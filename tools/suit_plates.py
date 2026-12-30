"""The hard plates of the player's suit, from the shoulders to the boots, and the fingers.

The rule is the one of the mask (suit_mask.py): the left side is closed and pale, the right side
dark and slim. The left arm carries the launcher and takes the blows, so it has the big shoulder.
The right arm draws the blade and has hardly any. Across the chest runs the same stroke as
across the face, from the right ribs to the left shoulder, with the same broken light in it.
Every plate follows the body: rays from outside look for it (Wrap in player_shapes.py).
"""

import math

import numpy as np

from actor_rig import INDEX
from player_shapes import Wrap, blur, rigid, unit
from suit_mask import AMBER, BLACK, CARBON, CLOTH, DARK_GLASS, GRAPHITE, GUN, ICE, PALE, RUBBER, SILVER, TAPE, VOID
from suit_shapes import Surface, cut, darker, hose, on, panel, screw, strip, turned


class Hull:
    """A list of shapes, and short ways to add to it. `flip` mirrors the first coordinate."""

    def __init__(self, surface, weights, flip=1):
        self.parts, self.surface, self.weights, self.flip = [], surface, weights, flip

    def turn(self, points):
        return [(p[0] * self.flip, p[1]) for p in points]

    def lay(self, outline, tint, **k):
        self.parts.append(panel(self.surface, self.turn(outline), tint, self.weights, **k))

    def split(self, outline, a, b, gap, tints, **k):
        """One outline cut in two along a line. The first tint is for the piece that lies
        further towards the start of the second coordinate."""
        flat = lambda p: [tuple(q) for q in self.surface.flat(self.turn(p))]
        pieces = cut(flat(outline), flat([a])[0], flat([b])[0], gap)
        pieces = sorted(pieces, key=lambda p: np.mean([q[1] for q in p]))
        for piece, tint in zip(pieces, tints):
            if tint and len(piece) > 2:
                self.parts.append(panel(self.surface, piece, tint, self.weights, flat=True, **k))

    def line(self, path, wide, tint, **k):
        self.parts.append(strip(self.surface, self.turn(path), wide, tint, self.weights, **k))

    def screws(self, places, up, size=0.0026):
        for p in places:
            self.parts.append(screw(self.surface, self.turn([p])[0], size, GUN, self.weights, up))


class Ground:
    """A flat field of rays: the back of a hand, the top of a boot. Coordinates in metres."""

    def __init__(self, cast, origin, x, y, up, wide, long, reach=0.05, smooth=5, n=21):
        self.o, self.x, self.y, self.up = np.asarray(origin, float), x, y, up
        self.us, self.vs = np.linspace(-wide, wide, n), np.linspace(*long, n)
        h = np.array([[cast(self.o + x * u + y * v, up, reach) for u in self.us] for v in self.vs])
        known = np.isfinite(h)
        h = np.where(known, h, np.nanmedian(h))
        self.h = blur(np.maximum(blur(h, smooth), h - 0.002), 2)

    def surface(self):
        return Surface(self.at, (1, 1))

    def at(self, u, v, up=0.0):
        i = np.clip(np.interp(v, self.vs, np.arange(len(self.vs))), 0, len(self.vs) - 1.001)
        j = np.clip(np.interp(u, self.us, np.arange(len(self.us))), 0, len(self.us) - 1.001)
        a, b = int(i), int(j)
        p, q = i - a, j - b
        h = ((self.h[a, b] * (1 - q) + self.h[a, b + 1] * q) * (1 - p)
             + (self.h[a + 1, b] * (1 - q) + self.h[a + 1, b + 1] * q) * p)
        return self.o + self.x * u + self.y * v + self.up * (h + up)


# --------------------------------------------------------------------- arms


