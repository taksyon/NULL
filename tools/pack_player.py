"""Build the player's body, NULL, from two Rocketbox avatars and our own armour.

Needs Blender 4.2 or newer and ImageMagick 7. Run from the project root:

    blender -b --factory-startup --disable-autoexec -P tools/pack_player.py -- [SOURCE] [NAME ...]

SOURCE is the directory filled by tools/fetch_actors.py. NAME is what to build, without
names everything is:

    body     null.nac         the whole body
    arms     null_arms.nac    sleeves and gloves for the first person
    hands                     the same without the maps, which stay as they are in the
                              packed file: a few seconds instead of minutes
    clips    null_clips.nac   how the whole body moves (player_poses.py)
    right    null_right.nac   how the arms in front of the camera move: the blade
    left     null_left.nac    the launcher and the powers
    climb    null_climb.nac   both hands on ladders and ledges

The last three need null_arms.nac, because the fingers close until they touch something.
The avatars share one skeleton, so parts of them can be combined freely:

    Male_Adult_18    hood, torso and sleeves
    Police_Male_02   trousers, boots and gloves

Everything else is made here with the helpers in player_shapes.py: mask, plates,
belt, light seams and the coat. Weapons are not in these files. src/armor.rs adds
them, so that first and third person show the same ones.

Output:

assets/packed/null.nac       the whole body, with bones for the coat
assets/packed/null_arms.nac  sleeves and gloves only, finer, for the first person. It
                             has 18 more bones for the fingers, see hand_rig.py

Both use the layout described in pack_actors.py with these differences:
    "NAC2" instead of "NAC1"
    after the bones: u32 chains, u32 links, then for each chain links + 1 bind
               positions (3 f32). Link l of chain c is bone 35 + c * links + l.
               Bone 34 is the blade
    per vertex 4 more bytes at the end, a colour and a code: 255 plain colour,
               160 a light seam, 0 use the textures
"""

import json
import math
from pathlib import Path
import struct
import sys

import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from actor_rig import BONES, G, HIP, INDEX, bones_world, load, orthonormal  # noqa: E402
from actor_rig import Skeleton  # noqa: E402
import arm_climb  # noqa: E402
import arm_left  # noqa: E402
import arm_right  # noqa: E402
import arm_shape  # noqa: E402
import hand_rig  # noqa: E402
import pack_actors as pack  # noqa: E402
import player_poses  # noqa: E402
from player_shapes import (  # noqa: E402
    GLOW, Coat, Shape, Wrap, box, finish, grid_faces, inlay, plate, rgb, rigid, ring, seam,
    shade, unit)

HOODIE, TROOPER = "Adults/Male_Adult_18", "Professions/Police_Male_02"
SCALE = 0.985  # Brings the hood to 1.79 m, with the eyes at the camera's height.
BLADE = len(BONES)
COAT = BLADE + 1
CELL = 1024

# The palette. Everything is close to black. Only wear and light stand out.
ICE = rgb(0x67FFF1, GLOW)
SHELL = rgb(0x2A2E35)
PLATE = rgb(0x363C45)
DARK = rgb(0x17191E)
INK = rgb(0x0B0D11)
STRAP = rgb(0x1E1F22)
STEEL = rgb(0x59616A)


class Donor:
    """One avatar's mesh in game space, as plain arrays with a row per corner."""

    def __init__(self, name):
        self.folder = pack.SOURCE / "Assets/Avatars" / name
        arm = load(next((self.folder / "Export").glob("*.fbx")))
        rot, pos = bones_world(arm, False)
        self.skeleton = Skeleton(rot, pos * SCALE)
        # The game's shared rig folds ring and little finger into the middle finger. The
        # arms keep every joint, see apart().
        at = np.array(arm.matrix_world)
        place = {n: at @ np.array(arm.data.bones[f"Bip01 {n}"].matrix_local) for n in hand_rig.JOINTS}
        self.apart_rot = np.array([G @ orthonormal(m[:3, :3]) for m in place.values()])
        self.apart_pos = np.array([G @ m[:3, 3] for m in place.values()]) * SCALE
        self.fingers = {n: p for n, p in zip(place, self.apart_pos) if "Finger" in n}
        source = max((o for o in bpy.data.objects if o.type == "MESH"),
                     key=lambda o: len(o.data.vertices))
        self.source = source
        mesh = source.data
        world = np.array(source.matrix_world)
        co = np.empty(len(mesh.vertices) * 3)
        mesh.vertices.foreach_get("co", co)
        self.points = (co.reshape(-1, 3) @ world[:3, :3].T + world[:3, 3]) @ G.T * SCALE
        self.bones, self.weights = pack.Avatar.weigh(source, len(self.points))
        self.apart_skin = pack.Avatar.weigh(source, len(self.points), hand_rig.bone, len(hand_rig.JOINTS))
        mesh.calc_loop_triangles()
        uv = np.empty(len(mesh.loops) * 2)
        mesh.uv_layers[0].data.foreach_get("uv", uv)
        self.uv = uv.reshape(-1, 2) * [1, -1] + [0, 1]  # Image rows run downwards.
        n = np.empty(len(mesh.loops) * 3)
        mesh.corner_normals.foreach_get("vector", n)
        self.normals = unit(n.reshape(-1, 3) @ orthonormal(world[:3, :3]).T @ G.T)
        self.tris = [(tuple(t.vertices), tuple(t.loops), mesh.materials[t.material_index].name
                      .split("_", 1)[1]) for t in mesh.loop_triangles]

    def apart(self):
        """From now on with all fifteen joints of each hand, as in hand_rig.py."""
        self.skeleton = Skeleton(self.apart_rot, self.apart_pos, hand_rig.INDEX, hand_rig.PARENTS)
        self.bones, self.weights = self.apart_skin

    def tips(self):
        """The end of every finger: the farthest point its last joint carries."""
        out = {}
        for s in "LR":
            for f, (_, before, last) in enumerate(hand_rig.CHAINS):
                a, b = (self.fingers[f"{s} {n}"] for n in (before, last))
                own = (self.apart_skin[0] == hand_rig.INDEX[f"{s} {last}"]) & (self.apart_skin[1] > 127)
                way = unit(b - a)
                out[f"{s} {f}"] = b + way * ((self.points[own.any(1)] - b) @ way).max()
        return out

    def main_bone(self, verts):
        """The bone that moves a triangle most."""
        total = np.zeros(len(hand_rig.JOINTS))
        for v in verts:
            np.add.at(total, self.bones[v], self.weights[v])
        return hand_rig.JOINTS[int(np.argmax(total))]


