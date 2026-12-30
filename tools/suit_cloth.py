"""The player's under-suit: woven muscle and ribbed joints, fitted to the body and painted.

The scans the player is made of wear a hoodie and wide trousers. `fit` pulls both close to the
body and takes their folds away. `paint` then draws a new skin on them, in millimetres on the
body itself: bundles of artificial muscle that run along the limbs, ribs of rubber wherever a
joint bends, and welded seams in between. `glove` does the same for the hands in front of the
camera, with grips on the palm and on the inside of every finger.
"""

import math

import numpy as np

from actor_rig import INDEX
from arm_shape import Sleeve, noise, step

unit = lambda v: v / np.maximum(1e-9, np.linalg.norm(v, axis=-1, keepdims=True))


class Limb:
    """An arm or a leg as a bent line, and coordinates around it."""

    def __init__(self, a, b, c, front):
        self.joint = [np.asarray(p, float) for p in (a, b, c)]
        self.front = np.asarray(front, float)

    def measure(self, p):
        """Along the limb (0 at its root, 1 at elbow or knee, 2 at its end), the angle around it
        in radians, the nearest point of the bone and the distance from it."""
        a, b, c = self.joint
        best, along = np.full(len(p), 9.0), np.zeros(len(p))
        middle, way = np.zeros((len(p), 3)), np.zeros((len(p), 3))
        for k, (s, e) in enumerate(((a, b), (b, c))):
            d = e - s
            t = (p - s) @ d / (d @ d)
            t = np.maximum(t, -0.6) if k == 0 else t
            t = np.minimum(t, 1) if k == 0 else np.clip(t, 0, 1.4)
            spot = s + t[:, None] * d
            far = np.linalg.norm(p - spot, axis=1)
            near = far < best
            best[near], along[near], middle[near], way[near] = far[near], k + t[near], spot[near], unit(d)
        front = unit(self.front - way * (way @ self.front)[:, None])
        side = np.cross(way, front)
        out = p - middle
        return along, np.arctan2((out * side).sum(1), (out * front).sum(1)), middle, best


def limbs(pos):
    """Arms and legs of a skeleton by name."""
    out = {}
    for s in "LR":
        j = lambda n: pos[INDEX[f"{s} {n}"]]
        out[f"{s} arm"] = Limb(j("UpperArm"), j("Forearm"), j("Hand"), [0, 0, 1.0])
        out[f"{s} leg"] = Limb(j("Thigh"), j("Calf"), j("Foot"), [0, 0, 1.0])
    return out


PARTS = ("L arm", "R arm", "L leg", "R leg", "hand", "foot", "trunk")
WORDS = (("L UpperArm", "L Forearm"), ("R UpperArm", "R Forearm"), ("L Thigh", "L Calf"), ("R Thigh", "R Calf"),
         ("Hand", "Finger"), ("Foot", "Toe"), ("Pelvis", "Spine", "Neck", "Clavicle", "Head"))


def shares(bones, weights):
    """How much each point belongs to each of PARTS, one column for every part."""
    from hand_rig import JOINTS
    total = np.zeros((len(bones), len(JOINTS)))
    np.add.at(total, (np.arange(len(bones))[:, None], np.asarray(bones)), np.asarray(weights) / 255)
    return np.stack([total[:, [i for i, n in enumerate(JOINTS) if any(w in n for w in words)]].sum(1) for words in WORDS], 1)


# How thick a leg is, in millimetres, along its length.
LEG = ([-0.6, 0.0, 0.3, 0.6, 0.85, 1.0, 1.15, 1.35, 1.6, 1.8, 2.0], [98, 95, 86, 76, 66, 62, 62, 62, 56, 49, 47])