def shoulder(body, joint, s, name):
    """The upper arm: a big closed shoulder on the left, a slim one on the right."""
    top, elbow = joint[INDEX[f"{name} UpperArm"]], joint[INDEX[f"{name} Forearm"]]
    upper = Wrap(body.ray, top, elbow, np.array([s, 0.25, 0.0]), (-120, 120), (-0.30, 0.95), 10)
    h = Hull(on(upper), rigid(INDEX[f"{name} UpperArm"]), s)
    if name == "L":
        # Three shells, one over the other, like the back of a beetle.
        h.lay([(-46, 0.22), (46, 0.22), (58, 0.33), (34, 0.44), (4, 0.49), (-30, 0.44), (-54, 0.33)], GRAPHITE, lift=0.003, thick=0.005, crown=0.002)
        h.lay([(-62, 0.08), (64, 0.08), (72, 0.20), (44, 0.31), (2, 0.36), (-40, 0.31), (-68, 0.20)], PALE, lift=0.013, thick=0.005, crown=0.004, deep=0.012)
        dome = [(-30, -0.23), (16, -0.25), (58, -0.16), (80, 0.00), (74, 0.10), (36, 0.19), (0, 0.23), (-36, 0.19), (-74, 0.10), (-76, -0.02), (-58, -0.15)]
        h.split(dome, (-90, 0.10), (90, -0.14), 0.0030, (GRAPHITE, PALE), lift=0.020, thick=0.007, bevel=0.0024, crown=0.012, deep=0.016, step=0.020)
        for a, b in ((-60, -36), (-30, -26), (-12, 14), (22, 30)):
            h.line([(a, 0.075 - a * 0.00133 - 0.0785), (b, 0.075 - b * 0.00133 - 0.0785)], 0.0022, ICE, up=0.0245)
        h.screws([(-60, 0.06), (58, -0.06), (0, 0.17)], 0.0325, 0.0032)
    else:
        h.lay([(-26, -0.16), (20, -0.17), (50, -0.07), (54, 0.05), (24, 0.14), (-14, 0.17), (-50, 0.07), (-50, -0.06)], GRAPHITE,
              lift=0.007, thick=0.0055, bevel=0.002, crown=0.004, deep=0.010, step=0.020)
        h.lay([(-44, 0.10), (-12, 0.20), (26, 0.17), (50, 0.09), (54, 0.20), (22, 0.32), (-16, 0.34), (-50, 0.22)], CARBON,
              lift=0.002, thick=0.005, crown=0.002)
        h.line([(-18, 0.06), (16, 0.02)], 0.0022, ICE, up=0.0168)
    h.lay([(-40, 0.55), (34, 0.52), (46, 0.60), (40, 0.76), (8, 0.82), (-30, 0.78), (-46, 0.66)], CARBON, lift=0.002, thick=0.0045, crown=0.002)
    h.line([(-44, 0.50), (0, 0.515), (44, 0.485)], 0.010, TAPE, up=0.0012)
    return h.parts


