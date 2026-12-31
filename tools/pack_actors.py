"""Convert the pinned Rocketbox avatars into the files src/actor.rs loads.

Needs Blender 4.2 or newer and ImageMagick 7. Run from the project root:

    blender -b --factory-startup --disable-autoexec -P tools/pack_actors.py -- [SOURCE] [name ...]

SOURCE is the directory filled by tools/fetch_actors.py. Without names, every
model in assets/actors.json and the clip library are rebuilt. "clips", "habits", "gaits" and
"steps" are also valid names, and the last two are only made when they are the only one. See actor_rig.py for how the character tools fit together.

Output, all little endian:

assets/packed/<model>.nac
    "NAC3", then u32: vertices, indices, bones, texture width, height, mips
    u32        so many more indices follow the usual ones: fewer triangles between the same
               corners, for whoever stands far away. Files that begin with "NAC1" have neither
    f32 hip    this avatar's pelvis height / the animation rig's
    f32 lift   metres to raise the body so the soles touch y = 0
    per bone   bind rotation (9 f32, row major), bind position (3 f32), and
               offset from the parent joint in the parent's frame (3 f32)
    per vertex position, normal, uv (8 f32), 4 bone indices (u8), 4 weights (u8,
               summing to 255)
    indices    u32 triangles
    textures   colour then surface, each BC3 with all its mips

assets/packed/clips.nac
    "NCL1", u32 clips, u32 bones, one parent byte per bone (255 for the pelvis),
    padded to 4 bytes. The weapon's rotation (9 f32) and origin (3 f32) in the
    right hand's frame. Then per clip: 12-byte name, u32 frames, u32 loops,
    f32 frames per second, f32 stride in metres, the pelvis positions (3 f32 per
    frame) and the local rotations (4 i16 per bone per frame, scaled by 32767)
"""

import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

import bpy
import numpy as np

# Blender does not add the script's folder to the import path.
sys.path.insert(0, str(Path(__file__).resolve().parent))
from actor_gaits import gaits  # noqa: E402
from actor_habits import habits  # noqa: E402
from actor_poses import library  # noqa: E402
from actor_rig import (  # noqa: E402
    BONES, G, HIP, PARENTS, Pose, Skeleton, bones_world, load, orthonormal, runtime_bone, sample)
from actor_steps import takes  # noqa: E402
from actor_shape import comb, round_off  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
# The game looks into the folder NULL_ASSETS as well, so new models can be tried out beside the
# packed ones without touching those.
OUT = Path(os.environ.get("NULL_ASSETS") or ROOT / "assets/packed").resolve()
args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
SOURCE = Path(args[0] if args else ROOT / "assets/source/rocketbox").resolve()
ONLY = set(args[1:])
CATALOG = json.loads((ROOT / "assets/actors.json").read_text())

CELL = 2048  # Pixels per side for the body and head maps, as many as the scans have.
MIPS = 9
# With many threads ImageMagick's compression spends minutes waiting for itself.
CALM = {**os.environ, "OMP_NUM_THREADS": "1", "MAGICK_THREAD_LIMIT": "1"}


