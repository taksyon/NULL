"""Hard shells for the player's suit: panels cut to any outline, turned parts, hoses, facets.

suit_mask.py and suit_plates.py draw with these. The main idea is the panel: an outline drawn
flat, like a sewing pattern, that is laid onto a curved surface, gets a thickness and a rounded
edge, and may bulge a little. Whole suits of armour come from such patterns: draw one big
outline, then cut it apart along lines. What is left between the pieces is a real gap, one can
look into it.

Every corner also carries two numbers for src/suit.glsl: how much its surroundings keep light
away from it (`shade_all`), and how much its edge has been rubbed. That is why the shells need
no pictures.
"""

import math

from mathutils import Vector
from mathutils.bvhtree import BVHTree
from mathutils.geometry import delaunay_2d_cdt
import numpy as np

from player_shapes import Shape, grid_faces, rigid, unit

# What a part is made of: the fourth number of its colour, read by src/suit.glsl. 0 is the
# under-suit, which has pictures. From 128 on it is a weapon (src/armor.rs).
FABRIC = 10  # Coated cloth of hood and coat, matt and water-tight.
SHELL = 20   # Ceramic paint on hard plates. Bare metal shows where the edges are rubbed.
WEAVE = 30   # Carbon cloth under clear lacquer.
METAL = 40   # Bare gunmetal: rings, screws, hinges.
HOSE = 50    # Black rubber with ribs across. The rubbed edge counts metres along it instead.
GLASS = 60   # Dark glass.
LENS = 70    # The front of an optic.
LIGHT = 80   # Shines by itself.


def rgb(c, code):
    """0xrrggbb and a material as four bytes."""
    return (c >> 16 & 255, c >> 8 & 255, c & 255, code)


def darker(tint, k):
    return (*[int(min(235, max(0, c * k))) for c in tint[:3]], tint[3])


# ------------------------------------------------------------------ outlines


def clean(outline):
    """Drop points that lie on top of each other."""
    out = []
    for p in outline:
        if not out or math.dist(p, out[-1]) > 1e-6:
            out.append((float(p[0]), float(p[1])))
    if len(out) > 1 and math.dist(out[0], out[-1]) < 1e-6:
        out.pop()
    return out


def cut(outline, a, b, gap=0.0):
    """Cut an outline along the endless line through a and b. Returns what lies on its left
    and what lies on its right, with `gap` metres between them.

    `outline`, a and b are in flat metres.
    """
    a, b = np.asarray(a, float), np.asarray(b, float)
    way = unit(b - a)
    left = np.array([-way[1], way[0]])

    def keep(side):
        out = []
        n = len(outline)
        for i in range(n):
            p, q = np.asarray(outline[i], float), np.asarray(outline[(i + 1) % n], float)
            u, v = (p - a) @ left * side - gap / 2, (q - a) @ left * side - gap / 2
            if u >= 0:
                out.append(tuple(p))
            if (u < 0) != (v < 0):
                out.append(tuple(p + (q - p) * (u / (u - v))))
        return clean(out)

    return keep(1), keep(-1)


def turning(p):
    """Twice the area, above zero if the outline runs counterclockwise."""
    q = np.roll(p, -1, 0)
    return float((p[:, 0] * q[:, 1] - q[:, 0] * p[:, 1]).sum())


def soften(p, radius):
    """Replace every corner by a short arc."""
    if radius <= 0:
        return p
    out, n = [], len(p)
    for i in range(n):
        a, b, c = p[i - 1], p[i], p[(i + 1) % n]
        u, v = a - b, c - b
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        bend = math.degrees(math.acos(np.clip(-(u @ v) / max(1e-12, lu * lv), -1, 1)))
        r = min(radius, lu * 0.42, lv * 0.42)
        if bend < 14 or r < 2e-4:
            out.append(b)
            continue
        s, e = b + u / lu * r, b + v / lv * r
        for t in ((0, 0.5, 1) if bend > 40 else (0, 1)):
            out.append((1 - t) ** 2 * s + 2 * t * (1 - t) * b + t * t * e)
    return np.array(out)


