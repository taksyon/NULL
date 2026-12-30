"""Shapes that dress the player: a way to measure the body, straps, a belt and a coat.

pack_player.py uses these. Nothing here knows about files or about Blender's
scene, only about points in game space: metres, Y up, facing +Z, +X on the left.

The hard plates on top are drawn in suit_shapes.py. They lie on a `Wrap`: rays from outside find
the surface of the clothes underneath, that surface is smoothed, and a plate floats a few
millimetres above it. So it follows the body like a moulded shell.
"""

import math

import numpy as np


def unit(v):
    """Scale a vector, or each row of an array, to length one."""
    v = np.asarray(v, float)
    return v / np.maximum(1e-9, np.linalg.norm(v, axis=-1, keepdims=True))


def shade(tint, k):
    """The same colour, brighter or darker."""
    return (*[int(min(230, max(0, c * k))) for c in tint[:3]], tint[3])


class Shape:
    """Loose geometry: points, faces with a colour each, and how it follows bones.

    `weights` is a function from points to (bones, weights), four of each. `wear` says how
    much each point has been rubbed, 0..1.
    """

    def __init__(self, points, faces, tints, weights, crease=38, wear=None):
        self.points = np.asarray(points, float)
        self.faces, self.tints, self.weights, self.crease = faces, tints, weights, crease
        self.wear = np.zeros(len(self.points)) if wear is None else np.asarray(wear, float)


def rigid(bone):
    """Weights for metal: everything follows one bone."""
    def weigh(points):
        n = len(points)
        return np.tile([bone, 0, 0, 0], (n, 1)), np.tile([255, 0, 0, 0], (n, 1))
    return weigh


def finish(shape):
    """Vertices ready for the GPU, with soft normals except across sharp edges.

    Faces that meet at less than `crease` degrees share a normal, which makes them
    look like one curved surface. Returns (points, normals, tints, bones, weights,
    triangles, wear).
    """
    p, faces = shape.points, shape.faces
    normals = []
    for f in faces:
        a, b, c = p[f[0]], p[f[1]], p[f[2]]
        n = np.cross(b - a, c - a)
        if len(f) == 4:
            n = n + np.cross(c - a, p[f[3]] - a)
        normals.append(n)  # Its length is the area, so big faces count for more.
    normals = np.array(normals)
    flat = unit(normals)
    around = {}
    # Points at the same place count as one, however they were made.
    place = [tuple(q) for q in np.round(p, 5)]
    for i, f in enumerate(faces):
        for v in f:
            around.setdefault(place[v], []).append(i)
    limit = math.cos(math.radians(shape.crease))
    lookup, out, tris = {}, [], []
    for i, f in enumerate(faces):
        corner = []
        for v in f:
            near = [j for j in around[place[v]] if flat[i] @ flat[j] > limit]
            n = unit(normals[near].sum(0))
            key = (v, *np.round(n, 2), shape.tints[i])
            if key not in lookup:
                lookup[key] = len(out)
                out.append((v, n, shape.tints[i]))
            corner.append(lookup[key])
        tris.append(corner[:3])
        if len(corner) == 4:
            tris.append([corner[0], corner[2], corner[3]])
    index = [o[0] for o in out]
    bones, weights = shape.weights(p)
    return (p[index], np.array([o[1] for o in out]), [o[2] for o in out],
            bones[index], weights[index], np.array(tris), shape.wear[index])


def grid_faces(rows, cols, start=0, flip=False):
    """Quads joining a rows x cols sheet of points."""
    out = []
    for i in range(rows - 1):
        for j in range(cols - 1):
            a = start + i * cols + j
            q = [a, a + 1, a + cols + 1, a + cols]
            out.append(q[::-1] if flip else q)
    return out


def blur(a, times):
    """Soften a grid of numbers, repeating the values at its border."""
    for _ in range(times):
        b = np.pad(a, 1, mode="edge")
        a = (b[1:-1, 1:-1] * 4 + b[:-2, 1:-1] + b[2:, 1:-1] + b[1:-1, :-2] + b[1:-1, 2:]) / 8
    return a


