"""What the guards wear and carry over their uniforms, part by part, for every rank.

The uniforms are photographed (pack_guards.py). This file adds what 2189 brought: respirators
with one big lens, layered plates with straps and buckles, packs with cables, status lights
in a housing, and the weapons. Shapes come from guard_forms.py, surfaces from guard_paint.py.

Everything is made for the wearer's left where both sides are alike, and mirrored. Measures
are metres in the bind pose: standing upright, arms spread by 45 degrees, looking along +Z.
"""

import math

import numpy as np

from guard_forms import (TAU, Form, Skin, X, Y, Z, band, block, buckle, coil, curve, drape, extrude, frame, grid, lathe,
                         loft, plate, rod, rounded, screw, smooth, strap, tube, unit, v3)

PELVIS, SPINE, SPINE1, CHEST, NECK, HEAD = range(6)
CLAVICLE, UPPER, FORE, HAND = 6, 7, 8, 9
THIGH, CALF, FOOT = 26, 27, 28
GUN = 34


def side(paint, outline, depth, at=(0, 0, 0), bevel=0.0015, steps=1, sharp=35):
    """A flat part seen from its side: the outline lists (ahead, up)."""
    area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1]))
    return extrude(paint, outline if area > 0 else outline[::-1], depth, np.stack([Z, Y, -X]), at, bevel, steps, sharp)


def row(form, step, count):
    """The same thing again and again, `step` apart, as one form."""
    first = form.copy()
    for i in range(1, count):
        form.join(first.copy().move(np.asarray(step, float) * i))
    return form


def mirror(form, on_x=0.0):
    """The same form on the other side."""
    out = form.copy()
    out.points = out.points * [-1, 1, 1] + [2 * on_x, 0, 0]
    flow, at = [], 0
    for i, f in enumerate(out.faces):
        out.faces[i] = f[::-1]
        if out.flow is not None:
            flow += list(out.flow[at:at + len(f)])[::-1]
        at += len(f)
    if out.flow is not None:
        out.flow = flow
    return out


class Body:
    """A photographed officer to be dressed: its surfaces, and a list that collects the parts."""

    def __init__(self, officer, keep):
        self.officer = officer
        self.keep = keep
        self.bones = officer.skeleton.pos
        chosen = [(k, p, c) for k, p, _, c in officer.triangles if keep(k, p)]
        self.cloth = Skin(officer.at, [c for k, p, c in chosen if k == "body" and p == 0])
        self.all = Skin(officer.at, [c for k, p, c in chosen if k in ("body", "head", "helmet", "equipment")])
        self.head = Skin(officer.at, [c for k, p, c in chosen if k == "head" and p == 0])
        self.shell = Skin(officer.at, [c for k, p, c in chosen if k == "helmet"])
        self.parts = []
        self.under = []     # what lies under falling cloth, besides body and head

    def lay(self, *forms):
        """Cloth that is hung over the body later shall lie on these forms too."""
        for f in forms:
            self.under.append(Skin(f.points, [(q[0], q[i], q[i + 1]) for q in f.faces for i in range(1, len(q) - 1)]))

    def carry(self, bone, at):
        """Which bones carry a point, and how much each of them: 4 numbers and 4 weights that
        make 255. See `on` and `between`."""
        if bone == "skin":
            _, _, i = self.cloth.nearest(at)
            corners = self.cloth.triangles[i]
            a, b, c = self.officer.at[list(corners)]
            m = np.linalg.lstsq(np.stack([a, b, c], 1), at, rcond=None)[0]
            m = np.clip(m, 0, 1) / max(1e-6, np.clip(m, 0, 1).sum())
            share = {}
            for k, v in zip(m, corners):
                for j, w in zip(self.officer.joints[v], self.officer.weights[v]):
                    share[int(j)] = share.get(int(j), 0) + k * float(w)
        elif isinstance(bone, tuple) and bone[0] == "over":
            # Cloth that lies on the body below and hangs from a bone above.
            _, low, high, upper = bone
            t = smooth((at[1] - low) / (high - low))
            share = {upper: t}
            for j, w in zip(*self.carry("skin", at)):
                share[j] = share.get(j, 0) + (1 - t) * w / 255
        elif isinstance(bone, tuple):
            _, a, b, start, end = bone
            start, end = np.array(start), np.array(end)
            t = smooth((at - start) @ (end - start) / max(1e-9, (end - start) @ (end - start)))
            share = {a: 1 - t, b: t}
        elif isinstance(bone, list):
            share = dict(bone)
        else:
            share = {bone: 1.0}
        top = sorted(share.items(), key=lambda k: -k[1])[:4]
        top += [(0, 0.0)] * (4 - len(top))
        w = np.array([k[1] for k in top], float)
        w = np.floor(w / w.sum() * 255)
        w[0] += 255 - w.sum()
        return [k[0] for k in top], [int(k) for k in w]

    def add(self, *forms):
        """Take in forms, also lists of them. Returns the first."""
        for f in forms:
            if isinstance(f, (list, tuple)):
                self.add(*f)
            else:
                self.parts.append(f)
        return forms[0]


def on(bone, *forms, twin=False, dense=None):
    """Say of several forms what carries them."""
    for f in forms:
        if isinstance(f, (list, tuple)):
            on(bone, *f, twin=twin, dense=dense)
        else:
            f.on(bone, dense, twin or None)
    return list(forms)


def between(a, b, start, end):
    """For cables from one bone to another: carried by a up to `start` and by b from `end` on."""
    return ("between", a, b, tuple(start), tuple(end))


# ------------------------------------------------------------------ lamps

def lamp(at, out, color, r=0.009, housing=True, up=(0, 1, 0), long=0.006):
    """A status light as it is built into things: bezel, rubber ring, and a dome that glows."""
    axes = np.stack([unit(np.cross(out, up)), unit(out), unit(np.cross(unit(np.cross(out, up)), out))])
    dome = lathe("lamp", [(r, 0.0), (r * 0.97, long * 0.45), (r * 0.80, long * 0.78), (r * 0.45, long * 0.96), (0.00001, long)],
                 16, axes, at, 80, (False, False))
    dome.kind, dome.tint = "lamp", color
    parts = [dome]
    if housing:
        parts.append(lathe("steel", [(r * 1.55, -0.004), (r * 1.55, long * 0.35), (r * 1.38, long * 0.55), (r * 1.08, long * 0.55), (r * 1.02, -0.001)],
                           20, axes, at, 35, (False, False)))
    return parts


def lampbar(at, out, along, color, size=(0.030, 0.006), housing="polymer"):
    """A small bar of light behind a ribbed cover, in a frame."""
    z, x = unit(out), unit(along)
    axes = np.stack([x, np.cross(z, x), z])
    w, h = size
    glow = block("lamp", (w, h, 0.004), (0, 0, 0.0025), None, 0.0014, 2).without(lambda p: p[2] < 0.001).turn(axes, at)
    glow.kind, glow.tint = "lamp", color
    frame_ = extrude(housing, rounded(w + 0.009, h + 0.009, 0.003, 2), 0.005, axes, np.asarray(at) + z * 0.0005, 0.001, 1)
    return [glow, frame_]


def shoulder_light(b, x=0.142, y=1.432, paint=0x232522):
    """A flashlight with its head at a right angle, clipped to whatever covers the left shoulder.
    The rules let it shine from there (torch.rs), and the game looks for the glass in the mesh."""
    solid = [b.all] + [Skin(f.points, [(q[0], q[i], q[i + 1]) for q in f.faces for i in range(1, len(q) - 1)])
                       for f in b.parts if f.bone != GUN and f.bone not in (HEAD, NECK)]
    def front(x, y):
        far = [d for d in (k.hit(v3(x, y, 0.6), -Z, 0.7) for k in solid) if d is not None]
        return 0.6 - min(far) if far else None
    low, high = front(x, y - 0.050), front(x, y + 0.004)
    lean = v3(0, 0.054, (high if high is not None else low - 0.02) - low)
    up = unit(lean * [1, 1, 0.75])
    out = unit(np.cross(X, up))
    # The barrel of the lamp stands a finger's breadth off the strap, on its clip.
    foot = v3(x, y - 0.050, max(low, (high or 0) - 0.010) + 0.0185)
    axes = np.stack([X, up, out])
    skin_ = ("coated", {"color": paint, "wear": 0.8, "dirt": 0.5, "under": "dark"})
    long = 0.074
    r = 0.0118
    tube_ = lathe(skin_, [(r * 0.80, -0.0030), (r * 1.06, 0.0000), (r * 1.06, 0.0100), (r, 0.0115), (r, long * 0.62), (r * 1.10, long * 0.66), (r * 1.10, long)],
                  18, np.stack([X, up, np.cross(X, up)]), foot, 35, (True, True))
    # Rings to screw the battery out, and a ribbed grip.
    ribs = [lathe("rubber", [(r * 1.00, 0), (r * 1.09, 0.0008), (r * 1.09, 0.0026), (r * 1.00, 0.0034)], 18, np.stack([X, up, np.cross(X, up)]), foot + up * (0.0165 + 0.0052 * k), 35, (False, False)) for k in range(5)]
    top = foot + up * (long * 0.96)
    way = np.stack([X, Z, np.cross(X, Z)])
    R = 0.0165
    head = lathe(skin_, [(R * 0.62, -0.0165), (R * 0.90, -0.0140), (R * 0.94, 0.0060), (R * 1.06, 0.0100), (R * 1.10, 0.0120), (R * 1.10, 0.0225), (R * 1.00, 0.0245), (R * 0.88, 0.0245), (R * 0.84, 0.0200)],
                 24, way, top, 35, (True, False))
    notch = [block("rubber", (0.0022, 0.0040, 0.0100), top + v3(math.cos(q) * R * 1.08, math.sin(q) * R * 1.08, 0.0172), np.stack([v3(-math.sin(q), math.cos(q), 0), v3(math.cos(q), math.sin(q), 0), Z]), 0.0008, 1) for q in (i / 9 * TAU for i in range(9))]
    glass = lathe("glass", [(R * 0.86, 0.0212), (R * 0.45, 0.0228), (0.00001, 0.0232)], 20, way, top, 70, (False, False))
    glass.kind, glass.tint = "torch", 0xe6e2d4
    button = lathe("rubber", [(0.0062, 0.0), (0.0060, 0.0024), (0.0036, 0.0036), (0.00001, 0.0038)], 14, np.stack([X, up, np.cross(X, up)]), top + up * 0.0148 - Z * 0.004, 45, (False, False))
    # A steel clip holds it, and a cord makes sure of it.
    clip = [block("steel", (0.0115, 0.0520, 0.0014), foot + up * 0.034 - out * (r + 0.0052), axes, 0.0004, 1),
            block("steel", (0.0115, 0.0016, 0.0090), foot + up * 0.0585 - out * (r + 0.0010), axes, 0.0004, 1)]
    cord = tube("webbing", curve([foot - up * 0.002, foot - up * 0.014 + X * 0.008 - out * 0.004, foot - up * 0.018 + X * 0.022 - out * 0.012, foot + up * 0.002 + X * 0.030 - out * 0.018], 6), 0.0013, 5)
    # It does not bend, so all of it moves like the cloth at its foot.
    share = [(j, w / 255) for j, w in zip(*b.carry("skin", foot - out * 0.02)) if w]
    b.add(on(share, tube_, ribs, head, notch, glass, button, clip, cord))


# ------------------------------------------------------------------ the head

def respirator(b, tint=0x15161a, canister=1, brow=1.647, wide=0.0845):
    """A mask over the whole face with one big lens. `canister`: 1 on the left cheek, 2 on both.
    Without a helmet scan it would end at the ears: straps run on to the back of the head."""
    z0 = 0.018

    def around(a, y, lift=0.0):
        """Point of the mask at `a` degrees from the front, at height y."""
        g = math.radians(a)
        s, c = math.sin(g), math.cos(g)
        chin = smooth((1.548 - y) / 0.075)
        deep = 0.121 - 0.016 * chin - 0.030 * chin ** 3 + 0.004 * smooth((y - 1.60) / 0.03) - 0.008 * smooth((y - 1.63) / 0.03)
        broad = wide - 0.006 * chin - 0.012 * chin ** 3
        k = (abs(s) ** 2.35 + abs(c) ** 2.35) ** (-1 / 2.35)
        return v3(s * k * (broad + lift), y, z0 + c * k * (deep + lift))

    top = lambda a: brow - 0.009 * (abs(a) / 80) ** 2
    low = lambda a: 1.583 + 0.020 * math.exp(-(a / 13) ** 2) + 0.013 * (abs(a) / 80) ** 3
    far = 80

    def lens(u, v):
        a = u * far * (1 - 0.05 * abs(v) ** 6)
        y = low(a) + (top(a) - low(a)) * (v + 1) / 2
        return around(a, y, 0.0035 + 0.0055 * (1 - abs(v) ** 2.2) * (1 - 0.5 * abs(u) ** 4))
    glass = grid("glass", lens, 28, 8, size=(0.2, 0.066), sharp=80)
    glass.kind = "glass"
    b.add(on(HEAD, glass, dense=1.2))

    # The frame that clamps the lens: along the upper edge, round the corner, and back below.
    path = []
    for i in range(29):
        a = -far + 2 * far * i / 28
        path.append(around(a, top(a) + 0.001, 0.003))
    for v in (0.75, 0.5, 0.25):
        path.append(around(far + 2.5, low(far) + (top(far) - low(far)) * v, 0.003))
    for i in range(29):
        a = far - 2 * far * i / 28
        path.append(around(a, low(a) - 0.001, 0.003))
    for v in (0.25, 0.5, 0.75):
        path.append(around(-far - 2.5, low(far) + (top(far) - low(far)) * v, 0.003))
    b.add(on(HEAD, tube("polymer", path, 0.0052, 8, True), dense=1.3))
    b.add(on(HEAD, tube("rubber", [p - unit(p * [1, 0, 1]) * 0.004 for p in path], 0.0072, 7, True)))

    # The face piece: soft black rubber from the lens to under the chin, with a folded rim.
    def face(u, v):
        a = u * (104 - 10 * v)
        y = 1.474 + (1.600 - 1.474) * (v + 1) / 2 + 0.016 * abs(u) ** 3 * (1 - v) / 2
        fold = 0.0022 * math.exp(-((v + 0.55) / 0.10) ** 2) + 0.0018 * math.exp(-((v + 0.20) / 0.08) ** 2)
        p = around(a, y, -0.001 + fold - 0.012 * smooth((-v - 0.75) / 0.25))
        close = smooth((abs(u) - 0.70) / 0.30)
        if close > 0:
            q, _, _ = b.head.nearest(p)
            p = p + (q + unit(q - v3(0, q[1], z0)) * 0.0025 - p) * close
        return p
    b.add(on(HEAD, grid(("rubber", {"color": tint}), face, 34, 18, size=(0.26, 0.12), sharp=60).thick(0.003)))
    rim = [face(-1 + 2 * i / 30, -1) for i in range(31)]
    b.add(on(HEAD, tube("rubber", rim, 0.0045, 6)))

    # The voice unit over the mouth, between two ribs of the face piece.
    way = unit((0, -0.20, 1))
    axes = np.stack([X, unit(np.cross(way, X)), way])
    turned = np.stack([X, way, np.cross(X, way)])
    mouth = around(0, 1.5455, 0.0) + v3(0, 0, 0.008)
    cup = loft("polymer", [[mouth + X * (w * math.cos(t) * k) + axes[1] * (h * math.sin(t) * k) + way * d
                            for t in (i / 24 * TAU for i in range(24))]
                           for w, h, d, k in ((0.043, 0.038, -0.024, 1.05), (0.040, 0.034, -0.008, 1.05), (0.039, 0.033, 0.004, 1), (0.034, 0.029, 0.013, 1), (0.029, 0.026, 0.016, 1))],
               (False, False), 30)
    b.add(on(HEAD, cup, dense=1.2))
    grille = lathe("polymer", [(0.0275, 0.012), (0.0275, 0.0185), (0.0262, 0.0200), (0.0225, 0.0200), (0.0215, 0.0150), (0.0185, 0.0150), (0.0175, 0.0205),
                               (0.0140, 0.0205), (0.0130, 0.0155), (0.0100, 0.0155), (0.0090, 0.0210), (0.0050, 0.0215), (0.00001, 0.0216)],
                   28, turned, mouth, 30, (False, False))
    b.add(on(HEAD, grille, dense=1.4))
    for i in range(3):
        g = math.radians(30 + 120 * i)
        b.add(on(HEAD, block("polymer", (0.050, 0.0034, 0.0045), (0, 0, 0.0190), None, 0.0008, 1)
                 .turn(np.stack([X, axes[1], way]) if i == 0 else np.stack([X * math.cos(g) + axes[1] * math.sin(g), axes[1] * math.cos(g) - X * math.sin(g), way]), mouth)))
    # The outlet valve under it: a cover with three slits, pointing down.
    drop, down = around(0, 1.503, 0.007), unit((0, -0.62, 0.78))
    axis = frame(down)
    valve = extrude("polymer", [(-0.019, 0.010), (-0.014, -0.012), (0.014, -0.012), (0.019, 0.010), (0.012, 0.015), (-0.012, 0.015)], 0.012, axis, drop, 0.0028, 1)
    valve.cut(row(block("polymer", (0.020, 0.0018, 0.01), drop + down * 0.007 - axis[1] * 0.006, axis, 0), axis[1] * 0.0055, 3))
    b.add(on(HEAD, valve))

    for s in ((1,) if canister == 1 else (1, -1)):
        out = unit((0.80 * s, -0.36, 0.52))
        at = around(47 * s, 1.541, -0.006)
        side_ = unit(np.cross(out, Y))
        turn = np.stack([side_, out, np.cross(side_, out)])
        b.add(on(HEAD, lathe("rubber", [(0.030, -0.010), (0.029, 0.008), (0.026, 0.012)], 20, turn, at, 40, (False, False))))
        rings = []
        for r, h, notch in ((0.0430, 0.010, 0.0), (0.0460, 0.0115, 0.0014), (0.0460, 0.0215, 0.0014), (0.0440, 0.0235, 0.0), (0.0440, 0.0380, 0.0),
                            (0.0455, 0.0395, 0.0), (0.0455, 0.0440, 0.0), (0.0435, 0.0462, 0.0), (0.0330, 0.0466, 0.0), (0.0320, 0.0448, 0.0), (0.0090, 0.0446, 0.0), (0.0085, 0.0470, 0.0), (0.0001, 0.0472, 0.0)):
            rings.append([at + side_ * (math.cos(-g) * q) + out * h + turn[2] * (math.sin(-g) * q)
                          for i in range(36) for g in (i / 36 * TAU,) for q in (r - (notch if i % 2 else 0.0),)])
        can = loft(("coated", {"color": 0x3a3d38, "wear": 0.5, "dirt": 0.9}), rings, (False, False), 40)
        can.sign("VNS F-12", at + out * 0.0466 - turn[2] * 0.0205, out, 0.0090, 0xb9b7ab, 0.30, up=turn[2])
        can.sign("2189-04", at + out * 0.0466 + turn[2] * 0.0215, out, 0.0062, 0xb9b7ab, 0.30, up=turn[2])
        b.add(on(HEAD, can, dense=1.4))
    if canister == 1:
        # Where the second one would go, a cover.
        out = unit((-0.80, -0.36, 0.52))
        at = around(-47, 1.541, -0.003)
        side_ = unit(np.cross(out, Y))
        turn = np.stack([side_, out, np.cross(side_, out)])
        b.add(on(HEAD, lathe("polymer", [(0.029, -0.012), (0.029, 0.006), (0.027, 0.009), (0.017, 0.0095), (0.0165, 0.007), (0.00001, 0.007)], 20, turn, at, 35, (False, False))))
        b.add(on(HEAD, block("polymer", (0.034, 0.0045, 0.0075), (0, 0, 0.0085), None, 0.0012, 1).turn(np.stack([side_, turn[2] * -1, out]), at)))

    # Straps to the back of the head.
    for s in (1, -1):
        for y, drop_ in ((1.606, 0.004), (1.556, -0.004)):
            points, normals = [], []
            for i in range(9):
                a = 82 + i * 10
                p, _, _ = b.head.nearest(around(a * s, y + drop_ * i / 8, 0.002))
                o = unit((p - v3(0, p[1], z0)))
                points.append(p + o * 0.0035)
                normals.append(o)
            b.add(on(HEAD, strap("webbing", points, normals, 0.017, 0.0016)))
        clip = around(84 * s, 1.606, 0.006)
        b.add(on(HEAD, block("steel", (0.014, 0.022, 0.004), clip, frame(unit(clip - v3(0, clip[1], z0))), 0.0012, 1)))
    return around


def shell(b, turn, y):
    """Point and normal of the helmet, `turn` degrees from the front towards the left, at height y."""
    g = math.radians(turn)
    way = v3(math.sin(g), 0, math.cos(g))
    start = v3(0, y, 0.022) + way * 0.4
    d = b.shell.hit(start, -way, 0.6)
    p = start - way * d
    e = 0.012
    q = [start + v3(way[2], 0, -way[0]) * e, start + Y * e]
    h = [b.shell.hit(k, -way, 0.6) or d for k in q]
    n = np.cross((q[0] - way * h[0]) - p, (q[1] - way * h[1]) - p)
    n = unit(n)
    return p, n if n @ way > 0 else -n


