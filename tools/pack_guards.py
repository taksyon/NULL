"""Build everybody who wears a uniform of Voss Neural, and pack them into one file.

    blender -b --factory-startup --disable-autoexec -P tools/pack_guards.py -- [SOURCE] [--quick]

SOURCE is the directory filled by tools/fetch_actors.py. The cloth, the vests, pouches,
helmets and boots are two photographed Rocketbox officers. What they never wore, plates,
visors, respirators, collars, packs and weapons, is modelled in tools/guard_shapes.py from
the shapes of tools/guard_forms.py and painted by tools/guard_paint.py. --quick paints with
fewer samples, for trying things out. --keep-paint takes the pictures of the last run.

Output, little endian:

assets/packed/security.nac
    "NAG2", then u32: texture width, height, mips, number of people
    per person  name (12 bytes), u32: vertices, indices, indices from afar, bones, f32 hip,
                f32 lift, and the bones as in NAC1 (tools/pack_actors.py)
                per vertex position, normal, uv (8 f32), 4 bone indices, 4 weights (u8),
                RGB (u8) and a number that says what it is made of (u8), see KINDS
                indices    u32 triangles, first those for near, then those from afar
    textures    colour then surface, each BC3 with all its mips, shared by everybody.
                Colour: RGB, and how much light reaches the place in A.
                Surface: R roughness, G normal Y, B metal, A normal X
"""

import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor

import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from actor_poses import library  # noqa: E402
from actor_rig import BONES, G, HIP, Skeleton, bones_world, load, orthonormal  # noqa: E402
from actor_shape import round_off  # noqa: E402
import guard_paint  # noqa: E402
import guard_shapes  # noqa: E402
import pack_actors as pack  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets/packed"
args = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
QUICK = "--quick" in args
paths = [a for a in args if not a.startswith("--")]
SOURCE = Path(paths[0] if paths else ROOT / "assets/source/rocketbox").resolve()

WIDE, HIGH = 8192, 4096  # Size of the common pictures.
MIPS = 9

# What a corner is made of: the fourth byte of its colour (actor.frag).
KINDS = {"scan": 0, "gear": 60, "glass": 90, "torch": 100, "lamp": 115}
GEAR = (4096, 0, 4096)  # Where the painted parts lie in the common pictures: x, y, side.

# The two photographed officers, and where their pictures go, in pixels: x, y, width,
# height. The lower half of the picture of a head is empty, so other things lie there.
OFFICERS = {
    "patrol": {
        "folder": "Assets/Avatars/Professions/Police_Male_02",
        "cells": {"body": (0, 0, 2048, 2048), "helmet": (0, 2048, 1024, 1024),
                  "head": (0, 3072, 1024, 1024), "equipment": (1024, 3072, 512, 512),
                  "pistol": (1536, 3072, 512, 512)},
    },
    "riot": {
        "folder": "Assets/Avatars/Professions/Police_Female_01",
        "cells": {"body": (2048, 0, 2048, 2048), "helmet": (1024, 2048, 1024, 1024),
                  "head": (0, 3072, 1024, 1024), "equipment": (1024, 3584, 512, 512),
                  "pistol": (1536, 3072, 512, 512), "shotgun": (1536, 3584, 512, 512),
                  "machinegun": (0, 3584, 512, 512)},
    },
}
HEIGHT = 1.76


# Real units have their names on their backs. These places get the company's: which picture,
# middle and size in thousandths of it, how far it is turned, the text, and the share of the
# height the letters take.
LABELS = [
    ("patrol", "body", (497.5, 285, 122, 50), 180, "VNS", 0.80),
    ("patrol", "body", (437, 446, 78, 34), 4, "VNS 09", 0.62),
    ("riot", "body", (476, 445, 80, 32), 4, "VNS 09", 0.70),
    ("riot", "body", (149.5, 535.5, 60, 25), 0, "SECURITY", 0.62),
    ("riot", "body", (856.5, 534.5, 58, 25), 0, "SECURITY", 0.62),
    ("riot", "body", (541, 900, 128, 64), 86, "VNS", 0.70),
    ("patrol", "equipment", (107, 67, 60, 15), 0, "VNS TR-9", 0.8),
    ("riot", "equipment", (107, 67, 60, 15), 0, "VNS TR-9", 0.8),
]