class Builder:
    """Collects vertices and triangles, then writes them in the NAC2 layout."""

    def __init__(self):
        self.rows, self.tris = [], []

    def cloth(self, donor, tris, x0, x1):
        """Textured triangles. Their map fills the atlas from x0 to x1."""
        lookup = {}
        for verts, loops, _ in tris:
            corner = []
            for v, l in zip(verts, loops):
                a, b = (c if 0 <= c <= 1 else c % 1 for c in donor.uv[l])
                key = (v, round(a, 4), round(b, 4), *np.round(donor.normals[l], 2))
                if key not in lookup:
                    lookup[key] = len(self.rows)
                    self.rows.append((*donor.points[v], *donor.normals[l], x0 + a * (x1 - x0), b,
                                      donor.bones[v], donor.weights[v], (255, 255, 255, 0)))
                corner.append(lookup[key])
            self.tris.append(corner)

    def shape(self, shape):
        p, n, tint, bones, weights, tris = finish(shape)
        start = len(self.rows)
        for row in zip(p, n, tint, bones, weights):
            self.rows.append((*row[0], *row[1], 0, 0, row[3], row[4], row[2]))
        self.tris += (tris + start).tolist()

    def write(self, path, donor, lift, size, images, chains=()):
        s = donor.skeleton
        data = bytearray(b"NAC2")
        data += struct.pack("<6I2f", len(self.rows), len(self.tris) * 3, len(s.pos), *size,
                            pack.MIPS, s.pos[0][1] / HIP, lift)
        for r, p, o in zip(s.rot, s.pos, s.offset):
            data += struct.pack("<9f3f3f", *r.ravel(), *p, *o)
        chains = np.asarray(chains, float)
        data += struct.pack("<2I", len(chains), chains.shape[1] - 1 if len(chains) else 0)
        data += chains.astype("<f4").tobytes()
        for v in self.rows:
            data += struct.pack("<8f4B4B4B", *v[:8], *v[8], *v[9], *v[10])
        data += np.array(self.tris, "<u4").tobytes()
        data += images if isinstance(images, bytes) else pack.compress(images[0]) + pack.compress(images[1])
        path.unlink(missing_ok=True)  # It may be a link to a shared file.
        path.write_bytes(data)
        print(f"{path.name}: {len(self.rows)} vertices, {len(self.tris)} triangles, "
              f"{size[0]}x{size[1]} maps, {len(data) / 1e6:.1f} MB, lift {lift:.3f}")


class Body:
    """Rays against the clothes, and weights copied from them."""

    def __init__(self, points, tris, bones, weights):
        self.tree = BVHTree.FromPolygons([Vector(p) for p in points], tris)
        self.points, self.tris, self.bones, self.weights = points, tris, bones, weights

    def ray(self, start, direction, reach):
        """Distance from an axis to the outermost surface, or nan."""
        start, direction = np.asarray(start, float), np.asarray(direction, float)
        far = start + direction * reach
        hit = self.tree.ray_cast(Vector(far), Vector(-direction), reach)
        return reach - hit[3] if hit[0] is not None else math_nan

    def soft(self, points):
        """Weights of the closest spot on the clothes, for things that must bend."""
        bones, weights = [], []
        for p in points:
            spot, _, face, _ = self.tree.find_nearest(Vector(p))
            verts = self.tris[face]
            near = np.array([1 / (1e-4 + np.linalg.norm(self.points[v] - np.array(spot)))
                             for v in verts])
            total = np.zeros(len(BONES))
            for v, k in zip(verts, near / near.sum()):
                np.add.at(total, self.bones[v], self.weights[v] * k)
            order = np.argsort(-total)[:4]
            w = total[order] / total[order].sum()
            b = np.floor(w * 255 + 0.5).astype(int)
            b[0] += 255 - b.sum()
            bones.append(order)
            weights.append(b)
        return np.array(bones), np.array(weights)


math_nan = float("nan")


def upper_part(donor):
    """Hoodie triangles: everything but its trousers, shoes, hands and face."""
    keep = []
    for t in donor.tris:
        if t[2] != "body":
            continue
        u, v = donor.uv[list(t[1])].mean(0)
        bone = donor.main_bone(t[0])
        side = u < 0.30 or u > 0.70
        if side and v < 0.425:  # Trousers.
            continue
        if any(k in bone for k in ("Foot", "Toe", "Calf", "Finger", "Hand")) and v > 0.7:
            continue
        keep.append(t)
    return keep


def lower_part(donor):
    """Trooper triangles: trousers from the waist down, boots, and gloves."""
    keep, y = [], donor.points[:, 1]
    for t in donor.tris:
        if t[2] != "body":
            continue
        u, v = donor.uv[list(t[1])].mean(0)
        bone = donor.main_bone(t[0])
        hand = "Hand" in bone or "Finger" in bone or ("Forearm" in bone and v > 0.82)
        leg = (any(k in bone for k in ("Thigh", "Calf", "Foot", "Toe", "Pelvis", "Spine"))
               and y[list(t[0])].max() < 0.99 and (u < 0.28 or u > 0.72 or v > 0.72))
        if hand or leg:
            keep.append(t)
    return keep


def deepen_hood(donor):
    """Pull the hood's rim forward and open it a little, so the mask sits in its shade."""
    head = (donor.weights * (donor.bones == INDEX["Head"])).sum(1) / 255
    p = donor.points
    step = lambda x, a, b: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
    front = step(p[:, 2], -0.03, 0.12) * head
    high = step(p[:, 1] / SCALE, 1.56, 1.76)
    p[:, 0] *= 1 + 0.075 * front
    p[:, 2] += front * (0.010 + 0.040 * high)
    p[:, 1] += front * high * 0.004


