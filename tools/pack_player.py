"""Build the player's body, NULL, from two Rocketbox avatars and a suit of our own.

Needs Blender 4.2 or newer and ImageMagick 7. Run from the project root:

    blender -b --factory-startup --disable-autoexec -P tools/pack_player.py -- [SOURCE] [NAME ...]

SOURCE is the directory filled by tools/fetch_actors.py. NAME is what to build, without
names everything is:

    body     suit.nac         the whole body
    outside                   the same without the maps, which stay as they are in the packed
                              file: half a minute instead of several
    arms     suit_arms.nac    sleeves and gloves for the first person
    hands                     the same without the maps
    clips    null_clips.nac   how the whole body moves (player_poses.py)
    right    null_right.nac   how the arms in front of the camera move: the blade
    left     null_left.nac    the launcher and the powers
    climb    null_climb.nac   both hands on ladders and ledges

The last three need suit_arms.nac, because the fingers close until they touch something.
The avatars share one skeleton, so parts of them can be combined freely. Only their shape under
the suit is left, and how it follows the bones:

    Male_Adult_18    torso and sleeves
    Police_Male_02   legs, boots and gloves

Everything one sees is made here:

    suit_cloth.py    pulls their clothes tight and paints the under-suit
    suit_mask.py     mask, turret, hood and collar
    suit_plates.py   all hard plates
    suit_shapes.py   panels, hoses, turned parts
    player_shapes.py belt, straps and the coat

Weapons are not in these files. src/armor.rs adds them, so that first and third person show the
same ones.

Output:

assets/packed/suit.nac       the whole body, with bones for the coat
assets/packed/suit_arms.nac  sleeves and gloves only, finer, for the first person. It
                             has 18 more bones for the fingers, see hand_rig.py

With NULL_ASSETS=FOLDER they go into that folder instead, and the game started with the same
setting reads them from there. The packed ones stay as they are.

Both use the layout described in pack_actors.py with these differences:
    "NAC2" instead of "NAC1"
    after the bones: u32 chains, u32 links, then for each chain links + 1 bind
               positions (3 f32). Link l of chain c is bone 35 + c * links + l.
               Bone 34 is the blade, and the one after the coat is the turret of the mask
    per vertex 4 more bytes at the end. The last one says what it is made of (suit_shapes.py).
               0 is the under-suit: it uses the maps, and the second byte is how much light its
               surroundings let through. For everything else the first three are its colour, and
               instead of a place on the maps there is how much light arrives and how much the
               edge has been rubbed
"""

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
from actor_rig import Skeleton, runtime_bone  # noqa: E402
import arm_climb  # noqa: E402
import arm_left  # noqa: E402
import arm_right  # noqa: E402
import arm_shape  # noqa: E402
import hand_rig  # noqa: E402
import pack_actors as pack  # noqa: E402
import player_poses  # noqa: E402
from player_shapes import Coat, Shape, finish, ring, seam, unit  # noqa: E402
import suit_cloth  # noqa: E402
import suit_mask  # noqa: E402
import suit_plates  # noqa: E402
from suit_shapes import FABRIC, darker, rgb, shade_all  # noqa: E402

HOODIE, TROOPER = "Adults/Male_Adult_18", "Professions/Police_Male_02"
SCALE = 0.985  # Brings the hood to 1.79 m, with the eyes at the camera's height.
BLADE = len(BONES)
COAT = BLADE + 1
TURRET = COAT + 2 * len(Coat.TURNS) * Coat.LINKS
CELL = 2048
STRAP = rgb(0x15171B, FABRIC)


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
        p, n, tint, bones, weights, tris, wear = finish(shape)
        start = len(self.rows)
        for row in zip(p, n, tint, bones, weights, wear):
            self.rows.append((*row[0], *row[1], 1, row[5], row[3], row[4], row[2]))
        self.tris += (tris + start).tolist()

    def shade(self):
        """Note down for every corner how much light the suit itself lets through to it."""
        place = np.array([r[:6] for r in self.rows], float)
        for i, light in enumerate(shade_all(place[:, :3], place[:, 3:], self.tris)):
            r = self.rows[i]
            if r[10][3] == 0:
                self.rows[i] = (*r[:10], (255, int(light * 255 + 0.5), 255, 0))
            else:
                self.rows[i] = (*r[:6], light, *r[7:])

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
            data += struct.pack("<8f4B4B4B", *v[:8], *(int(b) for b in v[8]), *(int(b) for b in v[9]), *v[10])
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
            total = np.zeros(max(len(BONES), int(self.bones.max()) + 1))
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
    """Hoodie triangles: torso and sleeves, without trousers, shoes, hands and face."""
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
    return [seam(points, n, 0.030, STRAP, body.soft, 0.0025)]