def forearm(body, joint, s, name, fine):
    """Elbow, forearm and the hinge of the wrist."""
    elbow, wrist = joint[INDEX[f"{name} Forearm"]], joint[INDEX[f"{name} Hand"]]
    lower = Wrap(body.ray, elbow, wrist, np.array([s, 0.25, 0.0]), (-150, 150), (-0.10, 1.0), 8)
    h = Hull(on(lower), rigid(INDEX[f"{name} Forearm"]), s)
    step = 0.010 if fine else 0.019
    first, second = (PALE, GRAPHITE) if name == "L" else (CARBON, GRAPHITE)
    # Elbow: a cup with a pin through it.
    h.lay([(-22, -0.075), (22, -0.075), (42, 0.0), (36, 0.075), (0, 0.105), (-36, 0.075), (-42, 0.0)], first, lift=0.004, thick=0.006,
          bevel=0.0018, crown=0.009, step=step)
    # Two shells along the bone. Between them lies an open channel with a rod in it.
    shell = [(-68, 0.18), (-30, 0.125), (26, 0.125), (66, 0.17), (74, 0.40), (66, 0.66), (46, 0.84), (18, 0.875), (-20, 0.875), (-48, 0.82),
             (-68, 0.62), (-76, 0.40)]
    flat = [tuple(p) for p in h.surface.flat(h.turn(shell))]
    a, b = h.surface.flat(h.turn([(14, 0.10), (-8, 0.92)]))
    outer, inner = cut(flat, a, b, 0.0095)
    if np.mean([p[0] for p in outer]) * s < np.mean([p[0] for p in inner]) * s:
        outer, inner = inner, outer   # `outer` is towards the thumb.
    lay = lambda outline, tint, **k: h.parts.append(panel(h.surface, outline, tint, h.weights, flat=True, **{"step": step, **k}))
    c, d = h.surface.flat(h.turn([(80, 0.36), (0, 0.44)]))
    for piece, tint in zip(sorted(cut(outer, c, d, 0.0024), key=lambda p: np.mean([q[1] for q in p])), (second, first)):
        lay(piece, tint, lift=0.002, thick=0.0058, crown=0.0015, bevel=0.0017)
    c, d = h.surface.flat(h.turn([(-80, 0.60), (4, 0.52)]))
    for piece, tint in zip(sorted(cut(inner, c, d, 0.0024), key=lambda p: np.mean([q[1] for q in p])), (first, second)):
        lay(piece, tint, lift=0.002, thick=0.0058, crown=0.0015, bevel=0.0017)
    at = lambda t, off=0.0: (14 - 22 * (t - 0.10) / 0.82 + off, t)
    h.line([at(0.13), at(0.86)], 0.0120, BLACK, up=0.0016, height=0.0008)
    for t0, t1 in ((0.17, 0.30), (0.315, 0.33), (0.40, 0.445), (0.47, 0.66), (0.68, 0.692), (0.735, 0.80)):
        h.line([at(t0), at(t1)], 0.0021, ICE, up=0.0036, height=0.0006)
    # Raised blocks: a cooler near the elbow, a small hatch near the wrist.
    h.lay([(34, 0.205), (58, 0.215), (61, 0.335), (38, 0.32)], BLACK, lift=0.0072, thick=0.0022, bevel=0.0008, deep=0.004, step=step)
    for k in range(5):
        t = 0.222 + k * 0.021
        h.lay([(38, t), (57, t + 0.004), (57.4, t + 0.012), (38.4, t + 0.008)], GUN, lift=0.0092, thick=0.0016, bevel=0.0005, deep=0.002,
              step=0.02, corner=0.0008)
    h.lay([(-24, 0.70), (-46, 0.67), (-50, 0.60), (-34, 0.585), (-20, 0.60)], first, lift=0.0080, thick=0.0026, bevel=0.0011, deep=0.004, step=step)
    h.screws([(-28, 0.165), (56, 0.50), (30, 0.80), (-34, 0.79), (-60, 0.40), (18, 0.155)], 0.0083, 0.0022)
    # The hinge: narrow rings that slide over each other when the hand turns.
    for k, (t, wide) in enumerate(((0.905, 50), (0.945, 42))):
        h.lay([(-wide, t - 0.012), (wide, t - 0.012), (wide - 6, t + 0.018), (-wide + 6, t + 0.018)], GUN if k else second,
              lift=0.0030 - 0.0006 * k, thick=0.0036, bevel=0.0010, step=step, crown=0.0008)
    return h.parts