def mask(head):
    """The faceless front: a smooth shell with one thin line of light."""
    # Height, half width and depth of the front, from the chin to the forehead.
    profile = np.array([
        (1.488, 0.030, 0.108), (1.500, 0.050, 0.126), (1.520, 0.064, 0.141),
        (1.548, 0.075, 0.150), (1.580, 0.083, 0.153), (1.612, 0.088, 0.151),
        (1.6250, 0.0895, 0.149), (1.6256, 0.0885, 0.1455), (1.6440, 0.0888, 0.1455),
        (1.6446, 0.0895, 0.1500), (1.665, 0.0870, 0.149), (1.695, 0.0790, 0.138),
        (1.720, 0.0660, 0.120), (1.738, 0.0500, 0.098)]) * [SCALE, 1, 1]
    turns = np.linspace(-84, 84, 23)
    back = 0.028

    def at(y, w, z, turn, up=0.0):
        a = np.radians(turn)
        # A keel down the middle, and the slit dips towards the nose.
        keel = 0.007 * max(0, 1 - abs(turn) / 26)
        dip = -0.006 * np.cos(a) ** 4 if 1.59 < y / SCALE < 1.67 else 0
        return np.array([(w + up) * np.sin(a) * (1 + 0.06 * np.sin(a) ** 2), y + dip,
                         back + (z - back + keel + up) * max(0, np.cos(a)) ** 0.82])

    points = [at(*row, t) for row in profile for t in turns]
    n = len(turns)
    faces = grid_faces(len(profile), n)
    tints = []
    for i in range(len(profile) - 1):
        for j in range(n - 1):
            low = i < 5
            # Matte above and below. A glossy visor would show lamps as two eyes.
            tints.append(INK if 6 <= i <= 8 else SHELL if low else DARK)
    parts = [Shape(points, faces, tints, rigid(head), 32)]
    y, w, z = 1.6348 * SCALE, 0.0885, 0.1455
    line = np.linspace(-62, 62, 34)
    p = np.array([at(y, w, z, t, 0.0014) for t in line])
    q = np.array([at(y, w, z, t, 0.02) for t in line])
    parts.append(seam(p, q - p, 0.0085, ICE, rigid(head), 0.0012))
    # Breathing slots low on each cheek.
    for s in (-1, 1):
        for k in range(3):
            yy = (1.530 + k * 0.011) * SCALE
            t = np.linspace(s * 14, s * (34 - k * 3), 7)
            ww, zz = np.interp(yy, profile[:, 0], profile[:, 1]), np.interp(yy, profile[:, 0], profile[:, 2])
            p = np.array([at(yy, ww, zz, a, 0.0004) for a in t])
            q = np.array([at(yy, ww, zz, a, 0.02) for a in t])
            parts.append(seam(p, q - p, 0.0042, INK, rigid(head), 0.0006))
    return parts


def skull(head):
    """A dark lining behind the mask, so the hood never looks empty."""
    points, n, m = [], 20, 12
    for i in range(m):
        b = np.pi * (i / (m - 1) - 0.5)
        for j in range(n):
            a = 2 * np.pi * j / n
            points.append(np.array([0.084 * np.cos(b) * np.sin(a), (1.625 + 0.135 * np.sin(b)) * SCALE,
                                    0.032 + 0.090 * np.cos(b) * np.cos(a)]))
    faces = [[i * n + j, i * n + (j + 1) % n, (i + 1) * n + (j + 1) % n, (i + 1) * n + j]
             for i in range(m - 1) for j in range(n)]
    neck = [np.array([0.062 * np.sin(a), y * SCALE, z + 0.062 * np.cos(a)])
            for y, z in ((1.42, -0.01), (1.56, 0.02)) for a in np.arange(n) * 2 * np.pi / n]
    base = len(points)
    points += neck
    faces += [[base + j, base + (j + 1) % n, base + n + (j + 1) % n, base + n + j] for j in range(n)]
    return [Shape(points, faces, [INK] * len(faces), rigid(head), 80)]


def limb_armor(body, joint, fine=1):
    """Plates on both arms. `fine` adds columns for the first-person model."""
    parts = []
    for s, name in ((1, "L"), (-1, "R")):
        shoulder, elbow, wrist = (joint[INDEX[f"{name} {b}"]] for b in ("UpperArm", "Forearm", "Hand"))
        out = np.array([s, 0.25, 0.0])
        # Angles grow towards one side of the limb. Mirror them for the right arm.
        m = lambda rows: [(t, a * s, b * s) if s > 0 else (t, b * s, a * s) for t, a, b in rows]
        upper = Wrap(body.ray, shoulder, elbow, out, (-120, 120), (-0.22, 0.75), 10)
        shape, at = plate(upper, m([(-0.16, -30, 34), (-0.10, -62, 66), (0.10, -78, 80),
                                    (0.24, -66, 66), (0.33, -30, 30)]),
                          INDEX[f"{name} UpperArm"], PLATE, 0.008, 0.007, 0.004,
                          [("across", 0.13)], bulge=0.008, columns=11)
        parts.append(shape)
        parts.append(inlay(at, [(0.22, 0.17), (0.5, 0.235), (0.78, 0.17)], 0.0045, ICE,
                           rigid(INDEX[f"{name} UpperArm"])))
        shape, _ = plate(upper, m([(0.27, -52, 52), (0.42, -58, 58), (0.50, -26, 26)]),
                         INDEX[f"{name} UpperArm"], SHELL, 0.003, 0.006, 0.003, columns=9)
        parts.append(shape)
        lower = Wrap(body.ray, elbow, wrist, out, (-150, 150), (-0.05, 1.0), 8)
        bone = INDEX[f"{name} Forearm"]
        shape, at = plate(lower, m([(0.16, -34, 34), (0.24, -74, 74), (0.70, -66, 66),
                                    (0.86, -52, 52), (0.92, -20, 20)]), bone, PLATE,
                          0.004, 0.007, 0.0035, [("across", 0.34), ("along", 0.24), ("along", 0.76)],
                          columns=11 * fine, bulge=0.003)
        parts.append(shape)
        for x, a, b in ((0.42, 0.40, 0.80), (0.58, 0.46, 0.86)):
            parts.append(inlay(at, [(x, a), (x, b - 0.07), (0.5 + (x - 0.5) * 0.4, b)], 0.0032, ICE,
                               rigid(bone)))
        shape, _ = plate(lower, m([(-0.02, -26, 26), (0.05, -44, 44), (0.13, -30, 30)]),
                         bone, SHELL, 0.004, 0.010, 0.004, bulge=0.008)
        parts.append(shape)
        # Back of the glove: a plate between wrist and knuckles, with a light.
        index, middle = joint[INDEX[f"{name} Finger1"]], joint[INDEX[f"{name} Finger2"]]
        ahead = unit(middle - wrist)
        side = unit((index - middle) - ahead * ((index - middle) @ ahead))
        back = np.cross(side, ahead)
        back = back * np.sign(back @ out)
        center = wrist + (middle - wrist) * 0.62
        height = np.nanmax([body.ray(center + side * k, back, 0.08) for k in (-0.012, 0.0, 0.012)])
        hand = rigid(INDEX[f"{name} Hand"])
        axes = (side, ahead, back)
        parts.append(box(center + back * (height - 0.0025), axes, (0.050, 0.056, 0.011), 0.004, SHELL, hand))
        parts.append(box(center + back * (height + 0.003) + ahead * 0.006, axes, (0.034, 0.030, 0.006),
                         0.002, PLATE, hand))
        parts.append(box(center + back * (height + 0.0033) - ahead * 0.018, axes, (0.026, 0.0035, 0.004),
                         0.001, ICE, hand))
    return parts