def tighten(donor, tris):
    """Pull a scan's clothes close to the body, with new normals."""
    donor.points = suit_cloth.fit(donor.points, donor.bones, donor.weights, donor.skeleton.pos)
    normals = suit_cloth.smooth_normals(donor.points, [t[0] for t in tris])
    for verts, loops, _ in tris:
        for v, l in zip(verts, loops):
            donor.normals[l] = normals[v]


class Sheet:
    """What spread_out needs to know about a scan: its triangles on the picture."""

    def __init__(self, donor, tris):
        self.points, self.tris = donor.points, tris
        self.uv = np.where((donor.uv >= 0) & (donor.uv <= 1), donor.uv, donor.uv % 1)


def blank(size):
    """An empty colour map and an empty surface map."""
    images = [np.zeros((size[1], size[0], 4), np.float32) for _ in range(2)]
    images[0][..., 3] = 1
    images[1][:] = (0.8, 0.5, 0, 0.5)
    return images


def build_body(hoodie, trooper, old=None):
    """`old` is an earlier file whose maps to keep, because packing them takes minutes."""
    b = Builder()
    upper, lower = upper_part(hoodie), lower_part(trooper)
    # The hood is a new one, the hem of the shirt ends under the belt.
    high = hoodie.points[:, 1]
    upper = [t for t in upper if high[list(t[0])].max() < 1.500 and high[list(t[0])].max() > 0.965
             or "arm" in hoodie.main_bone(t[0])]
    tighten(hoodie, upper)
    tighten(trooper, lower)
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
    shapes = suit_mask.mask(head, TURRET) + suit_mask.hood(head, bow) + suit_mask.neck(bow, INDEX["Spine2"], body)
    tips = trooper.tips()
    for s, name in ((1, "L"), (-1, "R")):
        shapes += suit_plates.shoulder(body, joint, s, name) + suit_plates.forearm(body, joint, s, name, False)
        # The shared skeleton has two fingers and a thumb. The other plates go with the second.
        at = {k[2:]: v for k, v in trooper.fingers.items() if k[0] == name}
        at["Hand"] = joint[INDEX[f"{name} Hand"]]
        shapes += suit_plates.hand(body, at, [tips[f"{name} {f}"] for f in range(5)], s, name,
                                   lambda k, name=name: runtime_bone(f"{name} {k}"), False)
        shapes += suit_plates.leg(body, joint, s, name)
    shapes += suit_plates.chest(body) + suit_plates.spine(body) + straps(body)
    band, at = ring(body.ray, 0.985, 0.040, STRAP, body.soft, thick=0.004)
    shapes += [band] + suit_plates.belt(at, body.soft)
    coat = Coat(body.ray, 0.985, COAT)
    p, normals, _, bones, weights, faces = coat.sheet()
    start = len(b.rows)
    b.rows += [(*a, *c, 1, 0, d, e, suit_mask.CLOTH) for a, c, d, e in zip(p, normals, bones, weights)]
    b.tris += (faces + start).tolist()
    for s in shapes + coat.hem(suit_mask.TAPE, darker(suit_mask.GRAPHITE, 0.9)):
        b.shape(s)
    b.shade()
    sole = np.array([r[:3] for r in b.rows])[:, 1].min()
    if old:
        b.write(pack.OUT / "suit.nac", hoodie, -sole, (2 * CELL, CELL), packed_maps(old), coat.joints())
        return
    images = [blank((CELL, CELL)) for _ in range(2)]
    for donor, tris, maps in ((hoodie, upper, images[0]), (trooper, lower, images[1])):
        own = suit_cloth.shares(donor.bones, donor.weights)
        where, known, own = spread_out(Sheet(donor, tris), np.array([CELL, CELL]), donor.points, own)
        rows, cols = np.where(known)
        skin = suit_cloth.suit(where[rows, cols], own[rows, cols], joint)
        suit_cloth.write(skin, rows, cols, maps, 1.0)
    both = [np.concatenate([m[i] for m in images], 1) for i in (0, 1)]
    b.write(pack.OUT / "suit.nac", hoodie, -sole, (2 * CELL, CELL), both, coat.joints())


