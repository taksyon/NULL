"""Shapes for armour and gear, made out of numbers: plates that follow a body, straps around
an arm, tubes, turned parts, soft boxes.

Everything is in game space: metres, +X on the wearer's left, +Y up, +Z ahead, and the body
stands in its bind pose with the arms spread. A Form is a mesh with a paint
(guard_paint.py) and the bone that carries it. `flow` is a second set of texture
coordinates in metres, along and across a strap or a plate, for weaves and stitches.

Plates find the body themselves: `Skin` shoots rays at the photographed officer and lays a
smooth surface over what they hit, so a plate sits on the cloth and not in it.
"""

import math

import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree
import numpy as np

TAU = math.tau


def v3(*a):
    """A vector as numpy array."""
    return np.array(a, float)


def unit(a):
    a = np.asarray(a, float)
    return a / max(1e-9, np.linalg.norm(a))


def smooth(t):
    t = min(max(t, 0.0), 1.0)
    return t * t * (3 - 2 * t)


def frame(ahead, up=(0, 1, 0)):
    """Three axes as rows: right hand side, up, ahead."""
    z = unit(ahead)
    y = np.asarray(up, float)
    y = unit(y - z * (y @ z))
    return np.stack([np.cross(y, z), y, z])


class Form:
    """A mesh in game space with one paint."""

    def __init__(self, paint, points=None, faces=None, flow=None, sharp=35):
        self.paint = paint
        self.points = np.array(points if points is not None else np.zeros((0, 3)), float).reshape(-1, 3)
        self.faces = [tuple(int(i) for i in f) for f in (faces or [])]
        # One pair per corner of a face, in the order of the faces.
        self.flow = flow
        self.sharp = sharp      # Edges steeper than this many degrees stay hard.
        self.mods = []          # Blender modifiers: (kind, settings)
        self.bone = None        # Number, list of (number, share), or "skin" to follow the cloth.
        self.dense = 1.0        # How many pixels it gets compared with others.
        self.twin = False       # Also wanted on the other side of the body, mirrored.
        self.kind = "gear"      # What actor.frag shall take it for: gear, glass or lamp.
        self.tint = 0xffffff    # The colour of a lamp.
        self.signs = []         # Letters painted on it, see `sign`.
        self.name = paint if isinstance(paint, str) else paint[0]

    def on(self, bone, dense=None, twin=None, name=None):
        """Say what carries it."""
        self.bone = bone
        if dense is not None:
            self.dense = dense
        if twin is not None:
            self.twin = twin
        if name:
            self.name = name
        return self

    def sign(self, text, at, out, high, color=0xc9c7bd, wear=0.4, up=(0, 1, 0)):
        """Paint letters on it: their middle, the way they face, their height."""
        z = unit(out)
        y = unit(np.asarray(up, float) - z * (np.asarray(up, float) @ z))
        self.signs.append((text, tuple(at), np.stack([np.cross(y, z), y, z]), high, color, wear))
        return self

    def cut(self, other):
        """Take the shape of another form out of this one, before edges are rounded. A sheet
        becomes a closed body first, because only that has an inside."""
        at = 0
        for i, (k, how) in enumerate(self.mods):
            if k == "SOLIDIFY":
                how["use_rim_only"] = False
            if k in ("SOLIDIFY", "BOOLEAN"):
                at = i + 1
        self.mods.insert(at, ("BOOLEAN", {"cutter": other}))
        return self

    def mod(self, kind, **how):
        self.mods.append((kind, how))
        return self

    def thick(self, by, back=False):
        """Give a sheet a thickness inwards. Its back lies on somebody and is left out."""
        return self.mod("SOLIDIFY", thickness=by, offset=-1.0, use_even_offset=True, use_rim=True, use_rim_only=not back)

    def bevel(self, by, steps=2, angle=30):
        # One step looks as round as two, as long as the edge is thinner than a finger nail.
        steps = 1 if by < 0.004 else steps
        return self.mod("BEVEL", width=by, segments=steps, limit_method="ANGLE",
                        angle_limit=math.radians(angle), use_clamp_overlap=True, harden_normals=False)

    def subdivide(self, levels=1):
        return self.mod("SUBSURF", levels=levels, render_levels=levels)

    def move(self, by):
        self.points = self.points + np.asarray(by, float)
        return self

    def turn(self, axes, at=(0, 0, 0)):
        """From the frame `axes` (rows) with its origin at `at` into the world."""
        self.points = self.points @ np.asarray(axes) + np.asarray(at, float)
        return self

    def spin(self, axis, degrees, around=(0, 0, 0)):
        a, (x, y, z) = math.radians(degrees), unit(axis)
        k = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
        r = np.eye(3) + math.sin(a) * k + (1 - math.cos(a)) * k @ k
        self.points = (self.points - around) @ r.T + around
        return self

    def scale(self, by, around=(0, 0, 0)):
        self.points = (self.points - around) * np.asarray(by, float) + around
        return self

    def copy(self):
        out = Form(self.paint, self.points.copy(), list(self.faces), None if self.flow is None else list(self.flow), self.sharp)
        for k in ("bone", "dense", "twin", "kind", "tint", "name"):
            setattr(out, k, getattr(self, k))
        out.mods, out.signs = list(self.mods), list(self.signs)
        return out

    def join(self, other):
        """Take in the faces of another form with the same paint."""
        first = len(self.points)
        if self.flow is not None or other.flow is not None:
            mine = self.flow or [(0, 0)] * sum(len(f) for f in self.faces)
            its = other.flow or [(0, 0)] * sum(len(f) for f in other.faces)
            self.flow = list(mine) + list(its)
        self.points = np.concatenate([self.points, other.points])
        self.faces += [tuple(i + first for i in f) for f in other.faces]
        return self

    def without(self, hidden):
        """Leave out all faces for whose points hidden(point) is true. A lamp has no back, so
        that the sum of its faces points the way it shines (`lamps` in src/squad.rs)."""
        faces, flow, at = [], [], 0
        for f in self.faces:
            if not all(hidden(self.points[i]) for i in f):
                faces.append(f)
                flow += self.flow[at:at + len(f)] if self.flow is not None else []
            at += len(f)
        self.faces = faces
        self.flow = flow if self.flow is not None else None
        return self

    def build(self):
        """The finished Blender object: modifiers applied, normals set, hard edges marked."""
        mesh = bpy.data.meshes.new(self.name)
        p = self.points
        mesh.from_pydata([(a, -c, b) for a, b, c in p], [], self.faces)
        if self.flow is not None:
            layer = mesh.uv_layers.new(name="flow")
            layer.data.foreach_set("uv", np.asarray(self.flow, np.float32).ravel())
        mesh.validate()
        ob = bpy.data.objects.new(self.name, mesh)
        bpy.context.scene.collection.objects.link(ob)
        knives = []
        for i, (kind, how) in enumerate(self.mods):
            m = ob.modifiers.new(f"m{i}", kind)
            if kind == "BOOLEAN":
                knife = how["cutter"].build()
                knives.append(knife)
                m.operation, m.solver, m.object = "DIFFERENCE", "EXACT", knife
                m.use_self = True
                continue
            for k, v in how.items():
                setattr(m, k, v)
        if self.mods:
            deps = bpy.context.evaluated_depsgraph_get()
            done = bpy.data.meshes.new_from_object(ob.evaluated_get(deps), preserve_all_data_layers=True, depsgraph=deps)
            ob.modifiers.clear()
            ob.data = done
            mesh = done
            for knife in knives:
                bpy.data.objects.remove(knife)
        mesh.materials.clear()
        mesh.polygons.foreach_set("material_index", np.zeros(len(mesh.polygons), np.int32))
        mesh.polygons.foreach_set("use_smooth", np.ones(len(mesh.polygons), bool))
        mesh.set_sharp_from_angle(angle=math.radians(self.sharp))
        if "flow" not in mesh.uv_layers:
            mesh.uv_layers.new(name="flow")
        # Paint is thought of in the space of the wearer, wherever the thing stands while it is painted.
        if "home" in mesh.attributes:       # left over from what was cut out of it
            mesh.attributes.remove(mesh.attributes["home"])
        home = np.empty(len(mesh.vertices) * 3, np.float32)
        mesh.vertices.foreach_get("co", home)
        mesh.attributes.new("home", "FLOAT_VECTOR", "POINT").data.foreach_set("vector", home)
        return ob