def helmet_kit(b, color, rail=True, beacon=True):
    """What is screwed to the helmet: a mount for goggles, rails, the lamp with the camera, a beacon."""
    # The plate in front, with a slot for night goggles.
    p, n = shell(b, 0, 1.700)
    axes = frame(n)
    mount = side("polymer", [(-0.016, -0.018), (0.016, -0.018), (0.016, 0.012), (0.009, 0.021), (-0.009, 0.021), (-0.016, 0.012)], 0.004)
    mount = extrude("polymer", [(-0.021, -0.018), (0.021, -0.018), (0.021, 0.010), (0.012, 0.020), (-0.012, 0.020), (-0.021, 0.010)], 0.007, axes, p + n * 0.002, 0.0015, 1)
    mount.cut(block("polymer", (0.018, 0.022, 0.02), (0, -0.003, 0.0075)).turn(axes, p + n * 0.002))
    b.add(on(HEAD, mount, dense=1.2))
    for x, y in ((-0.015, -0.011), (0.015, -0.011), (0, 0.015)):
        b.add(on(HEAD, screw(p + axes[0] * x + axes[1] * y + n * 0.0055, n, 0.0032)))
    if rail:
        for s in (1, -1):
            rails = []
            for i in range(9):
                a = 58 + i * 8
                q, m = shell(b, a * s, 1.672 - 0.0018 * i)
                rails.append((q + m * 0.004, m))
            path = [r[0] for r in rails]
            b.add(on(HEAD, strap("polymer", path, [r[1] for r in rails], 0.021, 0.006, 0.0014), dense=1.1))
            for i in (1, 7) if beacon else (1, 4, 7):
                b.add(on(HEAD, screw(rails[i][0] + rails[i][1] * 0.0062, rails[i][1], 0.0034)))
            if beacon:
                # A marker for whoever sees the guard from the side: friends must know at once.
                q, m = rails[5]
                b.add(on(HEAD, block("polymer", (0.026, 0.0150, 0.0070), q + m * 0.0085, frame(m), 0.0022, 1), dense=1.2))
                b.add(on(HEAD, *lamp(q + m * 0.0120 + unit(np.cross(Y, m)) * 0.0050, m, color, 0.0040, long=0.0042), dense=1.2))
    # The lamp: a camera that records everything, in a housing on the left rail.
    q, m = shell(b, 62, 1.680)
    ahead = unit(Z - m * (Z @ m) * 0.9)
    out = unit(m - ahead * (m @ ahead))
    axes = np.stack([np.cross(Y, ahead), np.cross(ahead, np.cross(Y, ahead)), ahead])
    axes = np.stack([unit(a) for a in axes])
    at = q + out * 0.020 + ahead * 0.012
    b.add(on(HEAD, block(("coated", {"color": 0x25272a, "wear": 0.8}), (0.027, 0.031, 0.056), at, axes, 0.0045, 2), dense=1.5))
    b.add(on(HEAD, block("polymer", (0.018, 0.022, 0.030), at - out * 0.016, axes, 0.002, 1)))
    b.add(on(HEAD, row(block("polymer", (0.029, 0.0016, 0.026), at + axes[1] * -0.008 - ahead * 0.008, axes, 0.0004, 1), axes[1] * 0.0042, 5)))
    face = at + ahead * 0.028
    b.add(on(HEAD, *lamp(face + axes[1] * 0.0050, ahead, color, 0.0088, long=0.0085), dense=1.4))
    eye = lathe("glass", [(0.0042, 0.0), (0.0036, 0.0012), (0.00001, 0.0016)], 12, np.stack([axes[0], ahead, np.cross(axes[0], ahead)]), face - axes[1] * 0.0095 + ahead * 0.0008, 60, (False, False))
    eye.kind = "glass"
    b.add(on(HEAD, eye))
    b.add(on(HEAD, screw(at + out * 0.0135 + ahead * 0.018, out, 0.0028), screw(at + out * 0.0135 - ahead * 0.018, out, 0.0028)))
    # Its cable runs under the rim to the back.
    cable = [at - ahead * 0.027 + axes[1] * -0.004]
    for a, y in ((92, 1.655), (118, 1.644), (145, 1.640), (168, 1.642)):
        c, k = shell(b, a, y)
        cable.append(c + k * 0.0045)
    b.add(on(HEAD, tube("rubber", curve(cable, 5), 0.0022, 6)))
    if beacon:
        p, n = shell(b, 180, 1.668)
        n = unit(n * [0.2, 0.35, 1])
        ax = frame(n)
        # Batteries for the lamp and the camera ride at the back, where they keep the balance.
        b.add(on(HEAD, block("cordura", (0.084, 0.050, 0.030), p + n * 0.012, ax, 0.0075, 2), dense=1.2))
        b.add(on(HEAD, block("cordura", (0.088, 0.020, 0.034), p + n * 0.012 + ax[1] * 0.017, ax, 0.0060, 2), dense=1.2))
        for x in (-0.028, 0.028):
            b.add(on(HEAD, block("webbing", (0.013, 0.036, 0.0022), p + n * 0.0290 + ax[0] * x + ax[1] * 0.006, ax, 0.0006, 1)))
        b.add(on(HEAD, block("polymer", (0.044, 0.020, 0.010), p + n * 0.0305 - ax[1] * 0.009, ax, 0.0026, 1), dense=1.3))
        b.add(on(HEAD, *lampbar(p + n * 0.0350 - ax[1] * 0.009, n, ax[0], color, (0.026, 0.0062)), dense=1.3))
    return at


def collar(b, color=0x26282a):
    """A padded collar against knives, quilted, open under the chin and held by a strap."""
    def at(g, t, lift=0.0):
        a = math.radians(g)
        flare = 0.012 * (1 - t) ** 2 + 0.003 * t
        r = 0.096 + flare + lift
        droop = 0.020 * max(0.0, math.cos(a)) ** 2      # lower in front, or he could not look down
        quilt = 0.0022 * abs(math.sin(t * math.pi * 3)) ** 0.6
        return v3(math.sin(a) * (r + quilt), 1.428 + 0.066 * t - droop * (0.4 + 0.6 * t) + 0.004 * math.cos(2 * a), -0.010 + math.cos(a) * (r + quilt) * 1.02)
    cloth = ("cordura", {"color": color, "dirt": 1.1, "fold": 0.5, "hems": (("v", 0.006), ("v", 0.064))})
    way = ("between", CHEST, NECK, (0, 1.425, 0), (0, 1.505, 0))
    f = patch(cloth, lambda g, t: at(g, t), (24, 336), (0, 1), 34, 9, size=(0.62, 0.070), sharp=70)
    b.add(on(way, f.thick(0.013).bevel(0.0045, 2, 40)))
    # The strap that closes it, with its buckle beside the throat.
    path = [at(g, 0.52, 0.004) for g in (-52, -40, -28, -14, 0, 14, 28, 40, 52)]
    outs = [unit(p - v3(0, p[1], -0.010)) for p in path]
    b.add(on(way, strap("webbing", curve(path, 3), curve(outs, 3), 0.024, 0.0022)))
    b.add(on(way, buckle(path[5] + outs[5] * 0.0025, outs[5], path[6] - path[4], 0.024)))
    tab = at(180, 0.95, 0.002)
    b.add(on(way, strap("webbing", [tab + v3(0, -0.028, -0.002), tab + v3(0, 0.004, -0.004), tab + v3(0, 0.013, 0.004), tab + v3(0, 0.004, 0.012)], [v3(0, 0, -1), v3(0, 0.2, -1), v3(0, 1, 0), v3(0, 0.2, 1)], 0.018, 0.002)))


# ------------------------------------------------------------------ plates on arms and legs

def trim(paint, place, outline, lift, r=0.0028, steps=30):
    """The rubber edge around a plate."""
    path = []
    for i in range(steps):
        a = i / steps * TAU
        s, t = math.cos(a), math.sin(a)
        k = 1 / max(abs(s), abs(t))
        x, y = outline(s * k, t * k)
        path.append(place(x, y, lift))
    return tube(paint, path, r, 5, True)


def soft(w, h, round_=0.5, top=1.0, bottom=1.0, sag=0.0):
    """Outline of a plate: w by h, corners rounded off (0 square, 1 round), narrower or wider at
    top and bottom, the lower edge hanging by `sag`."""
    def shape(s, t):
        k = round_ * 0.2929
        x = s * (1 - k * t * t * abs(s) ** 3)
        y = t * (1 - k * s * s * abs(t) ** 3)
        wide = bottom + (top - bottom) * (y + 1) / 2
        return x * w / 2 * wide, y * h / 2 - sag * (1 - s * s) * (1 - t) / 2
    return shape


def sleeve(b, bones, ahead=(0, 0, 1), reach=(0.0, 1.0), skin=None, **how):
    """The surface of a limb between two bones, for `limb_plate` and `band`."""
    return (skin or b.cloth).round(b.bones[bones[0]], b.bones[bones[1]], ahead, reach=reach, **how)


def on_limb(place, turn, t):
    """Flat coordinates on a limb: x metres around it (seen from outside, to the right), y metres
    up along it, from the point at `turn` degrees and `t`."""
    r = float(np.linalg.norm(place(turn, t) - (place(turn, t) + place(turn + 180, t)) / 2))

    def at(x, y, lift=0.0):
        return place(turn + math.degrees(x / r), t - y / place.long, lift)
    return at


def shell_paint(color, wear, under, seams=(), **how):
    """The coat of a plate. Off-white shells show every stain, and the grooves between panels."""
    if under == "dark":
        how = {"stain": 1.2, "seams": tuple(seams), "rough": 0.50, "dirt": 1.25, "scratch": 0.9, **how}
    return ("coated", {"color": color, "wear": wear, "under": under, **how})


def shoulder(b, color, wear=0.55, big=1.0, layers=3, twin=True, plain=False, under="metal"):
    """Overlapping plates over the shoulder, on a pad of cloth, with a strap round the arm."""
    place = sleeve(b, (UPPER, FORE), reach=(-0.05, 0.85))
    paint = shell_paint(color, wear, under, [("v", 0.013)])
    pad = on_limb(place, 92, 0.20)
    shape = soft(0.150 * big, 0.172 * big, 0.6, 0.86, 0.92)
    b.add(on(UPPER, plate(("cordura", {"fold": 0.7}), pad, shape, 0.005, 0.001, 12, 12, 0.0015), twin=twin))
    b.add(on(UPPER, trim("webbing", pad, shape, 0.004, 0.0030), twin=twin))
    spots = [(0.050, 0.150, 0.078, 0.016), (0.300, 0.142, 0.070, 0.0115), (0.475, 0.122, 0.060, 0.0075)][:layers]
    for i, (t, w, h, lift) in enumerate(spots):
        at = on_limb(place, 92, t)
        s = soft(w * big, h * big, 0.45 if i else 0.75, 0.80 if i == 0 else 0.98, 0.94, 0.008)
        b.add(on(UPPER, plate(paint, at, s, 0.0036, lift, 16, 10, 0.0010, crown=0.006 if i == 0 else 0.003), twin=twin, dense=1.2))
        b.add(on(UPPER, trim("rubber", at, s, lift + 0.0014, 0.0022), twin=twin))
        for x in (-0.40, 0.40):
            p, q = at(x * w * big, -0.004, lift + 0.0045), at(x * w * big, -0.004, lift + 0.02)
            b.add(on(UPPER, screw(p, q - p, 0.0046, high=0.0022), twin=twin))
    # A raised spine on the first plate, where the load of a blow goes.
    if not plain:
        at = on_limb(place, 92, spots[0][0])
        b.add(on(UPPER, plate(paint, at, soft(0.040 * big, 0.058 * big, 0.3, 0.7, 1.0), 0.004, spots[0][3] + 0.0065, 6, 8, 0.0012, crown=0.002), twin=twin))
    b.add(on(UPPER, band("webbing", place, 0.36, 0.026, 0.002, 0.0018, (150, 394), 26, 0.0, 0.0012), twin=twin))
    p = place(330, 0.36, 0.004)
    b.add(on(UPPER, buckle(p, p - place(150, 0.36), place(334, 0.36) - place(326, 0.36), 0.024), twin=twin))
    # The strap that keeps it up, over the shoulder to the vest.
    path, normals = [], []
    top = place(92, -0.10, 0.012)
    end = v3(0.090, 1.425, -0.010)
    for i in range(8):
        p, n, _ = b.cloth.nearest(top + (end - top) * i / 7 + Y * 0.01)
        path.append(p + n * (0.004 + 0.008 * (1 - i / 7) ** 2))
        normals.append(n)
    b.add(on("skin", strap("webbing", path, normals, 0.030, 0.0020), twin=twin))


def forearm(b, color, wear=0.55, screen=False, big=1.0, twin=True, under="metal"):
    """A guard for the outer side of the forearm: a long plate, a rib, two straps."""
    place = sleeve(b, (FORE, HAND), reach=(0.05, 0.90))
    paint = shell_paint(color, wear, under, [("v", 0.030), ("v", 0.128)])
    at = on_limb(place, 84, 0.47)
    s = soft(0.090 * big, 0.158, 0.5, 1.15, 0.80)
    b.add(on(FORE, plate(("cordura", {"fold": 0.4}), at, soft(0.100 * big, 0.170, 0.5, 1.12, 0.82), 0.004, 0.0005, 10, 12, 0.0012), twin=twin))
    b.add(on(FORE, plate(paint, at, s, 0.0036, 0.0050, 14, 16, 0.0010, crown=0.003), twin=twin, dense=1.2))
    b.add(on(FORE, trim("rubber", at, s, 0.0060, 0.0021), twin=twin))
    b.add(on(FORE, plate(paint, at, soft(0.026 * big, 0.128, 0.35, 1.1, 0.8), 0.0045, 0.0095, 6, 12, 0.0014, crown=0.002), twin=twin, dense=1.1))
    for t in (0.24, 0.70):
        b.add(on(FORE, band("webbing", place, t, 0.022, 0.0015, 0.0017, (118, 408), 26, 0.0, 0.001), twin=twin))
        p = place(20, t, 0.0035)
        b.add(on(FORE, buckle(p, p - place(200, t), place(24, t) - place(16, t), 0.020, big=0.85), twin=twin))
    for x, y in ((-0.030, 0.052), (0.030, 0.052), (-0.024, -0.056), (0.024, -0.056)):
        p, q = at(x * big, y, 0.0088), at(x * big, y, 0.03)
        b.add(on(FORE, screw(p, q - p, 0.0036), twin=twin))


def knee(b, color, wear=0.8, big=1.0, twin=True, under="resin"):
    """A knee pad: hard cap on foam, with a ridged middle that has seen many floors."""
    place = sleeve(b, (THIGH, FOOT), reach=(0.25, 0.85), order=3)
    # The knee is 0.381 of 0.758 m below the hip.
    at = on_limb(place, 8, 0.512)
    joint = [(THIGH, 0.42), (CALF, 0.58)]
    paint = ("coated", {"color": color, "wear": wear, "under": under, "scratch": 1.0, "dirt": 1.1})
    pad = soft(0.142 * big, 0.190 * big, 0.62, 0.95, 0.84)
    b.add(on(joint, plate(("cordura", {"fold": 0.6}), at, pad, 0.010, 0.0015, 12, 14, 0.003), twin=twin))
    cap = soft(0.112 * big, 0.128 * big, 0.62, 0.94, 0.88)
    b.add(on(joint, plate(paint, at, cap, 0.0050, 0.0115, 16, 16, 0.0014, crown=0.013), twin=twin, dense=1.2))
    b.add(on(joint, trim("rubber", at, cap, 0.0130, 0.0030), twin=twin))
    for y in (-0.030, -0.010, 0.010, 0.030):
        b.add(on(joint, plate("rubber", lambda x, z, l, y=y: at(x, z + y * big, l), soft(0.060 * big, 0.0125, 0.6), 0.004, 0.0275 - 9.0 * y * y, 8, 3, 0.0014), twin=twin))
    low = soft(0.090 * big, 0.044 * big, 0.5, 1.05, 0.80)
    b.add(on(CALF, plate(paint, lambda x, y, l: at(x, y - 0.082 * big, l), low, 0.0036, 0.0105, 12, 6, 0.0012, crown=0.004), twin=twin))
    for t, bone in ((0.425, THIGH), (0.590, CALF)):
        b.add(on(bone, band("webbing", place, t, 0.030, 0.002, 0.0019, (62, 314), 30, 0.0, 0.0015), twin=twin))
        p = place(100, t, 0.004)
        b.add(on(bone, buckle(p, p - place(280, t), place(104, t) - place(96, t), 0.028), twin=twin))


# ------------------------------------------------------------------ the back

def pack(b, color, lamp_color, wear=0.55):
    """A flat power pack between the shoulder blades: cooling ribs, latches, a cable to the helmet."""
    at = b.all.flat((0, 1.215, -0.12), (0, 0.04, -1), Y, (0.115, 0.12), 2)
    axes = at.axes
    n = axes[2]
    base = at(0, 0, 0.0)
    w, h, d = 0.205, 0.250, 0.034
    out = n
    paint = ("coated", {"color": color, "wear": wear})
    frame_ = [axes[0], axes[1], axes[2]]
    if color > 0x606060:
        paint = shell_paint(color, wear, "dark")
    P = lambda x, y, z: base + axes[0] * x + axes[1] * y + axes[2] * z
    # A soft back rest, the case, and its lid.
    b.add(on(CHEST, block("cordura", (w + 0.022, h + 0.020, 0.022), P(0, 0, 0.000), np.stack(frame_), 0.009, 2)))
    outline = [(-w / 2, -h / 2 + 0.030), (-w / 2 + 0.024, -h / 2), (w / 2 - 0.024, -h / 2), (w / 2, -h / 2 + 0.030),
               (w / 2, h / 2 - 0.045), (w / 2 - 0.035, h / 2), (-w / 2 + 0.035, h / 2), (-w / 2, h / 2 - 0.045)]
    case = extrude(paint, outline, d, np.stack(frame_), P(0, 0, 0.012 + d / 2), 0.0050, 2)
    slots = row(block("polymer", (0.112, 0.0065, 0.02), P(0, -0.082, 0.012 + d + 0.004), np.stack(frame_), 0), axes[1] * 0.0135, 7)
    case.cut(slots)
    case.sign("VNS 09", P(0.047, 0.090, 0.012 + d), n, 0.022, 0xa9a89e, 0.5)
    case.sign("PWR 48V  DO NOT OPEN", P(-0.040, 0.058, 0.012 + d), n, 0.0075, 0xa9a89e, 0.45)
    b.add(on(CHEST, case, dense=1.1))
    b.add(on(CHEST, row(block("steel", (0.108, 0.0016, 0.006), P(0, -0.0788, 0.012 + d - 0.0045), np.stack(frame_), 0), axes[1] * 0.0135, 7)))
    for x, y in ((-0.088, 0.066), (0.088, 0.066), (-0.088, -0.088), (0.088, -0.088)):
        b.add(on(CHEST, screw(P(x, y, 0.012 + d), n, 0.0050, high=0.002)))
    for s in (1, -1):
        b.add(on(CHEST, block("steel", (0.007, 0.040, 0.016), P(s * (w / 2 + 0.002), 0.030, 0.026), np.stack(frame_), 0.0016, 1)))
        b.add(on(CHEST, block("polymer", (0.012, 0.018, 0.009), P(s * (w / 2 + 0.004), 0.030, 0.034), np.stack(frame_), 0.002, 1)))
        # Straps from the pack over the shoulders and round the ribs.
        path, normals = [], []
        for x, y, z in ((0.070, 1.325, -0.16), (0.080, 1.380, -0.13), (0.088, 1.425, -0.075), (0.092, 1.440, -0.02), (0.092, 1.420, 0.04), (0.090, 1.375, 0.10)):
            q, k, _ = b.all.nearest(v3(x * s, y, z))
            path.append(q + k * 0.003)
            normals.append(k)
        path, normals = curve(path, 4), [unit(k) for k in curve(normals, 4)]
        b.add(on("skin", strap("webbing", path, normals, 0.030, 0.0024)))
        b.add(on("skin", buckle(path[-3] + normals[-3] * 0.002, normals[-3], path[-3] - path[-4], 0.030)))
    # Status bar.
    b.add(on(CHEST, *lampbar(P(-0.052, 0.094, 0.012 + d + 0.001), n, axes[0], lamp_color, (0.030, 0.0065)), dense=1.2))
    # Cable to the helmet, with plugs at both ends.
    plug = P(0.040, h / 2 - 0.004, 0.026)
    b.add(on(CHEST, rod("steel", plug - Y * 0.006, plug + Y * 0.014, 0.0075, None, 10, 0.0015)))
    goal = v3(0.034, 1.606, -0.098)
    path = curve([plug + Y * 0.010, plug + v3(0.006, 0.050, -0.012), v3(0.056, 1.455, -0.158), v3(0.050, 1.530, -0.146), goal], 6)
    b.add(on(between(CHEST, HEAD, plug + Y * 0.03, goal), tube("rubber", path, 0.0046, 8)))
    b.add(on(HEAD, rod("steel", goal + v3(-0.002, -0.014, -0.004), goal + v3(0, 0.010, 0.002), 0.0068, None, 10, 0.0012)))


# ------------------------------------------------------------------ weapons

def rail(y, z0, z1, x=0.0, wide=0.0212, paint="steel"):
    """A mounting rail with its teeth, on top of something at height y."""
    count = int((z1 - z0) / 0.0100)
    base = block(paint, (wide * 0.74, 0.0050, z1 - z0), (x, y + 0.0020, (z0 + z1) / 2), None, 0)
    teeth = row(extrude(paint, [(-wide / 2, 0.0030), (wide / 2, 0.0030), (wide / 2, 0.0050), (wide / 2 - 0.0022, 0.0072), (-wide / 2 + 0.0022, 0.0072), (-wide / 2, 0.0050)],
                        0.0053, None, (x, y, z0 + 0.0045), 0), Z * 0.0100, count)
    return [base, teeth]