def hand(body, joint, tips, s, name, index, fine):
    """The back of the hand, the knuckles and the backs of the fingers.

    `joint` gives the place of every joint by name, `index` the bone by name. Nothing here lies on
    the inside of the hand: that has to close around blade, rungs and necks.
    """
    wrist, first, middle = joint["Hand"], joint["Finger1"], joint["Finger2"]
    ahead = unit(middle - wrist)
    side = unit((first - middle) - ahead * ((first - middle) @ ahead))
    out = np.array([s, 0.25, 0.0])
    back = np.cross(side, ahead)
    back = back * np.sign(back @ out)
    long = float((middle - wrist) @ ahead)
    ground = Ground(body.ray, wrist, side, ahead, back, 0.040, (0.0, long + 0.004), 0.05)
    h = Hull(ground.surface(), rigid(index("Hand")))
    L = long
    step = 0.007 if fine else 0.016
    # Two shells with the stroke between them.
    shell = [(-0.022, 0.016), (0.012, 0.012), (0.026, 0.026), (0.031, L * 0.62), (0.027, L * 0.80), (0.008, L * 0.84), (-0.014, L * 0.80),
             (-0.031, L * 0.70), (-0.031, 0.034)]
    tints = (PALE, GRAPHITE) if name == "L" else (GRAPHITE, CARBON)
    h.split(shell, (-0.040, 0.024), (0.040, L * 0.80), 0.0062, tints[::-1], lift=0.0008, thick=0.0048, bevel=0.0014, crown=0.0016, step=step)
    way = lambda t: (-0.040 + 0.080 * t, 0.024 + (L * 0.80 - 0.024) * t)
    h.line([way(0.13), way(0.86)], 0.0090, BLACK, up=0.0010, height=0.0006)
    for a, b in ((0.20, 0.36), (0.40, 0.42), (0.47, 0.66), (0.72, 0.78)):
        h.line([way(a), way(b)], 0.0019, ICE, up=0.0027, height=0.0005, step=0.006)
    if fine:
        h.lay([(-0.024, L * 0.46), (-0.010, L * 0.55), (-0.012, L * 0.68), (-0.025, L * 0.62)], tints[0], lift=0.0066, thick=0.0020,
              bevel=0.0008, deep=0.003, step=step)
        for k in range(3):
            h.lay([(0.009 + k * 0.0052, 0.021), (0.012 + k * 0.0052, 0.021), (0.014 + k * 0.0052, 0.033), (0.011 + k * 0.0052, 0.033)], VOID,
                  lift=0.0060, thick=0.0009, bevel=0.0002, deep=0.002, step=None, corner=0.0006)
        h.screws([(-0.017, 0.021), (0.0255, L * 0.52), (-0.027, L * 0.36)], 0.0066, 0.0017)
    parts = h.parts
    for f in range(5):
        chain = [f"Finger{f}", f"Finger{f}1", f"Finger{f}2"]
        if chain[2] not in joint:
            continue
        place = [joint[n] for n in chain] + [tips[f]]
        for k in range(3):
            if f == 0 and k == 0:
                continue
            a, b = place[k], place[k + 1]
            size = float(np.linalg.norm(b - a))
            # Fingers lie next to each other. A longer ray would find the neighbour.
            up = back if f else unit(back * 0.75 + side * 0.65)
            wrap = Wrap(body.ray, a, b, up, (-66, 66), (-0.10, 1.0), 4, 0.0150)
            bone = index(chain[k])
            g = Hull(on(wrap), rigid(bone))
            dark = tints[0] if (f + k) % 2 == 0 else GRAPHITE
            near, far = 0.0065 / size, 1 - 0.0060 / size
            if k == 2:
                # The cap over the finger tip ends in a blunt nail.
                g.lay([(-44, near), (44, near), (48, 0.55), (30, 0.86), (0, 0.93), (-30, 0.86), (-48, 0.55)], GRAPHITE, lift=0.0004,
                      thick=0.0022, bevel=0.0008, crown=0.0005, step=0.006 if fine else 0.014, corner=0.0015 if fine else 0)
                continue
            if k == 0:
                # The knuckle guard sits right on the joint.
                g.lay([(-34, -0.16), (34, -0.16), (52, near * 0.6), (30, near * 1.7), (0, near * 2.1), (-30, near * 1.7), (-52, near * 0.6)], tints[0],
                      lift=0.0010, thick=0.0040, bevel=0.0014, crown=0.0022, step=0.006 if fine else 0.014, corner=0.0015 if fine else 0)
                near = near * 2.1 + 0.02
            g.lay([(-46, near), (0, near + 0.05), (46, near), (54, (near + far) / 2), (42, far), (0, far - 0.05), (-42, far), (-54, (near + far) / 2)],
                  dark, lift=0.0005, thick=0.0026, bevel=0.0009, crown=0.0007, step=0.006 if fine else 0.014, corner=0.0012 if fine else 0)
            if fine and f and k == 1:
                g.line([(0, near + 0.16), (0, far - 0.16)], 0.0022, BLACK, up=0.0040, height=0.0003, step=0.006)
            parts += g.parts
            g.parts = []
        # Everything of this finger that is still on the last hull.
        parts += [p for p in g.parts if p not in parts]
    return parts