# ------------------------------------------------------------------ plain bodies

def grid(paint, surface, nu, nv, u=(-1, 1), v=(-1, 1), size=(1, 1), closed=False, flip=False, sharp=35):
    """A sheet of nu by nv fields: surface(u, v) gives the points. `size` is its rough size in
    metres, for the flow. `closed` joins the last column to the first."""
    us = np.linspace(u[0], u[1], nu + 1)
    vs = np.linspace(v[0], v[1], nv + 1)
    columns = nu if closed else nu + 1
    points = [surface(a, b) for b in vs for a in us[:columns]]
    faces, flow = [], []
    for j in range(nv):
        for i in range(nu):
            k = (i + 1) % columns if closed else i + 1
            f = [j * columns + i, j * columns + k, (j + 1) * columns + k, (j + 1) * columns + i]
            t = [(i / nu * size[0], j / nv * size[1]), ((i + 1) / nu * size[0], j / nv * size[1]),
                 ((i + 1) / nu * size[0], (j + 1) / nv * size[1]), (i / nu * size[0], (j + 1) / nv * size[1])]
            if flip:
                f, t = f[::-1], t[::-1]
            faces.append(f)
            flow += t
    return Form(paint, points, faces, flow, sharp)


def loft(paint, rings, cap=(True, True), sharp=35):
    """A skin over rings of points, all with the same number of them, seen from outside when the
    rings run anticlockwise around the way they are stacked."""
    n = len(rings[0])
    points = np.concatenate([np.asarray(r, float) for r in rings])
    faces, flow = [], []
    long = 0.0
    around = [0.0]
    for i in range(n):
        around.append(around[-1] + np.linalg.norm(np.asarray(rings[0][(i + 1) % n]) - rings[0][i]))
    for j in range(len(rings) - 1):
        step = np.linalg.norm(np.mean(rings[j + 1], 0) - np.mean(rings[j], 0))
        for i in range(n):
            k = (i + 1) % n
            faces.append((j * n + i, j * n + k, (j + 1) * n + k, (j + 1) * n + i))
            flow += [(around[i], long), (around[i + 1], long), (around[i + 1], long + step), (around[i], long + step)]
        long += step
    for end, on in ((0, cap[0]), (len(rings) - 1, cap[1])):
        if on:
            ring = [end * n + i for i in range(n)]
            faces.append(tuple(ring[::-1] if end == 0 else ring))
            flow += [(0, 0)] * n
    return Form(paint, points, faces, flow, sharp)