class Officer:
    """One photographed officer: the mesh in game space, with every loose piece known."""

    def __init__(self, name):
        how = OFFICERS[name]
        self.name, self.folder, self.cells = name, SOURCE / how["folder"], how["cells"]
        arm = load(next((self.folder / "Export").glob("*.fbx")))
        rot, pos = bones_world(arm, False)
        source = max((o for o in bpy.data.objects if o.type == "MESH"),
                     key=lambda o: len(o.data.vertices))
        mesh = source.data
        world = np.array(source.matrix_world)
        n = len(mesh.vertices)
        co = np.empty(n * 3)
        mesh.vertices.foreach_get("co", co)
        co = (co.reshape(-1, 3) @ world[:3, :3].T + world[:3, 3]) @ G.T
        top, floor = co[:, 1].max(), co[:, 1].min()
        scale = HEIGHT / (top - floor)
        self.at = (co - [0, floor, 0]) * scale
        self.skeleton = Skeleton(rot, (pos - [0, floor, 0]) * scale)
        self.joints, self.weights = pack.Avatar.weigh(source, n)
        mesh.calc_loop_triangles()
        uv = np.empty(len(mesh.loops) * 2)
        mesh.uv_layers[0].data.foreach_get("uv", uv)
        self.uv = uv.reshape(-1, 2)
        normals = np.empty(len(mesh.loops) * 3)
        mesh.corner_normals.foreach_get("vector", normals)
        normals = normals.reshape(-1, 3) @ orthonormal(world[:3, :3]).T @ G.T
        self.normal = normals / np.maximum(1e-9, np.linalg.norm(normals, axis=1, keepdims=True))
        self.prefix = mesh.materials[0].name.split("_", 1)[0]
        kinds = [m.name.split("_", 1)[1] for m in mesh.materials]
        # A piece is everything that hangs together. It is known by its material and the
        # lowest number of its corners, which never changes.
        up = list(range(n))

        def root(a):
            while up[a] != a:
                up[a] = up[up[a]]
                a = up[a]
            return a
        for t in mesh.loop_triangles:
            a, b, c = sorted(root(v) for v in t.vertices)
            up[b] = up[c] = a
            up[root(c)] = root(a)
        first = {}
        for v in range(n):
            first.setdefault(root(v), v)
        self.triangles = [(kinds[t.material_index], first[root(t.vertices[0])], tuple(t.loops),
                           tuple(t.vertices)) for t in mesh.loop_triangles]

    def pieces(self):
        """Every loose piece: material, number, and how many triangles it has."""
        out = {}
        for kind, piece, _, _ in self.triangles:
            out[kind, piece] = out.get((kind, piece), 0) + 1
        return out

    def dress(self, out, keep):
        """Add all triangles to the mesh `out` for which keep(material, piece, middle) says yes."""
        seen = {}
        first = len(out.faces)
        for kind, piece, loops, corners in self.triangles:
            if kind not in self.cells or not keep(kind, piece, self.at[list(corners)].mean(0)):
                continue
            x, y, w, h = self.cells[kind]
            face = []
            for li, vi in zip(loops, corners):
                u, v = (c if 0 <= c <= 1 else c % 1 for c in self.uv[li])
                key = (vi, round(u, 4), round(v, 4), *np.round(self.normal[li], 2), kind)
                if key not in seen:
                    seen[key] = out.corner(
                        self.at[vi], self.normal[li],
                        ((x + u * w) / WIDE, (y + (1 - v) * h) / HIGH),
                        self.joints[vi], self.weights[vi], (255, 255, 255), "scan")
                face.append(seen[key])
            out.faces.append(face)
        plain = len(out.faces) - first
        if not plain:
            return
        out.afar += out.faces[first:]   # what was good enough before is good enough from afar
        out.faces[first:] = round_off(out.corners, out.faces[first:])
        print(f"{out.name}: {plain} photographed triangles, {len(out.faces) - first} with rounder outlines")