def leg_armor(body, joint):
    parts = []
    for s, name in ((1, "L"), (-1, "R")):
        hip, knee, ankle = (joint[INDEX[f"{name} {b}"]] for b in ("Thigh", "Calf", "Foot"))
        ahead = np.array([0.25 * s, 0, 1.0])
        shin = Wrap(body.ray, knee, ankle, ahead, (-110, 110), (-0.2, 1.0), 10, 0.2)
        calf = INDEX[f"{name} Calf"]
        shape, at = plate(shin, [(0.16, -30, 30), (0.24, -56, 56), (0.55, -50, 50), (0.80, -34, 34),
                                 (0.86, -14, 14)], calf, PLATE, 0.005, 0.007, 0.004,
                          [("across", 0.30)], ridge=0.007, columns=11)
        parts += [shape]
        parts.append(inlay(at, [(0.5, 0.36), (0.5, 0.50)], 0.0045, ICE, rigid(calf)))
        shape, _ = plate(shin, [(-0.13, -26, 26), (-0.06, -48, 48), (0.06, -46, 46), (0.12, -24, 24)],
                         calf, SHELL, 0.006, 0.010, 0.005, bulge=0.012, columns=11)
        parts.append(shape)
        thigh = Wrap(body.ray, hip, knee, np.array([s, 0, 0.35]), (-90, 90), (0.1, 0.95), 10, 0.2)
        shape, _ = plate(thigh, [(0.36, -20, 20), (0.42, -38, 38), (0.68, -34, 34), (0.78, -14, 14)],
                         INDEX[f"{name} Thigh"], SHELL, 0.004, 0.007, 0.004, [("across", 0.50)])
        parts.append(shape)
    return parts


def back_armor(body):
    """A row of vertebra plates from the belt to the neck, split by light."""
    spine = Wrap(body.ray, (0, 1.44, 0.0), (0, 0.99, 0.0), (0, 0, -1), (-75, 75), (0, 1), 8, 0.3)
    parts, n = [], 7
    for i in range(n):
        t = 0.02 + i * 0.138
        wide = np.interp(i, [0, 1.5, n - 1], [11, 17, 9])
        bone = INDEX["Spine2" if i < 3 else "Spine1" if i < 5 else "Spine"]
        for s in (-1, 1):
            rows = [(t, s * 2.2, s * wide * 0.72), (t + 0.05, s * 2.2, s * wide),
                    (t + 0.118, s * 2.2, s * wide * 0.80)]
            shape, _ = plate(spine, rows, bone, PLATE if i % 2 == 0 else SHELL, 0.005, 0.008,
                             0.0035, columns=5)
            parts.append(shape)
        p = np.array([spine.at(0, t + k * 0.118, 0.0065) for k in np.linspace(0.04, 0.96, 8)])
        parts.append(seam(p, [[0, 0, -1]] * 8, 0.0060, ICE, rigid(bone), 0.002))
    return parts


def chest_armor(body):
    chest = Wrap(body.ray, (0, 1.44, -0.01), (0, 0.99, 0.0), (0, 0, 1), (-85, 85), (0, 1), 12, 0.32)
    bone = INDEX["Spine2"]
    parts = []
    for s in (-1, 1):
        shape, _ = plate(chest, [(0.10, s * 5, s * 30), (0.17, s * 4, s * 50), (0.34, s * 4, s * 56),
                                 (0.44, s * 6, s * 30)], bone, SHELL, 0.004, 0.007, 0.004,
                         [("across", 0.25)], columns=9)
        parts.append(shape)
        # Narrow plates over the belly that can fold when the waist bends.
        for i, wide in enumerate((34, 31, 27, 23)):
            t = 0.485 + i * 0.115
            shape, _ = plate(chest, [(t, s * 3, s * wide * 0.86), (t + 0.025, s * 3, s * wide),
                                     (t + 0.10, s * 3, s * wide * 0.72)],
                             INDEX["Spine1" if i < 2 else "Spine"], SHELL if i % 2 else DARK,
                             0.003, 0.006, 0.003, columns=7)
            parts.append(shape)
    return parts


def straps(body):
    """The harness that carries the sheath: one strap around the chest."""
    # A slanted loop through the right shoulder and under the left arm.
    normal = unit([0.72, 0.70, 0.02])
    center = np.array([-0.01, 1.28, -0.005])
    u = unit(np.cross(normal, [0, 0, 1]))
    v = np.cross(normal, u)
    p, n = [], []
    for a in np.linspace(0, 2 * np.pi, 49):
        d = u * np.cos(a) + v * np.sin(a)
        r = body.ray(center, d, 0.26)
        p.append((r, d))
        n.append(d)
    r = np.array([x[0] for x in p])
    r = np.where(np.isfinite(r), r, np.nanmedian(r))
    for _ in range(4):
        r = np.maximum(r, np.convolve(np.pad(r, 1, mode="wrap"), [.25, .5, .25], "valid"))
    points = np.array([center + x[1] * (k + 0.006) for x, k in zip(p, r)])
    return [seam(points, n, 0.034, STRAP, body.soft, 0.004)]


def coat_maps(coat, x0, x1):
    """The coat's vertices, textured with the plain back of the hoodie."""
    p, n, uv, bones, weights, tris = coat.sheet()
    lo, hi = np.array([0.385, 0.045]), np.array([0.625, 0.300])
    uv = lo + uv * (hi - lo)
    rows = [(*a, *b, x0 + c[0] * (x1 - x0), c[1], d, e, (255, 255, 255, 0))
            for a, b, c, d, e in zip(p, n, uv, bones, weights)]
    return rows, tris