class Wrap:
    """Coordinates around a limb: an angle and a position along its axis.

    `surface` maps (angle in degrees, position 0..1) to the smoothed surface of the
    body below. Angle 0 points along `ahead`, and grows towards the left of
    somebody looking along the axis with their head towards `ahead`.
    """

    def __init__(self, cast, a, b, ahead, angles, span, smooth=6, reach=0.3):
        self.a, self.b = np.asarray(a, float), np.asarray(b, float)
        self.axis = unit(self.b - self.a)
        self.size = np.linalg.norm(self.b - self.a)
        ahead = np.asarray(ahead, float)
        self.front = unit(ahead - self.axis * (ahead @ self.axis))
        self.side = np.cross(self.axis, self.front)
        self.angles = np.linspace(*angles, 25)
        self.span = np.linspace(*span, 25)
        r = np.full((25, 25), np.nan)
        for i, t in enumerate(self.span):
            for j, angle in enumerate(self.angles):
                r[i, j] = cast(self.center(t), self.out(angle), reach)
        known = np.isfinite(r)
        assert known.mean() > 0.5, "the plate misses the body"
        # Fill the gaps from their neighbours, then hug the highest folds.
        fill = np.where(known, r, np.nanmedian(r))
        for _ in range(60):
            fill = np.where(known, r, blur(fill, 1))
        soft = blur(fill, smooth)
        self.radius = blur(np.maximum(soft, fill - 0.004), 3)

    def center(self, t):
        return self.a + (self.b - self.a) * t

    def out(self, angle):
        a = math.radians(angle)
        return self.front * math.cos(a) + self.side * math.sin(a)

    def under(self, angle, t):
        """Distance from the axis to the body surface."""
        x = np.interp(angle, self.angles, np.arange(25))
        y = np.interp(t, self.span, np.arange(25))
        i, j = min(23, int(y)), min(23, int(x))
        u, v = x - j, y - i
        r = self.radius
        return ((r[i, j] * (1 - u) + r[i, j + 1] * u) * (1 - v)
                + (r[i + 1, j] * (1 - u) + r[i + 1, j + 1] * u) * v)

    def at(self, angle, t, height=0.0):
        """A point `height` metres above the body."""
        return self.center(t) + self.out(angle) * (self.under(angle, t) + height)


def seam(points, normals, width, tint, weights, height=0.0012):
    """A thin raised line along a path, for light seams and piping."""
    p, n = np.asarray(points, float), unit(normals)
    ahead = unit(np.gradient(p, axis=0))
    side = unit(np.cross(n, ahead)) * width / 2
    w = np.linspace(0, 1, len(p))
    # Pointed ends look drawn on. Square ones look like tape.
    taper = np.clip(np.minimum(w, 1 - w) * len(p) * 0.9 + 0.25, 0, 1)[:, None]
    up = n * height
    sheet = np.stack([p - side * taper - up, p - side * taper * 0.7 + up,
                      p + side * taper * 0.7 + up, p + side * taper - up], 1).reshape(-1, 3)
    faces = grid_faces(len(p), 4)
    a, b, c, _ = (sheet[i] for i in faces[1])
    if np.cross(b - a, c - a) @ n[0] < 0:
        faces = [f[::-1] for f in faces]
    return Shape(sheet, faces, [tint] * len(faces), weights, 80)