def fit(points, bones, weights, pos):
    """The points of scan clothes, moved to where a tight suit would be."""
    p = np.array(points, float)
    own = dict(zip(PARTS, shares(bones, weights).T))
    out = p.copy()
    # The trunk: a waist, a flat belly, the chest as it is.
    y = p[:, 1]
    wide = np.interp(y, [0.86, 0.95, 1.05, 1.14, 1.24, 1.34], [0.94, 0.90, 0.86, 0.87, 0.93, 1.0])
    front = np.interp(y, [0.86, 0.95, 1.05, 1.16, 1.28, 1.38], [0.86, 0.80, 0.77, 0.82, 0.93, 1.0])
    back = np.interp(y, [0.86, 0.98, 1.10, 1.22, 1.34], [0.96, 0.94, 0.90, 0.95, 1.0])
    trunk = p * np.stack([wide, np.ones(len(p)), np.where(p[:, 2] > 0, front, back)], 1)
    out += (trunk - p) * own["trunk"][:, None]
    for name, limb in limbs(pos).items():
        w = own[name] * (1 - own["foot"])
        if name[0] == "L" and name.endswith("leg"):
            w = np.where(p[:, 0] < 0.0, 0, w)
        t, _, middle, r = limb.measure(p)
        rows = w > 0.02
        if name.endswith("leg"):
            want = np.interp(t, *LEG) / 1000
            # Folds go, the shape of the muscles stays.
            thin = want + (r - want) * 0.18
            thin = np.minimum(thin, r * 1.04)
            free = step(t, 0.0, 0.35)  # The seat keeps its shape.
            thin = r + (thin - r) * free
        else:
            want = np.interp(t, [0.0, 0.3, 0.7, 1.0, 1.25, 1.6, 1.9, 2.1], [74, 60, 50, 47, 46, 41, 37, 37]) / 1000
            thin = want + (r - want) * 0.35
            thin = r + (np.minimum(thin, r) - r) * step(t, 0.10, 0.45)
        move = middle + (p - middle) * (thin / np.maximum(r, 1e-6))[:, None] - p
        out[rows] += (move * w[:, None])[rows]
    return out


def sleeves(pos):
    """The change of shape for the finer sleeves in front of the camera (refine() in
    pack_player.py): tight, and never thinner than the end of the glove inside."""
    arms = [Sleeve(pos, s) for s in "LR"]

    def shape(points, bones, weights):
        out = points.copy()
        for s, own in ((arms[0], points[:, 0] > 0), (arms[1], points[:, 0] <= 0)):
            t, middle, way, r = s.measure(points[own])
            # The straps of the launcher hold on to the left one.
            want = np.interp(t, [-1.0, -0.5, 0.0, 0.3, 0.85, 1.1], [58, 50, 47, 46, 41, 40] if s.s == "L" else [56, 48, 44, 42, 38.5, 38]) / 1000
            slim = np.minimum(want + (r - want) * 0.30, r)
            slim = np.where(r > 0.040, np.maximum(slim, 0.0375), np.minimum(r, slim))
            out[own] = middle + way * slim[:, None]
        return out
    return shape


def smooth_normals(points, tris):
    """Normals of a skin without hard edges. Points at the same place count as one."""
    corners = np.array(tris)
    a, b, c = (points[corners[:, k]] for k in range(3))
    flat = np.cross(b - a, c - a)
    known, place = {}, np.zeros(len(points), int)
    for i, q in enumerate(np.round(points, 5)):
        place[i] = known.setdefault(tuple(q), len(known))
    total = np.zeros((len(known), 3))
    for k in range(3):
        np.add.at(total, place[corners[:, k]], flat)
    return unit(total)[place]


# ------------------------------------------------------------------- pattern


def ridges(x, sharp=1.6):
    """Rounded backs and narrow valleys, 0..1, one for every step of 1."""
    return 1 - np.abs(np.cos(np.pi * x)) ** (2 * sharp)


def line(x, wide):
    return np.exp(-(x / wide) ** 2)


class Skin:
    """The drawing: height in millimetres, how bright, and how dull, for places on the body."""

    def __init__(self, n):
        self.h, self.tone, self.rough = np.zeros(n), np.ones(n), np.full(n, 0.74)

    def lay(self, w, h, tone, rough):
        self.h += (h - self.h) * w
        self.tone += (tone - self.tone) * w
        self.rough += (rough - self.rough) * w


def muscle(along, around, radius, seed, fibres=2.6, bundle=7):
    """Bundles of fibres that run along a limb and twist a little. Lengths in millimetres."""
    twist = around + 0.0022 * along + 0.10 * np.sin(along / 47 + seed)
    count = max(3, round(2 * math.pi * radius / (fibres * bundle)))
    k = twist / (2 * math.pi) * count
    big, fine = ridges(k, 0.55), ridges(k * bundle, 1.0)
    # Every bundle is tied down now and then.
    tie = line((along + 23 * np.sin(np.floor(k) * 2.4)) % 58 - 29, 1.5)
    h = 1.25 * big + 0.42 * fine - 0.75 * tie
    return h, 0.66 + 0.28 * big + 0.16 * fine - 0.18 * tie, 0.66 - 0.10 * big + 0.12 * tie