def cloud(size, cells, seed):
    """Smooth random blotches in 0..1, for dirt."""
    rng = np.random.default_rng(seed)
    out = np.zeros(size)
    for k, a in ((1, 0.5), (2, 0.28), (4, 0.15), (8, 0.07)):
        h, w = cells[1] * k + 1, cells[0] * k + 1
        g = rng.random((h, w))
        y, x = np.linspace(0, h - 1.001, size[0]), np.linspace(0, w - 1.001, size[1])
        i, j = y.astype(int), x.astype(int)
        fy, fx = y - i, x - j
        fy, fx = (fy * fy * (3 - 2 * fy))[:, None], fx * fx * (3 - 2 * fx)
        a0 = g[i][:, j] * (1 - fx) + g[i][:, j + 1] * fx
        a1 = g[i + 1][:, j] * (1 - fx) + g[i + 1][:, j + 1] * fx
        out += a * (a0 * (1 - fy) + a1 * fy)
    return out


def dress(donor, size, level, contrast, seed):
    """One donor's body map, dyed nearly black and dirtied, and its surface map."""
    folder = donor.folder / "Textures"
    prefix = next(folder.glob("*_body_color.tga")).name[:-len("_color.tga")]
    full = [pack.pixels(folder / f"{prefix}_{k}.tga", (2048, 2048)) for k in ("color", "normal", "specular")]
    color, bump, gloss = (resize(m, size) for m in full)
    rgb_ = color[..., :3]
    lum = (rgb_ * [0.3, 0.59, 0.11]).sum(-1)
    # Bare fingers are warm, cloth is grey. Give skin the tone of the glove.
    skin = np.clip((rgb_[..., 0] - rgb_[..., 2] - 0.09) * 14, 0, 1)
    lum = lum * (1 - skin) + skin * (0.07 + 0.07 * lum)
    middle = np.median(lum[lum > 0.02])
    tone = level * (lum / middle) ** contrast
    dirt = cloud(tone.shape, (7, 7), seed)
    streak = cloud(tone.shape, (40, 5), seed + 1)
    tone *= 0.72 + 0.56 * dirt
    dust = np.clip((dirt + streak - 1.12) * 2.4, 0, 1)[..., None]
    out = tone[..., None] * np.array([0.90, 0.97, 1.10])
    out = out * (1 - dust * 0.5) + dust * 0.5 * np.array([0.20, 0.19, 0.175])
    g = gloss[..., :3].mean(-1)
    rough = np.clip(0.88 - 0.45 * np.sqrt(g) + 0.18 * (dirt - 0.5), 0.42, 0.95)
    rough = rough * (1 - skin) + skin * 0.62
    flat = np.ones_like(rough)
    paint = np.dstack([np.clip(out, 0, 1), flat])
    bump = 0.5 + (bump - 0.5) * 0.8  # The knit is coarse. Keep it from shimmering.
    surface = np.dstack([rough, bump[..., 1], np.zeros_like(rough), bump[..., 0]])
    return paint.astype(np.float32), surface.astype(np.float32)


def resize(image, size):
    """Shrink by averaging whole pixels, or keep as it is."""
    h, w = image.shape[:2]
    ky, kx = h // size[1], w // size[0]
    assert h == ky * size[1] and w == kx * size[0], (image.shape, size)
    return image.reshape(size[1], ky, size[0], kx, -1).mean((1, 3))


def build_body(hoodie, trooper):
    b = Builder()
    deepen_hood(hoodie)
    upper, lower = upper_part(hoodie), lower_part(trooper)
    b.cloth(hoodie, upper, 0, 0.5)
    b.cloth(trooper, lower, 0.5, 1)
    joint = hoodie.skeleton.pos
    n = len(hoodie.points)
    points = np.concatenate([hoodie.points, trooper.points])
    bones = np.concatenate([hoodie.bones, trooper.bones])
    weights = np.concatenate([hoodie.weights, trooper.weights])
    tris = [t[0] for t in upper] + [tuple(v + n for v in t[0]) for t in lower]
    body = Body(points, tris, bones, weights)
    head = INDEX["Head"]
    shapes = mask(head) + skull(head) + limb_armor(body, joint) + leg_armor(body, joint)
    shapes += back_armor(body) + chest_armor(body) + straps(body)
    belt, at = ring(body.ray, 0.985, 0.042, STRAP, body.soft)
    shapes.append(belt)
    hips = body.soft
    up = np.array([0, 1.0, 0])
    for angle, size, tint in ((0, (0.060, 0.050, 0.014), STEEL), (0.95, (0.060, 0.085, 0.034), DARK),
                              (-0.95, (0.060, 0.085, 0.034), DARK), (2.45, (0.075, 0.075, 0.036), DARK),
                              (-2.45, (0.095, 0.070, 0.036), DARK)):
        out = np.array([np.sin(angle), 0, np.cos(angle)])
        c = at(angle, -0.012 if tint is DARK else 0, size[2] * 0.4)
        shapes.append(box(c, (np.cross(up, out), up, out), size, 0.006, tint, hips))
        if tint is DARK:
            shapes.append(box(c + out * size[2] * 0.42 + up * size[1] * 0.22,
                              (np.cross(up, out), up, out), (size[0] * 1.04, size[1] * 0.5, 0.012),
                              0.003, STRAP, hips))
    coat = Coat(body.ray, 0.985, COAT)
    rows, faces = coat_maps(coat, 0, 0.5)
    start = len(b.rows)
    b.rows += rows
    b.tris += (faces + start).tolist()
    for s in shapes + coat.hem(INK):
        b.shape(s)
    sole = np.array([r[:3] for r in b.rows])[:, 1].min()
    maps = [dress(hoodie, (CELL, CELL), 0.155, 1.5, 3), dress(trooper, (CELL, CELL), 0.150, 1.15, 5)]
    images = [np.concatenate([m[i] for m in maps], 1) for i in (0, 1)]
    b.write(pack.OUT / "null.nac", hoodie, -sole, (2 * CELL, CELL), images, coat.joints())