# --------------------------------------------------------------------- legs


def leg(body, joint, s, name):
    hip, knee, ankle = (joint[INDEX[f"{name} {b}"]] for b in ("Thigh", "Calf", "Foot"))
    left = name == "L"
    parts = []
    # Thigh: a long shell outside, a second one in front of it.
    thigh = Wrap(body.ray, hip, knee, np.array([s, 0, 0.45]), (-110, 110), (0.10, 0.98), 10, 0.2)
    h = Hull(on(thigh), rigid(INDEX[f"{name} Thigh"]), -s)
    h.split([(-40, 0.30), (0, 0.22), (34, 0.27), (52, 0.42), (46, 0.66), (22, 0.80), (-12, 0.80), (-38, 0.66), (-50, 0.46)],
            (-70, 0.44), (70, 0.62), 0.0030, (GRAPHITE if left else CARBON, PALE if left else GRAPHITE), lift=0.003, thick=0.006, crown=0.003, step=0.020)
    h.line([(-58, 0.565), (-30, 0.565), (60, 0.60), (88, 0.60)], 0.016, TAPE, up=0.0014)
    if left:
        # Spare rounds for the launcher.
        for k in range(4):
            a = -20 + k * 11
            h.lay([(a, 0.335), (a + 7.5, 0.335), (a + 7.5, 0.415), (a, 0.415)], BLACK, lift=0.0085, thick=0.0060, bevel=0.0016, deep=0.007, step=0.02)
            h.line([(a + 3.7, 0.350), (a + 3.7, 0.366)], 0.004, AMBER if k == 0 else GUN, up=0.0150, height=0.0004)
    else:
        for t0, t1 in ((0.33, 0.42), (0.435, 0.445)):
            h.line([(4, t0), (6, t1)], 0.0022, ICE, up=0.0122)
    h.screws([(-34, 0.34), (28, 0.31), (30, 0.70), (-22, 0.74)], 0.0098, 0.003)
    parts += h.parts
    # Knee and shin.
    shin = Wrap(body.ray, knee, ankle, np.array([0.22 * s, 0, 1.0]), (-125, 125), (-0.24, 0.98), 10, 0.10)
    h = Hull(on(shin), rigid(INDEX[f"{name} Calf"]), -s)
    h.lay([(-24, -0.18), (22, -0.18), (40, -0.09), (42, 0.02), (22, 0.09), (0, 0.115), (-22, 0.09), (-42, 0.02), (-40, -0.09)],
          PALE if left else GRAPHITE, lift=0.007, thick=0.007, bevel=0.002, crown=0.008, step=0.020)
    h.lay([(-50, 0.02), (-24, 0.115), (0, 0.145), (24, 0.115), (50, 0.02), (56, 0.10), (30, 0.20), (0, 0.23), (-30, 0.20), (-56, 0.10)], CARBON,
          lift=0.002, thick=0.005, crown=0.001, step=0.020)
    ridge = [(0, 0.24), (0, 0.90)]
    h.split([(-48, 0.19), (-26, 0.235), (0, 0.262), (26, 0.235), (48, 0.19), (58, 0.34), (54, 0.60), (38, 0.80), (12, 0.92), (-12, 0.92), (-38, 0.80),
             (-54, 0.60), (-58, 0.34)], (-70, 0.70), (70, 0.46), 0.0030, (GRAPHITE, CARBON if left else GRAPHITE), lift=0.003, thick=0.006,
            crown=0.002, step=0.020, relief=lambda q: 0.0055 * max(0.0, 1 - abs(q[0]) / 0.020))
    for t0, t1 in ((0.33, 0.44), (0.455, 0.465)):
        h.line([(17 if left else -17, t0), (14 if left else -14, t1)], 0.0022, ICE, up=0.0118)
    h.screws([(-42, 0.27), (42, 0.27), (30, 0.78), (-30, 0.78)], 0.0094, 0.003)
    # The calf is open, held by two bands.
    for t in (0.36, 0.60):
        h.line([(54, t), (92, t + 0.02), (122, t + 0.03)], 0.018, TAPE, up=0.0014)
        h.line([(-54, t), (-92, t + 0.02), (-122, t + 0.03)], 0.018, TAPE, up=0.0014)
    parts += h.parts
    # The boot: a cap over the toes, a plate on the instep.
    toe = joint[INDEX[f"{name} Toe0"]]
    ahead = unit((toe - ankle) * [1, 0, 1])
    side = np.cross([0, 1.0, 0], ahead)
    up = np.array([0, 1.0, 0])
    base = np.array([ankle[0], 0.0, ankle[2]])
    far = float((toe - ankle) @ ahead)
    ground = Ground(body.ray, base, side, ahead, up, 0.050, (0.045, far + 0.080), 0.16, 5)
    h = Hull(ground.surface(), rigid(INDEX[f"{name} Toe0"]))
    h.lay([(-0.036, far + 0.004), (0.036, far + 0.004), (0.041, far + 0.030), (0.028, far + 0.062), (0, far + 0.072), (-0.028, far + 0.062),
           (-0.041, far + 0.030)], GRAPHITE, lift=0.001, thick=0.0045, crown=0.002, step=0.020, deep=0.012)
    parts += h.parts
    h = Hull(ground.surface(), rigid(INDEX[f"{name} Foot"]))
    h.lay([(-0.030, 0.062), (0.030, 0.062), (0.035, far - 0.016), (0, far - 0.004), (-0.035, far - 0.016)], CARBON, lift=0.001, thick=0.0045,
          crown=0.002, step=0.020, deep=0.010)
    return parts + h.parts


