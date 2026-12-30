#!/usr/bin/env python3
"""Arranges what shops sell and people leave outside: crates of fruit, pots on a stove, notices.

    tools/goods.py                  what can be made, page by page
    tools/goods.py kitchen street   make these pages, and a picture of each: shots/goods-kitchen.jpg
    then: tools/extras.py pack street

A real shop is full of small things, and a game can not afford a picture and a drawing order for
each of them. So whole arrangements are built here once: some forty lemons really fall into a
crate, bowls are stacked by hand, tins stand in a row a little crooked. Whatever nobody can see is
thrown away, and the rest is painted onto one picture of 1024 pixels, together with the shade
between the things, which is what makes a heap look like a heap. A page is such a picture with two
to six arrangements on it. Each of them is a piece of furniture for src/clutter.rs.

The things come from the collections of tools/extras.py. What they do not have (bowls, ladles,
umbrellas, printed paper) is turned, folded and printed here. All lettering is made up.

Measures are metres: x to the right, y away from who looks at it, z up. The front looks south.
"""
import math
import random
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
sys.dont_write_bytecode = True
try:
    import bpy
except ImportError:
    bpy = None

PAGES = {}  # name of a page: {name of an arrangement: (function, what stands behind and below it)}


def page(name, stands="floor"):
    """Marks a function as an arrangement. `stands` is "floor", "counter" (seen from all sides)
    or "wall" (its back is never seen)."""
    def mark(f):
        PAGES.setdefault(name, {})[f.__name__] = (f, stands)
        return f
    return mark


if bpy:
    import numpy as np
    from mathutils import Euler, Matrix, Vector
    from mathutils.bvhtree import BVHTree

    import vehicles as v

SIZE = 1024
SIGNS = ROOT / "assets" / "source" / "signs"
FONTS = {
    "round": SIGNS / "TiltNeon.ttf",
    "pen": SIGNS / "Sacramento-Regular.ttf",
    "fat": SIGNS / "DelaGothicOne-Regular.ttf",
    "bold": ROOT / "assets" / "source" / "fonts" / "BarlowCondensed-Bold.ttf",
    "plain": ROOT / "assets" / "source" / "fonts" / "BarlowCondensed-Medium.ttf",
}
WORK = Path("/tmp") / "null-goods"


# ---- things from the collections ----------------------------------------------------------------
STORED = {}   # model: {part: object}
THINNED = {}  # (model, parts, triangles): object
SKINS = {}    # name of a material: how it is made
CHANCE = random.Random(7)


def drop_all():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    STORED.clear()
    THINNED.clear()
    SKINS.clear()


def model(name):
    """All parts of a model, in metres, z up."""
    if name not in STORED:
        old = set(bpy.data.objects)
        folder = v.STORE / "models" / name
        bpy.ops.import_scene.gltf(filepath=str(next(folder.glob("*.gltf"))))
        STORED[name] = {}
        for o in [o for o in bpy.data.objects if o not in old]:
            if o.type != "MESH" or not o.data.materials:
                continue
            place = o.matrix_world.copy()
            o.parent = None
            if o.data.shape_keys:
                o.shape_key_clear()
            o.data = o.data.copy()
            o.data.transform(place)
            o.matrix_world = Matrix.Identity(4)
            STORED[name][o.name.split(".")[0]] = o
            o.hide_render = True
        for o in [o for o in bpy.data.objects if o not in old and o not in STORED[name].values()]:
            bpy.data.objects.remove(o)
    return STORED[name]


def join(things):
    """One object out of many."""
    bpy.ops.object.select_all(action="DESELECT")
    for o in things:
        o.hide_render = False
        o.select_set(True)
    bpy.context.view_layer.objects.active = things[0]
    if len(things) > 1:
        bpy.ops.object.join()
    return bpy.context.view_layer.objects.active


def twin(o):
    new = o.copy()
    new.data = o.data.copy()
    bpy.context.collection.objects.link(new)
    return new


def ready(o):
    """Every shape has one layout called `src`, a dye, and no leftovers of its file."""
    uv = o.data.uv_layers
    while len(uv) > 1:
        uv.remove(uv[-1])
    if not uv:
        uv.new(name="src")
    uv[0].name = "src"
    for a in [a.name for a in o.data.attributes if a.name in ("custom_normal", "sharp_edge", "Color", "dye")]:
        o.data.attributes.remove(o.data.attributes[a])
    o.data.attributes.new("dye", "FLOAT_COLOR", "POINT").data.foreach_set("color", np.ones(len(o.data.vertices) * 4, np.float32))
    return o


def dyed(o, rgb):
    """Mix a colour into one thing, so that not every lemon is the same lemon."""
    a = o.data.attributes["dye"].data
    old = np.empty(len(a) * 4, np.float32)
    a.foreach_get("color", old)
    a.foreach_set("color", old * np.tile(np.array([*rgb, 1], np.float32), len(a)))
    return o


def place(o, x=0, y=0, z=0, turn=0, lean=(0, 0), size=1.0):
    """Put it down: `turn` around the vertical, `lean` forward and to the side, in degrees."""
    s = size if isinstance(size, tuple) else (size,) * 3
    r = Euler((math.radians(lean[0]), math.radians(lean[1]), math.radians(turn)), "XYZ").to_matrix().to_4x4()
    o.data.transform(Matrix.Translation((x, y, z)) @ r @ Matrix.Diagonal((*s, 1)))
    return o


def stand(o, z=0.0):
    """Lift or lower something that leans, until it touches the ground."""
    return place(o, 0, 0, z - float(v.points(o)[:, 2].min()))


def before(o, x, z):
    """How far away the front of something is at this place, for whoever looks at it."""
    tree = BVHTree.FromPolygons([p.co for p in o.data.vertices], [f.vertices[:] for f in o.data.polygons])
    return tree.ray_cast(Vector((x, -5, z)), Vector((0, 1, 0)), 9)[0].y


def boards_of(o, x, y):
    """The heights of everything that can carry something at this place, from below."""
    tree = BVHTree.FromPolygons([p.co for p in o.data.vertices], [f.vertices[:] for f in o.data.polygons])
    out, z = [], 9.0
    while True:
        spot, normal, _, _ = tree.ray_cast(Vector((x, y, z)), Vector((0, 0, -1)), 20)
        if spot is None:
            return sorted(out)
        if normal.z > 0.7 and (not out or out[-1] - spot.z > 0.12):
            out.append(spot.z)
        z = spot.z - 0.002


def curve(points, n=5):
    """A soft line through these points, as a hose or a cable takes it."""
    p = [Vector(q) for q in points]
    p = [p[0] * 2 - p[1]] + p + [p[-1] * 2 - p[-2]]
    out = []
    for i in range(1, len(p) - 2):
        a, b, c, d = p[i - 1:i + 3]
        for k in range(n):
            t = k / n
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    return out + [p[-2]]


def put(name, x=0, y=0, z=0, turn=0, lean=(0, 0), size=1.0, part=None, triangles=600, dye=None, grip="foot", round_=45):
    """A thing from a collection. `grip` is the point that goes to x, y, z: the middle of its
    underside ("foot"), its middle, or where its own file has it ("own")."""
    key = (name, part, triangles, grip)
    if key not in THINNED:
        parts = model(name)
        names = [n for n in parts if part is None or any(n.endswith(p) for p in part.split())]
        if not names:
            raise SystemExit(f"{name} has no part {part}, only {', '.join(parts)}")
        o = join([twin(parts[n]) for n in names])
        ready(o)
        v.weld(o, 1e-5)
        o.data.calc_loop_triangles()
        whole = o
        o = v.thin(whole, min(triangles, len(whole.data.loop_triangles)))
        bpy.data.objects.remove(whole)
        v.smooth(o, round_)
        p = v.points(o)
        low, high = p.min(0), p.max(0)
        mid = (low + high) / 2
        to = {"foot": (mid[0], mid[1], low[2]), "middle": mid, "own": (0, 0, 0), "back": (mid[0], high[1], low[2])}[grip]
        o.data.transform(Matrix.Translation([-float(a) for a in to]))
        o.hide_render = True
        THINNED[key] = o
    o = twin(THINNED[key])
    o.hide_render = False
    if dye:
        dyed(o, dye)
    return place(o, x, y, z, turn, lean, size)


# ---- things made here ---------------------------------------------------------------------------
def skin(name, rgb, rough=0.6, metal=0.0, spots=0.35, scale=9.0, image=None, bump=None):
    """A plain material. `spots` is how much darker it is here and there."""
    if name not in SKINS:
        m = bpy.data.materials.new(name)
        SKINS[name] = dict(rgb=rgb, rough=rough, metal=metal, spots=spots, scale=scale, image=image, bump=bump)
        SKINS[name]["material"] = m
    return SKINS[name]["material"]


def solid(name, points, faces, material, uv=None, round_=50):
    """An object from points and faces."""
    m = bpy.data.meshes.new(name)
    m.from_pydata([tuple(p) for p in points], [], [tuple(f) for f in faces])
    m.materials.append(material)
    o = bpy.data.objects.new(name, m)
    bpy.context.collection.objects.link(o)
    ready(o)
    if uv is not None:
        o.data.uv_layers[0].data.foreach_set("uv", np.array([uv[i] for f in faces for i in f], np.float32).ravel())
    v.smooth(o, round_)
    return o


def lathe(profile, material, sides=20, round_=40):
    """Turned around the vertical axis: a list of (radius, height)."""
    points, faces = [], []
    for r, z in profile:
        points += [(r * math.cos(a), r * math.sin(a), z) for a in (math.tau * i / sides for i in range(sides))]
    for k in range(len(profile) - 1):
        for i in range(sides):
            j = (i + 1) % sides
            a, b, c, d = k * sides + i, k * sides + j, (k + 1) * sides + j, (k + 1) * sides + i
            if profile[k][0] < 1e-6:
                faces.append((a, c, d))
            elif profile[k + 1][0] < 1e-6:
                faces.append((a, b, c))
            else:
                faces.append((a, b, c, d))
    return solid("lathe", points, faces, material, round_=round_)


def tube(path, r, material, sides=6):
    """A wire, a hose, a handle: along a list of points."""
    path = [Vector(p) for p in path]
    points, faces = [], []
    up = Vector((0.13, 0.21, 0.97))
    for i, p in enumerate(path):
        d = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        a = d.cross(up if abs(d.dot(up)) < 0.95 else Vector((1, 0, 0))).normalized()
        b = d.cross(a)
        w = r[i] if isinstance(r, (list, tuple)) else r
        points += [p + (a * math.cos(t) + b * math.sin(t)) * w for t in (math.tau * k / sides for k in range(sides))]
    for i in range(len(path) - 1):
        for k in range(sides):
            j = (k + 1) % sides
            faces.append((i * sides + j, (i + 1) * sides + j, (i + 1) * sides + k, i * sides + k))
    faces.append(tuple(range(sides)))
    faces.append(tuple(reversed(range((len(path) - 1) * sides, len(path) * sides))))
    return solid("tube", points, faces, material, round_=60)


def bow(a, b, sag, n=8):
    """Points of a cable that hangs from a to b."""
    a, b = Vector(a), Vector(b)
    return [a.lerp(b, t) - Vector((0, 0, sag * 4 * t * (1 - t))) for t in (i / n for i in range(n + 1))]


def board(size, material, round_=0.003):
    """A box with soft edges, its foot in the middle of its underside."""
    import bmesh

    m = bmesh.new()
    bmesh.ops.create_cube(m, size=1.0)
    for p in m.verts:
        p.co = Vector((p.co.x * size[0], p.co.y * size[1], (p.co.z + 0.5) * size[2]))
    if round_ > 0:
        bmesh.ops.bevel(m, geom=m.edges[:], offset=min(round_, min(size) * 0.4), segments=1, affect="EDGES", profile=0.6)
    d = bpy.data.meshes.new("board")
    m.to_mesh(d)
    m.free()
    d.materials.append(material)
    o = bpy.data.objects.new("board", d)
    bpy.context.collection.objects.link(o)
    ready(o)
    # The picture runs along the longest side, a metre a picture.
    uv = np.empty(len(d.loops) * 2, np.float32)
    along, across = (0, 1) if size[0] >= size[1] else (1, 0)
    for f in d.polygons:
        a = max(range(3), key=lambda k: abs(f.normal[k]))
        for l in f.loop_indices:
            c = d.vertices[d.loops[l].vertex_index].co
            s, t = (c[along], c[across]) if a == 2 else (c[along], c[2]) if a == across else (c[2], c[across])
            uv[l * 2], uv[l * 2 + 1] = s * 1.3 + size[0] * 3.7, t * 1.3 + size[2] * 5.1
    d.uv_layers[0].data.foreach_set("uv", uv)
    v.smooth(o, 30)
    return o


def sheet(w, h, material, bend=lambda s, t: (0, 0, 0), n=(1, 1), thick=0.0):
    """A sheet standing upright, its back towards y+: paper, cloth, a curtain. `bend` moves its
    points (s, t from 0 to 1, t = 1 at the top)."""
    points, faces, uv = [], [], []
    for j in range(n[1] + 1):
        for i in range(n[0] + 1):
            s, t = i / n[0], j / n[1]
            dx, dy, dz = bend(s, t)
            points.append(((s - 0.5) * w + dx, dy, t * h + dz))
            uv.append((s, t))
    k = n[0] + 1
    for j in range(n[1]):
        for i in range(n[0]):
            faces.append((j * k + i, j * k + i + 1, (j + 1) * k + i + 1, (j + 1) * k + i))
    if thick:  # seen from behind as well
        m = len(points)
        points += [(x, y + thick, z) for x, y, z in points]
        uv += uv
        faces += [tuple(reversed([m + i for i in f])) for f in faces]
    return solid("sheet", points, faces, material, uv)


WIDTHS = {}  # how wide a line of text is at size 1
PRINTS = {}


def printed(name, w, h, draw, rough=0.75, back="#d8d2c2", spots=0.25, outline=None):
    """A material with something printed on it. `draw` is a list of arguments for ImageMagick,
    in a picture of w x h pixels. `outline`: polygons that are left of the sheet."""
    if name not in PRINTS or name not in SKINS:
        WORK.mkdir(exist_ok=True)
        path = WORK / f"{name}.png"
        mask = []
        if outline:
            shapes = sum([["-draw", "polygon " + " ".join(f"{x:.1f},{y:.1f}" for x, y in p)] for p in outline], [])
            mask = ["(", "-size", f"{w}x{h}", "xc:black", "-fill", "white", "-stroke", "none", *shapes, ")", "-alpha", "off", "-compose", "CopyOpacity", "-composite"]
        subprocess.run(["magick", "-size", f"{w}x{h}", f"xc:{back}", *[str(a) for a in draw], *mask, "-depth", "8", f"png:{path}"], check=True)
        image = bpy.data.images.load(str(path))
        image.colorspace_settings.name = "Non-Color"
        PRINTS[name] = image
    m = skin(name, (1, 1, 1), rough, 0.0, spots, 5.0, PRINTS[name])
    SKINS[name]["clip"] = bool(outline)
    return m


def text(font, size, colour, x, y, words, gravity="NorthWest", turn=0):
    at = f"+{x}+{y}" if turn == 0 else f"{turn}x{turn}+{x}+{y}"
    return ["-font", str(FONTS[font]), "-pointsize", str(size), "-fill", colour, "-stroke", "none", "-gravity", gravity, "-annotate", at, words]


def wide(font, size, words):
    """How many dots a line of text is wide."""
    key = (font, words)
    if key not in WIDTHS:
        run = subprocess.run(["magick", "-font", str(FONTS[font]), "-pointsize", "100", f"label:{words}", "-format", "%w", "info:"], capture_output=True, text=True, check=True)
        WIDTHS[key] = float(run.stdout) / 100
    return WIDTHS[key] * size


def fitted(font, size, room, colour, x, y, words, gravity="North", turn=0):
    """The same as `text`, but smaller where it would be wider than `room`, and then lower, so
    that it stays on its line."""
    real = min(size, size * room / max(wide(font, size, words), 1))
    return text(font, round(real, 1), colour, x, int(y + (size - real) * 0.62), words, gravity, turn)


def climbing(font, size, room, colour, x, y, words):
    """Words that run downwards. `x` is the middle of the line, `y` where it begins."""
    real = min(size, size * room / max(wide(font, size, words), 1))
    return ["-font", str(FONTS[font]), "-pointsize", f"{real:.1f}", "-fill", colour, "-stroke", "none", "-draw", f"translate {x - real * 0.33:.1f},{y} rotate 90 text 0,0 '{words}'"]