def slots(at, size, step, count):
    """Cutters for a row of long holes."""
    return row(block("polymer", size, at, None, 0), step, count)


def grip(paint="polymer", wide=0.029):
    """The pistol grip, with a rubber back strap and finger grooves."""
    g = side(paint, [(0.021, 0.034), (0.0165, 0.012), (0.0195, -0.006), (0.0150, -0.020), (0.0165, -0.034), (0.0120, -0.048), (0.0135, -0.066),
                     (-0.031, -0.070), (-0.031, -0.045), (-0.0245, -0.012), (-0.027, 0.016), (-0.036, 0.034)], wide, bevel=0.0085, steps=3)
    back = side("rubber", [(-0.024, -0.062), (-0.0345, -0.064), (-0.0335, -0.045), (-0.0270, -0.012), (-0.0290, 0.010), (-0.022, 0.010)], wide * 0.62, bevel=0.003, steps=2)
    cap = block("rubber", (wide * 0.92, 0.006, 0.046), (0, -0.0700, -0.009), None, 0.002, 1)
    return [g, back, cap]


def trigger(z=0.038):
    """Trigger and guard."""
    path = [v3(0, 0.030, 0.016), v3(0, 0.010, 0.019), v3(0, -0.001, 0.028), v3(0, -0.003, 0.044), v3(0, 0.000, 0.060), v3(0, 0.012, 0.068), v3(0, 0.030, 0.069)]
    path = curve(path, 3)
    middle = v3(0, 0.022, 0.043)
    guard = strap("polymer", path, [unit(p - middle) for p in path], 0.0115, 0.0026, 0.0006)
    pull = side("steel", [(z, 0.032), (z + 0.007, 0.032), (z + 0.0045, 0.020), (z + 0.0065, 0.008), (z + 0.0030, 0.007), (z - 0.0010, 0.018)], 0.0065, bevel=0.0010)
    return [guard, pull]


def sight(z, y, color=0xff3a28):
    """A reflex sight: hood, tilted lens, battery cap, clamp."""
    axes = np.stack([X, Y, Z])
    hood = extrude(("coated", {"color": 0x1d1f22, "wear": 0.8}), rounded(0.040, 0.040, 0.008, 3), 0.050, axes, (0, y + 0.034, z), 0.0022, 2)
    hood.cut(extrude("polymer", rounded(0.029, 0.028, 0.006, 3), 0.08, axes, (0, y + 0.035, z), 0))
    parts = [hood]
    for k, tilt in ((0.018, 0.10), (-0.018, -0.05)):
        lens = extrude("glass", rounded(0.030, 0.029, 0.006, 3), 0.0012, axes, (0, y + 0.035, z + k), 0)
        lens.kind = "glass"
        parts.append(lens)
    parts.append(block("steel", (0.026, 0.012, 0.042), (0, y + 0.012, z), None, 0.002, 1))
    parts.append(rod("steel", (-0.013, y + 0.010, z), (0.019, y + 0.010, z), 0.0042, None, 8, 0.0008))
    knob = np.stack([Z, X, np.cross(Z, X)])
    parts.append(lathe("steel", [(0.0092, 0.0), (0.0092, 0.007), (0.0080, 0.0085), (0.0001, 0.0085)], 14, knob, (0.019, y + 0.036, z - 0.004), 35, (False, False)))
    parts.append(screw((-0.0205, y + 0.036, z + 0.012), -X, 0.0040))
    return parts


def torch(at, long=0.085, r=0.0125, paint="steel"):
    """A lamp under the barrel: tube with cooling grooves and a lens."""
    axes = np.stack([X, Z, np.cross(X, Z)])
    body = lathe(paint, [(r * 0.75, 0.0), (r * 0.80, long * 0.55), (r * 0.80, long * 0.58), (r, long * 0.66), (r, long * 0.70), (r * 0.90, long * 0.71), (r * 0.90, long * 0.74),
                         (r, long * 0.75), (r, long * 0.79), (r * 0.90, long * 0.80), (r * 0.90, long * 0.83), (r, long * 0.84), (r, long), (r * 0.86, long), (r * 0.84, long * 0.96)], 16, axes, at, 35, (True, False))
    lens = lathe("glass", [(r * 0.86, long * 0.965), (r * 0.5, long * 0.978), (0.0001, long * 0.982)], 14, axes, at, 70, (False, False))
    lens.kind = "glass"
    return [body, lens]


def carbine(color=0x2a2c2f, accent=0x1c1d20, name="VNS C-9"):
    """The usual weapon: short, straight, worn where hands and doors touch it."""
    coat = ("coated", {"color": color, "wear": 0.75, "scratch": 0.9, "dirt": 0.55, "rough": 0.50})
    parts = []
    lower = side(coat, [(-0.088, 0.062), (-0.088, 0.044), (-0.040, 0.032), (0.070, 0.032), (0.078, 0.006), (0.134, -0.002), (0.142, 0.032), (0.176, 0.040), (0.176, 0.062)], 0.036, bevel=0.0024, steps=2)
    lower.cut(slots((0, 0.034, 0.108), (0.0235, 0.09, 0.046), Z, 1))
    lower.sign(name, (0.018, 0.0485, 0.020), X, 0.0075, 0xc9c7bd, 0.25)
    lower.sign("CAL 4.6  SN 0417-88", (0.018, 0.0400, 0.022), X, 0.0042, 0xc9c7bd, 0.25)
    lower.sign("PROPERTY OF VNS", (-0.018, 0.0470, 0.020), -X, 0.0052, 0xc9c7bd, 0.3)
    parts.append(lower)
    upper = extrude(coat, [(-0.0195, 0.0625), (0.0195, 0.0625), (0.0210, 0.068), (0.0210, 0.092), (0.0140, 0.1035), (-0.0140, 0.1035), (-0.0210, 0.092), (-0.0210, 0.068)], 0.268, None, (0, 0, 0.042), 0.0016, 1)
    upper.cut(slots((-0.022, 0.082, 0.050), (0.010, 0.0155, 0.062), Z, 1))
    parts.append(upper)
    # Bolt behind the port, cover, forward assist, handle.
    parts.append(block(("steel", {"color": 0x6b6d70, "rough": 0.3}), (0.006, 0.0135, 0.060), (-0.0165, 0.082, 0.050), None, 0.001, 1))
    parts.append(block(coat, (0.0022, 0.0125, 0.060), (-0.0225, 0.0675, 0.050), frame(Z, (-0.4, 0.9, 0)), 0.0006, 1))
    parts.append(rod("steel", (-0.018, 0.086, -0.012), (-0.032, 0.088, -0.026), 0.0062, None, 10, 0.001))
    parts.append(block("steel", (0.050, 0.0065, 0.012), (0, 0.1005, -0.094), None, 0.0018, 1))
    for z, y in ((-0.066, 0.050), (0.152, 0.048), (0.010, 0.0385), (0.052, 0.0385)):
        for s in (1, -1):
            parts.append(screw((s * 0.0182, y, z), X * s, 0.0034, high=0.001))
    # Selector.
    for s in (1, -1):
        parts.append(rod("steel", (s * 0.017, 0.044, -0.022), (s * 0.0215, 0.044, -0.022), 0.0058, None, 12))
        parts.append(block("steel", (0.0030, 0.0048, 0.020), (s * 0.0215, 0.0415, -0.014), frame(Z, (0, 0.94, 0.3)), 0.001, 1))
    parts += grip()
    parts += trigger()
    # Hand guard: eight sides, rows of holes for fittings.
    around = [(-0.0130, 0.0440), (0.0130, 0.0440), (0.0225, 0.0550), (0.0225, 0.0890), (0.0140, 0.1010), (-0.0140, 0.1010), (-0.0225, 0.0890), (-0.0225, 0.0550)]
    fore = extrude(coat, around, 0.226, None, (0, 0, 0.290), 0.0018, 1)
    holes = slots((0.0235, 0.072, 0.205), (0.010, 0.0075, 0.026), Z * 0.036, 6)
    holes.join(slots((-0.0235, 0.072, 0.205), (0.010, 0.0075, 0.026), Z * 0.036, 6))
    for s in (1, -1):
        way = unit((s * 0.012, 0.0085, 0))
        tip = frame(Z, way)
        holes.join(row(block("polymer", (0.0070, 0.012, 0.022), v3(s * 0.0190, 0.0955, 0.223), tip, 0), Z * 0.036, 5))
        way = unit((s * 0.011, -0.0095, 0))
        holes.join(row(block("polymer", (0.0062, 0.010, 0.022), v3(s * 0.0182, 0.0490, 0.223), frame(Z, way), 0), Z * 0.036, 5))
    fore.cut(holes)
    parts.append(fore)
    parts.append(extrude("rubber", [(a * 0.62, 0.072 + (c - 0.072) * 0.72) for a, c in around], 0.220, None, (0, 0, 0.290), 0))
    parts += rail(0.1030, -0.086, 0.402)
    # Barrel, gas block, brake.
    ahead = np.stack([X, Z, np.cross(X, Z)])
    parts.append(lathe("steel", [(0.0190, 0.400), (0.0190, 0.408), (0.0150, 0.411), (0.0088, 0.411), (0.0088, 0.456), (0.0105, 0.457), (0.0105, 0.460)], 18, ahead, (0, 0.072, 0), 35, (False, False)))
    brake = lathe(("steel", {"color": 0x202124, "wear": 0.9}), [(0.0118, 0.459), (0.0128, 0.461), (0.0128, 0.502), (0.0112, 0.505), (0.0058, 0.505), (0.0052, 0.490), (0.0001, 0.489)], 18, ahead, (0, 0.072, 0), 35, (True, False))
    brake.cut(slots((0, 0.074, 0.470), (0.04, 0.0100, 0.0060), Z * 0.0110, 3))
    parts.append(brake)
    # Where the left hand holds it.
    parts.append(side("polymer", [(0.212, 0.046), (0.212, 0.038), (0.226, 0.030), (0.236, 0.016), (0.252, 0.013), (0.300, 0.026), (0.324, 0.038), (0.324, 0.046)], 0.030, bevel=0.0055, steps=2))
    parts.append(row(block("rubber", (0.0305, 0.0022, 0.004), (0, 0.0235, 0.256), frame((0, 0.26, 1)), 0), v3(0, 0.0032, 0.0112), 4))
    # Magazine.
    mag = side(("polymer", {"color": 0x232427, "wear": 0.9}), [(0.0865, 0.030), (0.1295, 0.030), (0.1310, -0.010), (0.1370, -0.050), (0.1470, -0.090), (0.1520, -0.104), (0.1100, -0.118), (0.1040, -0.098), (0.0940, -0.055), (0.0880, -0.012)], 0.0215, bevel=0.0028, steps=2)
    grooves = block("polymer", (0.004, 0.0032, 0.030), (0.0112, -0.030, 0.1130), frame((0, -0.24, 1)), 0)
    grooves = row(grooves, v3(0, -0.0135, 0.0032), 5)
    grooves.join(mirror(grooves))
    mag.cut(grooves)
    parts.append(mag)
    parts.append(side("rubber", [(0.1055, -0.1115), (0.1560, -0.0955), (0.1585, -0.1055), (0.1070, -0.1235)], 0.0265, bevel=0.002))
    # Stock: tube, frame with a window, rubber pad.
    parts.append(rod("steel", (0, 0.078, -0.080), (0, 0.078, -0.212), 0.0140, None, 16))
    parts.append(row(rod("steel", (0, 0.078, -0.0890), (0, 0.078, -0.0925), 0.0162, None, 16), Z * -0.0050, 2))
    stock = side(("polymer", {"color": accent, "wear": 0.8}), [(-0.128, 0.0975), (-0.228, 0.0985), (-0.234, 0.092), (-0.234, -0.006), (-0.222, -0.012), (-0.208, -0.002), (-0.172, 0.044), (-0.128, 0.056)], 0.034, bevel=0.0050, steps=2)
    stock.cut(side("polymer", [(-0.216, 0.050), (-0.216, 0.018), (-0.186, 0.050)], 0.08, bevel=0))
    parts.append(stock)
    pad = side("rubber", [(-0.232, 0.099), (-0.244, 0.096), (-0.247, 0.045), (-0.243, -0.008), (-0.232, -0.012)], 0.033, bevel=0.0035, steps=2)
    pad.cut(row(block("rubber", (0.05, 0.0032, 0.010), (0, 0.004, -0.2475), None, 0), Y * 0.0100, 9))
    parts.append(pad)
    # Folded iron sights, the optic, and a lamp with its switch cable.
    for z in (0.372, -0.066):
        parts.append(block("polymer", (0.019, 0.011, 0.034), (0, 0.1150, z), None, 0.002, 1))
        parts.append(rod("steel", (-0.012, 0.1170, z + 0.012), (0.012, 0.1170, z + 0.012), 0.0030, None, 8))
    parts += sight(0.060, 0.1035)
    parts += torch((-0.0365, 0.0760, 0.316))
    parts.append(block("steel", (0.012, 0.020, 0.026), (-0.0275, 0.0755, 0.342), None, 0.002, 1))
    wire = curve([(-0.0365, 0.0740, 0.316), (-0.036, 0.066, 0.296), (-0.0275, 0.050, 0.262), (-0.0245, 0.0490, 0.200), (-0.0235, 0.055, 0.170)], 5)
    parts.append(tube("rubber", wire, 0.0020, 6))
    # A sling that is folded up and held by a rubber band.
    parts.append(tube("steel", [v3(0.021, 0.060 + 0.012 * math.sin(a), -0.146 + 0.010 * math.cos(a)) for a in (i / 12 * TAU for i in range(12))], 0.0018, 6, True))
    loop = curve([(0.0225, 0.048, -0.146), (0.026, 0.020, -0.140), (0.027, 0.004, -0.110), (0.025, 0.012, -0.070), (0.0225, 0.030, -0.048), (0.0195, 0.040, -0.042)], 5)
    parts.append(strap("webbing", loop, [X + v3(0, 0, 0.001)] * len(loop), 0.022, 0.0016))
    return on(GUN, *parts, dense=1.45)


def shotgun(color=0x2b2a27):
    """The heavy weapon: a wide barrel under a perforated shroud, a drum, spare rounds on its side."""
    coat = ("coated", {"color": color, "wear": 0.95, "scratch": 1.1, "dirt": 0.7, "rough": 0.52})
    parts = []
    body = side(coat, [(-0.096, 0.098), (-0.104, 0.084), (-0.100, 0.048), (-0.050, 0.030), (0.066, 0.030), (0.076, 0.012), (0.158, 0.012), (0.166, 0.036), (0.190, 0.040), (0.190, 0.098), (0.180, 0.106), (-0.080, 0.106)], 0.052, bevel=0.0045, steps=2)
    body.cut(slots((-0.028, 0.080, 0.058), (0.016, 0.022, 0.080), Z, 1))
    body.sign("VNS BR-12", (0.026, 0.0900, -0.030), X, 0.0095, 0xc9c7bd, 0.35)
    body.sign("12 GA  SLUG / SHOT", (0.026, 0.0470, -0.020), X, 0.0055, 0xc9c7bd, 0.35)
    body.sign("KEEP HANDS CLEAR", (-0.026, 0.0530, 0.050), -X, 0.0060, 0xd8b23a, 0.4)
    parts.append(body)
    parts.append(block(("steel", {"color": 0x707275, "rough": 0.32}), (0.008, 0.020, 0.078), (-0.0215, 0.080, 0.058), None, 0.0015, 1))
    parts.append(rod("steel", (-0.024, 0.086, 0.034), (-0.056, 0.090, 0.034), 0.0060, 0.0085, 10, 0.0015))
    for z, y in ((-0.074, 0.060), (0.176, 0.060), (0.000, 0.040), (0.060, 0.042), (0.120, 0.030)):
        for s in (1, -1):
            parts.append(screw((s * 0.0262, y, z), X * s, 0.0050, high=0.0018))
    parts += grip(wide=0.032)
    parts += trigger()
    # Barrel in a shroud with rows of holes.
    ahead = np.stack([X, Z, np.cross(X, Z)])
    shroud = lathe(coat, [(0.0255, 0.186), (0.0255, 0.430), (0.0235, 0.434)], 20, ahead, (0, 0.074, 0), 35, (True, True))
    holes = row(rod("steel", (-0.05, 0.074, 0.214), (0.05, 0.074, 0.214), 0.0062, None, 10), Z * 0.0225, 10)
    holes.join(row(rod("steel", (0, 0.090, 0.2253), (0, 0.140, 0.2253), 0.0062, None, 10), Z * 0.0225, 9))
    shroud.cut(holes)
    parts.append(shroud)
    parts.append(rod("steel", (0, 0.074, 0.190), (0, 0.074, 0.452), 0.0145, None, 16))
    brake = lathe(("steel", {"wear": 1.0}), [(0.0185, 0.448), (0.0215, 0.452), (0.0215, 0.498), (0.0190, 0.506), (0.0125, 0.506), (0.0118, 0.480), (0.0001, 0.478)], 20, ahead, (0, 0.074, 0), 35, (True, False))
    brake.cut(slots((0, 0.082, 0.468), (0.05, 0.0085, 0.0080), Z * 0.0145, 2))
    parts.append(brake)
    for i in range(6):
        a = i / 6 * TAU
        c = v3(math.cos(a) * 0.0165, 0.074 + math.sin(a) * 0.0165, 0.504)
        parts.append(block("steel", (0.0075, 0.0060, 0.014), c, frame(Z, c - v3(0, 0.074, 0.504)), 0.001, 1, (0.4, 0.5)))
    # Tube under the barrel, and the pump the left hand holds.
    parts.append(rod("steel", (0, 0.038, 0.186), (0, 0.038, 0.405), 0.0125, None, 14, 0.002))
    parts.append(block("steel", (0.020, 0.052, 0.014), (0, 0.054, 0.396), None, 0.003, 1))
    pump = side("polymer", [(0.204, 0.046), (0.204, 0.024), (0.216, 0.016), (0.326, 0.016), (0.338, 0.024), (0.338, 0.046)], 0.040, bevel=0.0070, steps=2)
    pump.cut(row(block("polymer", (0.06, 0.0045, 0.0050), (0, 0.0165, 0.222), None, 0), Z * 0.0130, 9))
    parts.append(pump)
    # The drum.
    axes = np.stack([Y, X, np.cross(Y, X)])
    middle = v3(0, -0.044, 0.117)
    drum = lathe(("coated", {"color": 0x232321, "wear": 0.95, "scratch": 1.2}), [(0.050, -0.0320), (0.0600, -0.0290), (0.0630, -0.0230), (0.0630, 0.0230), (0.0600, 0.0290), (0.050, 0.0320)], 32, axes, middle, 35)
    ribs = None
    for i in range(16):
        a = i / 16 * TAU
        c = middle + Y * (math.cos(a) * 0.0640) + Z * (math.sin(a) * 0.0640)
        k = block("polymer", (0.034, 0.0070, 0.0075), c, frame(Z * math.cos(a) - Y * math.sin(a), c - middle), 0)
        ribs = k if ribs is None else ribs.join(k)
    drum.cut(ribs)
    drum.sign("20", middle + v3(0.032, 0.020, 0), X, 0.016, 0xc9c7bd, 0.35)
    parts.append(drum)
    for s in (1, -1):
        parts.append(lathe("steel", [(0.0170, 0.0), (0.0170, 0.0030), (0.0140, 0.0045), (0.0001, 0.0045)], 18, np.stack([Y, X * s, np.cross(Y, X * s)]), middle + X * s * 0.0315, 35, (False, False)))
        for i in range(5):
            a = i / 5 * TAU
            parts.append(screw(middle + v3(s * 0.0316, math.cos(a) * 0.038, math.sin(a) * 0.038), X * s, 0.0040, high=0.002))
    parts.append(side("steel", [(0.090, 0.020), (0.146, 0.020), (0.140, 0.004), (0.096, 0.004)], 0.040, bevel=0.002))
    # Stock with a cheek pad and a thick rubber end.
    parts.append(rod("steel", (0, 0.078, -0.090), (0, 0.078, -0.215), 0.0160, None, 16))
    parts.append(side(("polymer", {"color": 0x1a1a1b, "wear": 0.9}), [(-0.118, 0.108), (-0.226, 0.106), (-0.230, -0.010), (-0.206, -0.012), (-0.166, 0.040), (-0.118, 0.052)], 0.040, bevel=0.0065, steps=2))
    parts.append(side("cordura", [(-0.126, 0.116), (-0.206, 0.115), (-0.206, 0.082), (-0.126, 0.080)], 0.047, bevel=0.0070, steps=2))
    pad = side("rubber", [(-0.228, 0.110), (-0.246, 0.106), (-0.250, 0.048), (-0.246, -0.012), (-0.228, -0.018)], 0.040, bevel=0.0045, steps=2)
    pad.cut(row(block("rubber", (0.06, 0.0035, 0.012), (0, 0.002, -0.2500), None, 0), Y * 0.0112, 9))
    parts.append(pad)
    # Rounds in loops on the left, brass ends down.
    parts.append(block("webbing", (0.004, 0.030, 0.108), (0.0285, 0.0700, 0.092), None, 0.001, 1))
    for i in range(5):
        z = 0.050 + i * 0.0215
        parts.append(rod(("polymer", {"color": 0x5a1512 if i != 3 else 0x1c2a1c, "wear": 0.7}), (0.0405, 0.052, z), (0.0405, 0.100, z), 0.0098, None, 12, 0.0015))
        parts.append(rod(("steel", {"color": 0x9a7a3c, "bright": 0xc9a65a, "rough": 0.30}), (0.0405, 0.036, z), (0.0405, 0.053, z), 0.0100, None, 12, 0.0010))
    parts += rail(0.1055, -0.080, 0.176)
    parts += sight(0.040, 0.1060)
    parts += torch((-0.0360, 0.0540, 0.270), 0.100, 0.0140)
    parts.append(block("steel", (0.014, 0.022, 0.030), (-0.0250, 0.0560, 0.300), None, 0.002, 1))
    return on(GUN, *parts, dense=1.3)