class Packed(Officer):
    """Somebody whose clothes are in a file of their own already, made by tools/pack_actors.py.
    Only what is worn on top of them comes from here."""

    def __init__(self, name):
        self.name, self.cells = name, {}
        data = (OUT / f"{name}.nac").read_bytes()
        assert data[:4] in (b"NAC1", b"NAC3")
        nv, ni, nb, width, height, _ = struct.unpack_from("<6I", data, 4)
        at = 32 if data[:4] == b"NAC3" else 28
        self.lift = struct.unpack_from("<2f", data, at)[1]
        at += 8
        frames = np.frombuffer(data, "<f4", nb * 15, at).reshape(nb, 15).astype(float)
        self.skeleton = Skeleton(frames[:, :9].reshape(-1, 3, 3), frames[:, 9:12])
        row = np.frombuffer(data, np.dtype([("f", "<f4", 8), ("b", "u1", 8)]), nv, at + nb * 60)
        self.at, self.normal, self.uv = row["f"][:, :3].astype(float), row["f"][:, 3:6].astype(float), row["f"][:, 6:8].astype(float)
        self.joints, self.weights = row["b"][:, :4].astype(int), row["b"][:, 4:].astype(int)
        faces = np.frombuffer(data, "<u4", ni, at + nb * 60 + nv * 40).reshape(-1, 3)
        border = height / width     # the head has its own square, right of the body's
        self.triangles = [("head" if self.uv[f[0], 0] > border else "body", 0, tuple(f), tuple(int(i) for i in f)) for f in faces]


# Parts with a smaller radius than this, in metres, are left out from afar.
SMALL = 0.0085
# How much is one from afar. At 9 m a pixel of a wide screen covers 7 mm.
CELL = 0.010


class Person:
    """The finished mesh of one kind of guard."""

    def __init__(self, name, skeleton):
        self.name, self.skeleton = name, skeleton
        self.corners, self.faces = [], []
        self.afar = []      # coarser faces between the same corners, for whoever stands far away

    def corner(self, at, normal, uv, joints, weights, tint, kind):
        """Add a corner and say its number."""
        self.corners.append((*at, *normal, *uv, *joints, *weights, *tint, KINDS[kind]))
        return len(self.corners) - 1

    def thin_out(self, faces, cell):
        """The same parts with fewer triangles, for a distance at which `cell` metres are hardly a
        pixel: all corners of one cell become one of them. Each patch of the picture is thinned
        out by itself, or it would show the paint of its neighbour."""
        f = np.array(faces)
        at = np.array([c[:3] for c in self.corners], float)
        patch = np.arange(len(at))
        while True:
            low = np.minimum(np.minimum(patch[f[:, 0]], patch[f[:, 1]]), patch[f[:, 2]])
            new = patch.copy()
            for i in range(3):
                np.minimum.at(new, f[:, i], low)
            new = new[new]
            if (new == patch).all():
                break
            patch = new
        used = np.unique(f)
        cells = np.floor(at[used] / cell).astype(np.int64)
        _, where = np.unique(cells, axis=0, return_inverse=True)
        where = where.ravel()
        # One goal for all patches that meet in a cell, so that they still meet afterwards.
        count = np.bincount(where)
        goal = np.stack([np.bincount(where, at[used][:, k]) for k in range(3)], 1) / count[:, None]
        off = np.linalg.norm(at[used] - goal[where], axis=1)
        _, group = np.unique(np.stack([patch[used], where], 1), axis=0, return_inverse=True)
        group = group.ravel()
        order = np.lexsort((off, group))
        first = np.unique(group[order], return_index=True)[1]
        stands_for = np.arange(len(at))
        stands_for[used] = used[order[first]][group]
        g = stands_for[f]
        g = g[(g[:, 0] != g[:, 1]) & (g[:, 1] != g[:, 2]) & (g[:, 2] != g[:, 0])]
        # Turn every triangle so that equal ones look equal, and keep one of each.
        turn = np.argmin(g, axis=1)
        g = np.stack([g[np.arange(len(g)), (turn + k) % 3] for k in range(3)], 1)
        return np.unique(g, axis=0).tolist()

    def pack(self, lift):
        """The bytes of this person, see the top of this file."""
        s = self.skeleton
        c = np.array(self.corners, dtype=object)
        data = self.name.encode().ljust(12, b"\0")
        data += struct.pack("<4I2f", len(c), len(self.faces) * 3, len(self.afar) * 3, len(BONES), s.pos[0][1] / HIP, lift)
        for r, p, o in zip(s.rot, s.pos, s.offset):
            data += struct.pack("<9f3f3f", *r.ravel(), *p, *o)
        row = np.zeros(len(c), np.dtype([("f", "<f4", 8), ("b", "u1", 12)]))
        row["f"] = c[:, :8].astype(np.float32)
        row["b"] = c[:, 8:].astype(np.uint8)
        data += row.tobytes() + np.array(self.faces, "<u4").tobytes() + np.array(self.afar, "<u4").tobytes()
        print(f"{self.name}: {len(c)} corners, {len(self.faces)} triangles, {len(self.afar)} from afar")
        return data