def bow(points):
    """How the lower end of the hood, the neck and the hoses follow: the upper part goes with the
    head, the lower one stays on the shoulders, and in between they give."""
    y = np.asarray(points)[:, 1]
    k = np.clip((y - 1.440) / 0.110, 0, 1)
    k = k * k * (3 - 2 * k)
    head, trunk = k * k, (1 - k) ** 2
    w = np.round(np.stack([head, trunk], 1) * 255).astype(int)
    out = np.zeros((len(y), 4), int)
    out[:, 1:3] = w
    out[:, 0] = 255 - w.sum(1)
    return np.tile([INDEX["Neck"], INDEX["Head"], INDEX["Spine2"], 0], (len(y), 1)), out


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


def spread_out(fine, size, *fields):
    """Lay numbers that belong to the points of a mesh out on its map. Returns one picture for
    each of `fields`, and after the first one which pixels the mesh covers at all."""
    w, h = size
    out = [np.zeros((h, w, f.shape[1])) for f in fields]
    known = np.zeros((h, w), bool)
    for verts, loops, _ in fine.tris:
        a, b, c = uv = fine.uv[list(loops)] * size - 0.5
        area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
        if abs(area) < 1e-9:
            continue
        x0, y0 = np.maximum(np.floor(uv.min(0)).astype(int) - 2, 0)
        x1, y1 = np.minimum(np.ceil(uv.max(0)).astype(int) + 3, size)
        x, y = np.meshgrid(np.arange(x0, x1), np.arange(y0, y1))
        k1 = ((x - a[0]) * (c[1] - a[1]) - (y - a[1]) * (c[0] - a[0])) / area
        k2 = ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])) / area
        k = np.stack([1 - k1 - k2, k1, k2], -1)
        # A little over the edge, so that seams stay closed. Never over what is there already.
        inside = k.min(-1)
        hit = (inside > -0.002) | (inside > -0.15) & ~known[y0:y1, x0:x1]
        rows, cols = y[hit], x[hit]
        for image, field in zip(out, fields):
            image[rows, cols] = k[hit] @ field[list(verts)]
        known[rows, cols] = True
    return (out[0], known, *out[1:])


def paint_gloves(donor, fine, images, x0):
    """Paint the gloves' part of the arms' maps. Everything is laid out in millimetres on the
    hand itself, so nothing is stretched."""
    size = np.array(ARMS_SIZE)
    normals = suit_cloth.smooth_normals(fine.flat, [t[0] for t in fine.tris])
    where, known, facing = spread_out(fine, size, fine.flat, normals)
    known[:, :x0] = False
    middle = donor.skeleton.pos[INDEX["Pelvis"]][0]
    for s, sign in (("L", 1), ("R", -1)):
        rows, cols = np.where(known & ((where[..., 0] - middle) * sign > 0))
        wrist = donor.skeleton.pos[INDEX[f"{s} Hand"]]
        index, mid = donor.fingers[f"{s} Finger1"], donor.fingers[f"{s} Finger2"]
        ahead = unit(mid - wrist)
        across = unit((index - mid) - ahead * ((index - mid) @ ahead))
        palm = np.cross(ahead, across) * sign
        joints = [[(donor.fingers[f"{s} Finger{f}{k}"] - wrist) * 1000 for k in ("", "1", "2")] for f in range(5)]
        skin = suit_cloth.glove((where[rows, cols] - wrist) * 1000, facing[rows, cols], joints, sign, wrist, ahead, across, palm)
        suit_cloth.write(skin, rows, cols, images, 0.42)