def lathe(paint, outline, sides=24, axes=None, at=(0, 0, 0), sharp=35, cap=(True, True)):
    """Turned on a lathe: `outline` lists (radius, height) from below, the axis is +Y."""
    rings = []
    for r, h in outline:
        r = max(r, 1e-5)
        rings.append([(r * math.cos(-i / sides * TAU), h, r * math.sin(-i / sides * TAU)) for i in range(sides)])
    f = loft(paint, rings, cap, sharp)
    if axes is not None:
        f.turn(axes, at)
    else:
        f.move(at)
    return f


def rod(paint, a, b, r, end=None, sides=12, round_=0.0):
    """A round bar from a to b."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    end = r if end is None else end
    long = np.linalg.norm(b - a)
    side = unit(np.cross(b - a, (0.13, 0.31, 0.94))) if abs(unit(b - a) @ v3(0.13, 0.31, 0.94)) < 0.95 else unit(np.cross(b - a, X))
    up = unit(b - a)
    axes = np.stack([side, up, np.cross(side, up)])
    if round_:
        q = round_
        shape = [(r - q, 0), (r - q * 0.3, q * 0.3), (r, q), (end, long - q), (end - q * 0.3, long - q * 0.3), (end - q, long)]
    else:
        shape = [(r, 0), (end, long)]
    return lathe(paint, shape, sides, axes, a)


X, Y, Z = v3(1, 0, 0), v3(0, 1, 0), v3(0, 0, 1)


def tube(paint, path, r, sides=8, closed=False, cap=True):
    """A cable or hose along points. `r` is a radius or a function of the way from 0 to 1."""
    path = [np.asarray(p, float) for p in path]
    n = len(path)
    radius = r if callable(r) else (lambda t: r)
    rings = []
    side = None
    for i, p in enumerate(path):
        ahead = unit((path[(i + 1) % n] if closed or i + 1 < n else p) - (path[i - 1] if closed or i else p))
        if side is None:
            side = unit(np.cross(ahead, Y if abs(ahead[1]) < 0.9 else X))
        else:
            side = unit(side - ahead * (side @ ahead))
        up = np.cross(ahead, side)
        k = radius(i / max(1, n - 1))
        rings.append([p + side * (k * math.cos(a)) + up * (k * math.sin(a)) for a in (j / sides * TAU for j in range(sides))])
    if closed:
        rings.append(rings[0])
        return loft(paint, rings, (False, False), 60)
    return loft(paint, rings, (cap, cap), 60)


def curve(points, steps=8):
    """A soft line through points."""
    p = [np.asarray(a, float) for a in points]
    p = [p[0] * 2 - p[1]] + p + [p[-1] * 2 - p[-2]]
    out = []
    for i in range(1, len(p) - 2):
        a, b, c, d = p[i - 1:i + 3]
        for k in range(steps):
            t = k / steps
            out.append(b + 0.5 * t * (c - a + t * (2 * a - 5 * b + 4 * c - d + t * (3 * (b - c) + d - a))))
    return out + [p[-2]]


def coil(path, r, turns, ahead=0):
    """Points of a coiled cable around a line of points."""
    path = [np.asarray(p, float) for p in path]
    n = max(8, turns * 10)
    out = []
    side = None
    for i in range(n + 1):
        t = i / n * (len(path) - 1)
        k = min(int(t), len(path) - 2)
        p = path[k] + (path[k + 1] - path[k]) * (t - k)
        d = unit(path[k + 1] - path[k])
        side = unit(np.cross(d, (0.2, 0.9, 0.4))) if side is None else unit(side - d * (side @ d))
        a = i / n * turns * TAU + ahead
        out.append(p + (side * math.cos(a) + np.cross(d, side) * math.sin(a)) * r)
    return out


def block(paint, size, at=(0, 0, 0), axes=None, bevel=0.003, steps=2, taper=None, sharp=35):
    """A box with rounded edges. `taper` shrinks its +Z end: (x, y)."""
    x, y, z = (np.asarray(size, float) * 0.5)
    tx, ty = taper or (1, 1)
    p = [(-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z),
         (-x * tx, -y * ty, z), (x * tx, -y * ty, z), (x * tx, y * ty, z), (-x * tx, y * ty, z)]
    f = [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (2, 3, 7, 6), (1, 2, 6, 5), (3, 0, 4, 7)]
    flow = []
    for face in f:
        q = np.array([p[i] for i in face])
        n = np.abs(np.cross(q[1] - q[0], q[2] - q[1]))
        keep = [i for i in range(3) if i != int(np.argmax(n))]
        flow += [(a[keep[0]], a[keep[1]]) for a in q]
    out = Form(paint, p, f, flow, sharp)
    if bevel:
        out.bevel(bevel, steps)
    if axes is not None:
        out.turn(axes, at)
    else:
        out.move(at)
    return out


def extrude(paint, outline, depth, axes=None, at=(0, 0, 0), bevel=0.002, steps=2, sharp=35):
    """A flat outline (x, y) given a depth along +Z and centred on it."""
    n = len(outline)
    if sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, list(outline[1:]) + [outline[0]])) < 0:
        outline = list(outline)[::-1]       # clockwise would turn it inside out
    p = [(x, y, -depth / 2) for x, y in outline] + [(x, y, depth / 2) for x, y in outline]
    f = [tuple(range(n))[::-1], tuple(range(n, 2 * n))] + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    flow = [outline[i] for i in range(n)][::-1] + list(outline)
    walk = 0.0
    for i in range(n):
        k = (i + 1) % n
        step = math.dist(outline[i], outline[k])
        flow += [(walk, 0), (walk + step, 0), (walk + step, depth), (walk, depth)]
        walk += step
    out = Form(paint, p, f, flow, sharp)
    if bevel:
        out.bevel(bevel, steps)
    if axes is not None:
        out.turn(axes, at)
    else:
        out.move(at)
    return out


def rounded(w, h, r, steps=4):
    """Outline of a rectangle with round corners."""
    out = []
    for cx, cy, a in ((w / 2 - r, h / 2 - r, 0), (-w / 2 + r, h / 2 - r, 90), (-w / 2 + r, -h / 2 + r, 180), (w / 2 - r, -h / 2 + r, 270)):
        for i in range(steps + 1):
            b = math.radians(a + 90 * i / steps)
            out.append((cx + r * math.cos(b), cy + r * math.sin(b)))
    return out


def screw(at, out, r=0.004, paint="steel", high=0.0015):
    """The head of a screw with a hexagon in it."""
    side = unit(np.cross(out, (0.3, 0.9, 0.2)))
    axes = np.stack([side, unit(out), np.cross(side, unit(out))])
    body = lathe(paint, [(r, 0.0), (r * 0.86, high), (r * 0.54, high)], 10, axes, at, 30, (False, False))
    hole = lathe(paint, [(r * 0.54, high), (r * 0.44, high * 0.15)], 6, axes, at, 20, (False, True))
    return body.join(hole).on(None, 1.0)


# ------------------------------------------------------------------ on the body

class Skin:
    """The photographed body as something to put things on."""

    def __init__(self, points, triangles):
        self.points = np.asarray(points, float)
        self.triangles = np.asarray(triangles)
        self.tree = BVHTree.FromPolygons([Vector(p) for p in self.points], [tuple(int(i) for i in t) for t in self.triangles])

    def hit(self, at, way, far=2.0):
        """Distance from `at` along `way` to the cloth, or None."""
        p, _, _, d = self.tree.ray_cast(Vector(at), Vector(way), far)
        return None if p is None else d

    def nearest(self, at):
        """The closest point of the cloth, its normal and the triangle."""
        p, n, i, _ = self.tree.find_nearest(Vector(at))
        return np.array(p), np.array(n), i

    def flat(self, at, out, up=(0, 1, 0), wide=(0.1, 0.1), order=2, soft=None):
        """A smooth surface laid over the body as seen along -out: returns f(x, y, lift), x to the
        right hand of `out`, in metres from `at`."""
        axes = frame(out, up)
        at = np.asarray(at, float)
        rows, values = [], []

        def terms(x, y):
            return [x ** i * y ** j for i in range(order + 1) for j in range(order + 1 - i)]
        for x in np.linspace(-1, 1, 15):
            for y in np.linspace(-1, 1, 15):
                p = at + axes[0] * x * wide[0] + axes[1] * y * wide[1]
                d = self.hit(p + axes[2] * 0.25, -axes[2], 0.45)
                if d is not None:
                    rows.append(terms(x, y))
                    values.append(0.25 - d)
        rows, values = np.array(rows), np.array(values)
        k = np.linalg.lstsq(rows, values, rcond=None)[0]
        # What sticks out counts more than a hollow, or it would come through the plate.
        for _ in range(6):
            off = values - rows @ k
            w = np.where(off > 0, 1.0, soft if soft is not None else 0.25)[:, None]
            k = np.linalg.lstsq(rows * w, values * w[:, 0], rcond=None)[0]

        def place(x, y, lift=0.0):
            z = float(np.dot(terms(x / wide[0], y / wide[1]), k))
            e = 0.004
            gx = (np.dot(terms((x + e) / wide[0], y / wide[1]), k) - z) / e
            gy = (np.dot(terms(x / wide[0], (y + e) / wide[1]), k) - z) / e
            n = unit(axes[2] - axes[0] * gx - axes[1] * gy)
            return at + axes[0] * x + axes[1] * y + axes[2] * z + n * lift
        place.axes = axes
        return place

    def round(self, a, b, ahead=(0, 0, 1), waves=3, order=2, reach=(0.0, 1.0), soft=0.3, far=0.17):
        """A smooth sleeve around the line from a to b: returns f(turn, t, lift). `turn` is in
        degrees, 0 is `ahead`, 90 towards +X; t goes from 0 at a to 1 at b."""
        a, b = np.asarray(a, float), np.asarray(b, float)
        axis = unit(b - a)
        z = unit(np.asarray(ahead, float) - axis * (np.asarray(ahead, float) @ axis))
        x = np.cross(axis, z)
        if x[0] < 0:
            x = -x

        def terms(g, t):
            s = (t - reach[0]) / (reach[1] - reach[0]) * 2 - 1
            round_ = [1.0] + [f(k * g) for k in range(1, waves + 1) for f in (math.cos, math.sin)]
            return [c * s ** j for c in round_ for j in range(order + 1)]
        rows, values = [], []
        for i in range(36):
            g = i / 36 * TAU
            way = z * math.cos(g) + x * math.sin(g)
            for t in np.linspace(reach[0], reach[1], 13):
                # From the bone outwards, or the other leg would be in the way.
                d = self.hit(a + (b - a) * t, way, far)
                if d is not None and d > 0.012:
                    rows.append(terms(g, t))
                    values.append(d)
        rows, values = np.array(rows), np.array(values)
        k = np.linalg.lstsq(rows, values, rcond=None)[0]
        for _ in range(6):
            off = values - rows @ k
            w = np.where(off > 0, 1.0, soft)[:, None]
            k = np.linalg.lstsq(rows * w, values * w[:, 0], rcond=None)[0]

        def place(turn, t, lift=0.0):
            g = math.radians(turn)
            r = float(np.dot(terms(g, t), k)) + lift
            return a + (b - a) * t + (z * math.cos(g) + x * math.sin(g)) * r
        place.axis, place.ahead, place.side = axis, z, x
        place.long = float(np.linalg.norm(b - a))
        return place


def plate(paint, place, outline, thick=0.005, lift=0.006, nu=10, nv=10, bevel=0.0012, crown=0.0, sharp=35, edge=None):
    """A plate on a surface `place(x, y, lift)`. `outline(s, t)` turns the square from -1 to 1
    into the shape of the plate in metres. `crown` pushes its middle out."""
    def at(s, t):
        x, y = outline(s, t)
        dome = crown * (1 - abs(s) ** 2.4) * (1 - abs(t) ** 2.4)
        drop = (edge or 0) * max(abs(s), abs(t)) ** 6
        return place(x, y, lift + thick + dome - drop)
    corners = [outline(-1, 0), outline(1, 0), outline(0, -1), outline(0, 1)]
    size = (math.dist(corners[0], corners[1]), math.dist(corners[2], corners[3]))
    f = grid(paint, at, nu, nv, size=size, sharp=sharp)
    f.thick(thick)
    if bevel:
        f.bevel(bevel, 1, 50)
    return f


def strap(paint, path, normals, width=0.025, thick=0.0018, bevel=0, close=False):
    """A band along points, flat on a surface with these normals."""
    path, normals = [np.asarray(p, float) for p in path], [unit(n) for n in normals]
    n = len(path)
    points, faces, flow = [], [], []
    long = [0.0]
    for i in range(1, n + (1 if close else 0)):
        long.append(long[-1] + np.linalg.norm(path[i % n] - path[i - 1]))
    for i, (p, up) in enumerate(zip(path, normals)):
        ahead = unit(path[(i + 1) % n if close else min(i + 1, n - 1)] - path[i - 1 if close or i else 0])
        side = unit(np.cross(ahead, up))
        for k in (-0.5, 0.0, 0.5):
            points.append(p + side * width * k + up * (thick + (0.0004 if k == 0 else 0)))
    for i in range(n - (0 if close else 1)):
        j = (i + 1) % n
        for k in range(2):
            faces.append((i * 3 + k, j * 3 + k, j * 3 + k + 1, i * 3 + k + 1)[::-1])
            a, b = long[i], long[i + 1]
            flow += [(a, k * width / 2), (b, k * width / 2), (b, (k + 1) * width / 2), (a, (k + 1) * width / 2)][::-1]
    f = Form(paint, points, faces, flow, 40)
    a, b, c = (f.points[i] for i in f.faces[0][:3])
    if np.cross(b - a, c - b) @ normals[0] < 0:
        f.faces = [x[::-1] for x in f.faces]
        f.flow = [t for i in range(0, len(flow), 4) for t in flow[i:i + 4][::-1]]
    f.thick(thick)
    if bevel:
        f.bevel(bevel, 1, 50)
    return f


def band(paint, place, t, width=0.025, lift=0.001, thick=0.0018, turns=(0, 360), steps=40, slant=0.0, wobble=0.0):
    """A strap around a limb at `t`, over `turns` degrees. `slant` moves its end along the limb."""
    close = turns[1] - turns[0] >= 359.9
    count = steps if close else steps + 1
    path, normals = [], []
    for i in range(count):
        g = turns[0] + (turns[1] - turns[0]) * i / steps
        s = t + slant * (i / steps - (0.5 if not close else 0.5 * math.cos(i / steps * TAU))) / place.long
        l = lift + wobble * math.sin(i * 1.7) * 0.5
        p = place(g, s, l)
        path.append(p)
        q = place(g, s, l + 0.01)
        normals.append(q - p)
    return strap(paint, path, normals, width, thick, close=close)


def buckle(at, out, along, width=0.028, paint="polymer", big=1.0):
    """A side release buckle: a socket with waist, a tongue whose prongs click into it, a slider."""
    z, x = unit(out), unit(np.asarray(along, float) - unit(out) * (np.asarray(along, float) @ unit(out)))
    axes = np.stack([x, np.cross(z, x), z])
    w = width * big * 0.5
    k = big
    socket = [(-0.0175 * k, -w), (-0.0060 * k, -w * 1.02), (-0.0030 * k, -w * 0.84), (0.0050 * k, -w * 0.84), (0.0075 * k, -w * 0.96),
              (0.0075 * k, w * 0.96), (0.0050 * k, w * 0.84), (-0.0030 * k, w * 0.84), (-0.0060 * k, w * 1.02), (-0.0175 * k, w)]
    tongue = [(0.0088 * k, -w * 0.94), (0.0190 * k, -w), (0.0190 * k, w), (0.0088 * k, w * 0.94)]
    parts = [extrude(paint, socket, 0.0062 * k, None, (0, 0, 0.0031 * k), 0.0012, 1), extrude(paint, tongue, 0.0052 * k, None, (0, 0, 0.0026 * k), 0.0010, 1)]
    for s in (-1, 1):
        parts.append(block(paint, (0.0095 * k, 0.0030 * k, 0.0036 * k), (0.0010 * k, s * w * 0.95, 0.0030 * k), None, 0))
    parts.append(block(paint, (0.0020 * k, w * 1.5, 0.0072 * k), (0.0150 * k, 0, 0.0030 * k), None, 0))
    return [p.turn(axes, at) for p in parts]


# ------------------------------------------------------------------ cloth that falls

def drape(form, skins, pins, frames=60, gap=0.005, bend=0.6, sew=0.0, heavy=0.35, shrink=0.0):
    """Let a sheet fall over the body with the cloth simulation of Blender, because folds that
    somebody thought up never look like folds. `pins` says for every point how firmly it is held,
    0 to 1. The form gets the new points; points closer than `sew` are sewn together first."""
    G = lambda p: (float(p[0]), float(-p[2]), float(p[1]))
    points = np.asarray(form.points, float)
    if sew:
        keys, first, of = {}, [], []
        for p in points:
            k = tuple(np.round(p / sew).astype(int))
            if k not in keys:
                keys[k] = len(first)
                first.append(p)
            of.append(keys[k])
        held = np.zeros(len(first))
        for i, k in enumerate(of):
            held[k] = max(held[k], pins[i])
        points, pins = np.array(first), held
        faces = [[of[i] for i in f] for f in form.faces]
        # A field beside a seam may have lost a corner.
        n, flow, fresh = 0, [], []
        for f in faces:
            keep = [i for i in range(len(f)) if f[i] != f[i - 1]]
            if len(keep) > 2:
                fresh.append([f[i] for i in keep])
                flow += [form.flow[n + i] for i in keep]
            n += len(f)
        form.points, form.faces, form.flow = points, fresh, flow
    scene = bpy.context.scene
    made = []
    for skin in skins:
        mesh = bpy.data.meshes.new("under")
        mesh.from_pydata([G(p) for p in skin.points], [], [[int(i) for i in t] for t in skin.triangles])
        ob = bpy.data.objects.new("under", mesh)
        scene.collection.objects.link(ob)
        ob.modifiers.new("hard", "COLLISION")
        ob.collision.thickness_outer = gap
        ob.collision.thickness_inner = 0.02
        ob.collision.cloth_friction = 18
        made.append(ob)
    mesh = bpy.data.meshes.new("sheet")
    mesh.from_pydata([G(p) for p in form.points], [], form.faces)
    sheet = bpy.data.objects.new("sheet", mesh)
    scene.collection.objects.link(sheet)
    made.append(sheet)
    group = sheet.vertex_groups.new(name="held")
    for i, w in enumerate(pins):
        if w > 0:
            group.add([i], float(w), "REPLACE")
    m = sheet.modifiers.new("cloth", "CLOTH")
    how = m.settings
    how.quality, how.mass, how.air_damping = 9, heavy, 1.5
    how.tension_stiffness = how.compression_stiffness = 22
    how.shear_stiffness, how.bending_stiffness = 9, bend
    how.tension_damping = how.compression_damping = 9
    how.shrink_min = shrink
    how.vertex_group_mass = "held"
    hits = m.collision_settings
    hits.use_collision, hits.collision_quality, hits.distance_min = True, 4, gap
    hits.use_self_collision, hits.self_distance_min = True, 0.004
    m.point_cache.frame_start, m.point_cache.frame_end = 1, frames
    scene.frame_start, scene.frame_end = 1, frames
    for i in range(1, frames + 1):
        scene.frame_set(i)
    deps = bpy.context.evaluated_depsgraph_get()
    done = sheet.evaluated_get(deps).data
    co = np.empty(len(done.vertices) * 3, np.float32)
    done.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3).astype(float)
    form.points = np.stack([co[:, 0], co[:, 2], -co[:, 1]], 1)
    for ob in made:
        bpy.data.objects.remove(ob)
    scene.frame_set(1)
    return form