# -------------------------------------------------------------------- trunk


def chest(body):
    # Degrees grow towards the left of the body, the second number runs down from the collar bones.
    wrap = Wrap(body.ray, (0, 1.44, -0.01), (0, 0.99, 0.0), (0, 0, 1), (-95, 95), (0, 1), 12, 0.32)
    bone = lambda n: rigid(INDEX[n])
    h = Hull(on(wrap), bone("Spine2"), -1)
    whole = [(-58, 0.07), (-36, -0.03), (-15, 0.03), (0, 0.055), (15, 0.03), (36, -0.03), (58, 0.07), (68, 0.21), (62, 0.36), (36, 0.47), (12, 0.45),
             (0, 0.42), (-12, 0.45), (-36, 0.47), (-62, 0.36), (-68, 0.21)]
    stroke = lambda a: 0.235 - 0.0050 * a
    flat = [tuple(p) for p in h.surface.flat(h.turn(whole))]
    a, b = h.surface.flat(h.turn([(-60, stroke(-60)), (60, stroke(60))]))
    upper, lower = sorted(cut(flat, a, b, 0.011), key=lambda p: np.mean([q[1] for q in p]))
    lay = lambda outline, tint, **k: h.parts.append(panel(h.surface, outline, tint, h.weights, flat=True, **{"step": 0.020, **k}))
    c, d = h.surface.flat(h.turn([(-25, -0.1), (-46, 0.5)]))
    for piece, tint in zip(sorted(cut(upper, c, d, 0.003), key=lambda p: np.mean([q[0] for q in p])), (GRAPHITE, CARBON)):
        lay(piece, tint, lift=0.004, thick=0.007, bevel=0.002, crown=0.005)
    c, d = h.surface.flat(h.turn([(72, 0.27), (-2, 0.50)]))
    for piece, tint in zip(sorted(cut(lower, c, d, 0.003), key=lambda p: np.mean([q[1] for q in p])), (PALE, GRAPHITE)):
        lay(piece, tint, lift=0.004, thick=0.007, bevel=0.002, crown=0.005)
    # The stroke, and around its middle the ring that makes it the sign for "nothing".
    h.line([(x, stroke(x)) for x in (-52, -30, 0, 30, 46)], 0.0150, DARK_GLASS, up=0.0040, height=0.0008)
    for x0, x1, off, wide in ((-46, -40, 0.0, 2.2), (-36, -17, 0.004, 2.4), (-13.5, -11.5, 0.004, 2.4), (-3, 3.4, 0.0, 2.6), (12, 14, -0.004, 2.2), (17, 34, -0.004, 2.4),
                              (37, 39, 0.0, 2.2)):
        h.line([(x0, stroke(x0) + off), (x1, stroke(x1) + off)], wide / 1000, ICE, up=0.0062, height=0.0006)
    middle = h.surface.flat(h.turn([(0, stroke(0))]))[0]
    spot, way = h.surface.at(middle, 0.0075), h.surface.out(middle)
    h.parts.append(turned(spot, way, [(0.0215, -0.004), (0.0215, 0.0050), (0.0203, 0.0062), (0.0178, 0.0062), (0.0166, 0.0050), (0.0166, -0.004)],
                          [GUN, GUN, SILVER, GUN, GUN], h.weights, 32))
    h.screws([(-50, 0.11), (50, 0.11), (-54, 0.33), (54, 0.33), (-20, 0.055), (26, 0.40)], 0.0135, 0.0034)
    parts = h.parts
    # Lames over the belly. They slide over each other when the waist bends.
    for i in range(5):
        t = 0.485 + i * 0.098
        g = Hull(h.surface, bone("Spine1" if i < 2 else "Spine"), -1)
        wide = 33 - i * 2.4
        for k in (-1, 1):
            tint = (PALE if i == 1 else GRAPHITE) if k > 0 else CARBON
            g.lay([(k * 5.5, t + 0.012), (k * wide * 0.8, t - 0.010), (k * wide, t + 0.012), (k * wide * 0.92, t + 0.066), (k * 14, t + 0.084), (k * 5.5, t + 0.080)],
                  tint, lift=0.0035 - 0.0004 * i, thick=0.0048, bevel=0.0015, crown=0.0015, step=0.020)
        g.lay([(-3.6, t + 0.020), (3.6, t + 0.020), (4.2, t + 0.050), (0, t + 0.074), (-4.2, t + 0.050)], GUN, lift=0.002, thick=0.0042, bevel=0.0014, step=0.02)
        parts += g.parts
    return parts