# ------------------------------------------------------------------ pictures

def scans(officers):
    """Both common pictures with everything that was photographed."""
    color = np.zeros((HIGH, WIDE, 4), np.float32)
    color[..., 3] = 1
    surface = np.zeros((HIGH, WIDE, 4), np.float32)
    surface[:] = (0.8, 0.5, 0, 0.5)
    done = set()
    for o in officers:
        for kind, cell in o.cells.items():
            if cell in done:
                continue
            done.add(cell)
            x, y, w, h = cell
            image = lambda part: o.folder / "Textures" / f"{o.prefix}_{kind}_{part}.tga"
            rgb = pack.pixels(image("color"), (w, h))[..., :3]
            bump = pack.pixels(image("normal"), (w, h))
            gloss = pack.pixels(image("specular"), (w, h))[..., :3].mean(-1)
            rough = np.clip(0.93 - 0.62 * np.sqrt(np.clip(gloss, 0, 1)), 0.28, 0.95)
            # Heads and what is painted later have nothing in the lower half.
            rows = h // 2 if kind == "head" else h
            color[y:y + rows, x:x + w, :3] = rgb[:rows]
            surface[y:y + rows, x:x + w] = np.stack(
                [rough, bump[..., 1], np.zeros_like(rough), bump[..., 0]], -1)[:rows]
    return color, surface