# ---- gravity ------------------------------------------------------------------------------------
def fall(things, around, frames=170, zone=None):
    """Let things drop and come to rest, on and between what is `around`. Ten times larger than
    life, because small things are too light for the simulation."""
    k = 10.0
    s = bpy.context.scene
    if s.rigidbody_world:
        bpy.ops.rigidbody.world_remove()
    bpy.ops.rigidbody.world_add()
    s.rigidbody_world.substeps_per_frame = 12
    s.rigidbody_world.solver_iterations = 25
    s.gravity = (0, 0, -9.81 * k)
    s.frame_start, s.frame_end = 1, frames
    s.rigidbody_world.point_cache.frame_end = frames
    stand, bodies = [], []

    def body(o, kind, shape):
        c = twin(o)
        c.data.transform(Matrix.Scale(k, 4))
        if kind == "ACTIVE":  # its middle has to be where it turns
            p = v.points(c)
            mid = Vector([float(a) for a in (p.min(0) + p.max(0)) / 2])
            c.data.transform(Matrix.Translation(-mid))
            c.matrix_world = Matrix.Translation(mid)
        bpy.ops.object.select_all(action="DESELECT")
        bpy.context.view_layer.objects.active = c
        c.select_set(True)
        bpy.ops.rigidbody.object_add(type=kind)
        c.rigid_body.collision_shape = shape
        c.rigid_body.use_margin = True
        c.rigid_body.collision_margin = 0.012
        c.rigid_body.friction = 0.75
        c.rigid_body.restitution = 0.0
        c.rigid_body.linear_damping = 0.12
        c.rigid_body.angular_damping = 0.35
        return c

    for o in around:
        stand.append(body(o, "PASSIVE", "MESH"))
    for o in things:
        bodies.append(body(o, "ACTIVE", "CONVEX_HULL"))
    start = [b.matrix_world.copy() for b in bodies]
    for f in range(1, frames + 1):
        s.frame_set(f)
    deps = bpy.context.evaluated_depsgraph_get()
    kept = []
    for o, b, a in zip(things, bodies, start):
        now = b.evaluated_get(deps).matrix_world.copy()
        move = Matrix.Scale(1 / k, 4) @ now @ a.inverted() @ Matrix.Scale(k, 4)
        o.data.transform(move)
        p = v.points(o)
        mid = (p.min(0) + p.max(0)) / 2
        if zone and not all(zone[0][i] <= mid[i] <= zone[1][i] for i in range(3)):
            bpy.data.objects.remove(o)
        else:
            kept.append(o)
    bpy.ops.rigidbody.world_remove()
    for o in stand + bodies:
        bpy.data.objects.remove(o)
    s.frame_set(1)
    return kept