def spine(body):
    """The back: a chain of vertebrae with a line of data in it, ribs, and the shoulder blades."""
    wrap = Wrap(body.ray, (0, 1.46, 0.0), (0, 0.99, 0.0), (0, 0, -1), (-85, 85), (0, 1), 8, 0.3)
    # Here degrees grow towards the left of the body as they are.
    parts, n = [], 9
    for i in range(n):
        t = 0.045 + i * 0.104
        bone = rigid(INDEX["Spine2" if i < 4 else "Spine1" if i < 7 else "Spine"])
        h = Hull(on(wrap), bone, 1)
        k = [1.0, 1.05, 1.1, 1.05, 1.0, 0.95, 0.9, 0.9, 0.95][i]
        for m in (-1, 1):
            h.lay([(m * 1.5, t + 0.006), (m * 6.5 * k, t), (m * 9.5 * k, t + 0.030), (m * 7.0 * k, t + 0.078), (m * 1.5, t + 0.088)], GUN if i % 3 == 1 else GRAPHITE,
                  lift=0.004, thick=0.0085, bevel=0.0022, crown=0.002, step=0.020)
            # Ribs reach out from every vertebra, shorter towards the waist.
            wide = [0, 0, 0, 34, 31, 28, 25, 23, 0][i]
            if wide:
                h.lay([(m * 11.5 * k, t + 0.022), (m * wide, t + 0.046), (m * (wide + 2), t + 0.070), (m * (wide - 3), t + 0.084), (m * 10.5 * k, t + 0.062)], CARBON,
                      lift=0.002, thick=0.0046, bevel=0.0014, crown=0.001, step=0.020)
        # The line of data is broken, like everything that is written on this body.
        for a, b in ([(0.012, 0.080)], [(0.012, 0.030), (0.042, 0.080)], [(0.030, 0.080)], [(0.012, 0.060)], [(0.012, 0.022), (0.034, 0.044)], [(0.012, 0.080)],
                     [(0.050, 0.080)], [(0.012, 0.040)], [(0.012, 0.024)])[i]:
            h.line([(0, t + a), (0, t + b)], 0.0036, ICE, up=0.0090, height=0.0007)
        parts += h.parts
    h = Hull(on(wrap), rigid(INDEX["Spine2"]), 1)
    for m, tint in ((1, PALE), (-1, GRAPHITE)):
        blade = [(m * 12, 0.055), (m * 34, 0.035), (m * 56, 0.10), (m * 60, 0.22), (m * 44, 0.33), (m * 22, 0.36), (m * 13, 0.28)]
        flat = [tuple(p) for p in h.surface.flat(blade)]
        a, b = h.surface.flat([(m * 8, 0.24 if m > 0 else 0.16), (m * 64, 0.12 if m > 0 else 0.24)])
        for piece, c in zip(sorted(cut(flat, a, b, 0.003), key=lambda p: np.mean([q[1] for q in p])), (tint, CARBON)):
            h.parts.append(panel(h.surface, piece, c, h.weights, flat=True, lift=0.003, thick=0.006, bevel=0.0018, crown=0.004, step=0.020))
    h.screws([(20, 0.075), (50, 0.12), (30, 0.31), (-20, 0.075), (-50, 0.12), (-30, 0.31)], 0.0112, 0.0032)
    return parts + h.parts