def ribs(x, pitch=8.0):
    """Rubber rings where something bends."""
    r = ridges(x / pitch, 1.3)
    return 1.9 * r - 0.5, 0.42 + 0.45 * r, 0.50 - 0.05 * r


def suit(p, own, pos):
    """The drawing for many places `p` of the under-suit. `own` is what `shares` says of them."""
    skin = Skin(len(p))
    own = dict(zip(PARTS, own.T))
    q = p * 1000
    x, y, z = q[:, 0], q[:, 1], q[:, 2]
    turn = np.arctan2(x, z)
    # The trunk: fibres up the belly and the back, fanned out over the chest.
    fan = turn + 0.0016 * (y - 1200) * np.sign(x) * step(np.abs(x), 5, 60)
    skin.lay(np.ones(len(p)), *muscle(y, fan, 150, 1, 3.2))
    # Ribs around the waist, highest at the sides, so that it can bend.
    waist = step(y, 985, 1030) * (1 - step(y, 1150, 1210))
    side = step(np.abs(np.sin(turn)), 0.55, 0.85)
    skin.lay(waist * side, *ribs(y + 26 * np.cos(turn) ** 2, 9.0))
    for name, limb in limbs(pos).items():
        t, a, _, r = limb.measure(p)
        upper, lower = (np.linalg.norm(limb.joint[k + 1] - limb.joint[k]) * 1000 for k in (0, 1))
        mm = np.where(t < 1, (t - 1) * upper, (t - 1) * lower)  # From the elbow or the knee.
        w = own[name]
        leg = name.endswith("leg")
        skin.lay(w, *muscle(mm, a, 70 if leg else 44, 3 + leg, 3.0 if leg else 2.4))
        # Where it folds the ribs are narrow, on the outside they fan out.
        inner = (-np.cos(a) if leg else np.cos(a)) * 0.5 + 0.5
        bend = (1 - step(np.abs(mm), 34, 52)) * w
        skin.lay(bend, *ribs(mm * (1.12 - 0.30 * (1 - inner)), 8.4))
        root = step(-mm, upper * 0.80, upper * 0.88) * w
        skin.lay(root, *ribs(mm + 14 * np.cos(a), 9.0))
        if not leg:
            wrist = step(mm, lower * 0.86, lower * 0.90) * w
            skin.lay(wrist, *ribs(mm, 6.0))
        # A welded seam along both sides.
        for at in (math.pi / 2, -math.pi / 2):
            off = np.abs(np.angle(np.exp(1j * (a - at)))) * r * 1000
            skin.lay(line(off, 4.2) * w * (1 - bend) * (1 - root), np.full(len(p), 0.9), np.full(len(p), 0.95), np.full(len(p), 0.55))
            skin.h -= 1.0 * line(np.abs(off) - 5.0, 0.8) * w * (1 - bend)
    # The seam down the front and the spine.
    middle = line(x, 5.0) * own["trunk"]
    skin.lay(middle, np.full(len(p), 1.0), np.full(len(p), 0.9), np.full(len(p), 0.5))
    # Boots: smooth moulded rubber with a few deep grooves.
    foot = own["foot"]
    groove = line((y + 0.35 * z) % 26 - 13, 1.2)
    skin.lay(foot, -1.4 * groove, 0.78 - 0.4 * groove, 0.52 + 0.1 * groove)
    # Years in the rain: unevenness, and grime in the valleys.
    skin.h += 0.10 * noise(q / 3.1, 21)
    skin.tone *= 0.93 + 0.16 * noise(q / 60, 5) + 0.09 * noise(q / 11, 6)
    skin.rough += 0.05 * noise(q / 24, 9)
    return skin


BASE = np.array([0.105, 0.113, 0.128])  # A cold black.


def write(skin, rows, cols, images, pixel, strength=0.8):
    """Turn a drawing into the two pictures. `pixel` is the size of one in millimetres."""
    paint, surface = images
    height = np.zeros(paint.shape[:2])
    height[rows, cols] = skin.h
    known = np.zeros(paint.shape[:2], bool)
    known[rows, cols] = True
    dy, dx = np.gradient(height / pixel)
    # No slope over the edge of a piece, there is nothing to compare with.
    inside = known.copy()
    for shift, axis in ((1, 0), (-1, 0), (1, 1), (-1, 1)):
        inside &= np.roll(known, shift, axis)
    deep = 0.62 + 0.38 * step(skin.h, -1.0, 0.7)
    paint[rows, cols, :3] = np.clip((skin.tone * deep)[:, None] * BASE, 0, 1)
    for channel, slope in ((3, -dx), (1, dy)):
        s = np.where(inside, np.clip(slope * strength, -0.85, 0.85), 0)
        surface[..., channel][known] = (0.5 + 0.5 * s)[known]
    surface[rows, cols, 0] = np.clip(skin.rough, 0.25, 0.95)
    surface[rows, cols, 2] = 0