class Avatar:
    """One character's mesh, bind pose and textures, converted to game space."""

    def __init__(self, entry):
        folder = SOURCE / entry["folder"]
        arm = load(next((folder / "Export").glob("*.fbx")))
        rot, pos = bones_world(arm, False)
        source = max((o for o in bpy.data.objects if o.type == "MESH"),
                     key=lambda o: len(o.data.vertices))
        mesh = source.data
        world = np.array(source.matrix_world)
        n = len(mesh.vertices)
        co = np.empty(n * 3)
        mesh.vertices.foreach_get("co", co)
        co = (co.reshape(-1, 3) @ world[:3, :3].T + world[:3, 3]) @ G.T
        # Stand the mesh on y = 0 and scale it, and its bones, to the listed height.
        top, floor = co[:, 1].max(), co[:, 1].min()
        scale = entry["height"] / (top - floor)
        co = (co - [0, floor, 0]) * scale
        self.skeleton = Skeleton(rot, (pos - [0, floor, 0]) * scale)

        order, byte = self.weigh(source, n)

        mesh.calc_loop_triangles()
        uv = np.empty(len(mesh.loops) * 2)
        mesh.uv_layers[0].data.foreach_get("uv", uv)
        uv = uv.reshape(-1, 2)
        normals = np.empty(len(mesh.loops) * 3)
        mesh.corner_normals.foreach_get("vector", normals)
        normals = normals.reshape(-1, 3) @ orthonormal(world[:3, :3]).T @ G.T
        normals /= np.maximum(1e-9, np.linalg.norm(normals, axis=1, keepdims=True))

        self.atlas = Atlas(entry, folder / "Textures", [m.name for m in mesh.materials])
        # Blender stores uv and normal per triangle corner. The GPU needs one
        # vertex per distinct combination, so share corners that match.
        vertices, lookup, indices = [], {}, []
        for tri in mesh.loop_triangles:
            slot = self.atlas.slots.get(tri.material_index)
            if slot is None:
                continue  # A dropped material, such as the head under a helmet.
            x0, y0, x1, y1 = slot
            for li, vi in zip(tri.loops, tri.vertices):
                # Wrapped coordinates must stay inside their part of the atlas.
                u, v = (c if 0 <= c <= 1 else c % 1 for c in uv[li])
                key = (vi, round(u, 4), round(v, 4), *np.round(normals[li], 2))
                if key not in lookup:
                    lookup[key] = len(vertices)
                    # Image rows run top-down in the packed file, so flip v.
                    vertices.append((*co[vi], *normals[li], x0 + u * (x1 - x0),
                                     y0 + (1 - v) * (y1 - y0), order[vi], byte[vi]))
                indices.append(lookup[key])
        self.vertices, self.indices, self.coarse = vertices, indices, []
        self.points = np.array([v[:3] for v in vertices])
        self.joints = np.array([v[8] for v in vertices])
        self.weights = np.array([v[9] for v in vertices]) / 255

    @staticmethod
    def weigh(source, n, bone=runtime_bone, count=len(BONES)):
        """The four strongest bones per vertex, with byte weights totalling 255. `bone`
        says which of `count` bones takes over a bone of the source."""
        groups = [bone(g.name) for g in source.vertex_groups]
        weights = np.zeros((n, count))
        for v in source.data.vertices:
            for g in v.groups:
                weights[v.index, groups[g.group]] += g.weight
        order = np.argsort(-weights, axis=1)[:, :4]
        w = np.take_along_axis(weights, order, 1)
        w /= w.sum(1, keepdims=True)
        byte = np.floor(w * 255 + 0.5).astype(int)
        byte[:, 0] += 255 - byte.sum(1)  # Give the rounding error to the largest.
        return order, byte

    def skin(self, q, root):
        """Vertex positions in a pose. Mirrors the vertex shader, for checking.

        Each bone moves a vertex as if rigidly attached: express the vertex in
        the bone's bind frame, then place it with the bone's posed transform.
        The result is the weighted average over the vertex's bones.
        """
        s = self.skeleton
        rot, pos = Pose(s, q, root * s.pos[0][1] / HIP).world()
        out = np.zeros_like(self.points)
        for k in range(4):
            j = self.joints[:, k]
            local = np.einsum("nji,nj->ni", s.rot[j], self.points - s.pos[j])
            out += self.weights[:, k, None] * (np.einsum("nij,nj->ni", rot[j], local) + pos[j])
        return out

    def soften(self):
        """Rounder outlines (actor_shape.py). The old triangles are kept for the distance."""
        corners = [(*v[:8], *v[8], *v[9]) for v in self.vertices]
        self.coarse = self.indices
        faces = np.array(self.indices).reshape(-1, 3).tolist()
        faces = comb(corners, round_off(corners, faces), CELL / self.atlas.size[0])
        self.indices = [i for f in faces for i in f]
        self.vertices = [(*c[:8], np.array(c[8:12]), np.array(c[12:16])) for c in corners]

    def write(self, name, lift):
        """Save in the layout described at the top of this file."""
        s = self.skeleton
        data = bytearray(b"NAC3" if self.coarse else b"NAC1")
        data += struct.pack("<6I", len(self.vertices), len(self.indices), len(BONES), *self.atlas.size, MIPS)
        if self.coarse:
            data += struct.pack("<I", len(self.coarse))
        data += struct.pack("<2f", s.pos[0][1] / HIP, lift)
        for r, p, o in zip(s.rot, s.pos, s.offset):
            data += struct.pack("<9f3f3f", *r.ravel(), *p, *o)
        for v in self.vertices:
            data += struct.pack("<8f4B4B", *v[:8], *v[8], *v[9])
        data += np.array(self.indices, "<u4").tobytes() + np.array(self.coarse, "<u4").tobytes()
        data += self.atlas.color + self.atlas.surface
        (OUT / f"{name}.nac").unlink(missing_ok=True)  # It may be a link to a shared file.
        (OUT / f"{name}.nac").write_bytes(data)
        print(f"{name}: {len(self.vertices)} vertices, {len(self.indices) // 3} triangles, "
              f"{len(data) / 1e6:.1f} MB, lift {lift:.3f}")