def cuff(body, elbow, wrist, bones, count=48):
    """A rubber bellows around the wrist. Glove and sleeve lie at almost the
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

    tints = [suit_mask.RUBBER if 2 < k < 9 else suit_mask.GUN for k in range(len(profile) - 1) for _ in range(count)]
    wear = [z + 0.03 if -0.021 < z < 0.0 else 0.3 for z, _ in profile for _ in range(count)]
    a, b, c = points[faces[count * 6][0]], points[faces[count * 6][1]], points[faces[count * 6][2]]
    if np.cross(b - a, c - a) @ (a - wrist) < 0:
        faces = [f[::-1] for f in faces]
    return Shape(points, faces, tints, weigh, 60, wear)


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
        arm_shape.longer_fingers(donor)
    joint = hoodie.skeleton.pos
    tips = trooper.tips()
    for donor, tris, crops, bones in (
            (hoodie, upper_part(hoodie), SLEEVES, ("UpperArm", "Forearm", "Hand")),
            (trooper, lower_part(trooper), GLOVES, ("Forearm", "Hand", "Finger"))):
        keep = [t for t in tris if any(k in donor.main_bone(t[0]) for k in bones)]
        joints = donor.skeleton.pos
        fine = refine(donor, keep, suit_cloth.sleeves(joints) if donor is hoodie else arm_shape.fingers(joints, tips))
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
    for s, name in ((1, "L"), (-1, "R")):
        at = {k: joint[hand_rig.INDEX[f"{name} {k}"]] for k in ["Hand"] + [n for c in hand_rig.CHAINS for n in c]}
        shapes = suit_plates.shoulder(body, joint, s, name) + suit_plates.forearm(body, joint, s, name, True)
        shapes += suit_plates.hand(body, at, [tips[f"{name} {f}"] for f in range(5)], s, name,
                                   lambda k, name=name: hand_rig.INDEX[f"{name} {k}"], True)
        fore, hand = INDEX[f"{name} Forearm"], INDEX[f"{name} Hand"]
        for shape in shapes + [cuff(body, joint[fore], joint[hand], (fore, hand))]:
            b.shape(shape)
    b.shade()
    if old:
        b.write(pack.OUT / "suit_arms.nac", hoodie, 0.0, ARMS_SIZE, packed_maps(old))
        return
    images = blank(ARMS_SIZE)
    where, known = spread_out(pieces[0], np.array(ARMS_SIZE), pieces[0].flat)
    known[:, GLOVES[0][1][0]:] = False
    rows, cols = np.where(known)
    p = where[rows, cols]
    own = np.zeros((len(p), len(suit_cloth.PARTS)))
    own[:, suit_cloth.PARTS.index("L arm")] = p[:, 0] > 0
    own[:, suit_cloth.PARTS.index("R arm")] = p[:, 0] <= 0
    suit_cloth.write(suit_cloth.suit(p, own, joint), rows, cols, images, 0.75)
    paint_gloves(trooper, pieces[1], images, GLOVES[0][1][0])
    b.write(pack.OUT / "suit_arms.nac", hoodie, 0.0, ARMS_SIZE, images)


def main():
    hoodie, trooper = Donor(HOODIE), Donor(TROOPER)
    if not pack.ONLY or "body" in pack.ONLY:
        build_body(hoodie, trooper)
    if "outside" in pack.ONLY:
        build_body(hoodie, trooper, pack.OUT / "suit.nac")
    if (not pack.ONLY or "body" in pack.ONLY or "outside" in pack.ONLY) and (not pack.ONLY or pack.ONLY & {"arms", "hands"}):
        hoodie, trooper = Donor(HOODIE), Donor(TROOPER)  # The body has pulled their clothes tight.
    if not pack.ONLY or "arms" in pack.ONLY:
        build_arms(hoodie, trooper)
    if "hands" in pack.ONLY:
        build_arms(hoodie, trooper, pack.OUT / "suit_arms.nac")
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