def relabel(color, surface, officers):
    """Cover the names of real units with a worn patch of the company's own."""
    rng = np.random.default_rng(9)
    for who, kind, (mx, my, w, h), turn, text, tall in LABELS:
        x, y, cw, ch = next(o for o in officers if o.name == who).cells[kind]
        mx, my, w, h = mx * cw / 1000, my * ch / 1000, w * cw / 1000, h * ch / 1000
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "a.gray"
            W, H = int(w * 4), int(h * 4)
            subprocess.run(["magick", "-size", f"{W}x{H}", "xc:black", "-fill", "white", "-font", str(guard_paint.FONT), "-pointsize", str(H * tall * 1.32),
                            "-gravity", "center", "-kerning", "4", "-annotate", "+0+0", text, "-depth", "8", f"gray:{out}"], check=True, env=pack.CALM)
            letters = np.frombuffer(out.read_bytes(), np.uint8).reshape(H, W) / 255.0
        a = np.radians(turn)
        r = int(np.hypot(w, h) / 2 + 4)
        gy, gx = np.mgrid[-r:r + 1, -r:r + 1].astype(float)
        u, v = gx * np.cos(a) + gy * np.sin(a), -gx * np.sin(a) + gy * np.cos(a)
        inside = np.clip(np.minimum(w / 2 - np.abs(u), h / 2 - np.abs(v)) + 0.5, 0, 1)
        # Four samples per pixel keep small letters readable.
        ink = np.zeros_like(u)
        for du, dv in ((-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)):
            i = np.clip(((v + dv + h / 2) * 4).astype(int), 0, H - 1)
            j = np.clip(((u + du + w / 2) * 4).astype(int), 0, W - 1)
            ink += letters[i, j] / 4
        rows, cols = slice(int(y + my) - r, int(y + my) + r + 1), slice(int(x + mx) - r, int(x + mx) + r + 1)
        fine = rng.random(u.shape)
        weave = 0.5 + 0.25 * np.sin(u * 2.1) + 0.25 * np.sin(v * 2.1)
        cloth = (0.088 + 0.026 * fine + 0.022 * weave)[..., None] * [1.0, 0.99, 0.975]
        edge = np.clip(np.minimum(w / 2 - np.abs(u), h / 2 - np.abs(v)) / 2.5, 0, 1)
        cloth = cloth * (0.6 + 0.4 * edge)[..., None]
        # Letters of rubber that is coming off.
        coarse = rng.random((r // 3 + 2, r // 3 + 2))
        old = coarse[(gy + r).astype(int) // 6 % coarse.shape[0], (gx + r).astype(int) // 6 % coarse.shape[1]]
        ink = ink * np.clip(1.30 - 0.50 * fine - 0.40 * old, 0, 1)
        face = cloth + (np.array([0.575, 0.57, 0.55]) - cloth) * ink[..., None]
        k = inside[..., None]
        color[rows, cols, :3] = color[rows, cols, :3] * (1 - k) + face * k
        flat = np.stack([0.86 - 0.22 * ink, np.full_like(u, 0.5) + 0.05 * np.sin(v * 2.1), np.zeros_like(u), np.full_like(u, 0.5) + 0.05 * np.sin(u * 2.1)], -1)
        surface[rows, cols] = surface[rows, cols] * (1 - k) + flat * k


# ------------------------------------------------------------------ parts

# Which bone is which on the other side of the body.
OTHER = {i: i + 10 if 6 <= i < 16 else i - 10 if 16 <= i < 26 else i + 4 if 26 <= i < 30 else i - 4 if 30 <= i < 34 else i
         for i in range(35)}


class Gear:
    """All parts of all ranks in one Blender object, to be unwrapped and painted together."""

    def __init__(self, dressed):
        """`dressed` lists (Person, Body)."""
        scene = bpy.context.scene.collection
        self.dressed = dressed
        self.forms = []
        mats = {}
        objects = []
        for i, (who, body) in enumerate(dressed):
            for form in body.parts:
                key = repr(form.paint) + repr([(s[0], *np.round(s[1], 4)) for s in form.signs]) if form.kind != "lamp" else "lamp"
                if key not in mats:
                    mats[key] = guard_paint.material("polymer" if form.kind == "lamp" else form.paint, form.signs)
                ob = form.build()
                ob.data.materials.append(mats[key])
                # The ranks stand apart while they are painted, so that nobody shades anybody.
                ob.location = (i * 3, -4 if form.bone == guard_shapes.GUN else 0, 0)
                mark = ob.data.attributes.new("form", "INT", "FACE")
                mark.data.foreach_set("value", np.full(len(ob.data.polygons), len(self.forms), np.int32))
                self.forms.append((who, body, form))
                objects.append(ob)
            # The clothes throw shadow on the parts.
            c = who.corners
            mesh = bpy.data.meshes.new("cloth")
            mesh.from_pydata([(k[0] + i * 3, -k[2], k[1]) for k in c], [], who.faces)
            scene.objects.link(bpy.data.objects.new("cloth", mesh))
        bpy.context.view_layer.update()
        bpy.ops.object.select_all(action="DESELECT")
        for ob in objects:
            ob.select_set(True)
        bpy.context.view_layer.objects.active = objects[0]
        bpy.ops.object.join()
        self.object = bpy.context.view_layer.objects.active
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
        self.strip()
        self.unwrap()

    def strip(self):
        """Throw away what nobody can ever see: undersides, and whatever lies inside something.
        It would cost triangles and, worse, room in the picture."""
        everything = [o for o in bpy.data.objects if o.type == "MESH"]
        points, faces = [], []
        for o in everything:
            first = len(points)
            points += [v.co[:] for v in o.data.vertices]
            faces += [tuple(first + i for i in p.vertices) for p in o.data.polygons]
        tree = BVHTree.FromPolygons(points, faces)
        rng = np.random.default_rng(3)
        ways = rng.normal(size=(22, 3))
        ways /= np.linalg.norm(ways, axis=1, keepdims=True)
        mesh = self.object.data
        glass = {i for i, (_, _, f) in enumerate(self.forms) if f.kind != "gear"}
        mark = mesh.attributes["form"].data
        gone = []
        for p in mesh.polygons:
            if mark[p.index].value in glass:
                continue
            n = np.array(p.normal)
            spots = [np.array(p.center)] + [(np.array(mesh.vertices[v].co) * 0.85 + np.array(p.center) * 0.15) for v in p.vertices]
            seen = False
            for spot in spots:
                start = Vector(spot + n * 0.0004)
                for w in ways:
                    k = w @ n
                    w = w if k > 0 else -w
                    if abs(k) > 0.10 and tree.ray_cast(start, Vector(w), 0.055)[3] is None:
                        seen = True
                        break
                if seen:
                    break
            if not seen:
                gone.append(p.index)
        flags = np.zeros(len(mesh.polygons), bool)
        flags[gone] = True
        # A part that hardly has anything left was built inside out, or lies inside another.
        marks = np.empty(len(flags), np.int32)
        mark.foreach_get("value", marks)
        for i in np.unique(marks):
            share = flags[marks == i].mean()
            if share > 0.8:
                print(f"gear: {share * 100:.0f} % of part {i}, {self.forms[i][2].name} of {self.forms[i][0].name}, is hidden")
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_mode(type="FACE")
        bpy.ops.mesh.select_all(action="DESELECT")
        bpy.ops.object.mode_set(mode="OBJECT")
        mesh.polygons.foreach_set("select", flags)
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.delete(type="FACE")
        # Fields without any area have no place in a picture and would break the unwrapping.
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.dissolve_degenerate(threshold=1e-6)
        bpy.ops.object.mode_set(mode="OBJECT")
        print(f"gear: {len(gone)} of {len(flags)} faces can never be seen")

    def unwrap(self):
        """Flatten everything onto one square, the more important parts larger."""
        mesh = self.object.data
        mesh.uv_layers.active = mesh.uv_layers.new(name="paint")
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.uv.smart_project(angle_limit=np.radians(62), margin_method="SCALED", island_margin=0.0, area_weight=0.0, correct_aspect=True, scale_to_bounds=False)
        bpy.ops.uv.select_all(action="SELECT")
        bpy.ops.uv.average_islands_scale()
        bpy.ops.object.mode_set(mode="OBJECT")
        n = len(mesh.polygons)
        mark = np.empty(n, np.int32)
        mesh.attributes["form"].data.foreach_get("value", mark)
        dense = np.array([(0.15 if f.kind == "lamp" else f.dense) for _, _, f in self.forms])[mark]
        count = np.empty(n, np.int32)
        mesh.polygons.foreach_get("loop_total", count)
        uv = np.empty(len(mesh.loops) * 2, np.float32)
        layer = mesh.uv_layers["paint"]
        layer.data.foreach_get("uv", uv)
        # Fields without any area have no place on the square. They would break the packing.
        uv = np.nan_to_num(uv, nan=0.0, posinf=0.0, neginf=0.0)
        uv[np.abs(uv) > 100] = 0
        uv = uv.reshape(-1, 2) * np.repeat(dense, count)[:, None]
        layer.data.foreach_set("uv", uv.astype(np.float32).ravel())
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.uv.select_all(action="SELECT")
        bpy.ops.uv.pack_islands(rotate=True, scale=True, margin_method="FRACTION", margin=3.0 / GEAR[2], shape_method="AABB" if QUICK else "CONCAVE")
        bpy.ops.object.mode_set(mode="OBJECT")
        mesh.calc_loop_triangles()
        layer.data.foreach_get("uv", (uv := np.empty(len(mesh.loops) * 2, np.float32)))
        uv = uv.reshape(-1, 2)
        tri = np.array([t.loops for t in mesh.loop_triangles])
        a, b, c = (uv[tri[:, i]] for i in range(3))
        wild = ~np.isfinite(uv).all(1) | (np.abs(uv) > 2).any(1)
        if wild.any():
            print(f"gear: {wild.sum()} corners have no place in the picture, for example in {self.forms[mark[mesh.loop_triangles[int(np.argmax(wild[tri].any(1)))].polygon_index]][2].name}")
            uv[wild] = 0
            layer.data.foreach_set("uv", uv.ravel())
            a, b, c = (uv[tri[:, i]] for i in range(3))
        flat = np.abs((b - a)[:, 0] * (c - a)[:, 1] - (b - a)[:, 1] * (c - a)[:, 0]).sum() / 2
        area = sum(p.area for p in mesh.polygons)
        print(f"gear: {len(self.forms)} parts, {len(tri)} triangles, {area:.2f} m2, {flat * 100:.0f} % of the square used, "
              f"{np.sqrt(flat * GEAR[2] ** 2 / area) / 1000:.2f} pixels per mm")

    def paint(self, color, surface):
        """Work out the look of every pixel and put it into the common pictures."""
        x, y, side = GEAR
        kept = Path(tempfile.gettempdir()) / f"null-gear-paint-{side}.npz"
        if "--keep-paint" in args and kept.exists():
            paint, finish, bumps = (np.load(kept)[k] for k in "abc")
        else:
            paint, finish, bumps = guard_paint.bake(self.object, side, 6 if QUICK else 20)
            np.savez(kept, a=paint, b=finish, c=bumps)
        code = lambda v: np.where(v <= 0.0031308, v * 12.92, 1.055 * np.maximum(v, 1e-6) ** (1 / 2.4) - 0.055)
        color[y:y + side, x:x + side, :3] = code(np.clip(paint, 0, 1))
        color[y:y + side, x:x + side, 3] = np.clip(finish[..., 2], 0, 1)
        surface[y:y + side, x:x + side] = np.stack([np.clip(finish[..., 0], 0.03, 1), bumps[..., 1], np.clip(finish[..., 1], 0, 1), bumps[..., 0]], -1)

    def dress(self):
        """Give every person their parts, both sides of the body included."""
        mesh = self.object.data
        nv, nl = len(mesh.vertices), len(mesh.loops)
        home, uv, normal = np.empty(nv * 3, np.float32), np.empty(nl * 2, np.float32), np.empty(nl * 3, np.float32)
        mesh.attributes["home"].data.foreach_get("vector", home)
        mesh.uv_layers["paint"].data.foreach_get("uv", uv)
        mesh.corner_normals.foreach_get("vector", normal)
        home, uv, normal = home.reshape(-1, 3) @ G.T, uv.reshape(-1, 2), normal.reshape(-1, 3) @ G.T
        mark = np.empty(len(mesh.polygons), np.int32)
        mesh.attributes["form"].data.foreach_get("value", mark)
        by_form = {}
        for t in mesh.loop_triangles:
            by_form.setdefault(int(mark[t.polygon_index]), []).append((tuple(t.loops), tuple(t.vertices)))
        def size(form):
            p = np.asarray(form.points, float)
            return np.linalg.norm(p.max(0) - p.min(0)) / 2
        for number, (who, body, form) in enumerate(self.forms):
            first = len(who.faces)
            tint = [form.tint >> s & 255 for s in (16, 8, 0)]
            if form.kind == "blur":     # Where on the disc of a rotor: actor.frag draws a smear.
                p = np.asarray(form.points, float)
                mid, wide = (p.max(0) + p.min(0)) / 2, np.ptp(p[:, 0]) / 2
                tint = lambda at: [int(127.5 + 127.5 * max(-1, min(1, t))) for t in ((at - mid) / wide)[[0, 2]]] + [0]
            carried = {}
            for s in (1, -1) if form.twin else (1,):
                seen = {}
                for loops, corners in by_form.get(number, []):
                    face = []
                    for li, vi in zip(loops, corners):
                        key = (vi, *np.round(uv[li], 5), *np.round(normal[li], 2))
                        if key not in seen:
                            if vi not in carried:
                                carried[vi] = body.carry(form.bone, home[vi])
                            joints, weights = carried[vi]
                            if s < 0:
                                joints = [OTHER[j] for j in joints]
                            u, v = uv[li]
                            seen[key] = who.corner(home[vi] * [s, 1, 1], normal[li] * [s, 1, 1],
                                                   ((GEAR[0] + u * GEAR[2]) / WIDE, (GEAR[1] + (1 - v) * GEAR[2]) / HIGH),
                                                   joints, weights, tint(home[vi]) if callable(tint) else tint, form.kind)
                        face.append(seen[key])
                    who.faces.append(face if s > 0 else face[::-1])
            if form.kind == "lamp" or size(form) > SMALL:
                who.large = getattr(who, "large", []) + who.faces[first:]
        for who, _ in self.dressed:
            who.afar += who.thin_out(who.large, CELL)


def shade(who, scans):
    """Darken the first `scans` corners of somebody, the photographed ones, where parts lie on
    them or stand close: a strap without a dark line below it seems to float."""
    at = np.array([c[:3] for c in who.corners], float)
    normal = np.array([c[3:6] for c in who.corners], float)
    body = [f for f in who.faces if who.corners[f[0]][8] != guard_shapes.GUN]
    tree = BVHTree.FromPolygons([Vector(p) for p in at], body)
    rng = np.random.default_rng(4)
    ways = rng.normal(size=(24, 3))
    ways /= np.linalg.norm(ways, axis=1, keepdims=True)
    known = {}
    for i in range(scans):
        key = (*np.round(at[i], 4), *np.round(normal[i], 1))
        if key not in known:
            n = normal[i]
            start = Vector(at[i] + n * 0.0025)
            free = total = 0.0
            for w in ways:
                w = w if w @ n > 0 else -w
                k = w @ n + 0.15
                hit = tree.ray_cast(start, Vector(w), 0.085)[3]
                free += k * (1 if hit is None else 0.75 * (hit / 0.085) ** 0.7)
                total += k
            known[key] = 0.25 + 0.75 * (free / total)
        c = who.corners[i]
        g = int(255 * known[key])
        who.corners[i] = (*c[:16], g, g, g, c[19])


def compress(image):
    """BC3 blocks for every mip level, largest first. Strips are squeezed side by side."""
    jobs = []
    for level in range(MIPS):
        if level:
            h, w, _ = image.shape
            image = image.reshape(h // 2, 2, w // 2, 2, 4).mean((1, 3))
        rows = max(256, 4)
        for y in range(0, image.shape[0], rows):
            jobs.append((np.clip(image[y:y + rows], 0, 1) * 255 + 0.5).astype(np.uint8))

    def squeeze(part):
        h, w, _ = part.shape
        with tempfile.TemporaryDirectory() as tmp:
            raw, dds = Path(tmp) / "a.rgba", Path(tmp) / "a.dds"
            raw.write_bytes(part.tobytes())
            subprocess.run(["magick", "-size", f"{w}x{h}", "-depth", "8", f"rgba:{raw}",
                            "-define", "dds:compression=dxt5", "-define", "dds:mipmaps=0",
                            "-define", f"dds:cluster-fit={'false' if QUICK else 'true'}", str(dds)],
                           check=True, env=pack.CALM)
            data = dds.read_bytes()
        assert data[:4] == b"DDS " and data[84:88] == b"DXT5" and len(data) == 128 + w * h
        return data[128:]
    with ThreadPoolExecutor(10) as pool:
        return b"".join(pool.map(squeeze, jobs))


def soles(person, idle):
    """How far to raise somebody so that the boots stand on the floor (see pack_actors)."""
    body = pack.Avatar.__new__(pack.Avatar)
    c = np.array(person.corners, dtype=object)
    low = (c[:, 1].astype(float) < 0.35) & (c[:, 8].astype(int) < guard_shapes.GUN)
    body.skeleton = person.skeleton
    body.points = c[low, :3].astype(float)
    body.joints = c[low, 8:12].astype(int)
    body.weights = c[low, 12:16].astype(float) / 255
    return -float(np.mean([body.skin(idle.q[i], idle.root[i])[:, 1].min() for i in range(0, len(idle.q), 20)]))


def main():
    start = time.time()
    tell = lambda what: print(f"{time.time() - start:6.1f} s  {what}")
    pack.SOURCE = SOURCE
    officers = {name: Officer(name) for name in OFFICERS}
    real = list(officers.values())
    officers |= {of: Packed(of) for of, _ in guard_shapes.RANKS.values() if of not in officers}
    idle = library(SOURCE)[0]["idle_m"]
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob)
    dressed, scans_ = [], []
    for name, (of, make) in guard_shapes.RANKS.items():
        body = make(officers[of])
        who = Person(name, officers[of].skeleton)
        officers[of].dress(who, lambda k, p, at: body.keep(k, p))
        dressed.append((who, body))
        scans_.append(len(who.corners))
    tell("everybody is dressed")
    gear = Gear(dressed)
    tell("parts are unwrapped")
    color, surface = scans(real)
    relabel(color, surface, real)
    gear.paint(color, surface)
    tell("parts are painted")
    gear.dress()
    data = struct.pack("<4s4I", b"NAG2", WIDE, HIGH, MIPS, len(dressed))
    for (who, body), count in zip(dressed, scans_):
        shade(who, count)
        data += who.pack(soles(who, idle) if count else body.officer.lift)
    tell("shadows are laid")
    data += compress(color) + compress(surface)
    (OUT / "security.nac").unlink(missing_ok=True)  # It may be a link to a shared file.
    (OUT / "security.nac").write_bytes(data)
    print(f"security.nac: {len(data) / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