def dense(p, step):
    """Points along the outline no further apart than `step`."""
    out = []
    for a, b in zip(p, np.roll(p, -1, 0)):
        n = max(1, math.ceil(np.linalg.norm(b - a) / step))
        out += [a + (b - a) * k / n for k in range(n)]
    return np.array(out)


def inset(p, d):
    """The outline moved inwards by d. It has to run counterclockwise."""
    before, after = unit(p - np.roll(p, 1, 0)), unit(np.roll(p, -1, 0) - p)
    n0, n1 = np.stack([-before[:, 1], before[:, 0]], 1), np.stack([-after[:, 1], after[:, 0]], 1)
    middle = unit(n0 + n1)
    k = 1 / np.maximum(0.45, (middle * n0).sum(1))
    return p + middle * (d * k)[:, None]


def away_from(p, outline):
    """Distance of some points from an outline."""
    a, b = outline, np.roll(outline, -1, 0)
    d = b - a
    t = np.clip(((p[:, None] - a) * d).sum(-1) / np.maximum(1e-12, (d * d).sum(-1)), 0, 1)
    return np.linalg.norm(p[:, None] - a - d * t[..., None], axis=-1).min(1)


def fill(ring, step, creases=()):
    """Triangles that fill an outline, with extra points inside so that they can bend."""
    points, edges = [Vector(q) for q in ring], []
    if step:
        lo, hi = ring.min(0), ring.max(0)
        xs = np.arange(lo[0] + step * 0.5, hi[0], step)
        ys = np.arange(lo[1] + step * 0.5, hi[1], step * 0.87)
        grid = np.array([(x + (step / 2 if j % 2 else 0), y) for j, y in enumerate(ys) for x in xs]).reshape(-1, 2)
        if len(grid):
            far = away_from(grid, ring) > step * 0.55
            for line in creases:
                a, b = (np.asarray(v, float) for v in line)
                t = np.clip((grid - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1)
                far &= np.linalg.norm(grid - a - t[:, None] * (b - a), axis=1) > step * 0.5
            points += [Vector(q) for q in grid[far]]
    for line in creases:
        a, b = (np.asarray(v, float) for v in line)
        n = max(1, round(np.linalg.norm(b - a) / (step or 1)))
        start = len(points)
        points += [Vector(a + (b - a) * k / n) for k in range(n + 1)]
        edges += [(start + k, start + k + 1) for k in range(n)]
    n = len(ring)
    edges += [(i, (i + 1) % n) for i in range(n)]
    verts, _, faces, origin, _, _ = delaunay_2d_cdt(points, edges, [list(range(n))], 1, 1e-7)
    # Points of the ring come first and in their order, whatever the library made of them.
    known = {}
    for i, o in enumerate(origin):
        for k in o:
            known.setdefault(k, i)
    order = [known[i] for i in range(n)]
    rest = [i for i in range(len(verts)) if i not in set(order)]
    place = {v: k for k, v in enumerate(order)}
    place.update({v: n + k for k, v in enumerate(rest)})
    flat = np.array([ring[i] for i in range(n)] + [tuple(verts[i]) for i in rest]).reshape(-1, 2)
    out = []
    for f in faces:
        f = [place[i] for i in f]
        a, b, c = flat[f[0]], flat[f[1]], flat[f[2]]
        if (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) < 0:
            f = f[::-1]
        if len(set(f)) == 3:
            out.append(f)
    return flat, out


# ------------------------------------------------------------------ surfaces


class Surface:
    """Something a panel can be laid on.

    `place(u, v, up)` is a point in space for two coordinates of the surface's own (often an
    angle in degrees and a height) and a distance above it. `scale` says how many metres one
    step of each coordinate is, so that patterns can be drawn without stretching.
    """

    def __init__(self, place, scale):
        self.place, self.scale = place, np.asarray(scale, float)

    def flat(self, points):
        """The surface's own coordinates in metres."""
        return np.asarray(points, float).reshape(-1, 2) * self.scale

    def at(self, p, up=0.0):
        """A point in space for flat metres."""
        return self.place(p[0] / self.scale[0], p[1] / self.scale[1], up)

    def out(self, p):
        """The way up from the surface."""
        e = 0.0015
        du = self.at((p[0] + e, p[1])) - self.at((p[0] - e, p[1]))
        dv = self.at((p[0], p[1] + e)) - self.at((p[0], p[1] - e))
        n = unit(np.cross(du, dv))
        up = self.at(p, 0.01) - self.at(p)
        return n if n @ up > 0 else -n


def on(wrap):
    """A player_shapes.Wrap as a surface: degrees around the limb, and 0..1 along it."""
    around = math.radians(1) * float(np.mean(wrap.radius))
    return Surface(wrap.at, (around, wrap.size))


class Facets:
    """A body cut from planes, with soft edges between them: how hood and mask get their
    clear, folded shape. `planes` are pairs of a direction and the distance from the middle.
    """

    def __init__(self, planes, sharp=14):
        self.n = unit([p[0] for p in planes])
        self.d = np.array([p[1] for p in planes], float)
        self.sharp = sharp

    def reach(self, way, start=(0, 0, 0)):
        """How far it is from `start` to the surface in the direction `way`."""
        left = self.d - self.n @ np.asarray(start, float)
        k = np.maximum(self.n @ np.asarray(way, float), 0) / np.maximum(left, 1e-4)
        top = k.max()
        return 1 / (top * ((k / top) ** self.sharp).sum() ** (1 / self.sharp))


# -------------------------------------------------------------------- shapes


def panel(surface, outline, tint, weights, lift=0.003, thick=0.005, bevel=0.0014, crown=0.0,
          step=0.011, corner=0.003, creases=(), relief=None, flat=False, deep=None):
    """A hard shell with the given outline.

    outline  points in the surface's own coordinates, or in flat metres if `flat`
    lift     how far its lower side floats above the surface
    crown    how much higher the middle is than the edge
    creases  lines that stay sharp, in the same coordinates as the outline
    relief   function from flat metres to extra height
    deep     how far down the wall goes. By default to the surface below
    """
    p = np.asarray(outline, float) if flat else surface.flat(outline)
    lines = [np.asarray(c, float) if flat else surface.flat(c) for c in creases]
    p = np.array(clean(p))
    if turning(p) < 0:
        p = p[::-1]
    p = dense(soften(p, corner), step or 1.0)
    top = lift + thick
    inner = inset(p, bevel)
    points, faces = fill(inner, step, lines)
    n = len(p)
    far = away_from(points, inner)
    wide = max(1e-6, far.max())
    if crown and n > 3 and wide < 0.004:
        crown *= wide / 0.004
    high = top + crown * (1 - (1 - np.clip(far / max(wide, 0.012), 0, 1)) ** 2)
    if relief:
        high = high + np.array([relief(q) for q in points])
    rim = np.arange(n)
    rows = [surface.at(q, h) for q, h in zip(points, high)]
    wear = [0.30] * n + [0.0] * (len(points) - n)
    for line in lines:
        near = np.linalg.norm(points - line[0] - np.clip((points - line[0]) @ (line[1] - line[0]) / max(
            1e-12, (line[1] - line[0]) @ (line[1] - line[0])), 0, 1)[:, None] * (line[1] - line[0]), axis=1) < 1e-4
        wear = [max(w, 0.55 * k) for w, k in zip(wear, near)]
    tints = [tint] * len(faces)
    faces = [list(f) for f in faces]
    # The rounded edge, then a wall down into whatever lies below.
    middle = inset(p, bevel * 0.29)
    low = -0.004 if deep is None else top - deep
    last = rim
    for ring, h, w in ((middle, high[rim] - bevel * 0.29, 1.0), (p, high[rim] - bevel, 0.75), (p, np.full(n, low), 0.0)):
        start = len(rows)
        rows += [surface.at(q, z) for q, z in zip(ring, h)]
        wear += [w] * n
        for i in range(n):
            j = (i + 1) % n
            faces.append([start + i, start + j, last[j], last[i]])
            tints.append(tint if w else darker(tint, 0.6))
        last = np.arange(start, start + n)
    # Some surfaces are drawn the other way round. Shells always face outwards.
    a, b, c = (rows[i] for i in faces[0][:3])
    q = points[faces[0][0]]
    if np.cross(b - a, c - a) @ (surface.at(q, 0.02) - surface.at(q)) < 0:
        faces = [f[::-1] for f in faces]
    return Shape(rows, faces, tints, weights, 52, wear)


def strip(surface, path, width, tint, weights, up=0.001, height=0.0008, flat=False, step=0.008, taper=False):
    """A thin raised line along a path on a surface: light, piping, tape."""
    p = np.asarray(path, float) if flat else surface.flat(path)
    line = [p[0]]
    for a, b in zip(p, p[1:]):
        n = max(1, math.ceil(np.linalg.norm(b - a) / step))
        line += [a + (b - a) * (k + 1) / n for k in range(n)]
    line = np.array(line)
    ahead = unit(np.gradient(line, axis=0))
    side = np.stack([-ahead[:, 1], ahead[:, 0]], 1) * width / 2
    k = np.ones(len(line))
    if taper:
        k = np.clip(np.minimum(np.linspace(0, 1, len(line)), np.linspace(1, 0, len(line))) * len(line) * 0.7 + 0.2, 0, 1)
    rows = []
    for q, s, w in zip(line, side, k):
        rows += [surface.at(q - s * w, up - height), surface.at(q - s * w * 0.72, up + height),
                 surface.at(q + s * w * 0.72, up + height), surface.at(q + s * w, up - height)]
    faces = grid_faces(len(line), 4)
    # Close both ends.
    m = len(rows)
    faces += [[0, 1, 2, 3][::-1], [m - 4, m - 3, m - 2, m - 1]]
    a, b, c = (np.asarray(rows[i]) for i in faces[1][:3])
    if np.cross(b - a, c - a) @ (surface.at(line[0], 0.02) - surface.at(line[0])) < 0:
        faces = [f[::-1] for f in faces]
    return Shape(rows, faces, [tint] * len(faces), weights, 70, [0, 1, 1, 0] * len(line))


def turned(center, axis, profile, tints, weights, sides=24, notch=None, crease=34):
    """A part from a lathe. `profile` is a list of (radius, height along the axis), from the
    outside bottom to the middle of the top. `tints` has one colour for each step of it.
    `notch(turn, k)` may change the radius of step k, for teeth and grips."""
    axis = unit(axis)
    u = unit(np.cross(axis, [0, 1.0, 0.01]))
    v = np.cross(axis, u)
    rows, wear = [], []
    for k, (r, z) in enumerate(profile):
        for i in range(sides):
            a = 2 * math.pi * i / sides
            f = notch(i / sides, k) if notch else 1.0
            rows.append(center + axis * z + (u * math.cos(a) + v * math.sin(a)) * r * f)
            wear.append(0.0)
    faces, colors = [], []
    for k in range(len(profile) - 1):
        for i in range(sides):
            j = (i + 1) % sides
            f = [k * sides + i, k * sides + j, (k + 1) * sides + j, (k + 1) * sides + i]
            if profile[k + 1][0] < 1e-6:
                f = f[:3]
            elif profile[k][0] < 1e-6:
                f = [f[0], f[2], f[3]]
            faces.append(f)
            colors.append(tints[min(k, len(tints) - 1)])
    # An outer corner of the profile is where hands and doors rub.
    for k in range(1, len(profile) - 1):
        a, b, c = (np.array(profile[k + d]) for d in (-1, 0, 1))
        if (b - a)[0] * (c - b)[1] - (b - a)[1] * (c - b)[0] > 1e-9:
            for i in range(sides):
                wear[k * sides + i] = 0.8
    return Shape(rows, faces, colors, weights, crease, wear)


def screw(surface, at, size, tint, weights, up, flat=False):
    """A round fastener sunk into a plate, with a dark socket."""
    p = np.asarray(at, float) if flat else surface.flat([at])[0]
    c, n = surface.at(p, up), surface.out(p)
    dark = rgb(0x050608, METAL)
    return turned(c, n, [(size, -0.0006), (size * 0.85, 0.0008), (size * 0.45, 0.0008), (0, -0.0006)], [tint, tint, dark], weights, 8)


def hose(path, radius, tint, weights, sides=10, step=0.010):
    """A round cable through some points, smoothly bent. `radius` may be a list, one per point."""
    p = np.asarray(path, float)
    radius = np.broadcast_to(np.asarray(radius, float), len(p))
    # Catmull-Rom through the points.
    q = np.concatenate([[2 * p[0] - p[1]], p, [2 * p[-1] - p[-2]]])
    line, size = [], []
    for i in range(len(p) - 1):
        a, b, c, d = q[i:i + 4]
        n = max(2, math.ceil(np.linalg.norm(c - b) / step))
        for t in np.arange(n + (i == len(p) - 2)) / n:
            line.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
            size.append(radius[i] + (radius[i + 1] - radius[i]) * t)
    line = np.array(line)
    ahead = unit(np.gradient(line, axis=0))
    u = unit(np.cross(ahead[0], [0.3, 0.9, 0.2]))
    rows, wear, far = [], [], 0.0
    for i, (c, a, r) in enumerate(zip(line, ahead, size)):
        u = unit(u - a * (u @ a))
        v = np.cross(a, u)
        far += np.linalg.norm(c - line[i - 1]) if i else 0
        for k in range(sides):
            t = 2 * math.pi * k / sides
            rows.append(c + (u * math.cos(t) + v * math.sin(t)) * r)
            wear.append(far)
    faces = []
    for i in range(len(line) - 1):
        for k in range(sides):
            j = (k + 1) % sides
            faces.append([i * sides + k, i * sides + j, (i + 1) * sides + j, (i + 1) * sides + k])
    return Shape(rows, faces, [tint] * len(faces), weights, 80, wear)


def sheet(place, us, vs, tint, weights, crease=60, wear=None, flip=False):
    """A net of points over two lists of numbers. `tint` may be a function of row and column."""
    rows = [place(u, v) for v in vs for u in us]
    faces = grid_faces(len(vs), len(us), flip=flip)
    n = len(us) - 1
    tints = [tint(i // n, i % n) if callable(tint) else tint for i in range(len(faces))]
    return Shape(rows, faces, tints, weights, crease, wear)


def shade_all(points, normals, tris, rays=40, reach=0.09, stop=()):
    """How much of the light from all sides arrives at each corner, 0..1, when only the suit
    itself is in the way."""
    tree = BVHTree.FromPolygons([Vector(p) for p in points], [list(t) for t in tris])
    rng = np.random.default_rng(5)
    # Directions spread evenly over a half sphere, denser towards the pole.
    k = (np.arange(rays) + 0.5) / rays
    turn = np.arange(rays) * 2.39996
    r = np.sqrt(k)
    fan = np.stack([r * np.cos(turn), r * np.sin(turn), np.sqrt(1 - k)], 1)
    known, out = {}, np.ones(len(points))
    for i, (p, n) in enumerate(zip(points, normals)):
        key = (*np.round(p, 4), *np.round(n, 1))
        if key not in known:
            u = unit(np.cross(n, rng.normal(size=3)))
            ways = fan @ np.stack([u, np.cross(n, u), n])
            start = Vector(p + n * 0.0012)
            light = 0.0
            for w in ways:
                hit = tree.ray_cast(start, Vector(w), reach)[3]
                light += 1.0 if hit is None else (hit / reach) ** 0.7
            known[key] = light / rays
        out[i] = known[key]
    return out