def belt(place, weights):
    """Hard segments around the hips. `place(angle, height, up)` is a point of the belt."""
    ground = Surface(lambda a, y, up: place(math.radians(a), y, up), (math.radians(1) * 0.165, 1))
    h = Hull(ground, weights, 1)
    for i, (a, b) in enumerate(((-9, 9), (12, 30), (33, 46), (74, 88), (91, 106), (109, 120), (-30, -12), (-46, -33), (-88, -74), (-106, -91), (-120, -109),
                               (150, 168), (-168, -150))):
        h.lay([(a, -0.016), (b, -0.020), (b, 0.017), (a, 0.020)], GUN if i == 0 else GRAPHITE if i % 2 else CARBON, lift=0.0, thick=0.0052, bevel=0.0016,
              crown=0.001, step=0.020)
    h.lay([(-5.5, -0.010), (5.5, -0.013), (5.5, 0.010), (-5.5, 0.013)], BLACK, lift=0.0052, thick=0.0018, bevel=0.0006, deep=0.002, step=0.02)
    h.line([(-4, -0.0045), (4, 0.0045)], 0.0022, ICE, up=0.0074, height=0.0004)
    # Flat pods instead of pouches.
    for a, wide, tall, thick in ((60, 11, 0.050, 0.020), (-60, 11, 0.050, 0.020), (135, 12, 0.044, 0.022), (-135, 12, 0.044, 0.022)):
        h.lay([(a - wide, -tall), (a + wide, -tall), (a + wide, tall * 0.42), (a - wide * 0.6, tall * 0.55), (a - wide, tall * 0.42)], GRAPHITE, lift=0.0, thick=thick,
              bevel=0.0035, crown=0.002, corner=0.006, step=0.020)
        h.lay([(a - wide * 0.72, -tall * 0.10), (a + wide * 0.72, -tall * 0.10), (a + wide * 0.72, tall * 0.26), (a - wide * 0.72, tall * 0.26)], CARBON,
              lift=thick, thick=0.0030, bevel=0.0012, step=0.02, deep=0.004)
        h.screws([(a - wide * 0.66, -tall * 0.72), (a + wide * 0.66, -tall * 0.72)], thick + 0.0010, 0.0026)
    return h.parts