def glove(q, facing, joints, side, wrist, ahead, across, palm):
    """The drawing for a glove. `q` are millimetres from the wrist, `joints` the three joints of
    all five fingers, thumb first, in the same millimetres."""
    n = len(q)
    skin = Skin(n)
    x, z = q @ across, q @ ahead
    inner = np.clip((facing @ palm - 0.05) * 3, 0, 1)
    # The back of the hand: fibres towards the knuckles. The palm: a tight hexagonal grip.
    h, tone, rough = muscle(z, x / 14.0, 14, 2, 2.0, 5)
    skin.lay(np.ones(n), h * 0.55, tone, rough + 0.02)
    u, v = x / 3.4, z / 3.4
    hexes = np.cos(2 * np.pi * u) + np.cos(2 * np.pi * (0.5 * u + 0.866 * v)) + np.cos(2 * np.pi * (0.5 * u - 0.866 * v))
    grip = step(hexes, -0.9, 0.5)
    skin.lay(inner, 0.42 * grip, 0.60 + 0.22 * grip, 0.66 - 0.10 * grip)
    # Pads on the palm: ball of the thumb, outer edge, below the fingers. Raised, with a groove.
    for cx, cz, hx, hz, lean, corner in ((21, 43, 11, 21, -0.30, 5), (-20, 45, 12, 23, 0.10, 5), (-5, 86, 29, 6.5, 0.06, 4)):
        a, b = x - cx - lean * (z - cz), z - cz
        dx, dz = np.abs(a) - hx + corner, np.abs(b) - hz + corner
        edge = np.hypot(np.maximum(dx, 0), np.maximum(dz, 0)) + np.minimum(np.maximum(dx, dz), 0) - corner
        on = inner / (1 + np.exp(edge * 2.4))
        slots = line((a + b) % 9.0 - 4.5, 0.7)
        skin.lay(on, 1.5 - 0.7 * slots, 0.96 - 0.4 * slots, np.full(n, 0.56))
        skin.h -= inner * 0.9 * line(edge, 0.8)
        skin.tone *= 1 - inner * 0.45 * line(edge, 0.9)
    # Fingers: ribbed rings at every joint, pads between them.
    for f, chain in enumerate(joints):
        for k in (0, 1, 2):
            a = chain[k]
            b = chain[k + 1] if k < 2 else chain[2] + (chain[2] - chain[1]) * 0.8
            way = unit(b - a)
            off = q - a
            along = off @ way
            far = np.linalg.norm(off - along[:, None] * way, axis=1)
            long = np.linalg.norm(b - a)
            close = 1 - step(far, 11.5, 14.0)
            if k or f == 0:
                w = close * (1 - step(np.abs(along), 6.0, 8.0))
                skin.lay(w, *(v * m for v, m in zip(ribs(along, 3.4), (0.42, 0.9, 1.15))))
            if k:
                w = close * inner * step(along, 7, 9) * (1 - step(along, long - 9, long - 7))
                cut = line(along % 4.2 - 2.1, 0.5)
                skin.lay(w, 0.9 - 0.6 * cut, 0.95 - 0.4 * cut, np.full(n, 0.58))
    # The three lines every palm has, pressed in by use.
    for off in (np.hypot(x - 32, z - 36) - 27, z - 63 - 0.28 * x, z - 77 + 0.22 * x):
        at = inner * (np.abs(x) < 34) * (z > 14) * (z < 90) * line(off, 0.8)
        skin.h -= at * 0.5
        skin.tone *= 1 - 0.3 * at
    # Bellows at the wrist.
    fold = line(z + 2, 12)
    skin.lay(fold, *(v * m for v, m in zip(ribs(z, 5.0), (0.5, 1, 1))))
    skin.h += 0.05 * noise(q / 1.1, 21)
    skin.tone *= 0.93 + 0.14 * noise(q / 17, 5) + 0.10 * noise(q / 4.1, 6)
    skin.rough += 0.06 * noise(q / 8, 9) - 0.10 * inner * step(noise(q / 13, 4), 0.1, 0.6)
    return skin