def heap(make, count, box, around, seed=1, layer=0.085):
    """`count` things from `make(i)` fall into a box: (x0, y0, x1, y1, floor, up to where)."""
    r = random.Random(seed)
    x0, y0, x1, y1, low, high = box
    things, across = [], max(1, int((x1 - x0) / layer))
    deep = max(1, int((y1 - y0) / layer))
    for i in range(count):
        o = make(i)
        k = i % (across * deep)
        x = x0 + (k % across + 0.5) * (x1 - x0) / across + r.uniform(-0.15, 0.15) * layer
        y = y0 + (k // across + 0.5) * (y1 - y0) / deep + r.uniform(-0.15, 0.15) * layer
        z = low + 0.05 + (i // (across * deep)) * layer * 1.25
        place(o, 0, 0, 0, r.uniform(0, 360), (r.uniform(-90, 90), r.uniform(-90, 90)))
        things.append(place(o, x, y, z))
    return fall(things, around, zone=((x0 - 0.03, y0 - 0.03, low), (x1 + 0.03, y1 + 0.03, high)))


def shade(r, low=0.82, high=1.08):
    """A little lighter or darker, a little warmer or colder."""
    k = r.uniform(low, high)
    return (k * r.uniform(0.96, 1.04), k, k * r.uniform(0.94, 1.03))


# ---- a page -------------------------------------------------------------------------------------
def unseen(o, stands):
    """Throw away every face nobody can see: below, behind, and in the middle of the heap."""
    p = v.points(o)
    low, high = p.min(0), p.max(0)
    points = [x.co.copy() for x in o.data.vertices]
    faces = [tuple(f.vertices) for f in o.data.polygons]
    far = 9.0
    n = len(points)
    points += [Vector((-far, -far, low[2] - 0.002)), Vector((far, -far, low[2] - 0.002)), Vector((far, far, low[2] - 0.002)), Vector((-far, far, low[2] - 0.002))]
    faces.append((n, n + 1, n + 2, n + 3))
    if stands == "wall":
        y = high[1] + 0.002
        points += [Vector((-far, y, -far)), Vector((far, y, -far)), Vector((far, y, far)), Vector((-far, y, far))]
        faces.append((n + 4, n + 5, n + 6, n + 7))
    tree = BVHTree.FromPolygons(points, faces)
    r = random.Random(3)
    rays = []
    for i in range(40):
        z = r.uniform(-0.35 if stands == "wall" else -0.05, 1)
        a = r.uniform(0, math.tau)
        w = math.sqrt(1 - z * z)
        rays.append(Vector((w * math.cos(a), w * math.sin(a), z)))
    good = np.zeros(len(o.data.polygons), bool)
    for i, f in enumerate(o.data.polygons):
        n = f.normal
        corners = [o.data.vertices[k].co for k in f.vertices]
        spots = [f.center] + [(f.center + c) / 2 for c in corners[:2]]
        for _ in range(min(60, int(f.area / 0.0012))):  # a large one may show only at its rim
            k = r.randrange(1, len(corners) - 1)
            a, b = sorted((r.random(), r.random()))
            spots.append(corners[0] * a + corners[k] * (b - a) + corners[k + 1] * (1 - b))
        for spot in spots:
            for d in rays:
                if d.dot(n) > 0.02 and tree.ray_cast(spot + n * 0.0008, d, 6.0)[0] is None:
                    good[i] = True
                    break
            if good[i]:
                break
    before = len(good)
    v.keep_faces(o, good)
    return before


def tree_for(kind, m, target):
    """Rebuild a material so that it shines with one of its properties."""
    known = SKINS.get(m.name)
    if known is None:
        known = dict(rgb=None, metal=0.0, rough=0.6, spots=0.0, scale=9.0, image=None, bump=None, material=m)
        t = m.node_tree
        base = v.picture_of(m, "Base Color")
        fin = v.picture_of(m, "Roughness") or v.picture_of(m, "Metallic")
        p = next((n for n in t.nodes if n.type == "BSDF_PRINCIPLED"), None)
        known.update(image=base, finish=fin, bump=v.picture_of(m, "Normal"), clip=bool(p and p.inputs["Alpha"].links))
        if p:
            c = p.inputs["Base Color"].default_value
            known["rgb"] = tuple(v.srgb(np.array(c[:3]))) if not base else (1, 1, 1)
            known["rough"], known["metal"] = p.inputs["Roughness"].default_value, p.inputs["Metallic"].default_value
        for i in (base, fin, known["bump"]):
            if i:
                i.colorspace_settings.name = "Non-Color"
        SKINS[m.name] = known
    m.use_nodes = True
    t = m.node_tree
    t.nodes.clear()
    out = t.nodes.new("ShaderNodeOutputMaterial")
    uv = t.nodes.new("ShaderNodeUVMap")
    uv.uv_map = "src"

    def image(i):
        n = t.nodes.new("ShaderNodeTexImage")
        n.image = i
        t.links.new(uv.outputs[0], n.inputs[0])
        return n

    def value(rgb):
        n = t.nodes.new("ShaderNodeRGB")
        n.outputs[0].default_value = (*rgb, 1)
        return n.outputs[0]

    def times(a, b):
        n = t.nodes.new("ShaderNodeVectorMath")
        n.operation = "MULTIPLY"
        t.links.new(a, n.inputs[0])
        t.links.new(b, n.inputs[1])
        return n.outputs[0]

    def spots(low):
        where = t.nodes.new("ShaderNodeNewGeometry")
        n = t.nodes.new("ShaderNodeTexNoise")
        n.inputs["Scale"].default_value = known["scale"]
        n.inputs["Detail"].default_value = 10
        n.inputs["Roughness"].default_value = 0.74
        t.links.new(where.outputs["Position"], n.inputs["Vector"])
        r = t.nodes.new("ShaderNodeMapRange")
        r.inputs[1].default_value, r.inputs[2].default_value = 0.30, 0.66
        r.inputs[3].default_value, r.inputs[4].default_value = low, 1.0
        t.links.new(n.outputs[0], r.inputs[0])
        return r.outputs[0]

    if kind == "NORMAL":
        s = t.nodes.new("ShaderNodeBsdfDiffuse")
        if known["bump"]:
            n = t.nodes.new("ShaderNodeNormalMap")
            n.uv_map = "src"
            t.links.new(image(known["bump"]).outputs[0], n.inputs["Color"])
            t.links.new(n.outputs[0], s.inputs["Normal"])
        t.links.new(s.outputs[0], out.inputs[0])
    else:
        e = t.nodes.new("ShaderNodeEmission")
        if kind == "colour":
            a = image(known["image"]).outputs[0] if known["image"] else value(known["rgb"])
            if known["image"] and known["rgb"] and known["rgb"] != (1, 1, 1):
                a = times(a, value(known["rgb"]))
            d = t.nodes.new("ShaderNodeAttribute")
            d.attribute_name = "dye"
            a = times(a, d.outputs["Color"])
            if known["spots"] > 0:
                a = times(a, spots(1 - known["spots"]))
            t.links.new(a, e.inputs[0])
        elif kind == "finish":
            if known.get("finish"):
                t.links.new(image(known["finish"]).outputs[0], e.inputs[0])
            else:
                t.links.new(value((1, known["rough"], known["metal"])), e.inputs[0])
        elif kind == "holes":
            if known.get("clip") and known["image"]:
                t.links.new(image(known["image"]).outputs["Alpha"], e.inputs[0])
            else:
                e.inputs[0].default_value = (1, 1, 1, 1)
        elif kind == "place":
            t.links.new(t.nodes.new("ShaderNodeNewGeometry").outputs["Position"], e.inputs[0])
        t.links.new(e.outputs[0], out.inputs[0])
    n = t.nodes.new("ShaderNodeTexImage")
    n.image = target
    t.nodes.active = n


def bake(o, kind, samples=1):
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.device = "CPU"
    s.cycles.samples = samples
    s.cycles.use_denoising = False
    s.render.bake.margin = 3
    s.render.bake.use_selected_to_active = False
    if s.world is None:
        s.world = bpy.data.worlds.new("w")
    s.world.light_settings.distance = 0.35
    image = bpy.data.images.new(kind, SIZE, SIZE, alpha=False, float_buffer=True, is_data=True)
    for slot in o.material_slots:
        tree_for("colour" if kind == "AO" else kind, slot.material, image)
    bpy.ops.object.select_all(action="DESELECT")
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.bake(type=kind if kind in ("AO", "NORMAL") else "EMIT")
    out = np.empty(SIZE * SIZE * 4, np.float32)
    image.pixels.foreach_get(out)
    bpy.data.images.remove(image)
    return out.reshape(SIZE, SIZE, 4)[::-1, :, :3].copy()


def lay_out(o, weight):
    """All pieces of all pictures next to each other, each as sharp as it is large. `weight`
    makes some arrangements sharper than others."""
    uv = o.data.uv_layers
    new = uv.new(name="sheet")
    new.active = True
    bpy.ops.object.select_all(action="DESELECT")
    o.select_set(True)
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.average_islands_scale()
    bpy.ops.object.mode_set(mode="OBJECT")
    a = np.empty(len(o.data.loops) * 2, np.float32)
    uv["sheet"].data.foreach_get("uv", a)
    owner = np.empty(len(o.data.polygons), np.int32)
    o.data.attributes["owner"].data.foreach_get("value", owner)
    count = np.empty(len(o.data.polygons), np.int32)
    o.data.polygons.foreach_get("loop_total", count)
    a = a.reshape(-1, 2) * np.repeat(np.array(weight, np.float32)[owner], count)[:, None]
    # Whatever can be read gets more of the picture.
    kind = np.empty(len(o.data.polygons), np.int32)
    o.data.polygons.foreach_get("material_index", kind)
    letters = np.array([1.75 if m.name in PRINTS else 1.0 for m in o.data.materials], np.float32)
    a *= np.repeat(letters[kind], count)[:, None]
    # Pieces that lie on top of each other in their own picture must not stick together.
    a += np.repeat(owner, count)[:, None] * 7.0
    uv["sheet"].data.foreach_set("uv", a.astype(np.float32).ravel())
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.pack_islands(rotate=True, scale=True, margin_method="FRACTION", margin=0.0016, shape_method="CONVEX")
    bpy.ops.object.mode_set(mode="OBJECT")


def make(name):
    """One page: build its arrangements, paint them onto one picture, write the file."""
    drop_all()
    sets, weight = {}, []
    apart = 12.0
    for i, (what, (f, stands)) in enumerate(PAGES[name].items()):
        CHANCE.seed(what)
        done = f()
        things, w = done if isinstance(done, tuple) else (done, 1.0)
        o = join(things)
        o.name = what
        v.weld(o, 1e-6)
        before = unseen(o, stands)
        bpy.ops.object.select_all(action="DESELECT")
        bpy.context.view_layer.objects.active = o
        o.select_set(True)
        bpy.ops.object.mode_set(mode="EDIT")
        bpy.ops.mesh.select_all(action="SELECT")
        bpy.ops.mesh.quads_convert_to_tris()
        bpy.ops.object.mode_set(mode="OBJECT")
        print(f"BUILT {what}: {before} faces, {len(o.data.polygons)} triangles can be seen")
        o.data.attributes.new("owner", "INT", "FACE").data.foreach_set("value", np.full(len(o.data.polygons), i, np.int32))
        # The ground and the wall keep light away, without being painted themselves.
        p = v.points(o)
        low, high = p.min(0), p.max(0)
        o.data.transform(Matrix.Translation((i * apart, 0, 0)))
        dark = skin("ground", (0.5, 0.5, 0.5))
        x = i * apart
        solid("ground", [(x - 3, -3, low[2] - 0.001), (x + 3, -3, low[2] - 0.001), (x + 3, 3, low[2] - 0.001), (x - 3, 3, low[2] - 0.001)], [(0, 1, 2, 3)], dark)
        if stands == "wall":
            y = high[1] + 0.001
            solid("wall", [(x - 3, y, low[2] - 1), (x + 3, y, low[2] - 1), (x + 3, y, high[2] + 1), (x - 3, y, high[2] + 1)], [(0, 1, 2, 3)], dark)
        sets[what] = o
        weight.append(w)
    for o in list(STORED.values()):
        for part in o.values():
            part.hide_render = True
    whole = join(list(sets.values()))
    lay_out(whole, weight)
    colour, bumps, finish, holes = bake(whole, "colour", 24), bake(whole, "NORMAL"), bake(whole, "finish"), bake(whole, "holes", 4)
    where = bake(whole, "place")
    dark = bake(whole, "AO", 96)[:, :, 0]
    colour, finish = weather(colour, finish, where, dark)
    sheets = [(np.dstack([colour, (holes[:, :, 0] > 0.5).astype(np.float32)]), np.dstack([np.clip(dark * 1.12, 0, 1), finish[:, :, 1], finish[:, :, 2]]), bumps)]
    # Apart again.
    owner = np.empty(len(whole.data.polygons), np.int32)
    whole.data.attributes["owner"].data.foreach_get("value", owner)
    whole.data.uv_layers.remove(whole.data.uv_layers["src"])
    whole.data.polygons.foreach_set("material_index", np.zeros(len(owner), np.int32))
    shapes = {}
    for i, what in enumerate(PAGES[name]):
        o = twin(whole)
        v.keep_faces(o, owner == i)
        o.data.transform(Matrix.Translation((-i * apart, 0, 0)))
        shapes[what] = o
    v.write(name, shapes, sheets)
    show(name, shapes, sheets[0])


def weather(colour, finish, where, dark):
    """Everything stands in a wet street or a greasy kitchen: dust where nobody wipes, and
    nothing as bright as in the shop."""
    dust = v.ramp(0.75, 0.25, dark)[:, :, None]
    c = v.grey(colour)[:, :, None]
    colour = c + (colour - c) * 0.88
    colour = colour * (1 - 0.35 * dust) + np.array([0.20, 0.17, 0.14], np.float32) * 0.35 * dust
    low = v.noise(SIZE, 5, (6, 24, 90))[:, :, None]
    return colour * (0.80 + 0.14 * low), finish


def show(name, shapes, sheet):
    """A picture of the finished page, lit by two lamps."""
    s = bpy.context.scene
    for o in bpy.data.objects:
        o.hide_render = True
    m = bpy.data.materials.new("done")
    m.use_nodes = True
    t = m.node_tree
    p = next(n for n in t.nodes if n.type == "BSDF_PRINCIPLED")
    folder = v.STORE / "models" / f"street_{name}" / "textures"

    def image(kind, data):
        n = t.nodes.new("ShaderNodeTexImage")
        n.image = bpy.data.images.load(str(folder / f"{name}_0_{kind}.png"))
        n.image.colorspace_settings.name = "Non-Color" if data else "sRGB"
        return n

    c = image("colour", False)
    t.links.new(c.outputs[0], p.inputs["Base Color"])
    t.links.new(c.outputs[1], p.inputs["Alpha"])
    sep = t.nodes.new("ShaderNodeSeparateColor")
    t.links.new(image("finish", True).outputs[0], sep.inputs[0])
    t.links.new(sep.outputs[1], p.inputs["Roughness"])
    t.links.new(sep.outputs[2], p.inputs["Metallic"])
    n = t.nodes.new("ShaderNodeNormalMap")
    t.links.new(image("bumps", True).outputs[0], n.inputs["Color"])
    t.links.new(n.outputs[0], p.inputs["Normal"])
    x, top = 0, 0
    for o in shapes.values():
        o.hide_render = False
        o.data.materials.clear()
        o.data.materials.append(m)
        q = v.points(o)
        low, high = q.min(0), q.max(0)
        o.location = (x - low[0], 0, -low[2])
        x += high[0] - low[0] + 0.25
        top = max(top, high[2] - low[2])
    x -= 0.25
    floor = solid("floor", [(-30, -30, 0), (30, -30, 0), (30, 30, 0), (-30, 30, 0)], [(0, 1, 2, 3)], skin("floor", (0.35, 0.35, 0.35)))
    tree_for("NORMAL", floor.data.materials[0], None)
    for at, power in (((x * 0.2, -2.2, 2.6), 90), ((x * 0.9, -1.6, 2.2), 60)):
        l = bpy.data.lights.new("l", "AREA")
        l.energy, l.size = power, 0.7
        b = bpy.data.objects.new("l", l)
        b.location = at
        b.rotation_euler = (Vector((x / 2, 0.2, 0.3)) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
        bpy.context.collection.objects.link(b)
    s.world.use_nodes = True
    s.world.node_tree.nodes["Background"].inputs[0].default_value = (0.05, 0.055, 0.07, 1) if "Background" in s.world.node_tree.nodes else (0, 0, 0, 1)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    bpy.context.collection.objects.link(cam)
    wide, tall = 2600, int(max(560, min(1500, 2600 * (top + 0.35) / (x + 0.3))))
    cam.data.lens = 60
    d = (x + 0.3) / 2 / (18 / 60) + 0.4
    cam.location = (x / 2, -d, top * 0.5 + d * 0.32)
    cam.rotation_euler = (Vector((x / 2, 0, top * 0.42)) - cam.location).to_track_quat("-Z", "Y").to_euler()
    s.camera = cam
    s.cycles.samples = 24
    s.cycles.use_denoising = True
    s.render.resolution_x, s.render.resolution_y = wide, tall
    s.render.image_settings.file_format = "JPEG"
    s.view_settings.view_transform = "Standard"
    (ROOT / "shots").mkdir(exist_ok=True)
    s.render.filepath = str(ROOT / "shots" / f"goods-{name}.jpg")
    bpy.ops.render.render(write_still=True)
    print("SEE", s.render.filepath)


# ---- the kitchen of a noodle shop ---------------------------------------------------------------
def steel():
    return skin("steel", (0.60, 0.60, 0.58), 0.34, 0.9, 0.35, 14)


def aluminium():
    return skin("aluminium", (0.66, 0.65, 0.62), 0.42, 0.85, 0.45, 11)


def black_iron():
    return skin("iron", (0.10, 0.095, 0.09), 0.55, 0.6, 0.3, 20)


def bowl(r=0.098, h=0.078, dye=None, sides=18):
    """A noodle bowl: dark glaze outside, a red line at the rim, white inside."""
    glaze = skin("glaze", (0.13, 0.10, 0.09), 0.22, 0, 0.3, 30)
    red = skin("red glaze", (0.50, 0.10, 0.07), 0.25, 0, 0.2, 30)
    white = skin("porcelain", (0.80, 0.77, 0.70), 0.20, 0, 0.12, 24)
    out = lathe([(0, 0.004), (0.034 / 0.098 * r, 0.0), (0.036 / 0.098 * r, 0.010), (0.055 / 0.098 * r, 0.018), (0.084 / 0.098 * r, 0.045 / 0.078 * h), (0.095 / 0.098 * r, h * 0.86)], glaze, sides)
    rim = lathe([(0.095 / 0.098 * r, h * 0.86), (r, h), (r * 0.965, h * 0.995), (r * 0.93, h * 0.84)], red, sides)
    inside = lathe([(r * 0.93, h * 0.84), (0.078 / 0.098 * r, h * 0.52), (0.045 / 0.098 * r, h * 0.24), (0, h * 0.20)], white, sides)
    o = join([out, rim, inside])
    return dyed(o, dye) if dye else o


def sticks(count, x, y, z, r, seed):
    """Chopsticks in a jar."""
    c = random.Random(seed)
    wood = skin("bamboo", (0.55, 0.38, 0.20), 0.6, 0, 0.3, 40)
    out = []
    for i in range(count):
        a, k = c.uniform(0, math.tau), r * math.sqrt(c.random())
        b, m = c.uniform(0, math.tau), r * 1.5 * math.sqrt(c.random())
        h = c.uniform(0.205, 0.235)
        o = tube([(x + k * math.cos(a) * 0.6, y + k * math.sin(a) * 0.6, z), (x + m * math.cos(b), y + m * math.sin(b), z + h)], [0.0022, 0.0034], wood, 4)
        out.append(dyed(o, shade(c, 0.6, 1.1)))
    return out


def bottle(x, y, z, r, h, colour, cap, label=None, turn=0):
    """Dark glass with something in it."""
    glass = skin(f"glass {colour}", colour, 0.12, 0, 0.1, 20)
    out = [place(lathe([(r * 0.9, 0), (r, 0.006), (r, h * 0.58), (r * 0.85, h * 0.67), (r * 0.42, h * 0.80), (r * 0.38, h * 0.93), (0, h * 0.93)], glass, 14), x, y, z),
           place(lathe([(r * 0.50, h * 0.90), (r * 0.50, h), (0, h)], skin(f"cap {cap}", cap, 0.4, 0, 0.2), 12), x, y, z)]
    if label:
        n = 8
        out.append(place(sheet(r * 2.2, h * 0.30, label, lambda s, t: (math.sin((s - 0.5) * 2.2) * r * 1.02 - (s - 0.5) * r * 2.2, -math.cos((s - 0.5) * 2.2) * r * 1.02, 0), (n, 1)), x, y, z + h * 0.16, turn))
    return out


def label(name, back, ink, words, face="fat", small="N7 QUARTER BOTTLING"):
    w, h = 256, 160
    return printed(f"label-{name}", w, h, ["-fill", "none", "-stroke", ink, "-strokewidth", 3, "-draw", f"rectangle 8,8 {w - 9},{h - 9}",
                                           *fitted(face, 58, w - 34, ink, 0, 34, words), *text("plain", 20, ink, 0, 118, small, "North")], 0.6, back, 0.3)


@page("kitchen", "counter")
def bowls():
    """Clean bowls for the next ten guests."""
    r = random.Random(4)
    out = []
    for x, y, n in ((-0.33, 0.0, 7), (-0.11, 0.05, 5), (0.10, 0.01, 8)):
        for i in range(n):
            out.append(place(bowl(dye=shade(r, 0.8, 1.05)), x + r.uniform(-0.003, 0.003), y + r.uniform(-0.003, 0.003), i * 0.0215, r.uniform(0, 360), (r.uniform(-1.2, 1.2), r.uniform(-1.2, 1.2))))
    for i in range(9):
        out.append(place(bowl(0.062, 0.022, shade(r, 0.9, 1.1), 16), 0.285 + r.uniform(-0.002, 0.002), 0.03, i * 0.0085, r.uniform(0, 360)))
    jar = skin("jar", (0.22, 0.13, 0.08), 0.35, 0, 0.3)
    out.append(place(lathe([(0.030, 0), (0.036, 0.01), (0.038, 0.12), (0.040, 0.125), (0.035, 0.125), (0.033, 0.02), (0, 0.02)], jar, 14), 0.40, -0.03))
    return out + sticks(22, 0.40, -0.03, 0.02, 0.026, 3)


@page("kitchen", "counter")
def sauces():
    """What stands in front of every stool."""
    tray = skin("lacquer", (0.17, 0.05, 0.04), 0.28, 0, 0.3, 12)
    out = [board((0.36, 0.17, 0.012), tray, 0.003), place(board((0.36, 0.008, 0.026), tray), 0, -0.081), place(board((0.36, 0.008, 0.026), tray), 0, 0.081),
           place(board((0.008, 0.17, 0.026), tray), -0.176), place(board((0.008, 0.17, 0.026), tray), 0.176)]
    out += bottle(-0.130, 0.025, 0.012, 0.030, 0.185, (0.07, 0.035, 0.025), (0.55, 0.08, 0.06), label("soy", "#b9a36a", "#5a1410", "SOY"))
    out += bottle(-0.060, 0.035, 0.012, 0.026, 0.165, (0.26, 0.17, 0.07), (0.12, 0.25, 0.14), label("vinegar", "#c9c3ae", "#1f3a28", "SOUR"), 14)
    chilli = skin("chilli", (0.42, 0.07, 0.03), 0.25, 0, 0.5, 60)
    out.append(place(lathe([(0.026, 0), (0.030, 0.008), (0.031, 0.052), (0.028, 0.055), (0.026, 0.050), (0, 0.048)], chilli, 14), 0.010, 0.02, 0.012))
    out.append(tube([(0.012, 0.022, 0.06), (0.040, 0.030, 0.10), (0.055, 0.034, 0.108)], 0.0022, steel(), 5))
    out.append(place(lathe([(0.018, 0), (0.021, 0.006), (0.020, 0.055), (0.013, 0.066), (0, 0.068)], aluminium(), 12), -0.015, -0.045, 0.012))
    # Paper napkins in a steel box.
    out.append(place(board((0.075, 0.115, 0.095), steel(), 0.004), 0.122, 0.005, 0.012, 3))
    paper = skin("napkin", (0.74, 0.72, 0.66), 0.8, 0, 0.1)
    out.append(place(sheet(0.055, 0.045, paper, lambda s, t: (0, 0.008 * math.sin(s * 9) * t, 0.006 * math.sin(s * 5)), (6, 2), 0.0008), 0.120, 0.004, 0.100, 80, (12, 0)))
    return out + sticks(16, 0.055, 0.045, 0.02, 0.018, 8) + [place(lathe([(0.026, 0), (0.028, 0.10), (0.025, 0.10), (0.024, 0.01), (0, 0.01)], aluminium(), 12), 0.055, 0.045, 0.012)]


@page("kitchen", "counter")
def meal():
    """Somebody has eaten here, and left in a hurry."""
    r = random.Random(9)
    out = [bowl(sides=24)]
    broth = skin("broth", (0.24, 0.12, 0.05), 0.08, 0, 0.55, 45)
    out.append(place(lathe([(0.0, 0), (0.079, 0)], broth, 24), 0, 0, 0.045))
    out[-1].data.flip_normals()
    noodle = skin("noodle", (0.66, 0.52, 0.28), 0.3, 0, 0.1)
    for i in range(7):
        a, k = r.uniform(0, 6.28), r.uniform(0.02, 0.05)
        path = [(k * math.cos(a + t * 0.55) * (1 - t * 0.05) + r.uniform(-0.006, 0.006), k * math.sin(a + t * 0.55) + r.uniform(-0.006, 0.006), 0.0462 + 0.004 * math.sin(t * 1.3 + i)) for t in range(9)]
        out.append(tube(path, 0.0022, noodle, 4))
    onion = skin("spring onion", (0.18, 0.34, 0.10), 0.35)
    for i in range(12):
        a, k = r.uniform(0, 6.28), r.uniform(0.01, 0.07)
        out.append(place(lathe([(0.0022, 0), (0.0042, 0.0004), (0.0042, 0.003), (0.0022, 0.003)], onion, 6), k * math.cos(a), k * math.sin(a), 0.0455, 0, (r.uniform(-25, 25), r.uniform(-25, 25))))
    wood = skin("bamboo", (0.55, 0.38, 0.20), 0.6, 0, 0.3, 40)
    for s in (0, 1):
        out.append(tube([(-0.13 + s * 0.01, -0.045 + s * 0.012, 0.081), (0.11, 0.015 + s * 0.016, 0.083)], [0.0036, 0.0022], wood, 4))
    # A steel cup, a small plate with what was left of the dumplings, a paper napkin.
    out.append(place(lathe([(0.030, 0), (0.033, 0.004), (0.037, 0.085), (0.035, 0.085), (0.031, 0.008), (0, 0.008)], aluminium(), 16), 0.155, 0.085))
    out.append(place(bowl(0.066, 0.020, (1.0, 1.0, 1.0), 18), 0.175, -0.050))
    dough = skin("dough", (0.62, 0.50, 0.33), 0.35, 0, 0.55, 50)
    for x, y, a in ((0.165, -0.060, 20), (0.190, -0.036, 65)):
        half = [((0.030 * math.cos(t), 0.030 * math.sin(t) * 0.55, 0.0) if j == 0 else (0.026 * math.cos(t) * (1 - j * 0.35), 0.030 * math.sin(t) * 0.55 * (1 - j * 0.30), 0.009 * j)) for j in range(3) for t in (math.pi * i / 8 for i in range(9))]
        out.append(place(solid("dumpling", half, [(j * 9 + i, j * 9 + i + 1, (j + 1) * 9 + i + 1, (j + 1) * 9 + i) for j in range(2) for i in range(8)], dough), x, y, 0.008, a))
    paper = skin("napkin", (0.74, 0.72, 0.66), 0.8, 0, 0.1)
    out.append(place(sheet(0.10, 0.09, paper, lambda s, t: (0, 0.018 * math.sin(s * 7 + t * 4) * math.cos(t * 5), 0.012 * math.sin(s * 11)), (7, 6), 0.0008), -0.175, 0.055, 0.004, 30, (-78, 0)))
    return out, 1.5


def ladle(x, y, z, length, r=0.042, flat=False, turn=0, lean=0):
    """Hangs from its hook at x, y, z."""
    head = [(0, 0), (r * 0.6, 0.006), (r * 0.95, 0.022), (r, 0.034), (r * 0.94, 0.034), (r * 0.85, 0.020), (r * 0.5, 0.008), (0, 0.005)]
    if flat:
        head = [(0, 0), (r * 0.8, 0.004), (r, 0.012), (r * 0.96, 0.013), (r * 0.7, 0.006), (0, 0.003)]
    out = [place(lathe(head, steel(), 14), 0, 0, -length - 0.02),
           tube([(0, r * 0.98, -length + 0.012), (0, r * 1.0, -length * 0.75), (0, 0.010, -0.03), (0, 0.004, -0.008), (0, -0.006, 0.002), (0, -0.012, -0.010)], 0.0034, steel(), 5)]
    o = join(out)
    return place(o, x, y, z, turn, (0, lean))


@page("kitchen", "wall")
def ladles():
    """A rail with everything a cook reaches for."""
    out = [tube([(-0.62, -0.045, 0.62), (0.62, -0.045, 0.62)], 0.008, steel(), 8)]
    for x in (-0.56, 0.0, 0.56):
        out.append(tube([(x, 0, 0.62), (x, -0.045, 0.62)], 0.006, black_iron(), 6))
        out.append(place(board((0.03, 0.006, 0.05), black_iron()), x, -0.003, 0.595))
    out += [ladle(-0.50, -0.045, 0.615, 0.36, 0.046, turn=8, lean=2), ladle(-0.38, -0.045, 0.615, 0.33, 0.040, turn=-14, lean=-3), ladle(-0.26, -0.045, 0.615, 0.40, 0.062, True, turn=5, lean=1)]
    out.append(put("brass_pan_01", -0.08, -0.030, 0.605, 0, (-94, 0), 0.92, triangles=700, dye=(0.55, 0.52, 0.52), grip="own"))
    # A strainer for noodles: a deep basket of wire.
    wire = skin("wire", (0.50, 0.49, 0.46), 0.4, 0.9, 0.4, 30)
    out.append(place(lathe([(0.0, 0), (0.030, 0.004), (0.050, 0.05), (0.056, 0.12), (0.052, 0.12), (0.046, 0.05), (0.026, 0.008), (0, 0.006)], wire, 12), 0.13, -0.075, 0.17))
    out.append(tube([(0.13, -0.022, 0.285), (0.13, -0.03, 0.42), (0.13, -0.045, 0.60), (0.13, -0.057, 0.618)], 0.006, skin("grip", (0.28, 0.17, 0.09), 0.6), 6))
    out.append(ladle(0.23, -0.045, 0.615, 0.30, 0.036, turn=12, lean=2))
    # Two boards and a cloth that was white once.
    out.append(put("wooden_cutting_board", 0.36, -0.032, 0.395, 0, (90, 0), 0.9, triangles=300, dye=(0.62, 0.55, 0.48), grip="middle"))
    cloth = skin("towel", (0.50, 0.47, 0.40), 0.9, 0, 0.45, 12)
    out.append(place(sheet(0.17, 0.40, cloth, lambda s, t: (0.010 * math.sin(t * 6), -0.052 - 0.010 * math.sin(s * 14) * (1.05 - t) + 0.004 * t, 0.012 * math.sin(s * 5) * (1 - t)), (10, 8), 0.004), 0.555, 0, 0.225))
    return out


@page("kitchen", "wall")
def pantry():
    """Two boards full of tins, jars and bottles."""
    r = random.Random(12)
    plank = skin("plank", (0.30, 0.20, 0.13), 0.65, 0, 0.55, 7)
    out = []
    for z in (0.0, 0.40):
        out.append(place(board((1.62, 0.26, 0.026), plank), 0, -0.13, z))
        for x in (-0.68, 0.0, 0.68):
            out.append(tube([(x, -0.004, z - 0.15), (x, -0.23, z - 0.004)], 0.006, black_iron(), 5))
            out.append(place(board((0.022, 0.008, 0.17), black_iron()), x, -0.005, z - 0.165))
    low, high = 0.026, 0.426
    x = -0.76
    for i in range(6):  # big jars with things in them
        colour = [(0.42, 0.14, 0.06), (0.55, 0.42, 0.20), (0.17, 0.20, 0.09), (0.60, 0.52, 0.38), (0.32, 0.18, 0.09), (0.48, 0.30, 0.12)][i]
        k = r.uniform(0.92, 1.08)
        jar = skin(f"jar {i}", colour, 0.14, 0, 0.55, 70)
        out.append(place(lathe([(0.046, 0), (0.050, 0.006), (0.050, 0.110), (0.040, 0.125)], jar, 14), x, -0.13 + r.uniform(-0.02, 0.02), low, 0, size=k))
        out.append(place(lathe([(0.044, 0.122), (0.044, 0.142), (0.040, 0.146), (0, 0.146)], skin("lid", (0.46, 0.10, 0.07), 0.4, 0.3, 0.4) if i % 3 else aluminium(), 14), x, out[-1].data.vertices[0].co.y, low, 0, size=k))
        x += 0.112
    for i, part in enumerate(["beans", "tomatoes", "beans", "tomatoes", "beans", "tomatoes"]):
        out.append(put("long_life_food", -0.055 + i % 3 * 0.118 + r.uniform(-0.006, 0.006), -0.13 + r.uniform(-0.02, 0.02), low + (0.15 if i > 2 and i % 2 == 0 else 0.0) if i < 5 else low, r.uniform(110, 250), size=0.98, part=part, triangles=260, dye=shade(r, 0.6, 0.85)) if i < 3 else
                   put("cleaner_tin_01", 0.30 + (i - 3) * 0.10, -0.12 + r.uniform(-0.02, 0.02), low, r.uniform(0, 360), triangles=260, dye=[(0.7, 0.9, 0.6), (0.8, 0.7, 0.4), (0.6, 0.5, 0.5)][i - 3]))
    out.append(put("vintage_electric_kettle", 0.66, -0.13, low, 28, triangles=1100, dye=(0.75, 0.72, 0.68)))
    x = -0.74
    kinds = [((0.10, 0.05, 0.03), (0.55, 0.08, 0.06), label("sake", "#c7bfa6", "#23201c", "No. 7")), ((0.06, 0.11, 0.06), (0.75, 0.68, 0.40), label("oil", "#a8862f", "#2a1808", "SESAME")),
             ((0.09, 0.045, 0.03), (0.10, 0.10, 0.10), label("soy", "#b9a36a", "#5a1410", "SOY"))]
    for i in range(7):
        c, cap, l = kinds[i % 3 if i != 4 else 0]
        out += bottle(x, -0.13 + r.uniform(-0.03, 0.03), high, 0.038 + 0.004 * (i % 2), 0.29 + 0.03 * (i % 3), c, cap, l, r.uniform(-60, 60))
        x += 0.096
    for i in range(6):
        out.append(place(bowl(dye=shade(r, 0.75, 1.0)), 0.06 + r.uniform(-0.003, 0.003), -0.13, high + i * 0.0215, r.uniform(0, 360)))
    out.append(put("ceramic_pot", 0.31, -0.13, high, 15, size=0.42, triangles=700, dye=(0.7, 0.62, 0.55)))
    out.append(put("jug_01", 0.53, -0.12, high, 215, triangles=500, dye=(0.75, 0.72, 0.68)))
    out.append(put("wooden_bowl_02", 0.70, -0.13, high, 40, size=1.1, triangles=260))
    # Slips of paper with what is in there.
    for i, words in enumerate(("SALT", "DRIED FISH", "CHILLI")):
        slip = printed(f"slip-{i}", 100, 60, fitted("round", 34, 88, "#2a2622", 0, 6, words), 0.8, "#c9bf9c")
        out.append(place(sheet(0.06, 0.036, slip), -0.70 + i * 0.36, -0.262, -0.006 + 0.0, r.uniform(-3, 3)))
    return out


def pot(r, h, lid=None, handles=True):
    """A stock pot of thin aluminium, dented and grey."""
    m = aluminium()
    out = [lathe([(0, 0), (r * 0.97, 0), (r, 0.012), (r, h), (r * 1.02, h + 0.006), (r * 0.985, h + 0.006), (r * 0.985, h * 0.45)], m, 28)]
    stock = skin("stock", (0.34, 0.24, 0.13), 0.10, 0, 0.6, 26)
    if lid is None:
        out.append(place(lathe([(r * 0.985, 0), (0, 0)], stock, 24), 0, 0, h * 0.82))
    else:
        out.append(place(lathe([(r * 1.03, 0), (r * 1.03, 0.010), (r * 0.9, 0.022), (r * 0.3, 0.034), (0, 0.035)], m, 26), lid[0], lid[1], h + 0.007, 0, (lid[2], 0)))
        out.append(place(tube([(-0.035, 0, 0.032), (-0.03, 0, 0.055), (0.03, 0, 0.055), (0.035, 0, 0.032)], 0.006, m, 6), lid[0], lid[1], h + 0.007, 20, (lid[2], 0)))
    if handles:
        for s in (-1, 1):
            out.append(tube([(s * r, -0.05, h * 0.78), (s * (r + 0.035), -0.045, h * 0.79), (s * (r + 0.035), 0.045, h * 0.79), (s * r, 0.05, h * 0.78)], 0.006, m, 6))
    return out


@page("kitchen", "wall")
def cooker():
    """The heart of the shop: two pots that have not been cold for years, a wok, and gas."""
    r = random.Random(2)
    s, iron = steel(), black_iron()
    w, d, top = 1.56, 0.62, 0.74
    out = [place(board((w, d, 0.035), s, 0.006), 0, -d / 2, top - 0.035), place(board((w, 0.012, 0.42), s, 0.003), 0, -0.008, top), place(board((w - 0.06, 0.020, 0.16), s), 0, -d + 0.03, top - 0.195)]
    for x in (-w / 2 + 0.03, w / 2 - 0.03):
        for y in (-d + 0.03, -0.03):
            out.append(place(board((0.04, 0.04, top - 0.035), s), x, y))
    out.append(place(board((w - 0.08, d - 0.08, 0.02), s), 0, -d / 2, 0.16))
    for i in range(4):  # knobs and what the cook has not wiped away
        x = -0.55 + i * 0.36
        out.append(place(lathe([(0.021, 0), (0.021, 0.016), (0.017, 0.026), (0, 0.026)], skin("knob", (0.05, 0.05, 0.05), 0.4), 12), x, -d + 0.020, top - 0.115, 0, (90, 0)))
        out.append(place(board((0.007, 0.012, 0.034), skin("mark", (0.6, 0.1, 0.06), 0.4)), x, -d - 0.004, top - 0.132, 0, (0, r.uniform(-70, 70))))
    for x in (-0.52, -0.02, 0.50):  # grates of cast iron
        out.append(place(lathe([(0.15, 0.0), (0.15, 0.022), (0.135, 0.022), (0.135, 0.0)], iron, 18), x, -0.32, top))
        for k in range(4):
            a = math.pi / 4 + k * math.pi / 2
            out.append(tube([(x + 0.15 * math.cos(a), -0.32 + 0.15 * math.sin(a), top + 0.026), (x + 0.05 * math.cos(a), -0.32 + 0.05 * math.sin(a), top + 0.030)], 0.007, iron, 4))
    fire = top + 0.034
    for o in pot(0.205, 0.40):
        out.append(place(o, -0.52, -0.32, fire, 20))
    for o in pot(0.165, 0.30, (0.03, 0.02, 5)):
        out.append(place(o, -0.02, -0.33, fire, -35))
    wok = [(0, 0.0), (0.05, 0.004), (0.12, 0.035), (0.175, 0.09), (0.180, 0.092), (0.176, 0.096), (0.115, 0.045), (0.05, 0.012), (0, 0.009)]
    out.append(place(lathe(wok, iron, 24), 0.50, -0.32, fire - 0.012))
    out.append(tube([(0.62, -0.45, fire + 0.075), (0.80, -0.62, fire + 0.13)], 0.011, skin("grip", (0.28, 0.17, 0.09), 0.6), 8))
    out.append(tube([(-0.44, -0.27, fire + 0.20), (-0.36, -0.21, fire + 0.46), (-0.34, -0.20, fire + 0.52)], 0.006, s, 6))
    # Below: more pots, a sack, and the gas.
    out.append(put("brass_pot_01", -0.52, -0.30, 0.18, 10, size=1.05, triangles=700, dye=(0.62, 0.60, 0.60)))
    out.append(put("brass_pot_02", -0.10, -0.32, 0.18, 70, size=0.95, triangles=500, dye=(0.55, 0.52, 0.52)))
    out.append(put("pot_enamel_01", 0.24, -0.30, 0.18, 25, size=1.1, triangles=700, dye=(0.7, 0.62, 0.6)))
    out.append(put("plastic_bottle_gallon", 0.56, -0.28, 0.18, 200, triangles=700, dye=(0.75, 0.58, 0.28)))
    out.append(tube([(0.70, -0.02, 0.30), (0.74, -0.03, 0.55), (0.66, -0.03, 0.70)], 0.010, skin("gas hose", (0.45, 0.20, 0.06), 0.5), 6))
    return out


# ---- crates and what is in them -----------------------------------------------------------------
def cut(name, model_, word, x, y, w, h, rough=0.8, spots=0.3):
    """A material from a part of a photograph that belongs to a model."""
    if name not in SKINS:
        WORK.mkdir(exist_ok=True)
        source = next((v.STORE / "models" / model_ / "textures").glob(f"*{word}*"))
        path = WORK / f"cut-{name}.png"
        # Mirrored once in each direction, so that it can go on without a seam.
        subprocess.run(["magick", str(source), "-crop", f"{w}x{h}+{x}+{y}", "+repage", "(", "+clone", "-flop", ")", "+append", "(", "+clone", "-flip", ")", "-append",
                        "-depth", "8", f"png:{path}"], check=True)
        image = bpy.data.images.load(str(path))
        image.colorspace_settings.name = "Non-Color"
        skin(name, (1, 1, 1), rough, 0.0, spots, 5.0, image)
    return SKINS[name]["material"]


def cardboard():
    return cut("cardboard", "cardboard_box_01", "diff", 666, 812, 44, 60, 0.85, 0.4)


def old_wood():
    return cut("old wood", "planter_box_01", "diff", 225, 325, 160, 340, 0.8, 0.4)


def tag(words, price, x, y, z, turn=0, lean=-12, ink="#7a1c12"):
    """A price, written by hand on a piece of cardboard."""
    paper = printed(f"tag {words} {price}", 160, 112, [*fitted("round", 44, 146, "#26221d", 0, 4, words), *fitted("fat", 50, 146, ink, 0, 50, price)], 0.85, "#c8b583", 0.3)
    return place(sheet(0.115, 0.080, paper, lambda s, t: (0, 0.006 * math.sin(s * 3), 0), (3, 1), 0.0015), x, y, z, turn, (lean, 0))


def lining(x, y, z, w, d, turn=0, lean=0):
    """Crumpled paper below the fruit. A crate looks full long before it is."""
    m = skin("lining", (0.20, 0.17, 0.12), 0.9, 0, 0.6, 30)
    o = sheet(w, d, m, lambda s, t: (0, 0.010 * math.sin(s * 23) * math.sin(t * 17), 0), (8, 6))
    return place(place(o, 0, 0, -d / 2), x, y, z, turn, (-90 + lean, 0))


FRUIT = {  # what falls into the crates: model, triangles, size, how much its colour changes
    "apple": ("food_apple_01", 60, 0.92), "lemon": ("lemon", 46, 0.95), "lime": ("food_lime_01", 40, 1.0), "onion": ("yellow_onion", 72, 1.05),
    "potato": ("sweet_potato", 48, 1.45), "pomegranate": ("food_pomegranate_01", 84, 0.85), "avocado": ("food_avocado_01", 48, 0.85),
    "lychee": ("food_lychee_01", 26, 1.0), "pear": ("food_pears_asian_01", 54, 1.35),
}


def some(kind, r, low=0.75, high=1.05):
    """One after the other of the same fruit, for heap()."""
    model_, triangles, size = FRUIT[kind]

    def one(i):
        part = "abcde"[i % 5] if kind == "pear" else None
        return put(model_, size=size * r.uniform(0.9, 1.08), part=f"01_{part}" if part else None, triangles=triangles, dye=shade(r, low, high), grip="middle", round_=180)
    return one


@page("produce")
def greens():
    """What the cook has not carried inside yet: onions, sweet potatoes, limes."""
    r = random.Random(21)
    a = put("plastic_crate_02", -0.28, 0, 0, 4, triangles=900, dye=(0.42, 0.62, 0.9))
    b = put("plastic_crate_02", 0.27, 0.02, 0, -3, triangles=900, dye=(0.62, 0.55, 0.6))
    c = put("plastic_crate_02", 0.10, 0.20, 0.252, 8, triangles=900, dye=(0.62, 0.30, 0.35))
    out = [a, b, c, lining(-0.28, 0, 0.10, 0.46, 0.36, 4), lining(0.27, 0.02, 0.10, 0.46, 0.36, -3), lining(0.10, 0.20, 0.36, 0.46, 0.36, 8)]
    out += heap(some("lime", r), 62, (-0.10, 0.04, 0.30, 0.36, 0.36, 0.66), out, 3, 0.07)
    out += heap(some("onion", r), 46, (-0.49, -0.16, -0.08, 0.16, 0.10, 0.36), out, 4, 0.08)
    out += heap(some("potato", r), 28, (0.08, -0.16, 0.44, 0.14, 0.10, 0.27), out, 5, 0.10)
    return out


@page("produce", "counter")
def fruit():
    """A stall with fruit in crates and baskets, a price on each."""
    r = random.Random(33)
    out, back, front = [], 0.215, -0.235
    trays = []
    for x, dye in ((-0.86, (0.34, 0.28, 0.25)), (-0.28, (0.30, 0.42, 0.62)), (0.30, (0.45, 0.22, 0.22)), (0.88, (0.40, 0.33, 0.30))):
        trays += [put("plastic_crate_02", x, back, 0.0, r.uniform(-3, 3), (9, 0), (1, 0.98, 0.82), triangles=560, dye=dye), lining(x, back + 0.01, 0.105, 0.46, 0.36, 0, 9)]
    for x in (-0.95, -0.52, -0.08, 0.37, 0.82):
        trays += [put("wicker_basket_01", x, front, 0.0, r.uniform(-7, 7), triangles=620, dye=(0.85, 0.8, 0.75)), lining(x, front, 0.045, 0.30, 0.22)]
    out += trays
    out += heap(some("apple", r, 0.6, 0.95), 34, (-1.06, 0.05, -0.66, 0.37, 0.10, 0.34), trays, 1, 0.10)
    out += heap(some("lemon", r), 40, (-0.48, 0.05, -0.08, 0.37, 0.10, 0.34), trays, 2, 0.09)
    out += heap(some("lime", r), 56, (0.10, 0.05, 0.50, 0.37, 0.10, 0.34), trays, 3, 0.07)
    out += heap(some("pomegranate", r, 0.6, 0.9), 26, (0.68, 0.05, 1.08, 0.37, 0.10, 0.35), trays, 4, 0.105)
    out += heap(some("pear", r), 26, (-1.08, -0.34, -0.82, -0.13, 0.04, 0.25), trays, 5, 0.075)
    out += heap(some("avocado", r, 1.0, 1.5), 12, (-0.65, -0.34, -0.39, -0.13, 0.04, 0.25), trays, 6, 0.11)
    out += heap(some("lychee", r), 52, (-0.21, -0.34, 0.05, -0.13, 0.04, 0.25), trays, 7, 0.055)
    out += heap(some("potato", r), 13, (0.24, -0.34, 0.50, -0.13, 0.04, 0.25), trays, 8, 0.09)
    out += heap(some("onion", r), 20, (0.69, -0.34, 0.95, -0.13, 0.04, 0.25), trays, 9, 0.08)
    for i, (words, price) in enumerate((("APPLES", "800"), ("LEMONS", "350"), ("LIMES", "300"), ("POMEGRANATES", "950"))):
        out.append(tag(words, price, (-0.86, -0.28, 0.30, 0.88)[i] + 0.12, back - 0.20, 0.19, r.uniform(-9, 9)))
    for i, (words, price) in enumerate((("PEARS", "700"), ("AVOCADOS", "450"), ("LYCHEES", "600"), ("SWEET POTATO", "280"), ("ONIONS", "150"))):
        out.append(tag(words, price, (-0.95, -0.52, -0.08, 0.37, 0.82)[i] - 0.08, front - 0.165, 0.045, r.uniform(-9, 9)))
    return out


@page("produce")
def empties():
    """Crates of bottles behind a bar, one of them still full."""
    r = random.Random(5)
    out = [put("plastic_crate_02", -0.27, 0, z, r.uniform(-4, 4), triangles=800, dye=d) for z, d in ((0, (0.55, 0.20, 0.25)), (0.215, (0.30, 0.36, 0.60)), (0.43, (0.55, 0.20, 0.25)))]
    out += [put("plastic_crate_02", 0.27, 0.02, z, 90 + r.uniform(-6, 6), triangles=800, dye=d) for z, d in ((0, (0.30, 0.36, 0.60)), (0.215, (0.60, 0.55, 0.65)))]
    kinds = [((0.12, 0.06, 0.03), (0.50, 0.08, 0.06), label("beer", "#b9ad8c", "#5a1410", "Rust Ale", "pen")), ((0.05, 0.10, 0.05), (0.55, 0.50, 0.32), label("sake", "#c7bfa6", "#23201c", "No. 7")),
             ((0.10, 0.05, 0.03), (0.08, 0.08, 0.08), None)]
    for x0, y0, z, wide, deep in ((-0.27, 0.0, 0.445, 5, 4), (0.27, 0.02, 0.23, 4, 5)):
        for i in range(wide * deep):
            if r.random() < 0.16:
                continue
            x, y = x0 + (i % wide - (wide - 1) / 2) * 0.090, y0 + (i // wide - (deep - 1) / 2) * 0.088
            c, cap, l = kinds[r.randrange(3)]
            one = join(bottle(0, 0, 0, 0.034, r.choice((0.27, 0.29, 0.30)), c, cap, l))
            out.append(dyed(place(one, x + r.uniform(-0.006, 0.006), y + r.uniform(-0.006, 0.006), z, r.uniform(0, 360), (r.uniform(-5, 5), r.uniform(-5, 5))), shade(r, 0.7, 1.1)))
    for x, y, a, k in ((0.02, -0.29, 25, 0), (0.13, -0.27, 190, 1)):
        c, cap, l = kinds[k]
        out.append(place(join(bottle(0, 0, 0, 0.034, 0.28, c, cap, l)), x, y, 0.035, a, (90, 0)))
    return out


# ---- beside the doors ---------------------------------------------------------------------------
@page("street", "wall")
def gas():
    """Two bottles of gas on a chain, a regulator, and a notice nobody reads."""
    r = random.Random(6)
    grey = skin("cylinder", (0.42, 0.42, 0.40), 0.5, 0.25, 0.55, 5)
    foot = skin("foot ring", (0.30, 0.16, 0.10), 0.8, 0.3, 0.5, 9)
    brass, copper = skin("brass", (0.52, 0.40, 0.18), 0.4, 0.9, 0.4, 30), skin("copper", (0.42, 0.24, 0.15), 0.45, 0.8, 0.5, 20)
    notice = printed("lpg", 128, 320, [*climbing("fat", 46, 205, "#8a1a12", 64, 14, "NO SMOKING"), *text("bold", 44, "#8a1a12", 0, 236, "LPG 50", "North")], 0.6, "#86847b", 0.45)
    out = []
    for x, h, a in ((-0.19, 1.16, 12), (0.19, 1.10, -20)):
        out += [place(lathe([(0.150, 0), (0.156, 0.03), (0.150, 0.075)], foot, 22), x, -0.19),
                place(lathe([(0.10, 0.045), (0.140, 0.06), (0.158, 0.11), (0.158, h - 0.16), (0.140, h - 0.07), (0.080, h - 0.015), (0.045, h), (0.045, h + 0.02), (0, h + 0.02)], grey, 22), x, -0.19, 0, a),
                place(lathe([(0.018, 0), (0.018, 0.06), (0.030, 0.062), (0.030, 0.085), (0, 0.09)], brass, 10), x, -0.19, h + 0.02),
                tube([(x - 0.03, -0.19, h + 0.055), (x + 0.03, -0.19, h + 0.055)], 0.010, brass, 6)]
        # The guard around the valve is open towards the front.
        ring = [(x + 0.075 * math.cos(t), -0.19 + 0.075 * math.sin(t)) for t in (math.radians(-60 + i * 300 / 12 + 0) for i in range(13))]
        points = [(px, py, z) for z in (h - 0.02, h + 0.14) for px, py in ring]
        out.append(solid("guard", points, [(i, i + 1, 14 + i, 13 + i) for i in range(12)] + [(13 + i, 14 + i, i + 1, i) for i in range(12)], grey))
        n = 8
        out.append(place(sheet(0.17, 0.42, notice, lambda s, t: (math.sin((s - 0.5) * 1.07) * 0.1595 - (s - 0.5) * 0.17, -math.cos((s - 0.5) * 1.07) * 0.1595, 0), (n, 1)), x, -0.19, 0.42, a * 0.6))
    # The regulator on the wall, the hoses, the pipe into the kitchen.
    out += [place(board((0.12, 0.05, 0.16), skin("regulator", (0.34, 0.38, 0.36), 0.5, 0.2, 0.4), 0.008), 0.0, -0.045, 1.30),
            place(lathe([(0.034, 0), (0.034, 0.018), (0.030, 0.022), (0, 0.022)], skin("dial", (0.62, 0.60, 0.52), 0.3), 14), 0.0, -0.070, 1.40, 0, (90, 0))]
    hose = skin("gas hose", (0.45, 0.20, 0.06), 0.5, 0, 0.3)
    out.append(tube(curve([(-0.19, -0.19, 1.24), (-0.20, -0.14, 1.37), (-0.12, -0.07, 1.43), (-0.055, -0.05, 1.36)]), 0.0075, hose, 6))
    out.append(tube(curve([(0.19, -0.19, 1.18), (0.21, -0.12, 1.32), (0.13, -0.06, 1.39), (0.055, -0.05, 1.34)]), 0.0075, hose, 6))
    out.append(tube([(0.0, -0.03, 1.46), (0.0, -0.025, 1.62), (0.012, -0.022, 1.66), (0.05, -0.022, 1.68), (0.42, -0.022, 1.68)], 0.0085, copper, 6))
    for x in (0.16, 0.36):
        out.append(place(board((0.03, 0.006, 0.02), steel()), x, -0.012, 1.67))
    # The chain sags in front of both.
    link = skin("chain", (0.32, 0.30, 0.28), 0.5, 0.8, 0.4, 40)
    way = [(-0.42, -0.01, 0.86), (-0.36, -0.20, 0.82), (-0.28, -0.34, 0.80), (-0.10, -0.345, 0.775), (0.08, -0.345, 0.775), (0.28, -0.34, 0.80), (0.36, -0.20, 0.82), (0.42, -0.01, 0.86)]
    way = curve(way, 6)
    walked, turned = 0.0, False
    for i in range(len(way) - 1):
        walked += (way[i + 1] - way[i]).length
        if walked < 0.030:
            continue
        walked, turned = 0.0, not turned
        d = (way[i + 1] - way[i]).normalized()
        side = d.cross(Vector((0, 0, 1))).normalized() if turned else Vector((0, 0, 1))
        ring = [way[i] + d * (0.024 * math.cos(t)) + side * (0.013 * math.sin(t)) for t in (math.tau * k / 8 for k in range(9))]
        out.append(tube(ring, 0.0036, link, 3))
    return out


@page("street")
def bin():
    """More rubbish than room for it. The lid gave up."""
    r = random.Random(8)
    out = [put("metal_trash_can", 0.0, 0.0, 0, 20, part="can_rust rust_handle_left rust_handle_right", triangles=1500, dye=(0.7, 0.66, 0.62)),
           put("trashbag", 0.01, 0.0, 0.52, 70, (4, 6), (0.92, 0.95, 0.88), triangles=900),
           put("metal_trash_can", 0.03, 0.03, 1.02, 60, (13, 100), part="rust_lid", triangles=500, dye=(0.7, 0.66, 0.62), grip="middle"),
           put("trashbag", 0.47, -0.10, 0, 200, size=(0.92, 0.95, 0.72), triangles=900, dye=(1, 1, 1)),
           put("trashbag", 0.40, 0.26, 0, 20, size=0.62, triangles=600, dye=(1.6, 1.7, 2.2))]
    green, brown = ((0.05, 0.10, 0.05), (0.42, 0.38, 0.28)), ((0.12, 0.06, 0.03), (0.50, 0.08, 0.06))
    out.append(place(join(bottle(0, 0, 0, 0.036, 0.29, *green, label("oil", "#a8862f", "#2a1808", "SESAME"))), 0.17, -0.36, 0.037, 30, (90, 0)))
    out += bottle(0.27, -0.33, 0, 0.034, 0.24, *brown, label("beer", "#b9ad8c", "#5a1410", "Rust Ale", "pen"), 25)
    out.append(put("plastic_bottle_gallon", -0.39, -0.12, 0, 40, triangles=500, dye=(0.6, 0.56, 0.5)))
    # A flattened box between can and wall.
    # Soaked, and trodden on: far from the colour it had in the shop.
    out.append(place(dyed(board((0.62, 0.012, 0.78), cardboard(), 0.002), (0.42, 0.36, 0.30)), -0.30, 0.31, 0, 6, (-9, 4)))
    out.append(place(dyed(board((0.50, 0.010, 0.60), cardboard(), 0.002), (0.50, 0.43, 0.35)), -0.26, 0.285, 0, -4, (-10, -3)))
    return out


@page("street", "wall")
def brooms():
    """Somebody still sweeps in front of the door."""
    rubber = skin("bucket", (0.16, 0.22, 0.28), 0.5, 0, 0.45, 10)
    out = [stand(put("wooden_broom", -0.20, -0.34, 0.0, 8, (-13, 5), triangles=1500, grip="own", dye=(0.8, 0.75, 0.7))),
           stand(put("dustpan", -0.02, -0.055, 0.0, 180, (78, 0), triangles=700, dye=(0.6, 0.5, 0.5)))]
    out.append(place(lathe([(0, 0), (0.105, 0), (0.112, 0.01), (0.145, 0.25), (0.152, 0.25), (0.152, 0.262), (0.139, 0.262), (0.110, 0.03), (0, 0.03)], rubber, 20), 0.29, -0.20))
    out.append(tube([(0.29 - 0.148, -0.20, 0.245), (0.29 - 0.13, -0.275, 0.20), (0.29, -0.345, 0.165), (0.29 + 0.13, -0.275, 0.20), (0.29 + 0.148, -0.20, 0.245)], 0.0035, steel(), 5))
    dirty = skin("rag", (0.34, 0.30, 0.25), 0.9, 0, 0.55, 18)
    out.append(place(sheet(0.24, 0.26, dirty, lambda s, t: (0.012 * math.sin(t * 9), -0.045 * math.sin(min(1, t * 1.25) * 3.1) - 0.012 * math.sin(s * 17), -0.10 * max(0, t - 0.55)), (12, 9), 0.004), 0.31, -0.33, 0.07, 14))
    # A mop that has seen everything.
    out.append(tube([(0.46, -0.20, 0.16), (0.49, -0.03, 1.32)], 0.012, skin("grip", (0.28, 0.17, 0.09), 0.6), 7))
    r = random.Random(1)
    yarn = skin("yarn", (0.38, 0.35, 0.30), 0.95, 0, 0.6, 30)
    for i in range(26):
        a = r.uniform(0, 6.28)
        k = r.uniform(0.04, 0.11)
        out.append(tube([(0.46, -0.20, 0.175), (0.46 + k * 0.55 * math.cos(a), -0.20 + k * 0.5 * math.sin(a), 0.12), (0.46 + k * math.cos(a), -0.20 + k * math.sin(a), 0.012 + r.uniform(0, 0.012)), (0.46 + k * 1.3 * math.cos(a + 0.3), -0.20 + k * 1.3 * math.sin(a + 0.3), 0.008)], 0.006, yarn, 4))
    return out


@page("street")
def menuboard():
    """Chalk on black: what there is tonight."""
    ink, red, dim = "#cfcabb", "#c9785a", "#8f8b80"
    lines = [("Noodles, black", "900"), ("Noodles, red", "950"), ("Wonton soup", "1100"), ("Dumplings, 6", "450"), ("Fried rice", "800"), ("Hot rice wine", "500")]
    draw = [*fitted("fat", 74, 400, red, 0, 26, "TONIGHT"), "-stroke", dim, "-strokewidth", 3, "-draw", "line 60,118 452,122"]
    for i, (what, price) in enumerate(lines):
        draw += fitted("round", 47, 320, ink, 40 + i % 2 * 5, 142 + i * 73, what, "NorthWest") + text("round", 47, ink, 42, 142 + i * 73, price, "NorthEast")
    draw += [*fitted("round", 44, 420, red, 0, 596, "gone is gone"), "-fill", "none", "-stroke", red, "-strokewidth", 4, "-draw", "line 44,470 330,464",
             "-stroke", ink, "-strokewidth", 5, "-draw", "arc 200,662 312,730 0,180", "-draw", "line 200,696 312,696", "-draw", "line 296,650 262,694", "-draw", "line 312,656 276,694"]
    # Chalk is never even: rubbed out words below, dust above.
    chalk = printed("chalkboard", 512, 760, [*draw, "-blur", "0x0.6", "(", "-size", "512x760", "plasma:grey30-grey62", "-blur", "0x14", "-colorspace", "gray", ")", "-compose", "softlight", "-composite"], 0.75, "#1d1f1e", 0.25)
    o = put("standing_chalkboard_01", 0, 0, 0, 0, triangles=900, dye=(0.62, 0.55, 0.5), grip="own")
    low, high = before(o, 0.2, 0.45), before(o, 0.2, 1.15)
    lean = math.atan2(high - low, 0.70)
    return [o, place(sheet(0.72, 1.12, chalk), 0.0, low - 0.19 * math.tan(lean) - 0.003, 0.26, 0, (-math.degrees(lean), 0))], 1.15


def foam_box(x, y, w, d, h, r, plants):
    """Fish came in it. Now spring onions grow there."""
    foam = skin("foam", (0.62, 0.62, 0.60), 0.8, 0, 0.45, 14)
    soil = skin("soil", (0.10, 0.075, 0.055), 0.95, 0, 0.6, 60)
    leaf = skin("leaf", (0.16, 0.30, 0.10), 0.45, 0, 0.35, 20)
    t = 0.024
    out = [place(board((w, t, h), foam, 0.004), x, y - d / 2 + t / 2), place(board((w, t, h), foam, 0.004), x, y + d / 2 - t / 2), place(board((t, d - 0.002, h - 0.001), foam, 0.004), x - w / 2 + t / 2 + 0.001, y),
           place(board((t, d - 0.002, h - 0.001), foam, 0.004), x + w / 2 - t / 2 - 0.001, y), place(board((w - t, d - t, 0.01), soil, 0), x, y, h - 0.05)]
    for i in range(plants):
        a, b = x + r.uniform(-0.42, 0.42) * (w - 0.08), y + r.uniform(-0.42, 0.42) * (d - 0.07)
        for k in range(r.choice((2, 3, 3))):
            t = r.uniform(0, 6.28)
            q, e = r.uniform(0.02, 0.10), r.uniform(0.17, 0.33)
            out.append(dyed(tube([(a, b, h - 0.045), (a + q * 0.25 * math.cos(t), b + q * 0.25 * math.sin(t), h - 0.045 + e * 0.6), (a + q * math.cos(t), b + q * math.sin(t), h - 0.045 + e * r.uniform(0.8, 1.0))], [0.0042, 0.0036, 0.001], leaf, 4), shade(r, 0.7, 1.25)))
    return out


@page("street")
def plants():
    """The garden of somebody who has no garden."""
    r = random.Random(17)
    block = skin("block", (0.36, 0.355, 0.34), 0.92, 0, 0.4, 25)
    out = [place(board((0.39, 0.19, 0.19), block, 0.005), x, 0.10, 0, a) for x, a in ((-0.42, 4), (0.40, -7))]
    out.append(place(board((1.30, 0.24, 0.035), old_wood(), 0.004), 0, 0.10, 0.19, 1))
    up = 0.226
    out += [put("planter_pot_clay", -0.52, 0.10, up, 30, triangles=500), put("planter_pot_clay", -0.24, 0.11, up, 100, size=0.86, triangles=500, dye=(0.8, 0.75, 0.7)),
            put("planter_pot_clay", 0.49, 0.10, up, 210, size=0.95, triangles=500, dye=(0.85, 0.8, 0.75))]
    out.append(put("potted_plant_04", -0.24, 0.11, up + 0.055, 10, size=1.15, part="plant ground", triangles=900, dye=(0.8, 0.85, 0.75)))
    out.append(put("potted_plant_02", -0.54, 0.12, up + 0.05, 200, size=0.62, part="leaves", triangles=1500, dye=(0.75, 0.78, 0.7)))
    out.append(put("potted_plant_02", 0.50, 0.11, up + 0.03, 40, size=0.48, part="leaves", triangles=1100, dye=(0.62, 0.72, 0.55)))
    out.append(put("potted_plant_04", 0.02, 0.10, up, 0, size=0.9, triangles=900, dye=(0.7, 0.68, 0.62)))
    out.append(put("can_rusted", 0.25, 0.09, up, 0, triangles=400))
    out.append(put("potted_plant_04", 0.25, 0.09, up + 0.10, 200, size=0.85, part="plant", triangles=700, dye=(1.0, 1.0, 0.6)))
    out += foam_box(-0.02, -0.17, 0.56, 0.27, 0.20, r, 26)
    out.append(put("watering_can_metal_01", 0.47, -0.14, 0, 130, triangles=700, dye=(0.7, 0.7, 0.7)))
    return out


def umbrella(x, y, z, turn, lean, cloth, handle):
    """A closed one: cloth in folds around a stick."""
    n, points, faces = 32, [], []
    rows = [(0.0, 0.004), (0.05, 0.010), (0.30, 0.024), (0.52, 0.034), (0.60, 0.030), (0.605, 0.012)]
    for k, (h, r) in enumerate(rows):
        for i in range(n):
            t = math.tau * i / n + h * 1.5
            q = r * (1 + (0.42 if 0 < k < 5 else 0) * math.sin(8 * math.tau * i / n))
            points.append((q * math.cos(t), q * math.sin(t), h))
    for k in range(len(rows) - 1):
        for i in range(n):
            j = (i + 1) % n
            faces.append((k * n + i, k * n + j, (k + 1) * n + j, (k + 1) * n + i))
    parts = [solid("cloth", points, faces, cloth, round_=60), tube([(0, 0, -0.06), (0, 0, 0.01)], 0.004, steel(), 6), tube([(0, 0, 0.60), (0, 0, 0.74)], 0.006, steel(), 6),
             tube([(0, 0, 0.73), (0, 0, 0.80), (0.012, 0, 0.835), (0.040, 0, 0.848), (0.068, 0, 0.832), (0.076, 0, 0.795)], 0.0095, handle, 7),
             place(lathe([(0.0345, 0.0), (0.0345, 0.018)], cloth, 12), 0, 0, 0.34)]
    return place(join(parts), x, y, z, turn, lean)


@page("street")
def umbrellas():
    """Beside every door, and never one's own."""
    r = random.Random(14)
    stand = skin("stand", (0.24, 0.24, 0.23), 0.5, 0.7, 0.5, 14)
    out = [lathe([(0, 0.004), (0.125, 0), (0.130, 0.01), (0.135, 0.40), (0.140, 0.405), (0.140, 0.42), (0.130, 0.42), (0.126, 0.02), (0, 0.02)], stand, 22)]
    colours = [(0.05, 0.05, 0.055), (0.07, 0.09, 0.16), (0.42, 0.43, 0.42), (0.30, 0.05, 0.05), (0.05, 0.05, 0.05), (0.45, 0.45, 0.44)]
    for i, c in enumerate(colours):
        a = i * 1.05 + 0.4
        clear = c[0] > 0.4
        out.append(umbrella(0.055 * math.cos(a), 0.055 * math.sin(a), 0.085, r.uniform(0, 360), (r.uniform(3, 8) * -math.sin(a), r.uniform(3, 8) * math.cos(a)),
                            skin(f"cloth {i}", c, 0.25 if clear else 0.5, 0, 0.25, 20), skin("black handle", (0.04, 0.04, 0.04), 0.35) if not clear else skin("white handle", (0.55, 0.54, 0.50), 0.35)))
    return out


def flat_box(name, w, h, r, words):
    """The side of a box that has been cut open: creases, a mark, the rest of a tape."""
    k = 640
    pw, ph = int(w * k), int(h * k)
    back = r.choice(("#a98c65", "#a0835c", "#ad9270", "#96795a"))
    draw = []
    for i in range(int(ph / 5)):  # the waves inside show through
        draw += ["-stroke", "#00000012" if i % 2 else "#ffffff0c", "-strokewidth", 2, "-draw", f"line 0,{i * 5} {pw},{i * 5}"]
    for y in (0.24, 0.77):
        draw += ["-stroke", "#3d301f", "-strokewidth", 2, "-draw", f"line 0,{int(ph * y)} {pw},{int(ph * y) + r.randrange(-2, 3)}", "-stroke", "#b59a70", "-strokewidth", 1, "-draw", f"line 0,{int(ph * y) + 3} {pw},{int(ph * y) + 3}"]
    x = int(pw * r.uniform(0.44, 0.56))
    draw += ["-stroke", "#3d301f", "-strokewidth", 3, "-draw", f"line {x},0 {x},{int(ph * 0.24)}", "-draw", f"line {x},{int(ph * 0.77)} {x},{ph}"]
    draw += ["-stroke", "none", "-fill", "#a3875a99", "-draw", f"rectangle {x - 20},{int(ph * 0.24)} {x + 20},{int(ph * 0.36)}"]
    draw += fitted("fat", 44, int(pw * 0.62), "#3a2a1dcc", int(pw * 0.08), int(ph * 0.34), words, "NorthWest") + text("bold", 30, "#3a2a1dcc", int(pw * 0.08), int(ph * 0.34) + 56, "N7 FREIGHT  KEEP DRY")
    cx, cy = int(pw * 0.80), int(ph * 0.42)
    draw += ["-fill", "none", "-stroke", "#3a2a1dcc", "-strokewidth", 5, "-draw", f"line {cx - 16},{cy + 34} {cx - 16},{cy - 20}", "-draw", f"polyline {cx - 28},{cy - 6} {cx - 16},{cy - 24} {cx - 4},{cy - 6}",
             "-draw", f"line {cx + 18},{cy + 34} {cx + 18},{cy - 20}", "-draw", f"polyline {cx + 6},{cy - 6} {cx + 18},{cy - 24} {cx + 30},{cy - 6}", "-draw", f"line {cx - 36},{cy + 42} {cx + 38},{cy + 42}"]
    # Water has climbed up from below, and something has leaked.
    draw += ["(", "-size", f"{pw}x{ph}", "gradient:white-#8d8273", "-level", "0%,55%", ")", "-compose", "multiply", "-composite",
             "(", "-size", f"{pw}x{ph}", "plasma:grey72-white", "-blur", "0x3", "-colorspace", "gray", ")", "-compose", "multiply", "-composite"]
    return printed(name, pw, ph, draw, 0.9, back, 0.2)


@page("street", "wall")
def bundle():
    """Cardboard, folded and tied up for the man who collects it. He has not come for a while."""
    r = random.Random(11)
    out = []
    y = -0.02
    rim = skin("rim", (0.40, 0.32, 0.21), 0.9, 0, 0.45, 60)
    for i in range(15):
        w, h = r.uniform(0.66, 1.0), r.uniform(0.46, 0.80)
        if i > 11:
            w, h = (0.92, 0.66, 0.80)[i - 12], (0.62, 0.52, 0.40)[i - 12]
        lean = -8 - i * 0.22
        bend = r.uniform(-0.012, 0.012)
        x, a = r.uniform(-0.06, 0.06), r.uniform(-1.8, 1.8)
        o = place(board((w, 0.0055, h), rim, 0), 0, 0)
        if i > 6:  # only the last ones show more than a rim
            o = join([o, place(sheet(w - 0.001, h - 0.001, flat_box(f"box {i}", w, h, r, r.choice(("THIS WAY UP", "HANDLE LIKE EGGS", "NO RAIN")))), 0, -0.0034, 0.0005)])
        for p in o.data.vertices:
            p.co.y += bend * math.sin(p.co.z / h * 3.0)
        out.append(place(dyed(o, shade(r, 0.80, 1.02)), x, y - 0.012, 0, 0, (lean, a)))
        y -= 0.0105
    string = skin("string", (0.52, 0.50, 0.44), 0.8)
    for x in (-0.20, 0.17):
        out.append(tube([(x, -0.005, 0.62), (x + 0.002, y - 0.062, 0.415), (x + 0.004, y - 0.050, 0.22), (x + 0.01, y - 0.020, 0.012)], 0.0028, string, 4))
    return out


# ---- repairs ------------------------------------------------------------------------------------
@page("repair", "wall")
def rack():
    """Parts up to the ceiling. The owner knows where each one is."""
    r = random.Random(19)
    y = -0.30
    out = [put("worn_metal_rack", 0, y, 0, triangles=1500, dye=(0.75, 0.75, 0.75))]
    boards = boards_of(out[0], 0.02, y)
    print("NOTE boards of the rack:", [round(z, 3) for z in boards])
    out += [put("industrial_pastic_container", -0.24, y, boards[0], 90, size=0.92, triangles=900, dye=(0.42, 0.46, 0.5)), put("metal_jerrycan", 0.17, y - 0.02, boards[0], 75, triangles=800, dye=(0.7, 0.68, 0.6)),
            put("old_tyre", 0.35, y, boards[0] + 0.27, 90, (0, 0), 0.9, triangles=700, grip="middle")]
    out += [put("bench_vice_01", -0.30, y - 0.02, boards[1], 25, triangles=1100, part="bar clamp dial frame"), put("rusted_wheel_rim_01", 0.05, y + 0.10, boards[1] + 0.20, 10, (-14, 0), triangles=900, grip="middle"),
            put("oil_tin", 0.02, y - 0.17, boards[1], 40, triangles=400), put("can_rusted", 0.17, y - 0.15, boards[1], 0, triangles=350), put("spray_paint_bottles", 0.31, y - 0.12, boards[1], 20, part="bottles dirty", triangles=500),
            put("small_oil_can_01", 0.32, y + 0.08, boards[1], 200, triangles=600)]
    out += [put("cardboard_box_01", -0.26, y, boards[2], 92, size=(0.9, 0.85, 0.85), triangles=700, dye=(0.75, 0.7, 0.65)), put("plastic_crate_02", 0.21, y - 0.01, boards[2], 3, size=(0.86, 0.95, 0.9), triangles=800, dye=(0.42, 0.55, 0.85)),
            put("circuit_board", 0.14, y - 0.02, boards[2] + 0.17, 20, (62, 0), 0.8, triangles=700, grip="middle"), put("circuit_board", 0.24, y + 0.02, boards[2] + 0.17, -10, (68, 8), 0.8, triangles=700, grip="middle")]
    out += [put("television_02", -0.22, y, boards[3], -8, triangles=900), put("cardboard_box_01", 0.22, y, boards[3], 85, size=(0.8, 0.8, 0.7), triangles=700, dye=(0.7, 0.65, 0.6))]
    cable = skin("cable", (0.04, 0.04, 0.045), 0.5)
    for i in range(7):  # a coil of cable on a hook at the side
        a = r.uniform(-0.2, 0.2)
        out.append(tube([(0.475 + i * 0.004, y - 0.12 + 0.13 * math.cos(t + a), 1.32 + 0.16 * math.sin(t + a) - i * 0.004) for t in (math.tau * k / 14 for k in range(15))], 0.005, cable, 5))
    return out


@page("repair", "wall")
def workbench():
    """Where things get a second life, or a third."""
    r = random.Random(23)
    out = [place(board((1.70, 0.68, 0.055), old_wood(), 0.006), 0, -0.36, 0.80)]
    for x in (-0.78, 0.78):
        for y in (-0.08, -0.64):
            out.append(place(board((0.07, 0.07, 0.80), old_wood(), 0.005), x, y))
    out += [place(board((1.52, 0.05, 0.10), old_wood()), 0, -0.64, 0.66), place(board((1.52, 0.50, 0.025), old_wood()), 0, -0.36, 0.18)]
    top = 0.856
    out += [put("bench_vice_01", -0.62, -0.60, top, 8, part="bar clamp dial frame", triangles=1300), put("desk_lamp_arm_01", 0.60, -0.26, top, -28, triangles=1800, dye=(0.6, 0.6, 0.6)),
            put("metal_tool_chest", -0.20, -0.24, top, 6, size=0.72, triangles=1500, dye=(0.62, 0.6, 0.6)), put("retro_multimeter", 0.24, -0.30, top, -24, triangles=900),
            put("circuit_board", 0.10, -0.56, top + 0.01, 24, size=0.62, triangles=800), put("cassette_player", 0.32, -0.58, top + 0.03, 60, (90, 0), triangles=700, grip="middle"),
            put("screwdrivers_02", -0.14, -0.60, top + 0.012, 80, triangles=400, grip="middle"), put("combination_wrench", -0.30, -0.63, top + 0.01, 70, triangles=250, grip="middle"),
            put("small_oil_can_01", 0.44, -0.24, top, 30, triangles=600), put("can_rusted", -0.52, -0.22, top, 0, triangles=350)]
    # Tools on nails, with an outline where one is missing.
    out.append(place(board((1.62, 0.018, 0.70), skin("pegboard", (0.30, 0.24, 0.17), 0.8, 0, 0.4, 7), 0.002), 0, -0.012, 1.06))
    y = -0.036
    for i, (name, size, tri) in enumerate((("adjustable_wrench", 1, 400), ("cross_pein_hammer", 1, 400), ("pipe_wrench", 0.92, 600), ("combination_wrench", 1, 260), ("combination_wrench", 0.8, 260), ("adjustable_wrench", 0.8, 400), ("cross_pein_hammer", 0.85, 400))):
        flat = name == "combination_wrench"
        out.append(put(name, -0.70 + i * 0.165, y, 1.45 + r.uniform(-0.03, 0.03), 0, (90 if flat else 0, r.uniform(-4, 4) + (180 if name == "pipe_wrench" else 0)), size, triangles=tri, dye=(0.75, 0.75, 0.75), grip="middle"))
    outline = printed("outline", 120, 200, ["-fill", "none", "-stroke", "#9a917c", "-strokewidth", 3, "-draw", "path 'M 60,185 L 52,80 L 25,60 L 30,20 L 92,20 L 95,58 L 70,80 L 72,185 Z'"], 0.8, "#4a3b2a", 0.3)
    out.append(place(sheet(0.16, 0.27, outline), 0.52, -0.0225, 1.30))
    cable = skin("cable", (0.04, 0.04, 0.045), 0.5)
    for i in range(6):
        out.append(tube([(0.70 + 0.075 * math.cos(t), -0.03 - i * 0.006, 1.42 + 0.12 * math.sin(t)) for t in (math.tau * k / 14 for k in range(15))], 0.005, cable, 5))
    out += [put("plastic_container", -0.36, -0.36, 0.206, 4, size=0.72, triangles=700, dye=(0.6, 0.58, 0.55)), put("old_tyre", 0.36, -0.36, 0.206 + 0.075, 20, (90, 0), 0.92, triangles=700, grip="middle"),
            put("old_tyre", 0.40, -0.34, 0.206 + 0.225, 70, (90, 0), 0.92, triangles=700, grip="middle")]
    return out


# ---- stalls -------------------------------------------------------------------------------------
@page("stall_parts", "counter")
def electronics():
    """Radios, consoles, boards in a crate: some of it works."""
    r = random.Random(29)
    out = [put("vintage_radio_transceiver", -0.92, 0.20, 0, 10, part="transceiver dial cables microphone plug_a plug_b", triangles=1300, dye=(0.8, 0.8, 0.8)),
           put("boombox", -0.30, 0.30, 0, -6, size=0.85, triangles=1000), put("television_02", 0.94, 0.26, 0, -14, size=0.9, triangles=900),
           put("gaming_console", 0.36, 0.27, 0, 12, triangles=420), put("gaming_console", 0.38, 0.28, 0.10, -5, triangles=420, dye=(0.6, 0.6, 0.62)),
           put("classic_laptop", 0.62, -0.20, 0, -16, size=0.62, triangles=900)]
    tray = put("plastic_crate_02", -0.38, -0.20, 0, 5, size=(1.0, 0.78, 0.5), triangles=800, dye=(0.36, 0.46, 0.65))
    out.append(tray)
    out += [put("circuit_board", -0.50 + i * 0.06, -0.20, 0.13 + 0.008 * i, r.uniform(-8, 8), (64 + r.uniform(-6, 6), 90 if i % 2 else 80), 0.55, triangles=260, grip="middle", dye=shade(r, 0.7, 1.0)) for i in range(5)]
    for i in range(4):
        out.append(put("portable_cassette_player", -0.06 + i * 0.125, -0.32 + r.uniform(-0.02, 0.02), 0.02, r.uniform(-12, 12), (90, 0), part="player lid", triangles=300, dye=[(0.8, 0.8, 0.8), (0.7, 0.4, 0.3), (0.5, 0.6, 0.8), (0.7, 0.7, 0.5)][i], grip="middle"))
    out += [put("cassette_player", -0.02, -0.10, 0.03, 20, (90, 0), triangles=600, grip="middle"), put("Camera_01", 0.18, -0.10, 0, 30, part="Camera_01", triangles=900, dye=(0.8, 0.8, 0.8)),
            put("vintage_video_camera", 0.32, -0.08, 0, 200, size=1.3, triangles=900), put("retro_multimeter", -0.80, -0.27, 0, 18, triangles=650), put("alarm_clock_01", -1.03, -0.25, 0, -12, triangles=520)]
    cable = skin("cable", (0.04, 0.04, 0.045), 0.5)
    grey = skin("grey cable", (0.34, 0.34, 0.32), 0.5)
    for n, (x, y, m) in enumerate(((0.98, -0.25, cable), (1.14, -0.10, grey))):
        for i in range(6):
            q = 0.085 + r.uniform(-0.009, 0.009)
            out.append(tube([(x + q * math.cos(t), y + q * math.sin(t) * 0.9, 0.006 + i * 0.0085 + 0.003 * math.sin(t * 3 + i)) for t in (math.tau * k / 13 for k in range(14))], 0.0048, m, 4))
    out += [tag("RADIO", "4500", -0.92, -0.03, 0.02, 5), tag("IT RUNS", "1200", 0.42, -0.36, 0.0, -8), tag("BOARDS", "50", -0.38, -0.38, 0.035, 4)]
    return out


@page("stall_parts", "counter")
def repairs():
    """A counter where tools live, and what they are for."""
    r = random.Random(31)
    felt = skin("felt", (0.10, 0.12, 0.10), 0.95, 0, 0.5, 15)
    out = [place(board((1.05, 0.46, 0.006), felt, 0.001), 0.10, -0.22), put("metal_tool_chest", -0.78, 0.18, 0, 10, size=0.95, triangles=1900, dye=(0.7, 0.68, 0.68)),
           put("bench_vice_01", 1.02, -0.18, 0, -10, part="bar clamp dial frame", triangles=1300), put("mantel_clock_01", 0.02, 0.27, 0, -8, triangles=900, part="mantel_clock_01"),
           put("wall_clock", 0.46, 0.24, 0.16, 10, (-14, 0), triangles=700, grip="middle"), put("television_02", 0.94, 0.26, 0, -20, size=0.8, triangles=800, dye=(0.7, 0.7, 0.75)),
           put("modified_thermos", -0.30, 0.30, 0, 60, triangles=500)]
    x = -0.34
    for i, (name, lying, size) in enumerate((("combination_wrench", 0, 1.0), ("combination_wrench", 0, 0.9), ("combination_wrench", 0, 0.78), ("combination_wrench", 0, 0.68), ("adjustable_wrench", 90, 1.0), ("cross_pein_hammer", 90, 0.8), ("screwdrivers_02", 0, 1.0))):
        out.append(put(name, x, -0.22 + r.uniform(-0.01, 0.01), 0.018, r.uniform(-4, 4), (lying, 0), size, triangles=300, dye=(0.85, 0.85, 0.85), grip="middle"))
        x += 0.105 if i < 4 else 0.14
    # Screws, sorted by nobody but him.
    tin = aluminium()
    for i in range(6):
        cx, cy = -0.98 + i % 3 * 0.155, -0.16 - i // 3 * 0.155
        out.append(place(lathe([(0, 0), (0.062, 0), (0.068, 0.028), (0.064, 0.028), (0.058, 0.004), (0, 0.004)], tin, 14), cx, cy))
        heap_ = skin(f"screws {i % 3}", [(0.45, 0.42, 0.36), (0.30, 0.29, 0.28), (0.42, 0.32, 0.14)][i % 3], 0.4, 0.8, 0.8, 160)
        out.append(place(lathe([(0.058, 0.006), (0.040, 0.016), (0.015, 0.022), (0, 0.023)], heap_, 14), cx, cy))
    out += [tag("WATCHES", "today", 0.24, 0.06, 0.0, 6), tag("SHARPENING", "600", -0.52, -0.38, 0.0, -10)]
    return out


@page("stall_tea", "counter")
def tea():
    """Tins of tea, a pot that is always warm, cups for whoever stands in the rain."""
    r = random.Random(37)
    out = []
    tins = [((0.16, 0.23, 0.17), "GREEN"), ((0.30, 0.10, 0.07), "BLACK"), ((0.32, 0.25, 0.10), "ROASTED"), ((0.12, 0.12, 0.13), "SMOKED"), ((0.14, 0.20, 0.28), "JASMINE")]
    for i in range(12):
        row = i // 6
        c, words = tins[(i * 2 + row) % 5]
        x, y = -1.10 + i % 6 * 0.125, 0.33 - row * 0.13
        body = skin(f"tin {words}", c, 0.35, 0.4, 0.3, 12)
        out.append(place(lathe([(0.050, 0), (0.052, 0.004), (0.052, 0.125), (0.0535, 0.126), (0.0535, 0.158), (0.050, 0.163), (0, 0.163)], body, 14), x, y))
        front = printed(f"tea {words}", 100, 130, [*climbing("fat", 40, 108, "#27211a", 50, 11, words)], 0.6, "#bfae7c", 0.25)
        out.append(place(sheet(0.060, 0.082, front, lambda s, t: (0, -math.sqrt(0.0532 ** 2 - ((s - 0.5) * 0.060) ** 2), 0), (4, 1)), x, y, 0.024, r.uniform(-24, 24)))
    out += [put("vintage_electric_kettle", 0.02, 0.26, 0, 30, size=1.1, triangles=1300, dye=(0.8, 0.78, 0.74)), put("tea_set_01", 0.44, 0.22, 0, 20, part="teapot_01 teapot_01_lid", triangles=1100, dye=(0.75, 0.72, 0.66)),
            put("modified_thermos", 0.70, 0.30, 0, 200, triangles=600), put("plastic_thermos", 0.86, 0.31, 0, 40, triangles=600), put("wicker_basket_01", 0.98, -0.02, 0, 4, triangles=1100, dye=(0.8, 0.75, 0.7))]
    # Dried leaves in open baskets.
    for i, (x, c) in enumerate(((-0.96, (0.13, 0.14, 0.07)), (-0.58, (0.20, 0.12, 0.06)), (-0.20, (0.30, 0.24, 0.10)))):
        out.append(put("wicker_basket_01", x, -0.24, 0, r.uniform(-6, 6), size=(0.9, 0.95, 0.75), triangles=620, dye=(0.8, 0.75, 0.7)))
        leaves = skin(f"leaves {i}", c, 0.9, 0, 0.85, 95)
        n, m = 14, 10
        points = [((a / n - 0.5) * 0.31, (b / m - 0.5) * 0.245, 0.078 + 0.045 * math.exp(-6 * ((a / n - 0.5) ** 2 + (b / m - 0.5) ** 2)) + r.uniform(-0.004, 0.004)) for b in range(m + 1) for a in range(n + 1)]
        out.append(place(solid("leaves", points, [(b * (n + 1) + a, b * (n + 1) + a + 1, (b + 1) * (n + 1) + a + 1, (b + 1) * (n + 1) + a) for b in range(m) for a in range(n)], leaves, round_=20), x, -0.24))
        out.append(tag(("GREEN", "BLACK", "ROASTED")[i], ("450", "600", "380")[i], x + 0.05, -0.405, 0.03, r.uniform(-8, 8)))
        out.append(place(lathe([(0, 0), (0.020, 0.002), (0.030, 0.014), (0.027, 0.014), (0.018, 0.005), (0, 0.004)], skin("scoop", (0.45, 0.33, 0.18), 0.6), 10), x + 0.05, -0.20, 0.105, 0, (12, 8)))
    white = skin("porcelain", (0.80, 0.77, 0.70), 0.20, 0, 0.12, 24)
    for i in range(9):  # cups, upside down
        out.append(place(lathe([(0.036, 0), (0.037, 0.003), (0.030, 0.052), (0.018, 0.056), (0.018, 0.062), (0, 0.062)], white, 11), 0.24 + i % 5 * 0.082, -0.22 - i // 5 * 0.085, 0, 0))
        dyed(out[-1], [(1, 1, 1), (0.55, 0.62, 0.72), (0.62, 0.5, 0.42)][i % 3])
    for i in range(3):
        out.append(put("tea_set_01", 0.88 + i % 2 * 0.17, -0.02 + 0.03, 0.03 + i * 0.012, i * 50, part="cup_small_01", triangles=500, size=0.8, dye=(0.72, 0.7, 0.66)))
    out.append(put("wooden_bowl_02", 1.10, -0.32, 0, 40, size=1.1, triangles=300))
    return out


@page("stall_tea", "counter")
def books():
    """Paper. Some come only to smell it."""
    r = random.Random(41)
    out = []
    cloth = [(0.24, 0.07, 0.05), (0.07, 0.10, 0.16), (0.09, 0.13, 0.08), (0.26, 0.20, 0.11), (0.08, 0.075, 0.07), (0.32, 0.29, 0.22), (0.20, 0.11, 0.14), (0.14, 0.18, 0.19)]
    paper = skin("pages", (0.52, 0.46, 0.34), 0.9, 0, 0.3, 90)
    gold = printed("spine", 40, 200, ["-fill", "#a08a52", "-draw", "rectangle 4,14 36,17", "-draw", "rectangle 4,170 36,173", *climbing("fat", 24, 122, "#a08a52", 20, 26, "NIGHT CLERK")], 0.5, "#ffffff", 0.2)

    def book(w, h, d, c, words=False):
        """Standing, its spine to the front."""
        m = skin(f"book {c}", c, 0.7, 0, 0.35, 26)
        parts = [place(board((0.004, d, h), m, 0.001), -w / 2 + 0.002, 0), place(board((0.004, d, h), m, 0.001), w / 2 - 0.002, 0), place(board((w, 0.004, h), m, 0.0015), 0, -d / 2 + 0.002),
                 place(board((w - 0.007, d - 0.012, h - 0.008), paper, 0), 0, 0.001, 0.004)]
        if words:
            parts.append(dyed(place(sheet(min(w * 0.8, 0.026), h * 0.72, gold), 0, -d / 2 - 0.0006, h * 0.12), tuple(k * 1.6 + 0.05 for k in c)))
        return join(parts)

    crate = old_wood()
    for cx, cy, n in ((-0.78, 0.20, 17), (0.02, 0.21, 18), (0.80, 0.20, 16)):
        w, d, h = 0.74, 0.30, 0.17
        out += [place(board((w, 0.014, h), crate), cx, cy - d / 2), place(board((w, 0.014, h), crate), cx, cy + d / 2), place(board((0.014, d, h), crate), cx - w / 2, cy), place(board((0.014, d, h), crate), cx + w / 2, cy)]
        x = cx - w / 2 + 0.012
        while x < cx + w / 2 - 0.05:
            t = r.uniform(0.016, 0.046)
            out.append(place(dyed(book(t, r.uniform(0.17, 0.235), r.uniform(0.13, 0.17), r.choice(cloth), t > 0.026), shade(r, 0.75, 1.2)), x + t / 2, cy - 0.055 + r.uniform(-0.008, 0.008), 0.012, r.uniform(-1.5, 1.5), (0, r.uniform(-2, 5))))
            x += t + 0.0015
    for cx, cy, n in ((-0.98, -0.24, 7), (-0.66, -0.26, 4), (-0.30, -0.24, 9), (0.06, -0.27, 5), (0.44, -0.24, 6), (0.80, -0.26, 3), (1.05, -0.22, 8)):
        z = 0.0
        for i in range(n):
            t = r.uniform(0.014, 0.040)
            out.append(place(dyed(place(book(t, r.uniform(0.17, 0.225), r.uniform(0.13, 0.165), r.choice(cloth), False), 0, 0, 0, 0, (0, 90)), shade(r, 0.75, 1.2)), cx - 0.10, cy, z + t / 2, 0))
            place(out[-1], -cx, -cy, 0)
            place(out[-1], cx, cy, 0, 90 + r.uniform(-14, 14))
            z += t + 0.001
    out += [put("binder_notebook", 0.24, -0.02, 0, 20, part="closed", triangles=300), tag("ANY BOOK", "200", -0.40, 0.03, 0.10, 0), tag("OLD MAPS", "850", 0.80, 0.03, 0.10, 5)]
    # One lies open, under a stone, so that the wind reads as well.
    page_ = printed("open book", 260, 190, sum([["-fill", "#4a4438", "-stroke", "none", "-draw", f"rectangle {x},{18 + k * 9} {x + 96 - (k * 37) % 40},{20 + k * 9}"] for x in (18, 146) for k in range(17)], []), 0.9, "#b8ab88", 0.3)
    out.append(place(sheet(0.30, 0.22, page_, lambda s, t: (0, -0.020 * math.sin(abs(s - 0.5) * 2 * math.pi) ** 1 - 0.004, 0), (14, 1)), 0.62, -0.02, 0.0, 12, (-90, 0)))
    return out


# ---- on the walls -------------------------------------------------------------------------------
def torn(w, h, material, r):
    """Paper that has hung in the rain: waves and a loose corner."""
    n = 7
    lift, corner = r.uniform(0.2, 1.0), r.choice(((0, 0), (1, 0), (0, 1), (1, 1)))
    seed = r.uniform(0, 9)

    def bend(s, t):
        far = max(0.0, 1 - math.hypot(s - corner[0], t - corner[1]) * 2.6)
        wave = 0.003 * math.sin(s * 7 + seed) * math.sin(t * 9 + seed * 2)
        return (0, -0.003 - abs(wave) - 0.05 * lift * far ** 2, 0.012 * lift * far ** 2 * (1 if corner[1] else -1) * -1)
    return sheet(w, h, material, bend, (n, n))


def rough_edge(a, b, r, much, step=5.0):
    """Points along a torn line from a to b."""
    n = max(2, int(math.hypot(b[0] - a[0], b[1] - a[1]) / step))
    d, e, out = r.uniform(0, 9), r.uniform(0, 9), []
    nx, ny = (b[1] - a[1]) / n / step, -(b[0] - a[0]) / n / step
    for i in range(n):
        t = i / n
        k = much * (0.5 * math.sin(t * 5 + d) + 0.3 * math.sin(t * 17 + e) + r.uniform(-0.18, 0.18)) * min(1, t * 9, (1 - t) * 9)
        out.append((a[0] + (b[0] - a[0]) * t + nx * k, a[1] + (b[1] - a[1]) * t + ny * k))
    return out


def rest_of(w, h, r, wear):
    """The outline of what is left of a sheet: often all of it, sometimes without a side."""
    q = [(0, 0), (w, 0), (w, h), (0, h)]
    if r.random() < wear:
        side = r.randrange(4)
        c, d = r.uniform(0.05, 0.4), r.uniform(0.05, 0.4)
        if side == 0:
            q[3], q[2] = (0, h * (1 - c)), (w, h * (1 - d))
        elif side == 1:
            q[1], q[2] = (w * (1 - c), 0), (w * (1 - d), h)
        elif side == 2:
            q[0], q[3] = (w * c, 0), (w * d, h)
        else:
            q = [(0, 0), (w, 0), (w, h * (1 - c)), (w * (1 - d), h), (0, h)]
    out = []
    for i in range(len(q)):
        a, b = q[i], q[(i + 1) % len(q)]
        whole = (a[0] == b[0] and a[0] in (0, w)) or (a[1] == b[1] and a[1] in (0, h))
        out += [a] if whole else rough_edge(a, b, r, 26)
    return [out]


def papers():
    """What people want to say, and have no money to say louder. All of it is invented.
    Width and height in metres and in dots, the sheet, how it is printed."""
    g = lambda *a: text(*a)
    lines = lambda x0, x1, y0, n, step, ink="#55504a": sum([["-fill", ink, "-stroke", "none", "-draw", f"rectangle {x0},{y0 + k * step} {x1 - (k * 53) % 60},{y0 + k * step + 2}"] for k in range(n)], [])
    return {
        "room": (0.21, 0.297, 300, 424, "#b9b19c", [*fitted("fat", 74, 270, "#221f1b", 0, 22, "TO LET"), *g("bold", 42, "#221f1b", 0, 128, "ROOM, NEARLY DRY", "North"), *g("plain", 27, "#221f1b", 0, 184, "NO WINDOW  NO QUESTIONS", "North"), *lines(40, 270, 238, 5, 13),
                                 *sum([["-fill", "none", "-stroke", "#777", "-strokewidth", 1, "-draw", f"line {k * 37 + 2},322 {k * 37 + 2},424"] + text("plain", 20, "#222", k * 37 + 12, 336, "N7-4471", "NorthWest", 90) for k in range(8)], [])]),
        "work": (0.21, 0.297, 300, 424, "#c2b88a", [*g("bold", 62, "#7c1d14", 0, 24, "NIGHT WORK", "North"), *fitted("fat", 46, 270, "#1f1c19", 0, 112, "DISHES"), *g("plain", 26, "#1f1c19", 0, 196, "TWO HANDS, NO MEMORY", "North"), *lines(36, 262, 252, 9, 14)]),
        "lost": (0.21, 0.297, 300, 424, "#b5b0a2", [*g("bold", 40, "#1e1b18", 0, 26, "HAVE YOU SEEN HIM", "North"), "-fill", "#4a4640", "-draw", "rectangle 70,96 230,290", "-fill", "#6d675c", "-draw", "ellipse 150,170 36,46 0,360", "-draw", "ellipse 150,284 66,56 180,360", *lines(40, 262, 314, 6, 15)]),
        "show": (0.42, 0.594, 420, 594, "#8c1f1a", ["-fill", "#c8b98a", "-draw", "circle 210,250 210,110", "-fill", "#17130f", "-draw", "circle 210,250 210,178", "-fill", "#c8b98a", *sum([["-draw", f"rectangle 0,{160 + k * 22} 420,{164 + k * 22}"] for k in range(9)], []),
                                 *fitted("fat", 84, 380, "#17130f", 0, 398, "BELOW 0"), *g("bold", 58, "#17130f", 0, 24, "NULL SIGNAL", "North"), *g("bold", 36, "#17130f", 0, 526, "ONE NIGHT  LOWER DECK", "North")]),
        "doctor": (0.297, 0.42, 380, 537, "#aeb0a4", ["-fill", "#1d3a45", "-draw", "rectangle 0,0 380,150", *fitted("fat", 62, 340, "#c9c3b0", 0, 34, "LOST & FOUND"), *g("bold", 40, "#1d3a45", 0, 174, "FORGOTTEN SOMETHING?", "North"), *g("plain", 32, "#1d3a45", 0, 236, "WE BUY WHAT IS LEFT", "North"), *lines(40, 330, 300, 9, 16, "#3d5058"), *g("bold", 56, "#7c1d14", 0, 458, "N7-0600", "North")]),
        "permit": (0.21, 0.297, 300, 424, "#c4bda9", [*g("bold", 48, "#24211d", 0, 18, "PERMIT", "North"), *lines(30, 276, 84, 17, 13), "-fill", "none", "-stroke", "#9a2a1c", "-strokewidth", 5, "-draw", "circle 226,350 226,308", *fitted("bold", 32, 66, "#9a2a1c", 226 - 150, 332, "PAID")]),
        "closed": (0.297, 0.21, 424, 300, "#bdb390", [*g("bold", 78, "#1f1c19", 0, 34, "CLOSED 22-06", "North"), *fitted("fat", 66, 390, "#1f1c19", 0, 160, "GO HOME")]),
        "noise": (0.148, 0.21, 210, 297, "#c9c4b4", [*fitted("fat", 50, 190, "#7c1d14", 0, 24, "QUIET"), *g("plain", 29, "#1f1c19", 0, 112, "PEOPLE SLEEP", "North"), *g("plain", 29, "#1f1c19", 0, 146, "BEHIND THIS WALL", "North"), *lines(24, 190, 206, 4, 14)]),
        "cat": (0.148, 0.21, 210, 297, "#c2b88a", [*fitted("round", 44, 190, "#24211d", 0, 14, "KITTENS"), "-fill", "#3a352e", "-draw", "ellipse 105,150 46,38 0,360", "-draw", "polygon 64,132 70,88 98,116", "-draw", "polygon 146,132 140,88 112,116", *lines(24, 190, 214, 4, 14)]),
        "plain": (0.21, 0.297, 300, 424, "#a69d86", lines(34, 270, 40, 24, 14, "#8d8674")),
    }


def paper(name, r, wear=0.0):
    """One of them, more or less whole."""
    w, h, pw, ph, back, draw = papers()[name]
    outline = rest_of(pw, ph, r, wear)
    whole = len(outline[0]) == 4
    # Wet paper has a darker rim, and folds that have been carried in a pocket.
    draw = [*draw, "-stroke", "#00000022", "-strokewidth", 2, "-fill", "none", "-draw", f"line 0,{ph // 2} {pw},{ph // 2 + 2}", "(", "-size", f"{pw}x{ph}", "plasma:grey62-white", "-blur", "0x5", "-colorspace", "gray", ")", "-compose", "multiply", "-composite"]
    return w, h, printed(f"p {name}" if whole else f"p {name} {r.randrange(10 ** 6)}", pw, ph, draw, 0.85, back, 0.3, None if whole else outline)


def glue(w, h, r):
    """What stays when paper is torn off: scraps, and the white of the paste."""
    pw, ph = int(w * 700), int(h * 700)
    blobs = []
    for _ in range(r.randrange(5, 9)):
        x, y, k, a = r.uniform(0.15, 0.85) * pw, r.uniform(0.15, 0.85) * ph, r.uniform(0.07, 0.24) * pw, r.uniform(0, 9)
        long_ = r.uniform(0.7, 2.0)
        blobs.append([(x + math.cos(t) * k * m, y + math.sin(t) * k * m * long_) for t, m in ((math.tau * i / 40, 1 + 0.28 * math.sin(3 * math.tau * i / 40 + a) + 0.16 * math.sin(7 * math.tau * i / 40 + a * 3) + r.uniform(-0.09, 0.09)) for i in range(40))])
    m = printed(f"glue {r.randrange(10 ** 6)}", pw, ph, ["(", "-size", f"{pw}x{ph}", "plasma:grey45-white", "-blur", "0x2", "-colorspace", "gray", ")", "-compose", "multiply", "-composite"], 0.95, r.choice(("#8f8872", "#a39a80", "#7c766a")), 0.35, blobs)
    return sheet(w, h, m, lambda s, t: (0, -0.0012, 0))


def pinned(rows, seed):
    """Layers of notices: (name, x, z, angle), the last on top."""
    r, out = random.Random(seed), []
    for i, (name, x, z, a) in enumerate(rows):
        if name == "glue":
            out.append(place(glue(r.uniform(0.26, 0.46), r.uniform(0.30, 0.52), r), x, -0.0012 * r.random(), z, 0, (0, a)))
            continue
        w, h, m = paper(name, r, 0.75 if i < len(rows) * 0.6 else 0.25)
        out.append(dyed(place(torn(w, h, m, r), x, -0.0016 * (i + 1), z, 0, (0, a)), shade(r, 0.72, 1.0)))
    return out


@page("wall", "wall")
def notices():
    """Ten years of paper on one wall."""
    return pinned([("glue", -0.45, 0.40, 3), ("glue", 0.20, 0.55, -4), ("glue", 0.48, 0.10, 8), ("plain", -0.52, 0.12, -3), ("plain", 0.10, 0.62, 5), ("glue", -0.10, 0.02, 0), ("show", -0.36, 0.30, 1.5), ("doctor", 0.02, 0.24, -2), ("permit", 0.33, 0.52, 3),
                   ("room", -0.03, 0.02, 2.5), ("show", 0.43, 0.02, -1.2), ("work", -0.56, 0.08, -4), ("closed", 0.02, 0.70, 1), ("lost", 0.27, 0.36, -5), ("noise", -0.14, 0.56, 6), ("cat", 0.62, 0.62, -3), ("room", -0.30, 0.03, -1.5)], 3)


@page("wall", "wall")
def notices_b():
    """A smaller crowd of them, beside a door."""
    return pinned([("glue", -0.10, 0.30, 3), ("glue", 0.12, 0.02, 9), ("plain", 0.08, 0.36, 4), ("doctor", -0.12, 0.26, -1.5), ("work", 0.13, 0.05, 3), ("permit", 0.17, 0.38, -2), ("cat", -0.22, 0.04, 5), ("noise", -0.02, 0.10, -4)], 8)


@page("wall", "wall")
def slats():
    """The menu of a noodle shop on slats of wood. One is turned round: sold out."""
    r = random.Random(43)
    rail = skin("lacquer", (0.17, 0.05, 0.04), 0.28, 0, 0.3, 12)
    out = [place(board((1.32, 0.022, 0.035), rail), 0, -0.012, 0.92), place(board((1.32, 0.022, 0.030), rail), 0, -0.012, 0.44)]
    menu = [("NOODLES, BLACK", "900"), ("NOODLES, RED", "950"), ("NOODLES, SALT", "850"), ("WONTON SOUP", "1100"), ("PORK, SLOW", "1200"), ("DUMPLINGS", "450"), ("FRIED RICE", "800"), ("COLD TOFU", "300"), ("MORE NOODLES", "150"), ("RICE WINE", "500"), ("RUST ALE", "600")]
    for row, z in ((0, 0.505), (1, 0.025)):
        for i in range(11):
            words, price = menu[(i + row * 4) % 11]
            x = -0.585 + i * 0.117
            if row and i in (2, 9):
                continue
            turned = row == 0 and i == 6
            back = "#a5865a" if (i + row) % 3 else "#957447"
            m = printed(f"slat {row} {i}", 100, 400, [] if turned else [*climbing(("round", "fat", "bold")[(i * 5 + row) % 3], 52, 290, "#1c1713", 50, 18, words), *fitted("fat", 34, 86, "#7a1c12", 0, 340, price)], 0.7, back, 0.35)
            slat = join([board((0.100, 0.010, 0.40), skin("slat wood", (0.52, 0.38, 0.22), 0.7, 0, 0.4, 30), 0.002), place(sheet(0.097, 0.395, m), 0, -0.0054, 0.0025)])
            out.append(dyed(place(slat, x, -0.030, z + r.uniform(-0.002, 0.002), 0, (r.uniform(0, 1.5), r.uniform(-1.4, 1.4))), shade(r, 0.70, 0.98)))
            out.append(tube([(x, -0.030, z + 0.398), (x, -0.024, z + 0.425)], 0.0016, black_iron(), 4))
    return out, 1.35


@page("wall", "wall")
def letterboxes():
    """Ten flats, ten tin boxes, three keys lost."""
    r = random.Random(47)
    out = [place(board((1.16, 0.03, 0.74), skin("backing", (0.20, 0.19, 0.18), 0.8, 0, 0.4), 0.002), 0, -0.015)]
    for i in range(10):
        x, z = -0.448 + i % 5 * 0.224, 0.385 - i // 5 * 0.345
        c = [(0.30, 0.33, 0.30), (0.30, 0.33, 0.30), (0.27, 0.30, 0.33), (0.34, 0.31, 0.24), (0.30, 0.33, 0.30)][r.randrange(5)]
        m = skin(f"box {c}", c, 0.45, 0.35, 0.5, 13)
        d = 0.145
        out.append(place(board((0.214, d, 0.325), m, 0.004), x, -0.03 - d / 2, z))
        y = -0.03 - d
        loose = i in (3, 7)
        # The slot with its flap, the little door, the lock, the name.
        out.append(place(board((0.160, 0.004, 0.036), skin("slot", (0.02, 0.02, 0.02), 0.9), 0), x, y, z + 0.262))
        out.append(place(sheet(0.168, 0.046, m, thick=0.002), x, y - 0.002, z + 0.256, 0, (0, 0)) if not loose else place(sheet(0.168, 0.046, m, thick=0.002), x, y - 0.034, z + 0.262, 0, (-46, 0)))
        door = join([place(board((0.186, 0.005, 0.205), m, 0.002), 0.093, 0), place(lathe([(0.008, 0), (0.008, 0.005), (0, 0.005)], steel(), 8), 0.168, -0.0025, 0.105, 0, (90, 0))])
        out.append(place(door, x - 0.093, y - 0.0025, z + 0.030, -34 if i == 7 else 0))
        if i == 7:
            out.append(place(board((0.176, 0.003, 0.195), skin("slot", (0.02, 0.02, 0.02), 0.9), 0), x, y, z + 0.035))
        name = printed(f"name {i}", 120, 44, text("round", 27, "#2a2622", 0, 6, ["41 WOOD", "42", "43 LIN", "44 HILL", "45", "46 VEGA", "47 CHAN", "48", "49 FIELD", "50"][i], "North"), 0.8, "#b9b29c" if i % 3 else "#8f8a7c", 0.3)
        out.append(place(sheet(0.066, 0.024, name), x - 0.045, y - 0.0065, z + 0.196))
    for i, (x, z, a, c) in enumerate(((-0.224, 0.650, 8, "work"), (0.0, 0.655, -5, "plain"), (0.224, 0.305, 11, "room"), (-0.448, 0.310, 3, "doctor"))):  # post that nobody takes
        w, h, m = paper(c, r)
        out.append(place(sheet(0.105, 0.20, m, lambda s, t: (0, -0.09 * (1 - t) ** 2, 0), (1, 5), 0.0012), x + 0.01 * i, -0.176, z - 0.14, 0, (-20, a)))
    return out


@page("wall", "wall")
def meters():
    """Three meters, one board, and more wires than there were in the beginning."""
    r = random.Random(53)
    out = [place(board((0.92, 0.028, 0.62), old_wood(), 0.004), 0, -0.014, 0.28)]
    case, dome = skin("bakelite", (0.055, 0.05, 0.048), 0.35, 0, 0.35, 14), skin("meter glass", (0.10, 0.105, 0.10), 0.08, 0, 0.2)
    face = printed("meter face", 200, 200, ["-fill", "#23211e", "-draw", "rectangle 42,56 158,92", "-fill", "#c9c3b0", *sum([["-draw", f"rectangle {47 + k * 22},61 {64 + k * 22},87"] for k in range(5)], []), *sum([text("bold", 25, "#1c1a18", 50 + k * 22, 60, "40719"[k]) for k in range(5)], []),
                                             *text("plain", 22, "#1c1a18", 0, 106, "kWh  N7", "North"), "-fill", "#8a8475", "-draw", "rectangle 40,142 160,150", "-fill", "#8a1a12", "-draw", "rectangle 96,142 106,150"], 0.5, "#b4ae9c", 0.25)
    for i, x in enumerate((-0.30, 0.0, 0.29)):
        z, a = 0.60 + r.uniform(-0.012, 0.012), r.uniform(-2, 2)
        o = [place(lathe([(0.092, 0), (0.092, 0.045), (0.084, 0.052)], case, 22), 0, 0, 0, 0, (90, 0)), solid("face", [(0.084 * math.cos(t), -0.050, 0.084 * math.sin(t)) for t in (math.tau * k / 22 for k in range(22))], [tuple(range(22))], face, [(0.5 + 0.5 * math.cos(t), 0.5 + 0.5 * math.sin(t)) for t in (math.tau * k / 22 for k in range(22))]),
             place(lathe([(0.084, 0.050), (0.086, 0.052), (0.086, 0.064), (0.080, 0.064), (0.080, 0.052)], steel(), 22), 0, 0, 0, 0, (90, 0)), place(board((0.125, 0.055, 0.085), case, 0.006), 0, -0.028, -0.172)]
        out.append(place(join(o), x, -0.028, z, 0, (0, a)))
        for k in range(3):  # wires below
            wx = x - 0.036 + k * 0.036
            out.append(tube([(wx, -0.050, z - 0.170), (wx + r.uniform(-0.01, 0.01), -0.046, z - 0.24), (x * 0.55 + (k - 1) * 0.012, -0.040, 0.315), (x * 0.5 + (k - 1) * 0.010, -0.036, 0.20)], 0.0042, skin(f"wire {k}", [(0.05, 0.05, 0.05), (0.32, 0.08, 0.05), (0.40, 0.40, 0.38)][k], 0.5), 5))
    # The fuse box, the pipe the wires go into, and a seal nobody has checked.
    box = skin("fuse box", (0.33, 0.35, 0.33), 0.5, 0.3, 0.5, 12)
    out += [place(board((0.36, 0.11, 0.26), box, 0.005), 0.0, -0.055, -0.06), place(board((0.33, 0.006, 0.23), box, 0.002), 0.0, -0.113, -0.045), place(lathe([(0.012, 0), (0.012, 0.01), (0, 0.012)], steel(), 8), 0.135, -0.116, 0.07, 0, (90, 0))]
    warn = printed("warn", 160, 140, ["-fill", "#1d1a14", "-draw", "polygon 80,10 150,128 10,128", "-fill", "#b99a35", "-draw", "polygon 80,28 134,118 26,118", "-fill", "#1d1a14", "-draw", "polygon 86,42 64,82 80,82 70,112 100,72 84,72 94,42"], 0.6, "#b9b19a", 0.35)
    out.append(place(sheet(0.075, 0.066, warn), -0.09, -0.1165, 0.06))
    pipe = skin("conduit", (0.36, 0.36, 0.35), 0.45, 0.6, 0.5, 10)
    out += [tube([(0.0, -0.03, 0.90), (0.0, -0.03, 1.12)], 0.013, pipe, 8), tube([(-0.36, -0.03, 0.90), (-0.36, -0.03, 1.12)], 0.010, pipe, 7), tube([(0.10, -0.03, -0.06), (0.10, -0.03, -0.30)], 0.013, pipe, 8)]
    for x in (-0.36, -0.02, 0.06):
        out.append(tube([(x, -0.03, 0.90), (x * 0.9 + 0.03, -0.05, 0.80), (x * 0.8, -0.045, 0.70)], 0.0045, skin("wire 0", (0.05, 0.05, 0.05), 0.5), 5))
    return out


@page("wall", "wall")
def bells():
    """Eight bells, five names, the number of the house."""
    plate_, brass = skin("bell plate", (0.40, 0.39, 0.36), 0.38, 0.8, 0.45, 18), skin("brass", (0.52, 0.40, 0.18), 0.4, 0.9, 0.4, 30)
    out = [place(board((0.155, 0.012, 0.330), plate_, 0.003), 0, -0.006)]
    for i in range(7):
        z = 0.034 + i * 0.034
        out.append(place(lathe([(0.008, 0), (0.008, 0.005), (0.006, 0.007), (0, 0.007)], brass, 10), 0.052, -0.012, z, 0, (90, 0)))
        m = printed(f"bell {i}", 160, 48, text(("round", "pen", "round", "bold", "round", "fat", "round")[i], 28, "#26221d", 0, 6, ["WOOD", "Lin", "", "HILL", "VEGA 2F", "FIELD", ""][i], "North"), 0.7, ["#b8b19a", "#aaa28a", "#8d8877"][i % 3], 0.3)
        out.append(place(sheet(0.080, 0.022, m), -0.022, -0.0126, z - 0.011))
    for k in range(5):  # where the voice comes out
        out.append(place(board((0.085, 0.003, 0.0035), skin("slot", (0.02, 0.02, 0.02), 0.9), 0), -0.010, -0.0125, 0.280 + k * 0.009))
    number = printed("number", 200, 130, [*text("fat", 74, "#c9c3ae", 0, 0, "41", "Center"), "-fill", "none", "-stroke", "#c9c3ae", "-strokewidth", 4, "-draw", "roundrectangle 7,7 192,122 10,10"], 0.35, "#1c3048", 0.35)
    out += [place(board((0.200, 0.008, 0.130), skin("enamel", (0.11, 0.19, 0.28), 0.3), 0.002), 0.0, -0.004, 0.40), place(sheet(0.198, 0.128, number), 0.0, -0.0086, 0.401)]
    return out, 1.8


def main():
    if bpy:
        names = sys.argv[sys.argv.index("--") + 1:]
        for name in names:
            make(name)
        return
    names = sys.argv[1:]
    unknown = [n for n in names if n not in PAGES]
    if not names or unknown:
        for name, sets in PAGES.items():
            print(f"{name}: " + ", ".join(f"{n} ({f.__doc__.strip().splitlines()[0]})" for n, (f, _) in sets.items()))
        sys.exit(f"unknown: {unknown}" if unknown else __doc__)
    # What has to be there first.
    import re

    import extras
    source = Path(__file__).read_text()
    rows = {r[0]: r for r in extras.catalog()}
    for m in sorted({m for m in re.findall(r'(?:put|model)\("([A-Za-z0-9_]+)"', source)}):
        extras.unpack(rows[m])
    run = subprocess.run(["blender", "-b", "--python-exit-code", "1", "-P", __file__, "--", *names], capture_output=True, text=True)
    keep = ("MADE", "BUILT", "SEE", "NOTE")
    print("\n".join(l for l in run.stdout.splitlines() if l.startswith(keep)))
    if run.returncode:
        sys.exit((run.stdout + run.stderr)[-3500:])


if __name__ == "__main__":
    main()