# Where the sleeves and gloves are on the 2048 pixel source maps (left, top, right,
# bottom), and where they go on the arms' own atlas. Nothing is scaled down: these
# are the only surfaces the camera ever gets close to.
SLEEVES = [((0, 870, 640, 1766), (0, 0)), ((1408, 870, 2048, 1766), (640, 0))]
GLOVES = [((0, 1664, 512, 2048), (1280, 0)), ((1536, 1664, 2048, 2048), (1280, 384))]
ARMS_SIZE = (2048, 1024)


def refine(donor, tris, shape, levels=2):
    """Smooth a piece of a mesh by subdividing it. Returns arrays per corner. `shape` may
    move the fine points afterwards, see arm_shape.py."""
    used = sorted({v for t in tris for v in t[0]})
    place, welded = {}, {}
    for v in used:  # Join the doubled vertices along texture seams.
        welded[v] = place.setdefault(tuple(np.round(donor.points[v], 5)), len(place))
    mesh = bpy.data.meshes.new("arms")
    mesh.from_pydata(list(place), [], [[welded[v] for v in t[0]] for t in tris])
    uv = mesh.uv_layers.new()
    for i, l in enumerate(l for t in tris for l in t[1]):
        uv.data[i].uv = donor.uv[l]
    o = bpy.data.objects.new("arms", mesh)
    bpy.context.collection.objects.link(o)
    # Blender blends weights while it subdivides.
    groups = [o.vertex_groups.new(name=n) for n in hand_rig.JOINTS]
    done = set()
    for v in used:
        if welded[v] in done:
            continue
        done.add(welded[v])
        for b, w in zip(donor.bones[v], donor.weights[v]):
            if w:
                groups[b].add([welded[v]], w / 255, "ADD")
    bpy.context.view_layer.objects.active = o
    o.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    # Pairs of triangles become quads again, which subdivide without dents.
    bpy.ops.mesh.tris_convert_to_quads(face_threshold=0.9, shape_threshold=1.2, uvs=True)
    bpy.ops.object.mode_set(mode="OBJECT")
    for p in mesh.polygons:
        p.use_smooth = True
    sub = o.modifiers.new("smooth", "SUBSURF")
    sub.levels = sub.render_levels = levels
    bpy.ops.object.modifier_apply(modifier="smooth")
    fine = Donor.__new__(Donor)
    fine.source = o
    weights = np.zeros((len(mesh.vertices), len(hand_rig.JOINTS)))
    for v in mesh.vertices:
        for g in v.groups:
            weights[v.index, g.group] += g.weight
    fine.bones = np.argsort(-weights, axis=1)[:, :4]
    w = np.take_along_axis(weights, fine.bones, 1)
    byte = np.floor(w / np.maximum(1e-9, w.sum(1, keepdims=True)) * 255 + 0.5).astype(int)
    byte[:, 0] += 255 - byte.sum(1)
    fine.weights = byte
    points = np.array([v.co for v in mesh.vertices])
    fine.flat = points  # Where they were, for painting.
    fine.points = shape(points, fine.bones, fine.weights)
    for v, p in zip(mesh.vertices, fine.points):
        v.co = p
    mesh.update()
    mesh.calc_loop_triangles()
    fine.uv = np.array([d.uv for d in mesh.uv_layers[0].data])
    fine.normals = np.array([n.vector for n in mesh.corner_normals])
    fine.tris = [(tuple(t.vertices), tuple(t.loops), "body") for t in mesh.loop_triangles]
    return fine


def spread_out(fine, points, normals, size):
    """Where on the hand every pixel of the map lies: position, normal and a mask."""
    w, h = size
    where, facing = np.zeros((h, w, 3)), np.zeros((h, w, 3))
    known = np.zeros((h, w), bool)
    for verts, loops, _ in fine.tris:
        a, b, c = uv = fine.uv[list(loops)] * size - 0.5
        area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        if abs(area) < 1e-9:
            continue
        x0, y0 = np.maximum(np.floor(uv.min(0)).astype(int) - 1, 0)
        x1, y1 = np.minimum(np.ceil(uv.max(0)).astype(int) + 2, size)
        x, y = np.meshgrid(np.arange(x0, x1), np.arange(y0, y1))
        k1 = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / area
        k2 = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area
        k = np.stack([1 - k1 - k2, k1, k2], -1)
        hit = k.min(-1) > -0.12  # A little over the edge, so that seams stay closed.
        rows, cols = y[hit], x[hit]
        where[rows, cols] = k[hit] @ points[list(verts)]
        facing[rows, cols] = k[hit] @ normals[list(verts)]
        known[rows, cols] = True
    return where, facing, known


class Flat:
    """A fine piece before arm_shape.py changed it: what the maps are drawn on."""

    def __init__(self, fine):
        self.points, self.uv, self.tris = fine.flat, fine.uv, fine.tris