class Atlas:
    """All of an avatar's maps in two images, so it draws with one texture pair.

    Body and head sit side by side at 2048 pixels. Hair cards and small gear
    share a half-width column on the right. `slots` maps a material index to its
    rectangle in 0..1 texture coordinates.

    colour   RGB plus opacity, which cuts out the hair
    surface  R roughness, G normal Y, A normal X. BC3 stores alpha separately from
             RGB, so splitting X and Y this way avoids blocky normals
    """

    def __init__(self, entry, folder, materials):
        self.slots = {}
        drop = entry.get("drop", [])
        kinds = [m.split("_", 1)[1] for m in materials]
        extra = [k for k in kinds if k not in ("body", "head") and k not in drop]
        assert len(extra) <= 2, extra
        cells = {"body": (0, 0, CELL, CELL)}
        x = CELL
        if "head" not in drop:
            cells["head"] = (x, 0, x + CELL, CELL)
            x += CELL
        half = CELL // 2
        for i, k in enumerate(extra):
            cells[k] = (x, i * half, x + half, (i + 1) * half)
        w = x + (half if extra else 0)
        self.size = (w, CELL)
        color = np.zeros((CELL, w, 4), np.float32)
        color[..., 3] = 1
        surface = np.zeros((CELL, w, 4), np.float32)
        surface[:] = (0.8, 0.5, 0, 0.5)
        for i, k in enumerate(kinds):
            if k not in cells:
                continue
            x0, y0, x1, y1 = cells[k]
            self.slots[i] = (x0 / w, y0 / CELL, x1 / w, y1 / CELL)
            size = (x1 - x0, y1 - y0)
            image = lambda part: folder / f"{materials[i]}_{part}.tga"
            rgba = pixels(image("color"), size)
            if k != "opacity":
                rgba[..., 3] = 1
            rgba[..., :3] = grade(rgba[..., :3], entry.get("grade", {}).get(k))
            bump = pixels(image("normal"), size) if image("normal").exists() else np.full(rgba.shape, 0.5)
            gloss = (pixels(image("specular"), size)[..., :3].mean(-1)
                     if image("specular").exists() else np.full(rgba.shape[:2], 0.08))
            # The source predates PBR. Read a bright highlight map as a smooth
            # surface, and keep skin between waxy and chalky.
            rough = np.clip(0.93 - 0.62 * np.sqrt(np.clip(gloss, 0, 1)), 0.28, 0.95)
            if k == "head":
                rough = np.clip(rough, 0.42, 0.85)
            color[y0:y1, x0:x1] = rgba
            surface[y0:y1, x0:x1] = np.stack(
                [rough, bump[..., 1], np.zeros_like(rough), bump[..., 0]], -1)
        self.color, self.surface = compress(color), compress(surface)


def grade(rgb, how):
    """Recolour a map to suit the setting, using the options in actors.json."""
    if not how:
        return rgb
    lum = (rgb * [0.3, 0.59, 0.11]).sum(-1, keepdims=True)
    if how.get("flatten"):
        # Hide yellow patches and bare fingers under the average fabric tone.
        warm = (rgb[..., 0] - rgb[..., 2])[..., None]
        mask = np.clip((warm - 0.09) * 14, 0, 1)
        lum = lum * (1 - mask) + mask * (0.09 + 0.16 * lum)
        rgb = rgb * (1 - mask) + lum * mask
    dyed = np.clip((lum + (rgb - lum) * how.get("saturation", 1)) * np.array(how.get("tint", [1, 1, 1])), 0, 1)
    if how.get("hands"):
        # Skin is known by how much less green and blue it has than red, and keeps its colour.
        red = np.maximum(rgb[..., :1], 1e-3)
        green, blue = rgb[..., 1:2] / red, rgb[..., 2:3] / red
        near = lambda x, low, high: np.clip((x - low) / 0.08, 0, 1) * np.clip((high - x) / 0.08, 0, 1)
        skin = near(green, 0.50, 0.90) * near(blue, 0.26, 0.80) * np.clip((red - 0.34) / 0.12, 0, 1)
        dyed = dyed * (1 - skin) + rgb * skin
    return dyed


def pixels(path, size):
    """Read and resize an image to float RGBA in 0..1, top row first."""
    raw = subprocess.run(
        ["magick", f"tga:{path}", "-resize", f"{size[0]}x{size[1]}!", "-depth", "8", "rgba:-"],
        check=True, capture_output=True).stdout
    return np.frombuffer(raw, np.uint8).reshape(size[1], size[0], 4).astype(np.float32) / 255