# ------------------------------------------------------------------ heavy armour

def patch(paint, surface, u, v, nu, nv, thick=0.0, bevel=0.0, size=(0.1, 0.1), sharp=35):
    """A piece of a curved surface (u, v) given by its borders."""
    f = grid(paint, lambda a, b: surface(u[0] + (u[1] - u[0]) * (a + 1) / 2, v[0] + (v[1] - v[0]) * (b + 1) / 2), nu, nv, size=size, sharp=sharp)
    if thick:
        f.thick(thick)
    if bevel:
        f.bevel(bevel, 1, 50)
    return f


def outline_of(surface, u, v, lift=0.0, corner=0.18, steps=44):
    """Points along the border of such a piece, with its corners rounded off."""
    out = []
    for i in range(steps):
        a = i / steps * TAU
        c, s = math.cos(a), math.sin(a)
        k = (abs(c) ** (2 / corner) + abs(s) ** (2 / corner)) ** (-corner / 2)
        out.append(surface((u[0] + u[1]) / 2 + (u[1] - u[0]) / 2 * c * k, (v[0] + v[1]) / 2 + (v[1] - v[0]) / 2 * s * k, lift))
    return out


def faceplate(b, color, lamp_color):
    """A steel visor in front of the whole face, with a slit of thick glass. It hangs on two
    hinges at the helmet and has stopped things before."""
    z0 = 0.020

    def at(a, y, lift=0.0):
        g = math.radians(a)
        s, c = math.sin(g), math.cos(g)
        low = smooth((1.560 - y) / 0.11)
        k = (abs(s) ** 2.3 + abs(c) ** 2.3) ** (-1 / 2.3)
        return v3(s * k * (0.129 - 0.022 * low + lift), y, z0 + c * k * (0.146 - 0.014 * low + 0.004 * math.cos((y - 1.60) * 20) + lift))
    paint = ("coated", {"color": color, "wear": 0.95, "scratch": 1.3, "dirt": 0.8, "rough": 0.50})
    top = lambda a: 1.676 - 0.010 * (abs(a) / 80) ** 2
    low = lambda a: 1.462 + 0.052 * smooth((abs(a) - 30) / 50)

    def sheet(u, v):
        a = u * 80
        return at(a, low(a) + (top(a) - low(a)) * (v + 1) / 2)
    face = grid(paint, sheet, 30, 14, size=(0.32, 0.2), sharp=50)
    face.thick(0.0045, True)
    window = extrude("steel", rounded(0.128, 0.033, 0.010, 3), 0.12, np.stack([X, Y, Z]), (0, 1.6125, 0.165), 0)
    face.cut(window)
    vents = None
    for s in (1, -1):
        for i in range(5):
            a = s * (11 + i * 7.5)
            p = at(a, 1.512 - 0.001 * i)
            n = unit(p - v3(0, 1.512, z0 + 0.02))
            k = block("steel", (0.0052, 0.030, 0.03), p, frame(n, (0.16 * s, 1, 0)), 0)
            vents = k if vents is None else vents.join(k)
    face.cut(vents)
    face.bevel(0.0012, 1, 50)
    face.sign("VNS 22", at(-52, 1.640, 0.001), at(-52, 1.640, 0.02) - at(-52, 1.640, 0), 0.013, 0xb9b3a0, 0.45)
    b.add(on(HEAD, face, dense=1.5))
    glass = patch("glass", lambda a, y: at(a, y, -0.0065), (-32, 32), (1.592, 1.633), 14, 3, size=(0.14, 0.04), sharp=80)
    glass.kind, glass.tint = "glass", 0xffd9a8
    b.add(on(HEAD, glass, dense=1.3))
    ring = []
    for x, y in rounded(0.136, 0.041, 0.013, 5):
        a = math.degrees(math.atan2(x, 0.146))
        ring.append(at(a, 1.6125 + y, 0.0008))
    b.add(on(HEAD, tube("steel", ring, 0.0036, 6, True), dense=1.2))
    border = [sheet(-1 + 2 * i / 26, 1) for i in range(27)] + [sheet(1, 1 - 2 * i / 6) for i in range(1, 6)]
    border += [sheet(1 - 2 * i / 26, -1) for i in range(27)] + [sheet(-1, -1 + 2 * i / 6) for i in range(1, 6)]
    b.add(on(HEAD, tube("rubber", [p - unit(p - v3(0, p[1], z0)) * 0.0022 for p in border], 0.0044, 6, True)))
    # A rib from the window to the chin, where it was welded.
    b.add(on(HEAD, patch(paint, lambda a, y: at(a, y, 0.0052 - 0.00030 * a * a), (-4.0, 4.0), (1.472, 1.586), 4, 8, 0.006, 0.0008, (0.02, 0.11))))
    for a in (-72, -54, -36, -18, 0, 18, 36, 54, 72):
        for y in (top(a) - 0.0085, low(a) + 0.0085):
            p, q = at(a, y, 0.0), at(a, y, 0.02)
            if a or y > 1.6:
                b.add(on(HEAD, screw(p, q - p, 0.0040, high=0.0022)))
    for s in (1, -1):
        # The hinge at the temple with its arm.
        hub = v3(s * 0.139, 1.662, 0.010)
        turn = np.stack([Z, X * s, np.cross(Z, X * s)])
        b.add(on(HEAD, lathe("steel", [(0.026, -0.016), (0.026, 0.004), (0.023, 0.008), (0.012, 0.008), (0.011, 0.012), (0.0001, 0.012)], 22, turn, hub, 35, (False, False)), dense=1.1))
        for i in range(4):
            g = i / 4 * TAU + 0.5
            b.add(on(HEAD, screw(hub + v3(s * 0.008, math.sin(g) * 0.0175, math.cos(g) * 0.0175), X * s, 0.0032)))
        b.add(on(HEAD, *lamp(hub + X * s * 0.0122, X * s, lamp_color, 0.0052, long=0.0042), dense=1.2))
        q = at(s * 73, 1.655, 0.006)
        mid = (hub + q) / 2 + v3(s * 0.004, 0, 0)
        b.add(on(HEAD, block("steel", (0.007, 0.022, np.linalg.norm(q - hub) + 0.016), mid, frame(q - hub), 0.002, 1)))
    # The lamp over the slit, under a small steel roof.
    p, n = at(0, 1.6535, 0.0045), unit(at(0, 1.6535, 0.02) - at(0, 1.6535))
    axes = frame(n)
    b.add(on(HEAD, block(paint, (0.056, 0.0170, 0.012), p + n * 0.004, axes, 0.003, 2), dense=1.2))
    b.add(on(HEAD, *lampbar(p + n * 0.0098 - Y * 0.0004, n, X, lamp_color, (0.030, 0.0056), "steel"), dense=1.3))
    b.add(on(HEAD, block(paint, (0.050, 0.0030, 0.013), p + n * 0.0140 + Y * 0.0080, axes, 0.0010, 1)))


def gorget(b, color, high=0.0, plates=True, wear=0.7, soft_=0x1b1c1d, lead=40):
    """A stiff collar that stands around the neck and the lower half of the helmet, open in front."""
    def at(g, v, lift=0.0):
        a = math.radians(g)
        s, c = math.sin(a), math.cos(a)
        back = smooth((abs(((g + 180) % 360) - 180) - 40) / 100)
        rx, rz = 0.128 + 0.034 * v + lift, 0.112 + 0.034 * v + lift
        base = 1.408 + 0.010 * abs(s) + 0.014 * back
        tall = 0.052 + high * 0.5 + (0.040 + high * 0.5) * back
        return v3(s * rx, base + tall * v, -0.018 + c * rz)
    ring = patch(("cordura", {"color": soft_, "fold": 0.9}), lambda g, v: at(g, v, 0.0), (lead, 360 - lead), (-0.30, 1.0), 40, 6, size=(0.8, 0.1), sharp=60)
    ring.thick(0.014, True).bevel(0.005, 2, 50)
    b.add(on(CHEST, ring))
    b.add(on(CHEST, tube("rubber", [at(lead + (360 - 2 * lead) * i / 44, 1.0, -0.006) + Y * 0.001 for i in range(45)], 0.0060, 6)))
    if plates:
        paint = shell_paint(color, wear, "dark" if color > 0x606060 else "metal", [("v", 0.014)])
        for mid, half, lift in ((180, 46, 0.0095), (104, 40, 0.0055), (256, 40, 0.0055)):
            p = patch(paint, lambda g, v, l=lift: at(g, v, l), (mid - half, mid + half), (0.08, 0.90), 16, 6, 0.0040, 0.0012, (0.22, 0.08))
            if mid == 180:
                p.sign("VNS", at(180, 0.52, lift), (0, 0, -1), 0.026, 0xb9b3a0, 0.45)
            b.add(on(CHEST, p, dense=1.1))
            for g in (mid - half + 7, mid + half - 7):
                q, r = at(g, 0.5, lift), at(g, 0.5, lift + 0.02)
                b.add(on(CHEST, screw(q, r - q, 0.0050, high=0.0025)))
    for s in (1, -1):
        # Clamps that hold it to the vest.
        q = at(s * (lead + 6), 0.2, 0.004)
        b.add(on(CHEST, buckle(q, q - v3(0, q[1], -0.018), (s * 0.3, -1, 0.1), 0.026)))


def chestplate(b, color, wear=0.8, text="VNS 22", w=0.270, h=0.176, y=1.302, under="metal", small="CLASS IV", glow=None):
    """A plate over the heart, on webbing that runs over the shoulders and round the ribs."""
    at = b.all.flat((0, y, 0.12), (0, 0.06, 1), Y, (w / 2, h / 2), 2)
    paint = shell_paint(color, wear, under, [("v", 0.040), ("u", w * 0.24), ("u", w * 0.76)], scratch=1.0)
    s = soft(w, h, 0.42, 0.70, 1.0, 0.012)
    b.add(on(CHEST, plate(("cordura", {"fold": 0.5}), at, soft(w + 0.016, h + 0.014, 0.42, 0.72, 1.0, 0.012), 0.010, 0.001, 12, 8, 0.003)))
    p = plate(paint, at, s, 0.0050, 0.0110, 18, 12, 0.0016, crown=0.007)
    if text:
        q = at(w * 0.27, h * 0.20, 0.02)
        p.sign(text, q, at(w * 0.27, h * 0.20, 0.04) - q, 0.021, 0xb9b3a0, 0.45)
        q = at(-w * 0.25, -h * 0.30, 0.02)
        p.sign(small, q, at(-w * 0.25, -h * 0.30, 0.04) - q, 0.0095, 0xb9b3a0, 0.45)
    b.add(on(CHEST, p, dense=1.2))
    if glow:
        q = at(-w * 0.27, h * 0.20, 0.0185)
        out = unit(at(-w * 0.27, h * 0.20, 0.04) - q)
        b.add(on(CHEST, *lampbar(q, out, np.cross(Y, out), glow, (0.024, 0.0062)), dense=1.2))
    b.add(on(CHEST, trim("rubber", at, s, 0.0135, 0.0030, 36)))
    b.add(on(CHEST, plate(paint, lambda x, z, l: at(x, z + 0.004, l), soft(0.052, h * 0.74, 0.3, 0.75, 1.0), 0.0045, 0.0215, 6, 10, 0.0014, crown=0.002)))
    for x, z in ((-0.36, 0.36), (0.36, 0.36), (-0.42, -0.34), (0.42, -0.34)):
        k = 0.80 if z > 0 else 1.0
        q, r = at(x * w * k, z * h, 0.0165), at(x * w * k, z * h, 0.03)
        b.add(on(CHEST, screw(q, r - q, 0.0062, high=0.0032)))
    for side_ in (1, -1):
        path, normals = [], []
        for x, yy, z in ((0.074, y + h * 0.38, 0.17), (0.080, 1.400, 0.11), (0.086, 1.432, 0.04), (0.088, 1.440, -0.03), (0.086, 1.415, -0.10), (0.082, 1.360, -0.15)):
            q, n, _ = b.all.nearest(v3(x * side_, yy, z))
            path.append(q + n * 0.004)
            normals.append(n)
        path, normals = curve(path, 4), [unit(k) for k in curve(normals, 4)]
        b.add(on("skin", strap("webbing", path, normals, 0.036, 0.0026)))
        b.add(on("skin", buckle(path[3] + normals[3] * 0.002, normals[3], path[3] - path[4], 0.036)))


def thigh(b, color, wear=0.75, big=1.0, twin=True, under="metal", turn=4):
    """A plate on the front of the thigh, on two straps."""
    place = sleeve(b, (THIGH, CALF), reach=(0.05, 0.80))
    at = on_limb(place, turn, 0.37)
    paint = shell_paint(color, wear, under, [("v", 0.044), ("u", 0.059)])
    s = soft(0.118 * big, 0.200, 0.45, 1.08, 0.86, 0.006)
    b.add(on(THIGH, plate(("cordura", {"fold": 0.5}), at, soft(0.130 * big, 0.214, 0.45, 1.08, 0.86, 0.006), 0.006, 0.0008, 10, 12, 0.002), twin=twin))
    b.add(on(THIGH, plate(paint, at, s, 0.0042, 0.0085, 14, 16, 0.0012, crown=0.005), twin=twin, dense=1.1))
    b.add(on(THIGH, trim("rubber", at, s, 0.0100, 0.0025), twin=twin))
    b.add(on(THIGH, plate(paint, lambda x, y, l: at(x, y + 0.046, l), soft(0.082 * big, 0.070, 0.4, 1.1, 0.8), 0.0040, 0.0165, 8, 6, 0.0012, crown=0.002), twin=twin))
    for t in (0.22, 0.52):
        b.add(on(THIGH, band("webbing", place, t, 0.030, 0.002, 0.0019, (turn + 48, turn + 312), 26, 0.0, 0.0015), twin=twin))
        p = place(turn + 84, t, 0.004)
        b.add(on(THIGH, buckle(p, p - place(turn + 264, t), place(turn + 88, t) - place(turn + 80, t), 0.028), twin=twin))
    for x, y in ((-0.38, 0.38), (0.38, 0.38), (-0.32, -0.40), (0.32, -0.40)):
        q, r = at(x * 0.118 * big, y * 0.200, 0.0128), at(x * 0.118 * big, y * 0.200, 0.03)
        b.add(on(THIGH, screw(q, r - q, 0.0048, high=0.0024), twin=twin))


def shin(b, color, wear=0.95, big=1.0, twin=True, under="metal"):
    """A guard from below the knee to the instep, dented and dirty."""
    place = sleeve(b, (CALF, FOOT), reach=(0.12, 1.0), order=3)
    at = on_limb(place, 2, 0.56)
    paint = shell_paint(color, wear, under, [("v", 0.050), ("v", 0.216)], scratch=1.1, dirt=1.3)
    s = soft(0.110 * big, 0.272, 0.55, 1.10, 0.74, 0.010)
    b.add(on(CALF, plate(("cordura", {"fold": 0.4}), at, soft(0.122 * big, 0.284, 0.55, 1.10, 0.76, 0.010), 0.007, 0.0008, 10, 14, 0.002), twin=twin))
    b.add(on(CALF, plate(paint, at, s, 0.0045, 0.0095, 14, 20, 0.0013, crown=0.005), twin=twin, dense=1.1))
    b.add(on(CALF, trim("rubber", at, s, 0.0110, 0.0026, 36), twin=twin))
    b.add(on(CALF, plate(paint, lambda x, y, l: at(x, y + 0.012, l), soft(0.034 * big, 0.214, 0.3, 1.1, 0.7), 0.0050, 0.0170, 6, 14, 0.0014, crown=0.003), twin=twin))
    for t in (0.26, 0.78):
        b.add(on(CALF, band("webbing", place, t, 0.028, 0.002, 0.0019, (52, 316), 26, 0.0, 0.0015), twin=twin))
        p = place(96, t, 0.004)
        b.add(on(CALF, buckle(p, p - place(276, t), place(100, t) - place(92, t), 0.026), twin=twin))


def elbow(b, color, wear=0.95, big=1.0, twin=True, under="metal"):
    """A cap on the elbow."""
    place = sleeve(b, (UPPER, HAND), reach=(0.20, 0.85), order=3)
    at = on_limb(place, 150, 0.525)
    joint = [(UPPER, 0.45), (FORE, 0.55)]
    paint = ("coated", {"color": color, "wear": wear, "under": under, "scratch": 1.2, "dirt": 1.0})
    s = soft(0.090 * big, 0.100 * big, 0.75, 0.9, 0.9)
    b.add(on(joint, plate("rubber", at, soft(0.106 * big, 0.118 * big, 0.75, 0.9, 0.9), 0.006, 0.001, 10, 10, 0.002), twin=twin))
    b.add(on(joint, plate(paint, at, s, 0.0045, 0.0075, 12, 12, 0.0014, crown=0.012), twin=twin))


def engine(b, color, lamp_color, wear=0.85):
    """The power for a heavy suit: a case between two bottles, valves, a gauge, a frame of tubes."""
    at = b.all.flat((0, 1.200, -0.16), (0, 0.02, -1), Y, (0.13, 0.14), 1)
    ax = at.axes
    base = at(0, 0, 0.0)
    P = lambda x, y, z: base + ax[0] * x + ax[1] * y + ax[2] * z
    paint = ("coated", {"color": color, "wear": wear, "scratch": 1.1})
    b.add(on(CHEST, block("cordura", (0.250, 0.300, 0.020), P(0, 0, 0.0), ax, 0.008, 2)))
    w, h, d = 0.128, 0.270, 0.058
    case = extrude(paint, [(-w / 2, -h / 2 + 0.018), (-w / 2 + 0.016, -h / 2), (w / 2 - 0.016, -h / 2), (w / 2, -h / 2 + 0.018), (w / 2, h / 2 - 0.028), (w / 2 - 0.024, h / 2), (-w / 2 + 0.024, h / 2), (-w / 2, h / 2 - 0.028)],
                   d, ax, P(0, 0, 0.010 + d / 2), 0.0050, 2)
    case.cut(row(block("polymer", (0.090, 0.0070, 0.024), P(0, -0.104, 0.010 + d), ax, 0), ax[1] * 0.0150, 5))
    case.cut(block("polymer", (0.070, 0.050, 0.010), P(0, 0.030, 0.010 + d), ax, 0))
    case.sign("VNS 22", P(0, 0.112, 0.010 + d), ax[2], 0.019, 0xb9b3a0, 0.5)
    case.sign("DANGER 300 BAR", P(0, -0.022, 0.010 + d), ax[2], 0.0085, 0xd8b23a, 0.4)
    b.add(on(CHEST, case, dense=1.1))
    b.add(on(CHEST, row(block("steel", (0.088, 0.0018, 0.008), P(0, -0.1005, 0.010 + d - 0.006), ax, 0), ax[1] * 0.0150, 5)))
    # A gauge and the lamp lie in the hollow of the lid.
    c = P(-0.016, 0.030, 0.010 + d - 0.005)
    turn = np.stack([ax[0], ax[2], np.cross(ax[0], ax[2])])
    b.add(on(CHEST, lathe("steel", [(0.0165, -0.001), (0.0165, 0.0060), (0.0140, 0.0068), (0.0136, 0.0040)], 20, turn, c, 35, (False, False))))
    dial = lathe("glass", [(0.0138, 0.0040), (0.007, 0.0046), (0.0001, 0.0048)], 16, turn, c, 70, (False, False))
    dial.kind = "glass"
    b.add(on(CHEST, dial, dense=1.4))
    b.add(on(CHEST, *lampbar(P(0.020, 0.036, 0.010 + d - 0.0042), ax[2], ax[0], lamp_color, (0.018, 0.0070), "steel"), dense=1.2))
    for x, y in ((-0.052, 0.094), (0.052, 0.094), (-0.052, -0.124), (0.052, -0.124)):
        b.add(on(CHEST, screw(P(x, y, 0.010 + d), ax[2], 0.0052, high=0.0025)))
    for s in (1, -1):
        r, x, z = 0.0400, s * 0.105, 0.052
        up = np.stack([ax[0], ax[1], ax[2]])
        bottle = lathe(("coated", {"color": 0x4a4437 if s > 0 else 0x39403a, "wear": 1.0, "scratch": 1.3}), [(0.012, -0.142), (0.030, -0.138), (r, -0.120), (r, 0.090), (0.034, 0.112), (0.018, 0.126), (0.014, 0.130), (0.014, 0.140)], 22, up, P(x, 0, z), 40)
        bottle.sign("AIR" if s > 0 else "CO2", P(x, 0.030, z + r), ax[2], 0.020, 0xb9b3a0, 0.5)
        b.add(on(CHEST, bottle, dense=0.9))
        for y in (-0.070, 0.052):
            ring = [P(x + math.cos(a) * (r + 0.0016), y, z + math.sin(a) * (r + 0.0016)) for a in (i / 24 * TAU for i in range(24))]
            out = [ax[0] * math.cos(i / 24 * TAU) + ax[2] * math.sin(i / 24 * TAU) for i in range(24)]
            b.add(on(CHEST, strap("webbing", ring, out, 0.026, 0.0020, close=True)))
        # Valve with a hand wheel.
        b.add(on(CHEST, rod("steel", P(x, 0.138, z), P(x, 0.166, z), 0.0095, None, 10, 0.0015)))
        wheel = [P(x + math.cos(a) * 0.0185, 0.172, z + math.sin(a) * 0.0185) for a in (i / 18 * TAU for i in range(18))]
        b.add(on(CHEST, tube(("coated", {"color": 0x6a1f17, "wear": 1.0}), wheel, 0.0036, 6, True)))
        for i in range(3):
            a = i / 3 * math.pi
            b.add(on(CHEST, rod("steel", P(x + math.cos(a) * 0.018, 0.172, z + math.sin(a) * 0.018), P(x - math.cos(a) * 0.018, 0.172, z - math.sin(a) * 0.018), 0.0022, None, 6)))
        # Hose from the valve round the collar to the jaw.
        start, goal = P(x, 0.152, z - 0.010), v3(s * 0.112, 1.532, 0.074)
        path = curve([start, start + v3(s * 0.006, 0.018, 0.026), v3(s * 0.176, 1.420, -0.070), v3(s * 0.190, 1.440, 0.010), v3(s * 0.160, 1.478, 0.062), goal], 7)
        k = 0.0075
        b.add(on(between(CHEST, HEAD, (s * 0.186, 1.438, 0.012), tuple(goal)), tube(("rubber", {"ribs": 0.007}), path, lambda t: k + 0.0011 * math.sin(t * 260), 8)))
        b.add(on(HEAD, rod("steel", goal + v3(s * 0.010, -0.010, -0.004), goal + v3(-s * 0.012, 0.012, 0.006), 0.0110, None, 12, 0.002)))
    # Guard rails around everything.
    for s in (1, -1):
        path = curve([P(s * 0.060, 0.140, 0.020), P(s * 0.072, 0.168, 0.050), P(s * 0.070, 0.140, 0.086), P(s * 0.066, 0.0, 0.092), P(s * 0.068, -0.120, 0.084), P(s * 0.060, -0.146, 0.030)], 5)
        b.add(on(CHEST, tube(("steel", {"wear": 1.0}), path, 0.0058, 8)))
    b.add(on(CHEST, rod(("steel", {"wear": 1.0}), P(-0.070, 0.150, 0.080), P(0.070, 0.150, 0.080), 0.0052, None, 8)))