def ring(cast, y, height, tint, weights, clear=0.006, thick=0.008, z=0.0, count=40, tilt=0.0):
    """A belt around the waist at height y, following the clothes below."""
    turns = np.arange(count) * 2 * math.pi / count
    out = np.stack([np.sin(turns), np.zeros(count), np.cos(turns)], 1)
    level = lambda i, dy: np.array([0, y + dy + tilt * math.cos(turns[i]), z])
    r = np.array([[cast(level(i, d), out[i], 0.26) for i in range(count)]
                  for d in (-height / 2, 0, height / 2)])
    r = np.nanmax(r, 0)
    r = np.where(np.isfinite(r), r, np.nanmedian(r))
    for _ in range(3):
        r = np.maximum(r, (np.roll(r, 1) + r * 2 + np.roll(r, -1)) / 4)
    r = (np.roll(r, 1) + r * 2 + np.roll(r, -1)) / 4 + clear
    h = height / 2
    profile = [(-h, -0.012), (-h, thick * 0.6), (-h + 0.004, thick), (h - 0.004, thick),
               (h, thick * 0.6), (h, -0.012)]
    points = np.array([level(i, dy) + out[i] * (r[i] + dr)
                       for dy, dr in profile for i in range(count)])
    faces, tints = [], []
    for k in range(len(profile) - 1):
        for i in range(count):
            j = (i + 1) % count
            faces.append([k * count + i, k * count + j, (k + 1) * count + j, (k + 1) * count + i])
            tints.append(tint if k in (0, 2, 4) else shade(tint, 1.7))
    place = lambda angle, dy, up=0.0: (
        np.array([math.sin(angle), 0, math.cos(angle)])
        * (np.interp(angle % (2 * math.pi), np.append(turns, 2 * math.pi), np.append(r, r[0]))
           + thick + up) + [0, y + dy + tilt * math.cos(angle), z])
    return Shape(points, faces, tints, weights), place