def compress(image):
    """BC3 blocks for every mip level, largest first.

    BC3 is a quarter of the size of RGBA8 and the GPU samples it directly.
    ImageMagick encodes it into a DDS file, whose 128-byte header we strip.
    """
    h, w, _ = image.shape
    out = b""
    with tempfile.TemporaryDirectory() as tmp:
        raw, dds = Path(tmp) / "a.rgba", Path(tmp) / "a.dds"
        for level in range(MIPS):
            a, b = w >> level, h >> level
            if level:
                image = image.reshape(b, 2, a, 2, 4).mean((1, 3))
            raw.write_bytes((np.clip(image, 0, 1) * 255 + 0.5).astype(np.uint8).tobytes())
            subprocess.run(["magick", "-size", f"{a}x{b}", "-depth", "8", f"rgba:{raw}",
                            "-define", "dds:compression=dxt5", "-define", "dds:mipmaps=0",
                            "-define", "dds:cluster-fit=true", str(dds)], check=True, env=CALM)
            data = dds.read_bytes()
            size = ((a + 3) // 4) * ((b + 3) // 4) * 16
            assert data[:4] == b"DDS " and data[84:88] == b"DXT5" and len(data) == 128 + size
            out += data[128:]
    return out


def write_clips(clips, grip, name="clips.nac", parents=PARENTS):
    """Save a library in the NCL1 layout described at the top of this file."""
    data = bytearray(b"NCL1") + struct.pack("<2I", len(clips), len(parents))
    data += bytes(p & 255 for p in parents) + bytes(-len(parents) % 4)
    data += struct.pack("<9f3f", *grip[0].ravel(), *grip[1])
    for title, c in clips.items():
        q = np.round(c.q / np.linalg.norm(c.q, axis=-1, keepdims=True) * 32767).astype("<i2")
        data += title.encode().ljust(12, b"\0")
        data += struct.pack("<2I2f", len(q), int(c.loop), c.fps, c.stride)
        data += c.root.astype("<f4").tobytes() + q.tobytes()
        print(f"clip {title}: {len(q)} frames at {c.fps:g} Hz, stride {c.stride:.3f}")
    (OUT / name).unlink(missing_ok=True)  # It may be a link to a shared file.
    (OUT / name).write_bytes(data)
    print(f"{name}: {len(data) / 1e6:.2f} MB")


def settle(clip, avatar, lift):
    """Shift each frame so the lowest point of the body rests on the floor.

    Authored poses only place joints. Flesh and gear around those joints would
    otherwise sink into the ground or hover, most visibly when lying down.
    """
    scale = avatar.skeleton.pos[0][1] / HIP
    for i in range(len(clip.q)):
        low = avatar.skin(clip.q[i], clip.root[i])[:, 1].min() + lift
        clip.root[i][1] -= low / scale


def main():
    """Convert the avatars, ground the clips on them, and write both."""
    if ONLY in ({"gaits"}, {"steps"}):
        # How people walk and run (actor_gaits.py), and how they set off and turn round
        # (actor_steps.py). They stand in the posture of habits.nac before and after.
        still = {s: sample(SOURCE / "Assets/Animations/all_animations_max_motextr_static" / f"{n}.max.fbx", 3)
                 for s, n in (("m", "m_idle_neutral_02"), ("f", "f_idle_neutral_01"))}
        make = gaits if ONLY == {"gaits"} else takes
        return write_clips(make(SOURCE, still), (np.eye(3), np.zeros(3)), f"{ONLY.copy().pop()}.nac")
    clips, grip = library(SOURCE)
    if not ONLY or "habits" in ONLY:
        write_clips(habits(SOURCE, clips), grip, "habits.nac")
    names = [n for n in CATALOG["models"] if not ONLY or n in ONLY]
    idle = clips["idle_m"]

    def sole(avatar):
        """Height that puts this avatar's shoes on the floor when standing."""
        frames = range(0, len(idle.q), 20)
        return -float(np.mean([avatar.skin(idle.q[i], idle.root[i])[:, 1].min() for i in frames]))

    for name in names:
        avatar = Avatar(CATALOG["models"][name])
        lift = sole(avatar)
        avatar.soften()
        avatar.write(name, lift)
    if not ONLY or "clips" in ONLY:
        # The trooper is the bulkiest body, so ground the authored clips with it.
        body = Avatar(CATALOG["models"]["trooper"])
        for name in ("aim", "strike", "stagger", "sneak", "cower", "fall", "drop", "slash", "stumble"):
            settle(clips[name], body, sole(body))
        # The female mocap was recorded on a rig that stands slightly higher than
        # the male one. Lower all of it by the same amount, so women's feet touch
        # the floor both here and in the clips that everybody shares.
        woman = Avatar(CATALOG["models"]["exec_f"])
        idle_f = clips["idle_f"]
        gap = sole(woman) + float(np.mean([
            woman.skin(idle_f.q[i], idle_f.root[i])[:, 1].min()
            for i in range(0, len(idle_f.q), 20)]))
        for name, c in clips.items():
            if name.endswith("_f"):
                c.root[:, 1] -= gap * HIP / woman.skeleton.pos[0][1]
        write_clips(clips, grip)


if __name__ == "__main__":
    main()