def dome(b, color, lamp_color, wear=0.55, number="07"):
    """A closed helmet with one mirrored visor from the forehead to the chin."""
    z0, y0 = 0.012, 1.612

    def at(a, y, lift=0.0):
        g = math.radians(a)
        s, c = math.sin(g), math.cos(g)
        t = (y - y0) / (0.168 if y > y0 else 0.170)
        k = max(0.0, 1 - abs(t) ** (2.5 if t > 0 else 3.0)) ** (1 / 2.5)
        jaw = smooth((1.545 - y) / 0.08)
        e = (abs(s) ** 2.2 + abs(c) ** 2.2) ** (-1 / 2.2)
        rx = 0.127 * k - 0.006 * jaw
        rz = (0.150 if c > 0 else 0.146) * k - (0.0 if c > 0 else 0.020) * jaw
        return v3(s * e * (rx + lift), y + lift * (1 - k), z0 + c * e * (rz + lift))
    paint = ("coated", {"color": color, "wear": wear, "under": "dark", "scratch": 0.9, "dirt": 1.2, "rough": 0.46, "stain": 1.15, "seams": (("v", 0.052), ("v", 0.252))})
    low = 1.470
    body = patch(paint, lambda a, v: at(a, low + (1.7785 - low) * (1 - (1 - v) ** 1.7)), (-180, 180), (0.0, 1.0), 40, 20, size=(0.85, 0.35), sharp=50)
    body.sign(number, at(112, 1.640, 0.001), at(112, 1.640, 0.03) - at(112, 1.640), 0.034, 0x26282b, 0.35)
    body.sign("VNS", at(-112, 1.640, 0.001), at(-112, 1.640, 0.03) - at(-112, 1.640), 0.026, 0x26282b, 0.35)
    b.add(on(HEAD, body, dense=1.1))
    b.add(on(HEAD, tube("rubber", [at(i / 40 * 360, low + 0.001, -0.002) for i in range(40)], 0.0065, 7, True)))
    # The visor bulges out of its frame.
    u, v = (-76, 76), (1.516, 1.690)
    ctr, hu, hv = (v[0] + v[1]) / 2, 76, (v[1] - v[0]) / 2

    def pane(p, q):
        k = (abs(p) ** 5 + abs(q) ** 5) ** (1 / 5) / max(abs(p), abs(q), 1e-6)
        x, y = p / max(k, 1.0), q / max(k, 1.0)
        return at(x * hu, ctr + y * hv * (1 - 0.10 * x * x) + 0.010 * x * x, 0.0045 + 0.0060 * (1 - x ** 4) * (1 - y ** 2))
    glass = grid("glass", pane, 28, 14, size=(0.32, 0.18), sharp=80)
    glass.kind, glass.tint = "glass", 0xdfeaf2
    b.add(on(HEAD, glass, dense=1.2))
    border = []
    for i in range(56):
        a = i / 56 * TAU
        c, s = math.cos(a), math.sin(a)
        m = max(abs(c), abs(s))
        border.append(pane(c / m, s / m))
    b.add(on(HEAD, tube("rubber", border, 0.0050, 7, True), dense=1.2))
    outer = []
    for i in range(56):
        a = i / 56 * TAU
        c, s = math.cos(a), math.sin(a)
        m = max(abs(c), abs(s))
        p = pane(c / m, s / m)
        q = pane(c / m * 0.94, s / m * 0.94)
        outer.append(p + unit(p - q) * 0.0085 - unit(p - v3(0, p[1], z0)) * 0.002)
    b.add(on(HEAD, tube(paint, outer, 0.0052, 7, True)))
    # A flat rib over the skull from the brow to the neck, screwed on, and a cover at the chin.
    path = [(0, 1.700), (0, 1.728), (0, 1.752), (0, 1.769), (0, 1.7782), (180, 1.7782), (180, 1.767), (180, 1.746), (180, 1.718), (180, 1.690)]
    line = [at(a, y, 0.0) if y < 1.778 else v3(0, 1.7795, z0 + (0.022 if a == 0 else -0.022)) for a, y in path]
    line = curve(line, 4)
    hub = v3(0, 1.62, z0)
    outs = [unit((p - hub) * [0, 1, 1]) for p in line]
    b.add(on(HEAD, strap(shell_paint(color, 0.9, "dark"), [p + n * 0.001 for p, n in zip(line, outs)], outs, 0.034, 0.0050, 0.0014)))
    for i in (2, len(line) // 2 - 6, len(line) // 2 + 6, len(line) - 3):
        b.add(on(HEAD, screw(line[i] + outs[i] * 0.0062, outs[i], 0.0044, high=0.002)))
    chin = patch("polymer", lambda a, y: at(a, y, 0.0050), (-27, 27), (1.4815, 1.5045), 12, 4, 0.004, 0.0012, (0.12, 0.022))
    chin.cut(row(block("polymer", (0.0042, 0.013, 0.02), at(0, 1.4925, 0.004) + X * -0.0405, None, 0), X * 0.0090, 10))
    b.add(on(HEAD, chin))
    for s in (1, -1):
        # Ear: a disc with bolts, and a clamp.
        hub, n = at(s * 97, 1.590, 0.001), v3(s, 0, -0.10)
        n = unit(n)
        turn = np.stack([unit(np.cross(Y, n)), n, np.cross(unit(np.cross(Y, n)), n)])
        b.add(on(HEAD, lathe("polymer", [(0.034, -0.012), (0.034, 0.006), (0.030, 0.011), (0.021, 0.011), (0.0195, 0.0075), (0.012, 0.0075), (0.011, 0.012), (0.0001, 0.012)], 26, turn, hub, 35, (False, False)), dense=1.1))
        for i in range(5):
            g = i / 5 * TAU
            b.add(on(HEAD, screw(hub + n * 0.0110 + turn[0] * math.cos(g) * 0.0255 + turn[2] * math.sin(g) * 0.0255, n, 0.0032)))
    # The lamp on the left temple, and one at the back.
    p, q = at(88, 1.700, 0.0), at(88, 1.700, 0.03)
    n = unit(q - p + v3(0, 0, 0.012))
    b.add(on(HEAD, block("polymer", (0.052, 0.020, 0.016), p + n * 0.004, frame(n), 0.0035, 2), dense=1.2))
    b.add(on(HEAD, *lampbar(p + n * 0.0120, n, np.cross(Y, n), lamp_color, (0.034, 0.0066)), dense=1.2))
    p, q = at(180, 1.665, 0.0), at(180, 1.665, 0.03)
    n = unit(q - p)
    b.add(on(HEAD, block("polymer", (0.060, 0.030, 0.018), p + n * 0.005, frame(n), 0.004, 2)))
    b.add(on(HEAD, *lampbar(p + n * 0.0140, n, np.cross(Y, n), lamp_color, (0.030, 0.0066)), dense=1.2))
    return at


# ------------------------------------------------------------------ cloth, leather, lenses

def folds(g, r, seed=0.0):
    """How far cloth stands off, -1 to 1: folds that run outwards and open towards the edge."""
    return (math.sin(g * 7 + seed) * 0.5 + math.sin(g * 13 + 1.7 + seed * 2) * 0.32 + math.sin(g * 23 + r * 3 + seed) * 0.18) * r


def mantle(b, color, reach, columns=46, rows=9, seed=3, ragged=0.22, lift=0.007, wave=0.010, fold=1.3):
    """Cloth that hangs from the neck over the shoulders. `reach` says how far, from the angle
    in degrees (0 in front). Every line of threads creeps outwards over what is below it."""
    rng = np.random.default_rng(seed)
    lines = []
    for i in range(columns):
        turn = i / columns * 360
        g = math.radians(turn)
        out = v3(math.sin(g), 0, math.cos(g))
        jag = 1 + ragged * (rng.random() - 0.5) * 2 * (1.0 if i % 3 else 1.5)
        step = reach(turn) * jag / rows
        p = v3(0.080 * math.sin(g), 1.462, -0.014 + 0.078 * math.cos(g))
        line = [p]
        for _ in range(rows):
            q, n, _ = b.all.nearest(p)
            if (p - q) @ n < 0:
                n = -n
            pull = unit(out * 0.85 + v3(0, -0.62, 0))
            ahead = unit(pull - n * min(0.0, pull @ n) - n * max(0.0, pull @ n) * 0.6)
            p = p + ahead * step
            q, n, _ = b.all.nearest(p)
            gap = (p - q) @ n
            if gap < lift:
                p = q + n * lift
            line.append(p)
        lines.append(line)
    at = np.array(lines)
    for _ in range(5):
        soft_ = (np.roll(at, 1, 0) + np.roll(at, -1, 0) + at * 2) / 4
        soft_[:, 1:-1] = soft_[:, 1:-1] * 0.6 + (soft_[:, 2:] + soft_[:, :-2]) * 0.2
        at[:, 1:-1] = soft_[:, 1:-1]
        at[:, -1] = at[:, -1] * 0.8 + soft_[:, -1] * 0.2
        for i in range(columns):
            for j in range(1, rows + 1):
                q, n, _ = b.all.nearest(at[i, j])
                gap = (at[i, j] - q) @ n
                if gap < lift:
                    at[i, j] = q + n * lift
    for i in range(columns):
        for j in range(rows + 1):
            q, n, _ = b.all.nearest(at[i, j])
            at[i, j] += n * wave * (0.45 + 0.55 * folds(i / columns * TAU, j / rows, seed)) * min(1.0, j / 3)
    f = grid(("cordura", {"color": color, "fold": fold, "dirt": 1.2}), lambda u, v: at[int(round((u + 1) / 2 * columns)) % columns, int(round((v + 1) / 2 * rows))],
             columns, rows, size=(1.1, 0.30), closed=True, flip=True, sharp=70)
    return f.thick(0.0030, True)


def cowl(b, color, reach, seed=1, deep=0.128, wide=0.118, top=1.782, columns=56, crown=8, sides=9, cape=13, fold=1.0, ragged=0.16, frames=70, paint=None, cord=True):
    """A hood with a cape in one piece. It is cut like a real one, two halves with a seam over the
    crown, hung over the head and dropped. `reach(turn)` says how long the cape is, `turn` in
    degrees, 0 in front."""
    rng = np.random.default_rng(seed)
    jag = [1 + ragged * (rng.random() - 0.6) for _ in range(columns + 1)]

    def around(s):
        """The hood from above: a U that is open in front. Returns x, z and the way outwards."""
        a = abs(s) * 1.0
        g = a * math.pi * 0.62
        x = wide * min(1.0, math.sin(min(g, math.pi / 2)) ** 0.8)
        z = -0.150 + 0.115 * (1 - math.cos(min(g, math.pi / 2)))
        if g > math.pi / 2:
            z = -0.035 + (deep + 0.035) * (g - math.pi / 2) / (math.pi * 0.12)
        turn = 180 - a * 176
        return (x if s >= 0 else -x), z, turn * (1 if s >= 0 else -1)
    rows, pins = [], []
    neck, brow = 1.462, 1.655
    for j in range(cape, 0, -1):
        line = []
        for i in range(columns + 1):
            s = -1 + 2 * i / columns
            x, z, turn = around(s)
            g = math.radians(turn)
            out = v3(math.sin(g), 0, math.cos(g))
            low = 0.70 + 0.30 * min(1.0, abs(z + 0.02) / 0.10)
            base = v3(x * 0.86, neck + 0.030, min(z, 0.085) * low)
            line.append(base + out * reach(abs(turn)) * jag[i] * j / cape + v3(0, 0.012 * math.sin(i * 1.9) * j / cape, 0))
        rows.append(line)
        pins += [0.0] * (columns + 1)
    for j in range(sides + 1):
        t = j / sides
        line = []
        for i in range(columns + 1):
            s = -1 + 2 * i / columns
            x, z, _ = around(s)
            low = 0.70 + 0.30 * min(1.0, abs(z + 0.02) / 0.10)
            k = smooth(t * 1.4)
            line.append(v3(x * (0.86 + 0.14 * k), neck + 0.030 + (brow - neck - 0.030) * t, min(z, 0.085) * low * (1 - k) + z * k))
            pins.append(0.0)
        rows.append(line)
    for j in range(1, crown + 1):
        t = j / crown * math.pi / 2
        line = []
        for i in range(columns + 1):
            s = -1 + 2 * i / columns
            x, z, _ = around(s)
            ridge = top - 0.30 * max(0.0, -z - 0.03) ** 1.25 - 0.10 * max(0.0, z - 0.06)
            line.append(v3(x * math.cos(t) if j < crown else 0.0, brow + (ridge - brow) * math.sin(t), z))
            # The hem over the brow stands by itself, it has a wire in it.
            pins.append(1.0 if abs(s) > 0.985 else 0.0)
        rows.append(line)
    at = np.array(rows)
    many = len(rows)
    f = grid(paint or ("cordura", {"color": color, "fold": fold, "dirt": 1.1, "mud": 0.10, "hems": (("v", 0.014), ("v", 0.612), ("u", 0.014), ("u", 0.886), ("v", 0.33))}), lambda u, v: at[int(round((v + 1) / 2 * (many - 1)))][int(round((u + 1) / 2 * columns))],
             columns, many - 1, size=(0.9, 0.62), sharp=80)
    # The outside has to look outwards.
    p = np.asarray(f.points)
    out = sum(np.cross(p[q[1]] - p[q[0]], p[q[2]] - p[q[0]]) @ (p[q[0]] - v3(0, 1.45, -0.02)) for q in f.faces)
    if out < 0:
        n = 0
        flow = []
        for q in f.faces:
            flow += list(f.flow[n:n + len(q)])[::-1]
            n += len(q)
        f.faces, f.flow = [q[::-1] for q in f.faces], flow
    # Pouches and cables would catch the hem, so it falls on body, head and what `lay` names.
    drape(f, [b.cloth, b.head] + b.under, pins, frames, 0.007, 0.5, 0.0004)
    # Threads do not break at an angle: even out what the coarse net leaves.
    beside = [set() for _ in f.points]
    for q in f.faces:
        for i in range(len(q)):
            beside[q[i]].update((q[i - 1], q[(i + 1) % len(q)]))
    points = np.array(f.points)
    for _ in range(3):
        middle = np.array([points[list(k)].mean(0) for k in beside])
        off = np.linalg.norm(points - middle, axis=1, keepdims=True)
        points = points + (middle - points) * np.clip(0.4 + off / 0.02, 0, 0.95)
    f.points = points
    f.mod("DECIMATE", ratio=0.6)
    cloth = f.thick(0.0030, True)
    # Above the collar the head carries it, on the shoulders the body.
    b.add(on(("over", 1.480, 1.570, HEAD), cloth))
    return cloth


def halfmask(b, tint=0x17181a):
    """A mask over mouth and nose with two flat filters."""
    z0 = 0.018

    def around(a, y, lift=0.0):
        g = math.radians(a)
        s, c = math.sin(g), math.cos(g)
        chin = smooth((1.545 - y) / 0.075)
        nose = math.exp(-(a / 20) ** 2) * smooth((y - 1.52) / 0.06)
        k = (abs(s) ** 2.2 + abs(c) ** 2.2) ** (-1 / 2.2)
        return v3(s * k * (0.081 - 0.014 * chin + lift), y, z0 + c * k * (0.118 - 0.040 * chin ** 2 + 0.012 * nose + lift))

    def face(u, v):
        a = u * (86 - 8 * v)
        y = 1.476 + (1.588 - 1.476) * (v + 1) / 2 - 0.030 * abs(u) ** 2 * (v + 1) / 2 + 0.018 * abs(u) ** 3 * (1 - v) / 2
        p = around(a, y, 0.004)
        close = smooth((abs(u) - 0.6) / 0.4)
        if close:
            q, _, _ = b.head.nearest(p)
            p = p + (q + unit(q - v3(0, q[1], z0)) * 0.002 - p) * close
        return p
    b.add(on(HEAD, grid(("rubber", {"color": tint}), face, 28, 14, size=(0.24, 0.11), sharp=60).thick(0.003)))
    edge = [face(-1 + 2 * i / 24, 1) for i in range(25)] + [face(1 - 2 * i / 24, -1) for i in range(25)]
    b.add(on(HEAD, tube("rubber", edge, 0.0036, 6, True)))
    for s in (1, -1):
        out = unit((0.72 * s, -0.22, 0.62))
        at = around(44 * s, 1.530, 0.002)
        side_ = unit(np.cross(out, Y))
        turn = np.stack([side_, out, np.cross(side_, out)])
        b.add(on(HEAD, lathe("polymer", [(0.022, -0.010), (0.022, 0.008), (0.0385, 0.010), (0.0400, 0.013), (0.0400, 0.021), (0.0380, 0.0235), (0.0300, 0.0240), (0.0290, 0.0225), (0.0120, 0.0225), (0.0110, 0.0245), (0.0001, 0.0248)],
                             26, turn, at, 35, (False, False)), dense=1.2))
    c = around(0, 1.527, 0.004)
    way = unit((0, -0.32, 1))
    b.add(on(HEAD, lathe("polymer", [(0.021, -0.008), (0.021, 0.009), (0.018, 0.0125), (0.012, 0.0125), (0.011, 0.010), (0.0001, 0.010)], 22, np.stack([X, way, np.cross(X, way)]), c, 35, (False, False)), dense=1.2))
    for s in (1, -1):
        for y0, y1 in ((1.560, 1.600), (1.512, 1.520)):
            path, normals = [], []
            for i in range(9):
                p, _, _ = b.head.nearest(around((74 + i * 12) * s, y0 + (y1 - y0) * i / 8, 0.002))
                o = unit(p - v3(0, p[1], z0))
                path.append(p + o * 0.003)
                normals.append(o)
            b.add(on(HEAD, strap("webbing", path, normals, 0.015, 0.0015)))
    return around


def lens(at, out, r, long, glow, body="polymer", ring="steel", up=(0, 1, 0)):
    """A camera: a tube with ribs and a bezel, thick glass, and deep in it a dim light."""
    side_ = unit(np.cross(out, up))
    turn = np.stack([side_, unit(out), np.cross(side_, unit(out))])
    at, out = np.asarray(at, float), unit(out)
    parts = [lathe(body, [(r * 0.90, 0.0), (r * 0.98, long * 0.12), (r * 0.98, long * 0.34), (r * 0.88, long * 0.37), (r * 0.88, long * 0.43), (r * 0.98, long * 0.46), (r * 0.98, long * 0.54), (r * 0.88, long * 0.57), (r * 0.88, long * 0.63), (r * 1.02, long * 0.66), (r * 1.02, long * 0.86)], 18, turn, at, 35, (True, False)),
             lathe(ring, [(r * 1.02, long * 0.86), (r * 1.12, long * 0.88), (r * 1.12, long), (r * 0.98, long * 1.01), (r * 0.90, long * 0.95), (r * 0.86, long * 0.88)], 20, turn, at, 30, (False, False))]
    eye = lathe("glass", [(r * 0.88, long * 0.90), (r * 0.62, long * 0.955), (r * 0.30, long * 0.985), (0.0001, long * 0.992)], 18, turn, at, 80, (False, False))
    eye.kind, eye.tint = "glass", glow
    parts.append(eye)
    return parts


def spider(b, color):
    """Four tubes of a night sight on a bridge, two ahead and two to the sides."""
    y, z = 1.6145, 0.112
    b.add(on(HEAD, block("polymer", (0.150, 0.034, 0.028), (0, y + 0.004, z), None, 0.006, 2), dense=1.2))
    b.add(on(HEAD, block(("coated", {"color": 0x2a2b2e, "wear": 0.9}), (0.046, 0.030, 0.040), (0, y + 0.030, z - 0.004), None, 0.005, 2)))
    b.add(on(HEAD, block("steel", (0.018, 0.040, 0.014), (0, y + 0.052, z - 0.010), None, 0.002, 1)))
    for s in (1, -1):
        b.add(on(HEAD, *lens((s * 0.0275, y, z + 0.010), (s * 0.03, 0.0, 1), 0.0178, 0.062, color), dense=1.4))
        b.add(on(HEAD, *lens((s * 0.0620, y, z + 0.004), (s * 0.36, 0.0, 1), 0.0178, 0.058, color), dense=1.4))
        b.add(on(HEAD, tube("rubber", curve([(s * 0.050, y + 0.018, z + 0.026), (s * 0.056, y + 0.034, z + 0.010), (s * 0.076, y + 0.034, z - 0.030), (s * 0.086, y + 0.010, z - 0.070)], 5), 0.0026, 6)))
        path, normals = [], []
        for i in range(8):
            a = math.radians(62 + i * 14)
            p, _, _ = b.head.nearest(v3(math.sin(a) * 0.12 * s, 1.632 + 0.002 * i, 0.02 + math.cos(a) * 0.14))
            o = unit(p - v3(0, p[1], 0.015))
            path.append(p + o * 0.0045)
            normals.append(o)
        b.add(on(HEAD, strap("webbing", path, normals, 0.024, 0.0020)))
    # The status light sits on the battery at the left of the bridge.
    b.add(on(HEAD, *lamp((0.0600, y + 0.0225, z + 0.004), unit((0.25, 0.25, 1)), color, 0.0062, long=0.006), dense=1.3))
    b.add(on(HEAD, *lamp((-0.0755, y + 0.0060, z + 0.002), unit((-1, 0.10, 0.45)), color, 0.0044, long=0.0045), dense=1.2))


def rifle(color=0x25272b, glow=0xa77dff):
    """A long rifle with a heavy scope, a silencer and folded legs."""
    coat = ("coated", {"color": color, "wear": 0.7, "scratch": 0.7, "dirt": 0.5, "rough": 0.52})
    parts = []
    body = side(coat, [(-0.090, 0.100), (-0.100, 0.090), (-0.096, 0.050), (-0.044, 0.032), (0.066, 0.032), (0.074, 0.014), (0.142, 0.012), (0.150, 0.036), (0.196, 0.042), (0.196, 0.100)], 0.040, bevel=0.0035, steps=2)
    body.cut(slots((-0.021, 0.082, 0.070), (0.010, 0.0170, 0.084), Z, 1))
    body.sign("VNS LR-3", (0.020, 0.0880, 0.020), X, 0.0080, 0xc9c7bd, 0.3)
    body.sign("8.6 MM  SN 0031", (0.020, 0.0480, 0.000), X, 0.0046, 0xc9c7bd, 0.3)
    parts.append(body)
    parts.append(block(("steel", {"color": 0x7c7e80, "rough": 0.28}), (0.006, 0.0145, 0.082), (-0.0160, 0.082, 0.070), None, 0.001, 1))
    # Bolt with its ball.
    parts.append(rod("steel", (-0.018, 0.080, 0.012), (-0.060, 0.062, 0.004), 0.0042, None, 8))
    parts.append(lathe("steel", [(0.0001, -0.0085), (0.006, -0.006), (0.0085, 0.0), (0.006, 0.006), (0.0001, 0.0085)], 12, None, (-0.063, 0.061, 0.0035), 80, (False, False)))
    for z, y in ((-0.070, 0.066), (0.180, 0.066), (0.010, 0.040), (0.120, 0.034)):
        for s in (1, -1):
            parts.append(screw((s * 0.0202, y, z), X * s, 0.0040, high=0.0014))
    parts += grip()
    parts += trigger()
    parts.append(side(("polymer", {"wear": 0.9}), [(0.086, 0.030), (0.136, 0.030), (0.139, -0.030), (0.146, -0.062), (0.098, -0.072), (0.090, -0.030)], 0.026, bevel=0.003, steps=2))
    # Fore end, slotted, then the free barrel and the silencer.
    around = [(-0.0120, 0.0480), (0.0120, 0.0480), (0.0200, 0.0580), (0.0200, 0.0880), (0.0120, 0.0980), (-0.0120, 0.0980), (-0.0200, 0.0880), (-0.0200, 0.0580)]
    fore = extrude(coat, around, 0.330, None, (0, 0, 0.360), 0.0018, 1)
    holes = slots((0.021, 0.073, 0.224), (0.010, 0.0085, 0.032), Z * 0.044, 7)
    holes.join(slots((-0.021, 0.073, 0.224), (0.010, 0.0085, 0.032), Z * 0.044, 7))
    fore.cut(holes)
    parts.append(fore)
    parts.append(rod("steel", (0, 0.073, 0.520), (0, 0.073, 0.690), 0.0105, 0.0092, 16))
    ahead = np.stack([X, Z, np.cross(X, Z)])
    can = [(0.0120, 0.668), (0.0185, 0.674), (0.0185, 0.700)]
    for i in range(7):
        z = 0.706 + i * 0.024
        can += [(0.0172, z), (0.0172, z + 0.004), (0.0185, z + 0.007), (0.0185, z + 0.020)]
    can += [(0.0185, 0.898), (0.0165, 0.905), (0.0065, 0.905), (0.0055, 0.880), (0.0001, 0.880)]
    parts.append(lathe(("coated", {"color": 0x1d1e20, "wear": 0.9, "rough": 0.6}), can, 20, ahead, (0, 0.073, 0), 35, (True, False)))
    # The left hand's place, and legs folded along the fore end.
    parts.append(side("polymer", [(0.214, 0.050), (0.214, 0.040), (0.228, 0.028), (0.244, 0.017), (0.300, 0.024), (0.326, 0.040), (0.326, 0.050)], 0.030, bevel=0.0055, steps=2))
    parts.append(block("steel", (0.034, 0.018, 0.024), (0, 0.044, 0.498), None, 0.003, 1))
    for s in (1, -1):
        parts.append(rod("steel", (s * 0.017, 0.040, 0.494), (s * 0.021, 0.036, 0.352), 0.0062, 0.0050, 10, 0.001))
        parts.append(rod("rubber", (s * 0.021, 0.036, 0.352), (s * 0.0215, 0.0355, 0.334), 0.0080, 0.0070, 10, 0.002))
    # Stock with a hole for the thumb, a cheek rest on two pillars.
    stock = side(("polymer", {"color": 0x1c1d20, "wear": 0.8}), [(-0.092, 0.092), (-0.226, 0.090), (-0.232, -0.026), (-0.212, -0.030), (-0.176, 0.006), (-0.120, 0.036), (-0.092, 0.040)], 0.036, bevel=0.0055, steps=2)
    stock.cut(side("polymer", [(-0.206, 0.058), (-0.206, 0.016), (-0.170, 0.030), (-0.140, 0.052)], 0.08, bevel=0))
    parts.append(stock)
    parts.append(side("cordura", [(-0.120, 0.118), (-0.206, 0.117), (-0.206, 0.102), (-0.120, 0.102)], 0.034, bevel=0.005, steps=2))
    for z in (-0.140, -0.186):
        parts.append(rod("steel", (0, 0.086, z), (0, 0.106, z), 0.0050, None, 8))
    pad = side("rubber", [(-0.230, 0.094), (-0.245, 0.090), (-0.249, 0.040), (-0.245, -0.028), (-0.230, -0.034)], 0.035, bevel=0.004, steps=2)
    parts.append(pad)
    parts += rail(0.0995, -0.086, 0.196)
    # The scope: bells, knobs, rings, a cap that has flipped open.
    tube_ = [(0.0180, -0.100), (0.0215, -0.096), (0.0215, -0.066), (0.0190, -0.058), (0.0165, -0.048), (0.0165, 0.066), (0.0185, 0.080), (0.0270, 0.106), (0.0270, 0.166), (0.0250, 0.168), (0.0240, 0.158)]
    middle = v3(0, 0.150, 0)
    parts.append(lathe(("coated", {"color": 0x18191b, "wear": 0.8, "rough": 0.5}), tube_, 22, ahead, middle, 35, (True, False)))
    front = lathe("glass", [(0.0242, 0.160), (0.0150, 0.1625), (0.0001, 0.1635)], 20, ahead, middle, 80, (False, False))
    front.kind, front.tint = "glass", glow
    parts.append(front)
    back = lathe("glass", [(0.0176, 0.0985), (0.0001, 0.0995)], 16, np.stack([X, -Z, np.cross(X, -Z)]), middle, 80, (False, False))
    back.kind, back.tint = "glass", glow
    parts.append(back)
    parts.append(lathe("steel", [(0.0120, 0.012), (0.0120, 0.026), (0.0105, 0.028), (0.0001, 0.028)], 16, None, middle + v3(0, 0, 0.010), 35, (False, False)))
    for s in (1, -1):
        parts.append(lathe("steel", [(0.0115, 0.012), (0.0115, 0.025), (0.0100, 0.027), (0.0001, 0.027)], 16, np.stack([Z, X * s, np.cross(Z, X * s)]), middle + v3(0, 0, 0.010), 35, (False, False)))
    for z in (-0.036, 0.050):
        parts.append(lathe("steel", [(0.0195, -0.008), (0.0195, 0.008)], 18, ahead, middle + Z * z, 35))
        parts.append(block("steel", (0.018, 0.034, 0.016), (0, 0.120, z), None, 0.002, 1))
        for s in (1, -1):
            parts.append(screw((s * 0.0205, 0.151, z), X * s, 0.0034))
    parts.append(lathe("rubber", [(0.0280, -0.0020), (0.0280, 0.0020), (0.0001, 0.0024)], 18, frame((0, 0.95, -0.3)) @ np.eye(3), middle + v3(0, 0.030, 0.186), 35, (True, False)))
    return on(GUN, *parts, dense=1.35)


def tubes_case(b, color, lamp_color):
    """What a marksman carries on the back: a round case for the barrel, a small radio."""
    a, c = v3(-0.110, 1.010, -0.185), v3(0.095, 1.400, -0.165)
    way = unit(c - a)
    side_ = unit(np.cross(way, Z))
    turn = np.stack([side_, way, np.cross(side_, way)])
    long = np.linalg.norm(c - a)
    tube_ = lathe(("coated", {"color": color, "wear": 0.9}), [(0.030, 0.0), (0.036, 0.004), (0.036, 0.030), (0.0325, 0.034), (0.0325, long - 0.060), (0.036, long - 0.056), (0.036, long - 0.006), (0.031, long)], 20, turn, a, 35)
    b.add(on(CHEST, tube_))
    b.lay(tube_)
    for t in (0.24, 0.72):
        p = a + way * long * t
        ring = [p + side_ * math.cos(g) * 0.0345 + turn[2] * math.sin(g) * 0.0345 for g in (i / 20 * TAU for i in range(20))]
        out = [side_ * math.cos(g) + turn[2] * math.sin(g) for g in (i / 20 * TAU for i in range(20))]
        b.add(on(CHEST, strap("webbing", ring, out, 0.028, 0.0020, close=True)))
        b.add(on(CHEST, buckle(p - Z * 0.037, -Z, side_, 0.028)))
    at = b.all.flat((-0.050, 1.300, -0.12), (0, 0.05, -1), Y, (0.05, 0.05), 1)
    base, ax = at(0, 0, 0.0), at.axes
    P = lambda x, y, z: base + ax[0] * x + ax[1] * y + ax[2] * z
    b.add(on(CHEST, block(("coated", {"color": color, "wear": 0.8}), (0.090, 0.130, 0.042), P(0, 0, 0.024), ax, 0.006, 2)))
    b.add(on(CHEST, *lampbar(P(0.018, 0.040, 0.0458), ax[2], ax[0], lamp_color, (0.022, 0.006)), dense=1.2))
    b.add(on(CHEST, row(block("polymer", (0.060, 0.0030, 0.004), P(0, -0.040, 0.0455), ax, 0.0008, 1), ax[1] * 0.0110, 5)))
    b.add(on(CHEST, tube("rubber", curve([P(-0.030, 0.062, 0.022), P(-0.032, 0.150, 0.020), P(-0.040, 0.260, 0.036), P(-0.056, 0.360, 0.066)], 6), lambda t: 0.0034 - 0.0018 * t, 6)))
    b.add(on(CHEST, rod("steel", P(-0.030, 0.060, 0.022), P(-0.030, 0.082, 0.022), 0.0065, None, 10, 0.0015)))


def leash(b, path, width=0.038, paint="leather", lift=0.0035, stitched=True):
    """A leather strap over the body along points near it."""
    points, normals = [], []
    for p in curve(path, 6):
        q, n, _ = b.all.nearest(p)
        points.append(q + n * lift)
        normals.append(n)
    # Leather does not follow every fold.
    for _ in range(3):
        points = [points[0]] + [(points[i - 1] + points[i] * 2 + points[i + 1]) / 4 for i in range(1, len(points) - 1)] + [points[-1]]
        normals = [normals[0]] + [unit(normals[i - 1] + normals[i] * 2 + normals[i + 1]) for i in range(1, len(normals) - 1)] + [normals[-1]]
    b.add(on("skin", strap(paint, points, normals, width, 0.0032)))
    return points, normals


def roller(at, out, along, width=0.044, paint="steel"):
    """A roller buckle of steel with its pin."""
    z = unit(out)
    x = unit(np.asarray(along, float) - z * (np.asarray(along, float) @ z))
    y = np.cross(z, x)
    w = width / 2 + 0.004
    ring = [np.asarray(at) + x * u + y * v + z * 0.004 for u, v in ((-0.014, -w), (0.014, -w), (0.016, -w * 0.8), (0.016, w * 0.8), (0.014, w), (-0.014, w), (-0.016, w * 0.8), (-0.016, -w * 0.8))]
    return [tube(paint, ring, 0.0024, 6, True), rod(paint, np.asarray(at) - x * 0.014 + z * 0.006, np.asarray(at) + x * 0.018 + z * 0.005, 0.0017, None, 6)]


def snout(b, glow):
    """The face of the Retriever: a leather cap, six cameras, and a muzzle of leather in a steel cage."""
    hide = ("leather", {"color": 0x1d1510})
    z0 = 0.010

    def skull(a, y, lift=0.0):
        g = math.radians(a)
        s, c = math.sin(g), math.cos(g)
        t = max(0.0, (y - 1.630) / 0.128)
        k = max(0.0, 1 - t ** 2.1) ** (1 / 2.1)
        low = smooth((1.560 - y) / 0.10)
        return v3(s * k * (0.098 - 0.022 * low + lift), y + lift * (1 - k), z0 + c * k * ((0.116 if c > 0 else 0.106) - 0.030 * low + lift))
    cap = patch(hide, lambda a, v: skull(a, 1.468 + (1.7578 - 1.468) * (1 - (1 - v) ** 1.8)), (-180, 180), (0, 1), 34, 18, size=(0.66, 0.32), sharp=60)
    b.add(on(HEAD, cap, dense=1.1))
    # Bands over the seams of the cap, riveted.
    for a in (0, 62, -62):
        ways = [(a, y) for y in (1.668, 1.690, 1.712, 1.732, 1.747)]
        path = [skull(a, y) for _, y in ways] + [v3(0, 1.7584, z0)] + [skull(a + 180, y) for y in (1.747, 1.732, 1.704, 1.660, 1.600, 1.530)]
        path = curve(path, 4)
        outs = [unit(p - v3(0, 1.60, z0)) for p in path]
        b.add(on(HEAD, strap(hide, [p + n * 0.002 for p, n in zip(path, outs)], outs, 0.022, 0.0028)))
        for i in range(1, len(path), 6):
            b.add(on(HEAD, screw(path[i] + outs[i] * 0.0050, outs[i], 0.0034, high=0.0018)))
    for y in (1.664, 1.560):
        path = [skull(a, y + (0.006 if abs(a) > 90 else 0), 0.0025) for a in (i / 34 * 360 for i in range(34))]
        outs = [unit(p - v3(0, p[1], z0)) for p in path]
        b.add(on(HEAD, strap(hide, path, outs, 0.020, 0.0028, close=True)))
        b.add(on(HEAD, roller(skull(118, y, 0.006), skull(118, y, 0.02) - skull(118, y), skull(122, y) - skull(114, y), 0.022)))

    # The muzzle: sections from the face to the nose.
    sections = [(0.030, 1.560, 0.078, 0.070), (0.080, 1.556, 0.076, 0.062), (0.112, 1.552, 0.066, 0.052), (0.150, 1.546, 0.054, 0.043), (0.190, 1.540, 0.046, 0.037), (0.222, 1.536, 0.041, 0.033), (0.236, 1.535, 0.036, 0.029)]

    def ring(z, y, w, h, grow=0.0, n=26):
        out = []
        for i in range(n):
            a = i / n * TAU
            c, s = math.cos(a), math.sin(a)
            k = (abs(c) ** 2.6 + abs(s) ** 2.6) ** (-1 / 2.6)
            out.append(v3(c * k * (w + grow), y + s * k * (h + grow), z))
        return out
    b.add(on(HEAD, loft(hide, [ring(*q) for q in sections], (False, False), 60), dense=1.4))
    b.add(on(HEAD, loft("rubber", [ring(0.236, 1.535, 0.036, 0.029), ring(0.2375, 1.535, 0.030, 0.0235), ring(0.226, 1.535, 0.026, 0.020)], (False, True), 40)))
    b.add(on(HEAD, tube("steel", ring(0.2370, 1.535, 0.0335, 0.0265, 0, 28), 0.0036, 7, True), dense=1.3))
    for x in (-0.018, -0.006, 0.006, 0.018):
        h = 0.0255 * math.sqrt(max(0.05, 1 - (x / 0.034) ** 2))
        b.add(on(HEAD, rod("steel", (x, 1.535 - h, 0.2385), (x, 1.535 + h, 0.2385), 0.0021, None, 7)))
    # The cage: hoops of steel wire, and bars along the snout.
    for z, y, w, h in ((0.108, 1.5525, 0.0675, 0.0535), (0.150, 1.546, 0.0545, 0.0435), (0.192, 1.540, 0.0460, 0.0370)):
        b.add(on(HEAD, tube("steel", ring(z, y, w, h, 0.0045, 28), 0.0027, 6, True), dense=1.2))
    for i in (1, 4, 7, 10, 14, 17, 20, 23):
        path = [ring(*q, 0.0062, 28)[i] for q in sections[2:]]
        b.add(on(HEAD, tube("steel", curve(path, 2), 0.0023, 6), dense=1.2))
    for s in (1, -1):
        # Breathing hoses leave the snout and go down to the chest.
        out = unit((0.80 * s, -0.42, 0.28))
        root = v3(s * 0.050, 1.527, 0.150)
        side_ = unit(np.cross(out, Y))
        b.add(on(HEAD, lathe("steel", [(0.0190, -0.012), (0.0190, 0.008), (0.0165, 0.011), (0.0165, 0.018), (0.0145, 0.019)], 18, np.stack([side_, out, np.cross(side_, out)]), root, 35, (False, False)), dense=1.1))
        goal = v3(s * 0.112, 1.250, 0.150)
        path = curve([root + out * 0.012, root + out * 0.040 + v3(0, -0.010, 0), v3(s * 0.112, 1.455, 0.158), v3(s * 0.124, 1.360, 0.172), goal], 8)
        k = 0.0128
        b.add(on(between(CHEST, HEAD, tuple(path[-12]), tuple(path[4])), tube(("rubber", {"ribs": 0.0085}), path, lambda t: k + 0.0016 * math.sin(t * 235), 10)))
        b.add(on(CHEST, rod("steel", goal + v3(0, 0.020, 0.002), goal + v3(0, -0.016, -0.004), 0.0165, None, 14, 0.002)))
    # Six cameras in two rows, none like its neighbour.
    for x, y, z, r, long, way in ((0.0345, 1.6200, 0.092, 0.0175, 0.044, (0.10, 0.04, 1)), (-0.0345, 1.6200, 0.092, 0.0175, 0.044, (-0.10, 0.04, 1)),
                                  (0.0760, 1.6330, 0.066, 0.0108, 0.036, (0.70, 0.12, 1)), (-0.0760, 1.6330, 0.066, 0.0108, 0.036, (-0.70, 0.12, 1)),
                                  (0.0180, 1.6640, 0.094, 0.0100, 0.030, (0.16, 0.36, 1)), (-0.0250, 1.6660, 0.092, 0.0122, 0.026, (-0.20, 0.36, 1))):
        b.add(on(HEAD, *lens((x, y, z), way, r, long, glow, ("coated", {"color": 0x2a2b26, "wear": 1.0})), dense=1.4))
    b.add(on(HEAD, block("steel", (0.105, 0.010, 0.012), (0, 1.6430, 0.108), None, 0.003, 1)))
    # Ears: cups with antennas on springs.
    for s in (1, -1):
        hub = v3(s * 0.098, 1.610, 0.004)
        turn = np.stack([Z, X * s, np.cross(Z, X * s)])
        b.add(on(HEAD, lathe(("coated", {"color": 0x2d2e28, "wear": 1.0}), [(0.030, -0.014), (0.032, 0.002), (0.029, 0.010), (0.018, 0.0125), (0.017, 0.0100), (0.0001, 0.0100)], 22, turn, hub, 35, (False, False)), dense=1.1))
        if s < 0:
            b.add(on(HEAD, *lamp(hub + X * s * 0.0102, X * s, glow, 0.0050, long=0.0045), dense=1.2))
        for i, (back, up, long) in enumerate(((-0.55, 0.80, 0.215), (-0.85, 0.42, 0.165), (-0.25, 0.95, 0.120))):
            way = unit((s * 0.24, up, back))
            foot = hub + v3(s * 0.006, 0.012 - 0.012 * i, -0.012 + 0.012 * i * (1 if i < 2 else 0.4))
            b.add(on(HEAD, tube("steel", coil([foot, foot + way * 0.030], 0.0040, 6), 0.0011, 5)))
            b.add(on(HEAD, tube(("rubber", {"color": 0x101112}), [foot + way * 0.024, foot + way * long * 0.6, foot + way * long + v3(0, -0.004, -0.004)], lambda t: 0.0027 - 0.0014 * t, 6)))
            b.add(on(HEAD, rod("steel", foot + way * long * 0.99 + v3(0, -0.004, -0.004), foot + way * (long + 0.006) + v3(0, -0.004, -0.004), 0.0022, None, 6)))
    # The number is known to everybody who had to run. Its light sits under the lower lens.
    b.add(on(HEAD, *lamp((0.0600, 1.5960, 0.1010), unit((0.45, 0.05, 1)), glow, 0.0060, long=0.006), dense=1.3))


def harness(b, glow):
    """Leather straps that cross on the chest, and a plate with the number."""
    centre, n, _ = b.all.nearest(v3(0, 1.285, 0.2))
    for s in (1, -1):
        p, q = leash(b, [v3(s * 0.100, 1.440, -0.02), v3(s * 0.096, 1.425, 0.06), v3(s * 0.066, 1.365, 0.14), v3(s * 0.018, 1.300, 0.17)])
        b.add(on("skin", *roller(p[8] + q[8] * 0.003, q[8], p[9] - p[7], 0.038)))
        for i in (3, 5, 12, 14, 16):
            b.add(on("skin", screw(p[i] + q[i] * 0.0030, q[i], 0.0036, high=0.0018)))
        leash(b, [v3(s * 0.018, 1.265, 0.17), v3(s * 0.080, 1.205, 0.16), v3(s * 0.150, 1.160, 0.08), v3(s * 0.170, 1.150, 0.0), v3(s * 0.140, 1.160, -0.10), v3(s * 0.050, 1.180, -0.15)])
        leash(b, [v3(s * 0.100, 1.440, -0.02), v3(s * 0.092, 1.400, -0.12), v3(s * 0.070, 1.300, -0.16), v3(s * 0.050, 1.190, -0.16)])
    axes = frame(n * 0.4 + Z * 0.6)
    c = centre + axes[2] * 0.012
    tag = extrude(("steel", {"color": 0x55544c, "wear": 1.0, "dirt": 0.9}), rounded(0.078, 0.074, 0.012, 3), 0.007, axes, c, 0.0018, 1)
    tag.sign("04", c + axes[2] * 0.0036 + axes[1] * 0.004, axes[2], 0.036, 0x0a0a0a, 0.10)
    tag.sign("RETRIEVER", c + axes[2] * 0.0036 - axes[1] * 0.024, axes[2], 0.0078, 0x0a0a0a, 0.15)
    b.add(on(CHEST, tag, dense=1.5))
    b.add(on(CHEST, extrude(("leather", {"color": 0x1d1510}), rounded(0.094, 0.090, 0.016, 3), 0.006, axes, c - axes[2] * 0.0055, 0.002, 1)))
    for x, y in ((-0.031, 0.029), (0.031, 0.029), (-0.031, -0.029), (0.031, -0.029)):
        b.add(on(CHEST, screw(c + axes[0] * x + axes[1] * y + axes[2] * 0.0035, axes[2], 0.0040, high=0.002)))
    b.add(on(CHEST, *lamp(c + axes[0] * 0.026 + axes[1] * 0.005 + axes[2] * 0.0035, axes[2], glow, 0.0036, long=0.0040), dense=1.2))


def sampler(b, glow):
    """The machine on its back that tastes the air: a drum with cooling fins between two plates."""
    at = b.all.flat((0, 1.235, -0.12), (0, 0.03, -1), Y, (0.10, 0.11), 1)
    ax, base = at.axes, at(0, 0, 0.0)
    P = lambda x, y, z: base + ax[0] * x + ax[1] * y + ax[2] * z
    b.add(on(CHEST, block(("leather", {"color": 0x1d1510}), (0.180, 0.270, 0.016), P(0, 0, 0.004), ax, 0.006, 2)))
    coat = ("coated", {"color": 0x34352c, "wear": 1.0, "scratch": 1.1})
    turn = np.stack([ax[0], ax[1], ax[2]])
    drum = lathe(coat, [(0.020, -0.128), (0.044, -0.124), (0.048, -0.114), (0.048, 0.112), (0.044, 0.122), (0.024, 0.126), (0.022, 0.140), (0.0001, 0.140)], 26, turn, P(-0.032, 0, 0.066), 35)
    drum.sign("TRACE UNIT", P(-0.032, 0.040, 0.066 + 0.048), ax[2], 0.0105, 0xb9b3a0, 0.4)
    drum.sign("04", P(-0.032, 0.014, 0.066 + 0.048), ax[2], 0.026, 0xb9b3a0, 0.45)
    b.add(on(CHEST, drum))
    for y in (-0.100, 0.096):
        b.add(on(CHEST, lathe("steel", [(0.0480, -0.007), (0.0515, -0.006), (0.0515, 0.006), (0.0480, 0.007)], 26, turn, P(-0.032, y, 0.066), 35, (False, False))))
    # Fins beside the drum: thin plates, some bent.
    for i in range(9):
        y = -0.098 + i * 0.0245
        bent = (0.10 if i == 2 else -0.16 if i == 6 else 0.0)
        fin = block("steel", (0.070, 0.0022, 0.088), P(0.050, y, 0.060), None, 0)
        fin.points = (fin.points - P(0.050, y, 0.060)) @ frame(ax[2] + ax[1] * bent, ax[1]) + P(0.050, y, 0.060)
        b.add(on(CHEST, fin))
    for x, z in ((0.030, 0.040), (0.066, 0.040), (0.048, 0.086)):
        b.add(on(CHEST, rod("steel", P(x, -0.110, z), P(x, 0.110, z), 0.0042, None, 8)))
    for y in (-0.116, 0.112):
        b.add(on(CHEST, block(coat, (0.074, 0.008, 0.094), P(0.050, y, 0.060), ax, 0.002, 1)))
    b.add(on(CHEST, *lampbar(P(-0.032, 0.076, 0.066 + 0.0475), ax[2], ax[0], glow, (0.020, 0.0062), "steel"), dense=1.2))
    for s, x in ((1, 0.066), (-1, -0.052)):
        path = curve([P(x, 0.120, 0.060), P(x + 0.006 * s, 0.170, 0.050), v3(s * -0.112, 1.440, -0.075) if ax[0][0] < 0 else v3(s * 0.112, 1.440, -0.075), v3((-s if ax[0][0] < 0 else s) * 0.126, 1.420, 0.02)], 6)
        b.add(on(CHEST, tube(("rubber", {"ribs": 0.0085}), path, lambda t: 0.0105 + 0.0013 * math.sin(t * 190), 9)))


def claws(b):
    """Four blades over the back of each hand, screwed to a plate on the knuckles."""
    r, at = b.officer.skeleton.rot[HAND], b.bones[HAND]
    along, back, across = r[:, 0], -r[:, 1], r[:, 2]
    # Where the cloth or skin of the hand's back is.
    def top(a, c):
        p = at + along * a + across * c + back * 0.10
        d = b.cloth.hit(p, -back, 0.2)
        return p - back * (d if d is not None else 0.075)
    base = top(0.075, 0.0) + back * 0.006
    ax = np.stack([across, np.cross(back, across), back])
    if np.linalg.det(ax) < 0:
        ax[0] = -ax[0]
    b.add(on(HAND, block(("leather", {"color": 0x1d1510}), (0.082, 0.066, 0.008), top(0.052, 0.0) + back * 0.003, frame(back, along), 0.004, 2), twin=True))
    b.add(on(HAND, block("steel", (0.080, 0.030, 0.008), base, frame(back, along), 0.0025, 1), twin=True, dense=1.2))
    for i in range(4):
        c = -0.029 + i * 0.0193
        root = base + across * c + back * 0.0055
        b.add(on(HAND, block("steel", (0.0105, 0.034, 0.0095), root, frame(back, along), 0.0018, 1), twin=True))
        for k in (-0.010, 0.010):
            b.add(on(HAND, screw(root + along * k + back * 0.0048, back, 0.0026, high=0.0012), twin=True))
        # A blade: straight back, belly ground thin, point raised and then hooked down.
        long = 0.168 - 0.014 * abs(i - 1.4)
        shape = [(0.0, 0.0048), (long * 0.45, 0.0075), (long * 0.80, 0.0050), (long, -0.0065), (long * 0.86, -0.0082), (long * 0.50, -0.0085), (0.0, -0.0062)]
        fan = unit(along + across * (0.030 * (i - 1.5)) + back * 0.05)
        axes = np.stack([fan, unit(back - fan * (back @ fan)), np.cross(fan, unit(back - fan * (back @ fan)))])
        blade = extrude(("steel", {"color": 0x8a8c8e, "wear": 1.0, "dirt": 0.6, "rough": 0.24, "bright": 0xc8cacc}), shape, 0.0034, axes, root + along * 0.014, 0)
        # Thin along the belly.
        local = (blade.points - (root + along * 0.014)) @ axes.T
        thin = np.where(local[:, 1] < -0.004, 0.12, 1.0)
        blade.points = root + along * 0.014 + (local * np.stack([np.ones(len(local)), np.ones(len(local)), thin], 1)) @ axes
        b.add(on(HAND, blade, twin=True, dense=1.5))


def bracer(b, glow):
    """Leather round the forearm, laced; on the right one a harpoon, on the left a small screen."""
    place = sleeve(b, (FORE, HAND), reach=(0.05, 0.95))
    hide = ("leather", {"color": 0x1d1510})
    b.add(on(FORE, patch(hide, lambda g, t: place(g, t, 0.004), (-180, 180), (0.94, 0.30), 26, 8, 0.0035, 0.0, (0.30, 0.17), 60), twin=True))
    for t in (0.36, 0.60, 0.84):
        b.add(on(FORE, band(hide, place, t, 0.020, 0.0085, 0.0028, (0, 360), 26), twin=True))
        p = place(10, t, 0.012)
        b.add(on(FORE, *roller(p, p - place(190, t), place(14, t) - place(6, t), 0.020), twin=True))
    # Mirrored parts are the same on both arms, so these two are placed one by one.
    side_box = place(92, 0.52, 0.020)
    out = unit(place(92, 0.52, 0.05) - side_box)
    ax = frame(out, -place.axis)
    b.add(on(FORE, block(("coated", {"color": 0x34352c, "wear": 1.0}), (0.052, 0.096, 0.022), side_box, ax, 0.004, 2)))
    glass_ = block("glass", (0.036, 0.046, 0.003), side_box + out * 0.0112 + ax[1] * 0.014, ax, 0.001, 1)
    glass_.kind, glass_.tint = "glass", glow
    b.add(on(FORE, glass_, dense=1.3))
    b.add(on(FORE, *lamp(side_box + out * 0.0108 - ax[1] * 0.030, out, glow, 0.0034, long=0.0040)))
    right = [mirror(f) for f in (
        rod("steel", place(92, 0.10, 0.030), place(92, 0.98, 0.034), 0.0135, None, 16, 0.002),
        rod("steel", place(92, 0.20, 0.052), place(92, 0.62, 0.054), 0.0085, None, 12, 0.002),
        block(("coated", {"color": 0x34352c, "wear": 1.0}), (0.040, 0.070, 0.030), place(92, 0.40, 0.020), frame(out, -place.axis), 0.003, 1),
        rod(("steel", {"color": 0x8a8c8e, "rough": 0.26}), place(92, 0.98, 0.034), place(92, 1.16, 0.036), 0.0050, 0.0008, 8))]
    b.add(on(FORE + 10, *right))


# ------------------------------------------------------------------ the Protector

COPPER = ("steel", {"color": 0x5e3420, "bright": 0xb06a44, "wear": 0.9, "dirt": 0.9, "rough": 0.42})
GOLD = ("steel", {"color": 0x8a6428, "bright": 0xd2a552, "wear": 0.8, "dirt": 0.7, "rough": 0.30})


def tight(b, paint, lift=0.0035, inside=None):
    """A thin hood that clings to head and neck. Returns its surface, (turn, t, lift)."""
    nu, nv = 48, 30
    mid = v3(0, 1.605, 0.022)

    def ray(i, j):
        g, t = i / nu * TAU, j / nv
        flat_ = v3(math.sin(g), 0, math.cos(g))
        if t < 0.42:
            k = t / 0.42
            return v3(0, 1.436 + (mid[1] - 1.436) * k, -0.022 + (mid[2] + 0.022) * smooth(k * 1.3)), flat_
        e = (t - 0.42) / 0.58 * math.pi / 2
        return mid, flat_ * math.cos(e) + Y * math.sin(e)
    far = np.zeros((nv + 1, nu))
    for j in range(nv + 1):
        for i in range(nu):
            at, way = ray(i, j)
            d = b.head.hit(at + way * 0.24, -way, 0.24)
            far[j, i] = 0.24 - d if d is not None else np.nan
        row_ = far[j]
        row_[np.isnan(row_)] = np.nanmean(row_) if (~np.isnan(row_)).any() else 0.06
    first = far.copy()
    for _ in range(6):
        wide = (np.roll(far, 1, 1) + np.roll(far, -1, 1) + far * 2) / 4
        wide[1:-1] = (wide[2:] + wide[:-2] + wide[1:-1] * 2) / 4
        far = np.maximum(wide, first - 0.002)
    if inside:
        # Under a mask it is pressed flat, or it would come through.
        for j in range(nv + 1):
            for i in range(nu):
                base, way = ray(i, j)
                while True:
                    p = base + way * (far[j, i] + lift)
                    limit = inside(p[1], math.atan2(p[0], p[2]))
                    if limit is None or math.hypot(p[0], p[2]) < limit - 0.0055:
                        break
                    far[j, i] *= 0.985

    def at(turn, t, up=0.0):
        x, y = (turn / 360 * nu) % nu, min(max(t, 0.0), 1.0) * nv
        i, j = int(x), min(int(y), nv - 1)
        fx, fy = x - i, y - j
        r = [far[j + b_][(i + a_) % nu] * (fx if a_ else 1 - fx) * (fy if b_ else 1 - fy) for a_ in (0, 1) for b_ in (0, 1)]
        base, way = ray(x, y)
        return base + way * (sum(r) + lift + up)
    f = grid(paint, lambda u, v: at((u + 1) * 180, (v + 1) / 2), nu, nv, size=(0.62, 0.42), closed=True, sharp=80)
    b.add(on(("between", NECK, HEAD, (0, 1.470, 0), (0, 1.530, 0)), f))
    return at


MASK = [(1.492, 0.020, 0.118), (1.500, 0.040, 0.133), (1.518, 0.058, 0.148), (1.545, 0.072, 0.156), (1.580, 0.084, 0.160), (1.615, 0.091, 0.161),
        (1.650, 0.094, 0.159), (1.685, 0.092, 0.153), (1.718, 0.081, 0.141), (1.744, 0.062, 0.124), (1.760, 0.034, 0.104)]


def visage(y, a, lift=0.0):
    """A point on the mask at a height and an angle from the middle: a calm face that nobody has."""
    k = min(max(sum(1 for m in MASK if m[0] <= y) - 1, 0), len(MASK) - 2)
    t = min(max((y - MASK[k][0]) / (MASK[k + 1][0] - MASK[k][0]), 0.0), 1.0)

    def curve_(c):
        p, q, r, s = (MASK[min(max(k + i, 0), len(MASK) - 1)][c] for i in (-1, 0, 1, 2))
        return q + 0.5 * t * (r - p + t * (2 * p - 5 * q + 4 * r - s + t * (3 * (q - r) + s - p)))
    wide, deep = curve_(1), curve_(2)

    def bump(y0, sy, a0, sa):
        return math.exp(-((y - y0) / sy) ** 2 - ((abs(a) - a0) / sa) ** 2)
    nose = 0.0
    if 1.584 < y < 1.672:
        down = (1.672 - y) / 0.080
        nose = (0.004 + 0.013 * down ** 1.5) * math.exp(-(a / (0.085 + 0.055 * down)) ** 2) * smooth((y - 1.584) / 0.010)
    shape = (nose - 0.0105 * bump(1.632, 0.015, 0.37, 0.19) + 0.0045 * bump(1.662, 0.011, 0.34, 0.26) + 0.0035 * bump(1.602, 0.020, 0.60, 0.22)
             - 0.0035 * bump(1.572, 0.012, 0.42, 0.18) + 0.0050 * bump(1.5530, 0.0055, 0.0, 0.20) + 0.0056 * bump(1.5400, 0.0060, 0.0, 0.17)
             - 0.0040 * bump(1.5470, 0.0022, 0.0, 0.26) - 0.0030 * bump(1.5270, 0.006, 0.0, 0.20) + 0.0040 * bump(1.508, 0.009, 0.0, 0.18))
    out = v3(math.sin(a), 0, math.cos(a))
    return v3(math.sin(a) * wide, y, math.cos(a) * deep) + out * (shape + lift)


def porcelain(b, hood_, glow):
    """The mask: thin glazed china, broken once and mended with gold. One splinter was never found."""
    low, high = MASK[0][0], MASK[-1][0]
    f = grid(("china", {"color": 0xa8a192, "dirt": 1.1, "back": (0, 1.61, -0.04)}), lambda u, v: visage(low + (high - low) * (v + 1) / 2, u * (1.36 - 0.10 * abs(v) ** 3)), 52, 50, size=(0.27, 0.27), sharp=50)
    f.thick(0.0036)

    def almond(s):
        out = []
        for i in range(18):
            g = i / 18 * TAU
            out.append((0.0165 * math.cos(g), 0.0060 * math.sin(g) * (1.15 if math.sin(g) > 0 else 0.8) * (1 - 0.25 * math.cos(g)) + 0.0014 * math.cos(g)))
        return extrude("china", [(x * s, y) for x, y in out], 0.12, None, (s * 0.0335, 1.6315, 0.130), 0)
    f.cut(almond(1))
    f.cut(almond(-1))
    # What is missing at the jaw.
    f.cut(extrude("china", [(-0.030, -0.014), (-0.016, 0.020), (0.000, 0.012), (0.010, 0.026), (0.034, 0.014), (0.034, -0.040), (-0.024, -0.040)], 0.09, frame((0.80, -0.10, 0.62)), (0.064, 1.532, 0.112), 0))
    f.mod("DECIMATE", ratio=0.42)
    f.bevel(0.0010, 1, 50)
    b.add(on(HEAD, f, dense=1.5))
    # Lines along which it broke, filled with gold.
    lines = [[(1.752, 0.20), (1.735, 0.27), (1.716, 0.24), (1.700, 0.34), (1.684, 0.31), (1.668, 0.42), (1.648, 0.40)],
             [(1.622, 0.44), (1.604, 0.50), (1.590, 0.46), (1.574, 0.58), (1.560, 0.55), (1.548, 0.64)],
             [(1.716, 0.24), (1.708, 0.08), (1.712, -0.10), (1.698, -0.22), (1.704, -0.42)],
             [(1.590, 0.46), (1.585, 0.74), (1.594, 0.95), (1.588, 1.24)]]
    for line in lines:
        path = curve([visage(y, a, 0.0002) for y, a in line], 3)
        b.add(on(HEAD, tube(GOLD, path, lambda t: 0.0012 + 0.0004 * math.sin(t * 31), 5), dense=1.4))
    # Behind the left hole a camera looks out instead of an eye.
    b.add(on(HEAD, *lens((0.0335, 1.6310, 0.128), (0.05, 0, 1), 0.0078, 0.014, glow, ("steel", {"color": 0x202124})), dense=1.4))
    # Two leather straps hold it, from steel rings at the edge round the back of the head.
    for y, back in ((1.668, 1.690), (1.566, 1.560)):
        path, outs = [], []
        for i in range(29):
            g = 82 + (278 - 82) * i / 28
            k = math.sin((i / 28) * math.pi)
            want = y + (back - y) * k
            # The place on the hood at this height.
            t = min(np.linspace(0.2, 0.95, 90), key=lambda t: abs(hood_(g, t)[1] - want))
            p = hood_(g, t, 0.0010)
            path.append(p)
            outs.append(unit(p - v3(0, p[1] - 0.01, 0.0)))
        b.add(on(HEAD, strap("leather", path, outs, 0.014, 0.0022)))
        b.add(on(HEAD, *roller(path[14] + outs[14] * 0.0028, outs[14], path[15] - path[13], 0.014)))
        for s in (0, -1):
            p, n = path[s], outs[s]
            b.add(on(HEAD, tube("steel", [p + n * 0.003 + Y * 0.0085 * math.cos(g) + unit(np.cross(n, Y)) * 0.0085 * math.sin(g) for g in (i / 14 * TAU for i in range(14))], 0.0013, 5, True)))
    # The unit at the left temple with the light everybody of the staff wears, and its cable.
    at = hood_(74, 0.60, 0.004)
    out = unit(at - v3(0, at[1], 0.0))
    ax = frame(out)
    b.add(on(HEAD, block("polymer", (0.030, 0.042, 0.014), at + out * 0.004, ax, 0.004, 2)))
    b.add(on(HEAD, *lamp(at + out * 0.0112 + ax[1] * 0.009, out, glow, 0.0058, long=0.0055), dense=1.3))
    for k in (-0.012, 0.012):
        b.add(on(HEAD, screw(at + out * 0.0112 - ax[1] * 0.012 + ax[0] * k * 0.8, out, 0.0026)))
    # On the other side only a small one, so that nobody runs into this in the dark.
    spot = hood_(-72, 0.62, 0.0035)
    turn_ = unit(spot - v3(0, spot[1], 0.0))
    b.add(on(HEAD, block("polymer", (0.018, 0.018, 0.0080), spot + turn_ * 0.002, frame(turn_), 0.0030, 1)))
    b.add(on(HEAD, *lamp(spot + turn_ * 0.0062, turn_, glow, 0.0044, long=0.0042), dense=1.2))
    down = curve([at - ax[1] * 0.020 + out * 0.003, hood_(84, 0.46, 0.007), hood_(104, 0.32, 0.007), hood_(128, 0.18, 0.008), hood_(150, 0.05, 0.012)], 6)
    b.add(on(("between", NECK, HEAD, (0, 1.470, 0), (0, 1.530, 0)), tube("rubber", down, 0.0026, 6)))


def spine(b, hood_, glow):
    """What was taken out of the burnt laboratory: seven coils of copper on a harness."""
    at = b.all.flat((0, 1.235, -0.12), (0, 0.02, -1), Y, (0.07, 0.20), 2)
    ax = at.axes
    P = lambda x, y, z: at(x, y, z)
    b.add(on("skin", plate("carbon", at, lambda s, t: (0.056 * s * (1 - 0.18 * max(0.0, -t) ** 2), 0.205 * t), 0.005, 0.004, 8, 20, 0.0014)))
    b.add(on("skin", plate("rubber", at, lambda s, t: (0.061 * s * (1 - 0.18 * max(0.0, -t) ** 2), 0.211 * t), 0.004, 0.0, 8, 20, 0.0010)))
    white = ("china", {"color": 0x8d8778, "dirt": 1.5})
    turn = np.stack([ax[0], Y, np.cross(ax[0], Y)])
    line = 0.047
    for i in range(7):
        y = -0.155 + i * 0.0475
        c = P(0, y, line)
        spool = lathe(white, [(0.012, -0.0175), (0.0335, -0.0175), (0.0345, -0.0160), (0.0345, -0.0135), (0.0330, -0.0120), (0.0240, -0.0118)], 22, turn, c, 35, (False, False))
        spool.join(lathe(white, [(0.0240, 0.0118), (0.0330, 0.0120), (0.0345, 0.0135), (0.0345, 0.0160), (0.0335, 0.0175), (0.012, 0.0175)], 22, turn, c, 35, (False, False)))
        b.add(on("skin", spool))
        # Wire, wound five times. One coil has burnt through and is black.
        wire = COPPER if i != 4 else ("steel", {"color": 0x17120f, "bright": 0x3a2c24, "wear": 0.5, "dirt": 1.2, "rough": 0.7})
        round_ = [(0.024, -0.0118)]
        for k in range(5):
            m = -0.0094 + k * 0.0047
            round_ += [(0.0282, m - 0.0021), (0.0306, m), (0.0282, m + 0.0021)]
        round_ += [(0.024, 0.0118)]
        b.add(on("skin", lathe(wire, round_, 20, turn, c, 60, (False, False)), dense=1.2))
        b.add(on("skin", rod("steel", P(0, y + 0.016, line), P(0, y + 0.032, line), 0.0135, None, 14)))
        if i not in (3, 6):
            b.add(on("skin", *lampbar(P(0, y + 0.0238, line + 0.0225), ax[2], ax[0], 0xffb45a, (0.0170, 0.0048), "steel"), dense=1.1))
        # Every coil hands its current on to the rail.
        s = 1 if i % 2 else -1
        b.add(on("skin", tube(COPPER, curve([P(s * 0.026, y - 0.008, line + 0.014), P(s * 0.040, y - 0.004, line + 0.012), P(s * 0.046, y + 0.004, 0.026)], 4), 0.0016, 5)))
    for s in (1, -1):
        b.add(on("skin", tube("steel", [P(s * 0.046, -0.186 + 0.366 * i / 12, 0.024) for i in range(13)], 0.0055, 9)))
        for y in (-0.176, -0.010, 0.166):
            b.add(on("skin", block("steel", (0.020, 0.022, 0.026), P(s * 0.046, y, 0.016), ax, 0.002, 1)))
            b.add(on("skin", screw(P(s * 0.046, y, 0.029), ax[2], 0.0040, high=0.002)))
    # Above it a distributor from which hoses go to the neck and into both arms.
    b.add(on("skin", block(("coated", {"color": 0x2a2b2e, "wear": 0.9}), (0.112, 0.034, 0.046), P(0, 0.196, 0.024), ax, 0.004, 1)))
    b.add(on("skin", *[screw(P(x, 0.196 + y, 0.0475), ax[2], 0.0034) for x in (-0.048, 0.048) for y in (-0.010, 0.010)]))
    for s in (1, -1):
        # The rows of ax[0] point to the wearer's right, so go by the world.
        root = P(0.030, 0.214, 0.026) if P(0.030, 0.214, 0.026)[0] * s > 0 else P(-0.030, 0.214, 0.026)
        neck = hood_(180 - s * 26, 0.10, 0.012)
        path = curve([root, root + v3(0, 0.022, -0.004), neck + v3(s * 0.006, -0.012, -0.016), neck + v3(0, 0.012, 0.0)], 5)
        b.add(on(("between", CHEST, NECK, tuple(path[4]), tuple(path[-3])), tube(("rubber", {"ribs": 0.006}), path, 0.0062, 8)))
        b.add(on(NECK, rod("steel", neck + v3(0, 0.004, 0), neck + v3(0, 0.022, 0.001), 0.0082, None, 10, 0.0012)))
    # The harness: over the shoulders, under the arms, closed on the chest like a holster.
    for s in (1, -1):
        p, q = leash(b, [v3(s * 0.035, 1.420, -0.15), v3(s * 0.075, 1.448, -0.09), v3(s * 0.098, 1.440, -0.01), v3(s * 0.104, 1.390, 0.07), v3(s * 0.112, 1.300, 0.12), v3(s * 0.132, 1.215, 0.10), v3(s * 0.160, 1.150, 0.02),
                         v3(s * 0.130, 1.120, -0.08), v3(s * 0.050, 1.110, -0.13)], 0.026)
        b.add(on("skin", *roller(p[17] + q[17] * 0.003, q[17], p[18] - p[16], 0.026)))
        for i in (13, 21, 24, 27):
            b.add(on("skin", screw(p[i] + q[i] * 0.0030, q[i], 0.0030, high=0.0014)))
    p, q = leash(b, [v3(0.114, 1.285, 0.12), v3(0.060, 1.278, 0.15), v3(0.0, 1.276, 0.15), v3(-0.060, 1.278, 0.15), v3(-0.114, 1.285, 0.12)], 0.020)
    b.add(on("skin", *roller(p[9] + q[9] * 0.003, q[9], p[10] - p[8], 0.020)))


def conduit(b, glow, s):
    """The hose that runs down the back of an arm, held by three clips."""
    path = [v3(s * 0.052, 1.432, -0.165), v3(s * 0.110, 1.436, -0.120)]
    upper, fore = sleeve(b, (UPPER, FORE), reach=(0.0, 1.0)), sleeve(b, (FORE, HAND), reach=(0.0, 0.9))
    for t in (0.10, 0.35, 0.62, 0.88):
        path.append(upper(168, t, 0.010) * [s, 1, 1])
    for t in (0.10, 0.28):
        path.append(fore(150, t, 0.012) * [s, 1, 1])
    path = curve(path, 6)
    b.add(on("skin", tube(("rubber", {"ribs": 0.007}), path, 0.0068, 8)))
    for i in (12, 21, 30):
        d = unit(path[i + 1] - path[i - 1])
        b.add(on("skin", rod("steel", path[i] - d * 0.007, path[i] + d * 0.007, 0.0088, None, 12)))


def cuff(b, glow):
    """On the left arm: a launcher like the one of the player, made by people who had only seen it."""
    place = sleeve(b, (FORE, HAND), reach=(0.05, 0.95))
    b.add(on(FORE, patch("carbon", lambda g, t: place(g, t, 0.005 + 0.004 * smooth((abs(t - 0.6) - 0.25) / 0.1)), (-180, 180), (0.95, 0.20), 30, 10, 0.004, 0.0, (0.31, 0.19), 60)))
    for t in (0.30, 0.86):
        b.add(on(FORE, band("steel", place, t, 0.016, 0.0095, 0.0026, (0, 360), 30)))
        for g in (20, 160, 270):
            b.add(on(FORE, screw(place(g, t, 0.0135), unit(place(g, t, 0.05) - place(g, t)), 0.0036, high=0.0018)))
    coat = ("coated", {"color": 0x2a2b2e, "wear": 1.0, "scratch": 1.0})
    a, c = place(92, 0.24, 0.046), place(92, 1.02, 0.040)
    way, out = unit(c - a), unit(place(92, 0.5, 0.05) - place(92, 0.5))
    out = unit(out - way * (out @ way))
    ax = np.stack([np.cross(way, out), way, out])
    long = float(np.linalg.norm(c - a))
    P = lambda x, y, z: a + ax[0] * x + way * y + out * z
    turn = np.stack([ax[0], way, np.cross(ax[0], way)])
    b.add(on(FORE, block(coat, (0.044, 0.130, 0.024), P(0, 0.075, -0.024), ax, 0.003, 1)))
    # A drum with six chambers, and the barrel in front of it.
    drum = lathe(coat, [(0.010, 0.030), (0.0300, 0.030), (0.0325, 0.033), (0.0325, 0.088), (0.0300, 0.091), (0.010, 0.091)], 24, turn, P(0, 0, 0.004), 35, (False, False))
    for i in range(6):
        g = i / 6 * TAU
        spot = P(0, 0, 0.004) + ax[0] * math.cos(g) * 0.0335 + turn[2] * math.sin(g) * 0.0335
        drum.cut(rod("steel", spot + way * 0.044, spot + way * 0.100, 0.0055, None, 10))
    b.add(on(FORE, drum, dense=1.2))
    for i in range(6):
        g = (i + 0.5) / 6 * TAU
        spot = P(0, 0, 0.004) + ax[0] * math.cos(g) * 0.0215 + turn[2] * math.sin(g) * 0.0215
        b.add(on(FORE, rod(("coated", {"color": (0x7a2a1c if i % 3 else 0x8a7a3a), "wear": 0.6}), spot + way * 0.024, spot + way * 0.0315, 0.0072, None, 12, 0.001)))
    ribs = [(0.0140, 0.088), (0.0165, 0.090)]
    for i in range(6):
        ribs += [(0.0165, 0.098 + i * 0.010), (0.0138, 0.100 + i * 0.010), (0.0138, 0.104 + i * 0.010), (0.0165, 0.106 + i * 0.010)]
    ribs += [(0.0165, 0.160), (0.0130, 0.163), (0.0130, long), (0.0175, long + 0.002), (0.0175, long + 0.022), (0.0150, long + 0.025), (0.0100, long + 0.025), (0.0095, long + 0.004), (0.0001, long + 0.004)]
    b.add(on(FORE, lathe("steel", ribs, 18, turn, P(0, 0, 0.004), 35, (False, False))))
    b.add(on(FORE, block("steel", (0.030, 0.016, 0.030), P(0, 0.158, -0.010), ax, 0.002, 1)))
    b.add(on(FORE, block("polymer", (0.018, 0.052, 0.020), P(0.034, 0.075, -0.006), ax, 0.003, 1)))
    b.add(on(FORE, *lamp(P(0.034, 0.092, 0.005), out, glow, 0.0034, long=0.0036), dense=1.2))
    b.add(on(FORE, *lens(P(0.032, 0.098, 0.002), way, 0.0075, 0.020, glow), dense=1.2))
    b.add(on(FORE, tube("rubber", curve([P(-0.020, 0.012, -0.020), P(-0.034, 0.040, -0.004), P(-0.030, 0.100, -0.006), P(-0.014, 0.150, -0.004)], 6), 0.0030, 6)))


def armblade(b, glow):
    """On the right arm: a blade as long as the forearm in a spring housing."""
    place = sleeve(b, (FORE, HAND), reach=(0.05, 0.95))
    parts = [patch("carbon", lambda g, t: place(g, t, 0.005 + 0.004 * smooth((abs(t - 0.58) - 0.27) / 0.1)), (-180, 180), (0.95, 0.18), 30, 10, 0.004, 0.0, (0.31, 0.19), 60)]
    for t in (0.28, 0.58, 0.88):
        parts.append(band("steel", place, t, 0.013, 0.0095, 0.0026, (0, 360), 30))
    a, c = place(96, 0.16, 0.016), place(96, 0.98, 0.018)
    way, out = unit(c - a), unit(place(96, 0.5, 0.05) - place(96, 0.5))
    out = unit(out - way * (out @ way))
    ax = np.stack([np.cross(way, out), way, out])
    P = lambda x, y, z: a + ax[0] * x + way * y + out * z
    coat = ("coated", {"color": 0x2a2b2e, "wear": 1.0, "scratch": 1.0})
    parts.append(block(coat, (0.050, 0.150, 0.016), P(0, 0.075, 0.004), ax, 0.0025, 1))
    for s in (1, -1):
        parts.append(block("steel", (0.007, 0.190, 0.022), P(s * 0.0235, 0.098, 0.009), ax, 0.0015, 1))
        parts += [screw(P(s * 0.0235, y, 0.0205), out, 0.0030, high=0.0014) for y in (0.018, 0.075, 0.132, 0.184)]
    parts.append(tube("steel", coil([P(-0.012, 0.012, 0.0165), P(-0.012, 0.105, 0.0165)], 0.0046, 13), 0.0011, 5))
    parts.append(rod("steel", P(-0.012, 0.004, 0.0165), P(-0.012, 0.140, 0.0165), 0.0022, None, 8))
    # Straight back, long ground edge, point like a chisel, two grooves.
    tip = 0.560
    shape = [(0.0150, 0.02), (0.0150, tip - 0.055), (-0.0110, tip), (-0.0150, tip - 0.012), (-0.0170, 0.180), (-0.0150, 0.165), (-0.0150, 0.02)]
    blade_ = extrude(("steel", {"color": 0x6e7072, "bright": 0xb9bbbd, "wear": 0.8, "dirt": 0.7, "rough": 0.24}), [(x, y) for x, y in shape], 0.0042, ax, P(0.004, 0, 0.0145), 0)
    blade_.subdivide(0)
    local = (blade_.points - P(0.004, 0, 0.0145)) @ ax.T
    thin = np.where((local[:, 0] < -0.009) & (local[:, 1] > 0.17), 0.10, 1.0)
    blade_.points = P(0.004, 0, 0.0145) + (local * np.stack([np.ones(len(local)), np.ones(len(local)), thin], 1)) @ ax
    parts.append(blade_)
    parts.append(block("steel", (0.0030, tip - 0.30, 0.0050), P(0.0125, 0.17 + (tip - 0.30) / 2, 0.0145), ax, 0.0006, 1))
    lamps = lamp(P(0.012, 0.030, 0.0125), out, glow, 0.0032, long=0.0034)
    for f in parts + lamps:
        m = mirror(f)
        m.kind, m.tint = f.kind, f.tint
        b.add(on(FORE + 10, m, dense=1.3 if f is blade_ else None))


# ------------------------------------------------------------------ the ranks

RED, AMBER, VIOLET, ICE, LIME = 0xff2a1c, 0xffa23c, 0xa77dff, 0x86d8ff, 0xb8ff3c


def guard(officer):
    """The usual patrol: a gas mask with one big lens under a used helmet."""
    # Goggles, microphone and headset go.
    gone = {("helmet", 4168), ("helmet", 4361), ("helmet", 4848), ("helmet", 4914), ("helmet", 4822), ("helmet", 4400), ("opacity", 4443),
            ("body", 5300), ("body", 5336)}
    b = Body(officer, lambda k, p: (k, p) not in gone)
    respirator(b)
    helmet_kit(b, RED)
    collar(b)
    shoulder(b, 0x363530)
    forearm(b, 0x363530)
    knee(b, 0x2b2d30)
    pack(b, 0x363530, RED)
    shoulder_light(b)
    b.add(carbine())
    return b


# Handcuffs on the chest of the riot officer, where the plate goes.
RIOT_GONE = {("equipment", p) for p in (4880, 5014, 4948, 5082, 4856, 4868, 4966, 4978, 4990, 5002)}


def enforcer(officer):
    """The heavy one: a steel visor with a slit, a collar like a bomb squad's, bottles on the back."""
    gone = RIOT_GONE | {("opacity", 7055), ("helmet", 6985), ("helmet", 5815), ("helmet", 5839), ("helmet", 5721), ("helmet", 5779), ("helmet", 5791)}
    b = Body(officer, lambda k, p: (k, p) not in gone and k != "shotgun")
    faceplate(b, 0x3a3730, AMBER)
    gorget(b, 0x3a3730, 0.010)
    chestplate(b, 0x3a3730)
    shoulder(b, 0x3a3730, 0.8, 1.26)
    elbow(b, 0x3a3730)
    forearm(b, 0x3a3730, 0.8, big=1.22)
    thigh(b, 0x3a3730)
    knee(b, 0x2c2a26, 0.95, 1.08)
    shin(b, 0x3a3730)
    engine(b, 0x3a3730, AMBER)
    shoulder_light(b, 0.152, 1.428)
    b.add(shotgun())
    return b


def warden(officer):
    """The guard of the laboratories: off-white shells that nobody has cleaned, a mirror for a face."""
    gone = RIOT_GONE
    b = Body(officer, lambda k, p: (k, p) not in gone and k not in ("shotgun", "helmet", "machinegun", "opacity"))
    white = 0x807f77
    dome(b, white, ICE)
    gorget(b, white, 0.0, wear=0.5, lead=52)
    chestplate(b, white, 0.55, "VNS 07", 0.290, 0.186, 1.296, "dark", "LAB SECTOR", ICE)
    shoulder(b, white, 0.5, 1.12, 3, plain=True, under="dark")
    elbow(b, 0x2a2b2d, 0.8, 0.95)
    forearm(b, white, 0.5, under="dark")
    thigh(b, white, 0.5, under="dark")
    knee(b, 0x2a2b2d, 0.8)
    shin(b, white, 0.7, under="dark")
    pack(b, white, ICE, 0.45)
    shoulder_light(b, 0.152, 1.428, 0x54534d)
    b.add(carbine(0x62615b, 0x1c1d20, "VNS W-2"))
    return b


def marksman(officer):
    """The one on the roof: hood and torn mantle, four eyes, a rifle as long as a leg."""
    b = Body(officer, lambda k, p: k not in ("helmet", "opacity") and (k, p) not in {("body", 5300), ("body", 5336), ("body", 5354), ("body", 5426), ("body", 5411), ("body", 5546)})
    cloth = 0x2b2b2e
    halfmask(b)
    spider(b, VIOLET)

    def reach(turn):
        c, s = math.cos(math.radians(turn)), abs(math.sin(math.radians(turn)))
        return 0.150 + 0.110 * s + (0.330 * max(0.0, -c) ** 2 if c < 0 else 0.0)
    forearm(b, 0x2c2e33)
    knee(b, 0x26282b)
    tubes_case(b, 0x2c2e33, VIOLET)
    over = cowl(b, cloth, reach)
    # The light on his back would lie under the cape, so there is one on the hood.
    skin = Skin(over.points, [(q[0], q[i], q[i + 1]) for q in over.faces for i in range(1, len(q) - 1)])
    spot, way, _ = skin.nearest(v3(0.030, 1.690, -0.30))
    way = way if way[2] < 0 else -way
    b.add(on(HEAD, *lampbar(spot + way * 0.0045, way, X, VIOLET, (0.024, 0.0062)), dense=1.2))
    b.add(rifle())
    return b


def hunter(officer):
    """The Retriever, number 04. It follows a trail, and it does not need a weapon."""
    b = Body(officer, lambda k, p: k not in ("helmet", "opacity") and (k, p) not in {("body", 5300), ("body", 5336), ("body", 5354), ("body", 5426), ("body", 5411), ("body", 5546), ("equipment", 3239), ("equipment", 3285), ("body", 5228)})
    snout(b, LIME)
    harness(b, LIME)
    sampler(b, LIME)
    bracer(b, LIME)
    claws(b)
    knee(b, 0x34352c, 1.0)
    return b


def protector(officer):
    """The bodyguard of the last floor. His suit is a photograph, and stays in its own file."""
    b = Body(officer, lambda k, p: True)
    warm = 0xffd9a0
    hood_ = tight(b, ("cordura", {"color": 0x0b0c0e, "fold": 0.15, "weave": 0.0012, "dirt": 0.35}),
                  inside=lambda y, a: math.hypot(*visage(y, a)[[0, 2]]) if MASK[0][0] < y < MASK[-1][0] and abs(a) < 1.40 else None)
    porcelain(b, hood_, warm)
    spine(b, hood_, warm)
    conduit(b, warm, 1)
    conduit(b, warm, -1)
    cuff(b, warm)
    armblade(b, warm)
    return b


RANKS = {"guard": ("patrol", guard), "enforcer": ("riot", enforcer), "marksman": ("patrol", marksman), "warden": ("riot", warden), "hunter": ("patrol", hunter),
         "protector": ("exec_m", protector)}