class Coat:
    """Two panels of cloth hanging from the belt, split at the front and back.

    Each panel hangs on a few chains of bones that src/hero.rs swings like ropes.
    `angles` are the directions of those chains, 0 in front and growing to the
    left. The right panel mirrors the left one.
    """

    LINKS = 3
    TURNS = (44.0, 88.0, 132.0, 176.0)
    LENGTH = 0.60

    def __init__(self, cast, top, first_bone):
        self.top, self.first = top, first_bone
        self.cast = cast
        self.hips = {}
        turns = np.linspace(36, 181, 30)
        for k in (0.0, 0.06, 0.12, 0.2, 0.3):
            row = []
            for turn in turns:
                hit = [cast(np.array([0, top - k, 0.0]), self.away(s * turn), 0.25) for s in (1, -1)]
                row.append(np.nanmax([0.12, *hit]))
            row = np.array(row)
            for _ in range(4):
                row = np.maximum(row, np.convolve(np.pad(row, 1, mode="edge"), [.25, .5, .25], "valid"))
            self.hips[k] = row
        self.turns = turns

    @staticmethod
    def away(turn):
        a = math.radians(turn)
        return np.array([math.sin(a), 0, math.cos(a)])

    def spot(self, side, turn, s, depth=0.0):
        """Point of the hanging cloth, s metres below the belt."""
        ks = sorted(self.hips)
        rows = [np.interp(turn, self.turns, self.hips[k]) for k in ks]
        k = s / self.LENGTH
        hug = np.interp(min(s, ks[-1]), ks, rows) + 0.012
        # It hangs clear of the seat and widens a little towards the hem.
        r = max(hug, rows[0] + 0.012 + 0.10 * s) + 0.03 * k * k
        # Coated cloth is stiff: it breaks into a few flat panels instead of soft folds.
        fold = abs((math.radians(turn) * 2.4 + 0.35) % 2 - 1) * 2 - 1
        r += 0.011 * k ** 0.8 * fold + depth
        p = self.away(side * turn) * [r, 0, r * 0.98]
        return p + [0, self.top - s, 0]

    def joints(self):
        """Bind position of every chain: LINKS + 1 points each."""
        return np.array([[self.spot(side, min(turn, 172), i * self.LENGTH / self.LINKS)
                          for i in range(self.LINKS + 1)]
                         for side in (1, -1) for turn in self.TURNS])

    def weigh(self, side, turn, s):
        """Bones and weights: two neighbouring chains times two neighbouring links."""
        c = np.interp(turn, self.TURNS, np.arange(len(self.TURNS)))
        i = min(len(self.TURNS) - 2, int(c))
        w = c - i
        x = s / self.LENGTH * self.LINKS - 0.5
        j = int(np.clip(math.floor(x), 0, self.LINKS - 2))
        v = float(np.clip(x - j, 0, 1))
        v = v * v * (3 - 2 * v)
        base = 0 if side > 0 else len(self.TURNS)
        pairs = [((base + i + a) * self.LINKS + j + b, (w if a else 1 - w) * (v if b else 1 - v))
                 for a in (0, 1) for b in (0, 1)]
        raw = np.array([p[1] for p in pairs])
        whole = np.floor(raw * 255 + 0.5).astype(int)
        whole[np.argmax(whole)] += 255 - whole.sum()
        return [self.first + p[0] for p in pairs], whole

    def outline(self, side, turn, s):
        """How long the coat is at this angle. The left panel falls to a sharp point beside the
        knee, the right one is cut short, out of the way of the hand that draws."""
        if side > 0:
            k = np.interp(turn, [36, 62, 104, 150, 181], [0.52, 0.74, 1.0, 0.86, 0.76])
        else:
            k = np.interp(turn, [36, 62, 118, 150, 181], [0.36, 0.46, 0.66, 0.76, 0.62])
        return s * k

    def sheet(self, columns=26, rows=16):
        """Points, normals, uv, bones and weights, and triangles of both panels.

        The uv run 0..1 across a panel and 0..1 down it. Each panel has an outside
        and a lining a few millimetres further in.
        """
        out = [[], [], [], [], [], []]
        turns = np.linspace(38, 180, columns)
        downs = np.linspace(0, self.LENGTH, rows)
        for side in (1, -1):
            for layer in (0, 1):
                p = np.array([[self.spot(side, t, self.outline(side, t, s), -0.005 * layer)
                               for t in turns] for s in downs])
                du, dv = np.gradient(p, axis=1), np.gradient(p, axis=0)
                n = unit(np.cross(dv, du) * side) * (-1 if layer else 1)
                start = sum(len(x) for x in out[0])
                out[0].append(p.reshape(-1, 3))
                out[1].append(n.reshape(-1, 3))
                uv = np.array([[(i / (columns - 1), j / (rows - 1)) for i in range(columns)]
                               for j in range(rows)])
                out[2].append(uv.reshape(-1, 2))
                bw = [self.weigh(side, t, self.outline(side, t, s)) for s in downs for t in turns]
                out[3].append(np.array([b for b, _ in bw]))
                out[4].append(np.array([w for _, w in bw]))
                quads = grid_faces(rows, columns, start, flip=(side > 0) == (layer == 0))
                out[5] += [t for q in quads for t in (q[:3], [q[0], q[2], q[3]])]
        return [np.concatenate(x) for x in out[:5]] + [np.array(out[5])]

    def hem(self, tape, edge):
        """Welded tape along the seams of both panels, and a stiff edge all around, which gives
        thin cloth a visible rim."""
        shapes = []
        for side in (1, -1):
            for turn in (38, 180):
                at = [(turn, s) for s in np.linspace(0.0, self.LENGTH, 22)]
                shapes.append(self.trim(side, at, 0.012, edge))
            at = [(t, self.LENGTH) for t in np.linspace(38, 180, 46)]
            shapes.append(self.trim(side, at, 0.014, edge))
            for turn in (74, 118, 150):
                at = [(turn, s) for s in np.linspace(0.02, self.LENGTH * 0.985, 18)]
                shapes.append(self.trim(side, at, 0.009, tape))
        return shapes

    def trim(self, side, at, width, tint, up=0.002):
        """A seam sewn onto a panel along (angle, distance below the belt) points."""
        spot = lambda t, s, d=0.0: self.spot(side, t, self.outline(side, t, s), d)
        points = np.array([spot(t, s, up) for t, s in at])
        normals = np.array([self.away(side * t) for t, _ in at])
        bw = [self.weigh(side, t, self.outline(side, t, s)) for t, s in at for _ in range(4)]
        fixed = np.array([b for b, _ in bw]), np.array([w for _, w in bw])
        return seam(points, normals, width, tint, lambda _: fixed, 0.003)