def tailor(donor, fine, images, x0):
    """Work leather, seams and wrinkles into the gloves' part of the arms' maps.

    The scan shows bare finger tips and a smooth palm. Everything is laid out in
    millimetres on the hand itself, so nothing is stretched.
    """
    size = np.array(ARMS_SIZE)
    corners = np.array([t[0] for t in fine.tris])
    fine = Flat(fine)
    a, b, c = (fine.points[corners[:, k]] for k in range(3))
    normals = np.zeros_like(fine.points)
    for k in range(3):
        np.add.at(normals, corners[:, k], np.cross(b - a, c - a))
    where, facing, known = spread_out(fine, fine.points, unit(normals), size)
    rng = np.random.default_rng(11)
    paint, surface = images
    height = np.zeros(known.shape)
    tone = np.ones(known.shape)
    rough = np.full(known.shape, 0.60)
    thread = np.zeros(known.shape)
    middle = donor.skeleton.pos[INDEX["Pelvis"]][0]
    for s, sign in (("L", 1), ("R", -1)):
        side = known & ((where[..., 0] - middle) * sign > 0)
        side[:, :x0] = False
        wrist = donor.skeleton.pos[INDEX[f"{s} Hand"]]
        index, mid = donor.fingers[f"{s} Finger1"], donor.fingers[f"{s} Finger2"]
        ahead = unit(mid - wrist)
        across = unit((index - mid) - ahead * ((index - mid) @ ahead))
        palm = np.cross(ahead, across) * sign
        q = (where[side] - wrist) * 1000  # Millimetres from here on.
        x, z = q @ across, q @ ahead
        inner = np.clip((facing[side] @ palm - 0.05) * 3, 0, 1)
        up, dark, stitch = np.zeros(len(q)), np.ones(len(q)), np.zeros(len(q))
        # Padding on the palm: ball of the thumb, outer edge, and below the fingers.
        for cx, cz, hx, hz, lean, corner in ((21, 43, 11, 21, -0.30, 9), (-20, 45, 12, 23, 0.10, 9),
                                             (-5, 86, 29, 6.5, 0.06, 5)):
            u, v = x - cx - lean * (z - cz), z - cz
            dx, dz = np.abs(u) - hx + corner, np.abs(v) - hz + corner
            edge = np.hypot(np.maximum(dx, 0), np.maximum(dz, 0)) + np.minimum(np.maximum(dx, dz), 0) - corner
            up += inner * 1.5 / (1 + np.exp(edge * 1.8))
            up -= inner * 0.7 * np.exp(-(edge / 0.8) ** 2)
            dark *= 1 - inner * 0.45 * np.exp(-(edge / 0.9) ** 2)
            dark *= 1 + inner * 0.30 * np.exp(-((edge + 1.6) / 1.4) ** 2)
            dash = np.sin((np.arctan2(v, u) * (hx + hz) * 0.5) * 2.1) > -0.2
            stitch = np.maximum(stitch, inner * (z > 26) * dash * np.exp(-((edge + 2.6) / 0.42) ** 2))
        # Wrinkles where fingers bend, on both sides of every joint.
        for f in "1234":
            chain = [donor.fingers[f"{s} Finger{f}{k}"] for k in ("", "1", "2")]
            bone = unit(chain[2] - chain[1])
            for k in (1, 2):
                off = (where[side] - chain[k]) * 1000
                along = off @ bone
                near = np.exp(-((np.linalg.norm(off - along[:, None] * bone, axis=1) / 11) ** 6))
                for d, deep in ((-2.6, 0.5), (0, 1.0), (2.4, 0.6)):
                    cut = near * deep * np.exp(-((along - d) / 0.55) ** 2)
                    up -= cut * 0.45
                    dark *= 1 - 0.4 * cut
        # The three lines every palm has, pressed into the leather by use.
        for off in (np.hypot(x - 32, z - 36) - 27, z - 63 - 0.28 * x, z - 77 + 0.22 * x):
            line = inner * (np.abs(x) < 34) * (z > 14) * (z < 90) * np.exp(-(off / 0.8) ** 2)
            up -= line * 0.55
            dark *= 1 - 0.35 * line
        # Folds at the wrist, between the glove and the sleeve.
        fold = np.exp(-((z + 1) / 9) ** 2)
        up += fold * 0.25 * np.sin(z * 1.15 + 0.12 * x)
        dark *= 1 - fold * 0.2
        height[side], tone[side], thread[side] = up, dark, stitch
    # Leather: soft unevenness, then the grain, then pores.
    def noise(step):
        small = rng.random((known.shape[0] // step + 3, known.shape[1] // step + 3))
        r, c = np.mgrid[0:known.shape[0], 0:known.shape[1]] / step
        i, j = r.astype(int), c.astype(int)
        a, b = (t * t * (3 - 2 * t) for t in (r - i, c - j))
        return ((small[i, j] * (1 - a) + small[i + 1, j] * a) * (1 - b)
                + (small[i, j + 1] * (1 - a) + small[i + 1, j + 1] * a) * b)

    crease = noise(9) * 0.5 + noise(21) * 0.5
    grain = 1 - np.abs(noise(3) + noise(5) - 1)
    wear = np.clip(noise(37) * 0.6 + noise(13) * 0.4 - 0.45, 0, 1) * 2
    height -= crease * 0.35 + grain * 0.09 + noise(2) * 0.04
    tone *= 1.06 - 0.24 * crease - 0.12 * grain
    tone *= 0.82 + 0.5 * wear
    area = known.copy()
    area[:, :x0] = False
    # Keep what the scan has to say about padding on the back of the hand. Skin and
    # the pale gaps between the pieces become dark leather like the rest.
    old = paint[..., :3].mean(-1)
    old = np.clip(old / 0.15, 0.55, 1.35)
    value = 0.150 * tone * (0.35 + 0.65 * old)
    leather = value[..., None] * np.array([1.0, 0.97, 0.95])
    leather += thread[..., None] * np.array([0.13, 0.125, 0.115])
    paint[..., :3][area] = leather[area]
    # One pixel is about 0.4 mm on the hand.
    dy, dx = np.gradient(height / 0.42)
    keep = 0.75
    slope_x, slope_y = np.clip(-dx * 0.75, -0.5, 0.5), np.clip(dy * 0.75, -0.5, 0.5)
    surface[..., 3][area] = np.clip(0.5 + (surface[..., 3] - 0.5) * keep + slope_x * 0.5, 0.1, 0.9)[area]
    surface[..., 1][area] = np.clip(0.5 + (surface[..., 1] - 0.5) * keep + slope_y * 0.5, 0.1, 0.9)[area]
    surface[..., 0][area] = np.clip(rough + 0.14 * crease - 0.16 * wear + 0.2 * thread, 0.38, 0.9)[area]


def cuff(body, elbow, wrist, bones, count=48):
    """A padded leather cuff around the wrist. Glove and sleeve lie at almost the
    same height there, and without it one would poke through the other."""
    ahead = unit(wrist - elbow)
    u = unit(np.cross(ahead, [0, 1.0, 0]))
    v = np.cross(ahead, u)
    turns = np.arange(count) * 2 * math.pi / count
    out = np.cos(turns)[:, None] * u + np.sin(turns)[:, None] * v
    r = np.nanmax([[body.ray(wrist + ahead * z, d, 0.09) for d in out]
                   for z in (-0.022, -0.016, -0.010, -0.004)], 0)
    r = np.where(np.isfinite(r), r, np.nanmedian(r))
    for _ in range(4):
        r = np.maximum(r, (np.roll(r, 1) + r * 2 + np.roll(r, -1)) / 4)
    for _ in range(3):
        r = (np.roll(r, 1) + r * 2 + np.roll(r, -1)) / 4
    # Along the arm, and how far it stands off: a rolled edge, a groove, a rolled edge.
    profile = [(-0.026, -0.004), (-0.0255, 0.0012), (-0.0235, 0.0026), (-0.0205, 0.0028), (-0.0185, 0.0017),
               (-0.0165, 0.0024), (-0.0110, 0.0032), (-0.0055, 0.0026), (-0.0035, 0.0016),
               (0.0030, 0.0032), (0.0065, 0.0026), (0.0080, 0.0002), (0.0080, -0.0070)]
    points = np.concatenate([wrist + ahead * z + out * (r + d)[:, None] for z, d in profile])
    faces = []
    for k in range(len(profile) - 1):
        for i in range(count):
            j = (i + 1) % count
            faces.append([k * count + i, k * count + j, (k + 1) * count + j, (k + 1) * count + i])

    def weigh(p):
        # The far end goes along with the hand, the near end stays on the forearm.
        t = np.clip(((np.asarray(p) - wrist) @ ahead + 0.026) / 0.029, 0, 1)
        w = np.zeros((len(p), 4), int)
        w[:, 1] = np.round((0.10 + 0.40 * t) * 255)
        w[:, 0] = 255 - w[:, 1]
        return np.tile([*bones, 0, 0], (len(p), 1)), w

    tints = [shade(STRAP, 0.55 if k in (3, 4, 7, 8) else 0.85) for k in range(len(profile) - 1) for _ in range(count)]
    a, b, c = points[faces[count * 6][0]], points[faces[count * 6][1]], points[faces[count * 6][2]]
    if np.cross(b - a, c - a) @ (a - wrist) < 0:
        faces = [f[::-1] for f in faces]
    return Shape(points, faces, tints, weigh, 60)


def packed_maps(path):
    """The compressed images of a file packed earlier. They are at its end."""
    data = path.read_bytes()
    points, corners, bones = struct.unpack_from("<3I", data, 4)
    chains, links = struct.unpack_from("<2I", data, 36 + bones * 60)
    return data[44 + bones * 60 + chains * (links + 1) * 12 + points * 44 + corners * 4:]


def build_arms(hoodie, trooper, old=None):
    """`old` is an earlier file whose maps to keep, because packing them takes minutes."""
    b = Builder()
    pieces = []
    for donor in (hoodie, trooper):
        donor.apart()
    for donor, tris, crops, bones in (
            (hoodie, upper_part(hoodie), SLEEVES, ("UpperArm", "Forearm", "Hand")),
            (trooper, lower_part(trooper), GLOVES, ("Forearm", "Hand", "Finger"))):
        keep = [t for t in tris if any(k in donor.main_bone(t[0]) for k in bones)]
        joints = donor.skeleton.pos
        fine = refine(donor, keep, arm_shape.sleeves(joints) if donor is hoodie else arm_shape.fingers(joints, trooper.tips()))
        # Move each side's texture coordinates to its place on the atlas.
        for i, (u, v) in enumerate(fine.uv):
            (x0, y0, x1, y1), (x, y) = crops[0 if u < 0.5 else 1]
            px = np.clip(u * 2048, x0 + 1, x1 - 1) - x0 + x
            py = np.clip(v * 2048, y0 + 1, y1 - 1) - y0 + y
            fine.uv[i] = px / ARMS_SIZE[0], py / ARMS_SIZE[1]
        b.cloth(fine, fine.tris, 0, 1)
        pieces.append(fine)
    n = len(pieces[0].points)
    body = Body(np.concatenate([p.points for p in pieces]),
                [t[0] for t in pieces[0].tris] + [tuple(v + n for v in t[0]) for t in pieces[1].tris],
                np.concatenate([p.bones for p in pieces]), np.concatenate([p.weights for p in pieces]))
    joint = hoodie.skeleton.pos
    for s in limb_armor(body, joint, 2):
        b.shape(s)
    for s in "LR":
        fore, hand = INDEX[f"{s} Forearm"], INDEX[f"{s} Hand"]
        b.shape(cuff(body, joint[fore], joint[hand], (fore, hand)))
    if old:
        maps = packed_maps(old)
        b.write(pack.OUT / "null_arms.nac", hoodie, 0.0, ARMS_SIZE, maps)
        return
    images = [np.zeros((ARMS_SIZE[1], ARMS_SIZE[0], 4), np.float32) for _ in range(2)]
    images[0][..., 3] = 1
    for donor, crops, level, contrast, seed in ((hoodie, SLEEVES, 0.155, 1.5, 3),
                                                (trooper, GLOVES, 0.150, 1.15, 5)):
        maps = dress(donor, (2048, 2048), level, contrast, seed)
        for (x0, y0, x1, y1), (x, y) in crops:
            for image, m in zip(images, maps):
                image[y:y + y1 - y0, x:x + x1 - x0] = m[y0:y1, x0:x1]
    tailor(trooper, pieces[1], images, GLOVES[0][1][0])
    where, _, known = spread_out(pieces[0], pieces[0].flat, pieces[0].flat, np.array(ARMS_SIZE))
    known[:, GLOVES[0][1][0]:] = False
    arm_shape.cloth(joint, where, known, images)
    b.write(pack.OUT / "null_arms.nac", hoodie, 0.0, ARMS_SIZE, images)


def main():
    hoodie, trooper = Donor(HOODIE), Donor(TROOPER)
    if not pack.ONLY or "body" in pack.ONLY:
        build_body(hoodie, trooper)
    if not pack.ONLY or "arms" in pack.ONLY:
        build_arms(hoodie, trooper)
    if "hands" in pack.ONLY:
        build_arms(hoodie, trooper, pack.OUT / "null_arms.nac")
    if not pack.ONLY or "clips" in pack.ONLY:
        clips, grip = player_poses.library(pack.SOURCE, SCALE)
        pack.write_clips(clips, grip, "null_clips.nac")
    if not pack.ONLY or pack.ONLY & {"right", "left", "climb"}:
        pack_arms_clips()


def pack_arms_clips():
    """The clips of the first person, one file per lane of work: right, left, climb."""
    arms = hand_rig.Arms()
    stand = player_poses.in_front(arms, player_poses.standing(pack.SOURCE, SCALE)[2])
    none = np.eye(3), np.zeros(3)  # Only the right hand holds something for the game.
    for name, make in (("right", lambda: arm_right.clips(arms, stand)),
                       ("left", lambda: (arm_left.clips(arms, stand), none)),
                       ("climb", lambda: (arm_climb.clips(arms, stand), none))):
        if not pack.ONLY or name in pack.ONLY:
            clips, grip = make()
            pack.write_clips(clips, grip, f"null_{name}.nac", hand_rig.PARENTS)


if __name__ == "__main__":
    main()
