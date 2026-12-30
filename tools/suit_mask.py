"""The player's face: a split mask, the turret of lenses over the right eye, the hood around it.

The design. NULL had his memory cut out, and his mask is the sign for "nothing", a round
shape with a stroke through it. A stroke of black glass runs across the whole face, from the
right side of the jaw to the left temple. Above it is the machine that sees: dark carbon, and
over the right eye a turret with three lenses. Below it is a closed shell of lighter metal that
shows nothing at all. The two halves do not match, as if they came from two different faces.
Behind the glass a few short lines of light are left, uneven, like a text with most of its
letters gone.

Nobody else in the game wears anything like it. Guards have round helmets with a window,
Wardens a slot in a pot, the Protector smooth white porcelain, and Voss his own face.

Heights are millimetres above the eyes, angles are degrees from the nose to the left.
"""

import math

from mathutils import Vector
import numpy as np

from player_shapes import Shape, grid_faces, rigid, unit
from suit_shapes import (
    FABRIC, GLASS, HOSE, LENS, LIGHT, METAL, SHELL, WEAVE, Facets, Surface, clean, cut, darker, hose, panel, rgb,
    screw, sheet, strip, turned)

EYES = 1.612     # Height of the eyes above the soles.
BACK = 0.020     # The middle of the head is this far in front of the spine.
MIDDLE = np.array([0, EYES, BACK])

# Near black, and two kinds of grey that are told apart by how they shine.
CARBON = rgb(0x1B1E23, WEAVE)
GRAPHITE = rgb(0x24282E, SHELL)
PALE = rgb(0x6A727A, SHELL)   # The closed half: bare, bead-blasted titanium.
GUN = rgb(0x4C535B, METAL)
SILVER = rgb(0x8D959B, METAL)
BLACK = rgb(0x0E1013, METAL)
VOID = rgb(0x020203, FABRIC)
RUBBER = rgb(0x111316, HOSE)
CLOTH = rgb(0x1A1D22, FABRIC)
TAPE = rgb(0x2B3037, FABRIC)
DARK_GLASS = rgb(0x0A1418, GLASS)
EYE = rgb(0x2FB9C4, LENS)
ICE = rgb(0x67FFF1, LIGHT)
AMBER = rgb(0xFFA02E, LIGHT)

# ---------------------------------------------------------------- the turret
# hero.rs turns the bone TURRET about this axis. The two numbers are in both files, and a test
# there compares them with the packed mesh.
SEAT = (-16.0, 0.0)              # Where it sits on the mask.
WELL = 0.0268                    # Radius of the opening around it.

FACE = Facets([
    ((0.13, 0.02, 0.98), 0.1275), ((-0.13, 0.02, 0.98), 0.1275),    # A soft ridge down the nose.
    ((0.60, 0.02, 0.80), 0.1185), ((-0.60, 0.02, 0.80), 0.1185),    # Cheeks.
    ((0.975, 0, 0.21), 0.0895), ((-0.975, 0, 0.21), 0.0895),        # Sides.
    ((0.10, 0.52, 0.85), 0.1330), ((-0.10, 0.52, 0.85), 0.1330),    # Forehead.
    ((0.55, 0.52, 0.65), 0.1240), ((-0.55, 0.52, 0.65), 0.1240),
    ((0.74, -0.50, 0.45), 0.1120), ((-0.74, -0.50, 0.45), 0.1120),  # Jaw.
    ((0.40, -0.45, 0.80), 0.1340), ((-0.40, -0.45, 0.80), 0.1340),
    ((0, -0.62, 0.78), 0.1560),                                     # Chin.
], 15)


def face_at(a, y, up=0.0):
    """A point on the mask: degrees to the left of the nose, millimetres above the eyes."""
    a = math.radians(a)
    way = np.array([math.sin(a), 0, math.cos(a)])
    r = FACE.reach(way, (0, y / 1000, 0))
    return MIDDLE + [0, y / 1000, 0] + way * (r + up)


MASK = Surface(face_at, (0.00215, 0.001))


def stroke(a):
    """Height of the middle of the stroke across the face."""
    return -27.0 + 1.50 * a


# The edges of the stroke. It opens into a long splinter in front of the left eye.
UPPER = [(-62, 5.5), (-20, 6.0), (2, 7.0), (12, 14.0), (27, 12.0), (35, 6.5), (70, 5.5)]
LOWER = [(-62, 5.5), (-16, 5.5), (6, 8.0), (24, 13.0), (33, 9.0), (40, 6.0), (70, 5.5)]


def edge(rows, side, start, end, more=0.0):
    """Points along one edge of the stroke between two angles."""
    a = [start] + [r[0] for r in rows if start < r[0] < end] + [end]
    return [(x, stroke(x) + side * (np.interp(x, *zip(*rows)) + more)) for x in a]


def arc(start, end, radius=WELL, n=9):
    """Part of the round opening for the turret, in degrees counterclockwise from the left."""
    k = 1 / MASK.scale[0]
    return [(SEAT[0] + math.cos(t) * radius * k, SEAT[1] + math.sin(t) * radius * 1000)
            for t in np.radians(np.linspace(start, end, n))]


def flat(points):
    return [tuple(p) for p in MASK.flat(points)]


def mask(head, bone=None):
    w = rigid(head)
    parts = []
    # The bed below all shells: rubber and frames, only seen through the gaps.
    parts.append(sheet(lambda a, y: face_at(a, y, -0.0050 - 0.016 * float(np.clip((-70 - y) / 40, 0, 1))
                                            * float(np.clip((abs(a) - 20) / 30, 0, 1))),
                       np.linspace(-98, 98, 45), np.linspace(-118, 112, 30), darker(BLACK, 0.9), w))
    lay = lambda outline, tint, **k: parts.append(panel(MASK, outline, tint, w, flat=True, **k))
    line = lambda a, b: (flat([a])[0], flat([b])[0])

    # Above the stroke: brow and bridge in one piece, cut open around the turret.
    brow = flat([(-60, 20), (-34, 14)] + arc(145, -52, n=14) + [(-7, -30)] + edge(UPPER, 1, -5, 60, 0.6)[0:]
                + [(66, 84), (54, 108), (-54, 108), (-64, 74)])
    crown, front = cut(brow, *line((-64, 47), (58, 98)), gap=0.0026)
    if np.mean([p[1] for p in crown]) < np.mean([p[1] for p in front]):
        crown, front = front, crown
    lay(crown, GRAPHITE, lift=0.0015, thick=0.0045, crown=0.0015)
    lay(front, CARBON, lift=0.0010, thick=0.0050, crown=0.0020, step=0.008)
    # A blade over the brow, which throws its shadow on the lenses.
    lay(flat([(-66, 30), (-34, 26), (-16, 31), (-2, 27), (9, 14), (13, 21), (2, 41), (-20, 46), (-60, 45)]), GRAPHITE,
        lift=0.0055, thick=0.0045, bevel=0.0018, crown=0.0020, step=0.008, deep=0.005)
    # Below the turret: a slim cheek, and behind it the hinge of the jaw.
    cheek = flat([(-57, 14), (-34, 8)] + arc(163, 300, n=10) + [(-7.5, -34.5)] + edge(UPPER, 1, -48, -8.5, 0.6)[::-1] + [(-57, -74)])
    outer, inner = cut(cheek, *line((-44, -110), (-37, 30)), gap=0.0022)
    lay(outer, CARBON, lift=0.0010, thick=0.0042, crown=0.001, step=0.008)
    lay(inner, GRAPHITE, lift=0.0015, thick=0.0050, crown=0.0020, step=0.008)
    lay(flat([(-62, 42), (-60, -78), (-74, -66), (-94, -20), (-96, 60), (-68, 66)]), GRAPHITE, lift=0.0, thick=0.0045)

    # Below the stroke: the closed half. One big pale shell, a second one over the cheekbone.
    shell = flat(edge(LOWER, -1, -12, 62, 0.6) + [(92, 58), (95, -8), (80, -52), (52, -92), (30, -116), (17, -119), (14.5, -72), (4, -58), (-12, -58)])
    upper, jaw = cut(shell, *line((0, -98), (96, 6)), gap=0.0026)
    if np.mean([p[1] for p in upper]) < np.mean([p[1] for p in jaw]):
        upper, jaw = jaw, upper
    lay(upper, PALE, lift=0.0015, thick=0.0055, crown=0.0035, bevel=0.0016, step=0.008)
    lay(jaw, GRAPHITE, lift=0.0010, thick=0.0050, crown=0.0020)
    lay(flat([(38, 8), (60, 44), (94, 40), (95, 14), (62, -8), (44, -30), (36, -20)]), PALE,
        lift=0.0065, thick=0.0042, crown=0.0020, bevel=0.0018, step=0.008, deep=0.005)

    # The breather: a block that stands out from the chin, off the middle, with slanted slots.
    chin = flat([(-34, -84), (-15, -56), (3, -63), (13, -76), (15, -120), (-2, -128), (-26, -124), (-37, -106)])
    lay(chin, GRAPHITE, lift=0.0010, thick=0.0120, bevel=0.0026, step=0.008, corner=0.004)
    top = 0.0130
    for k in range(5):
        x = -27 + k * 6.6
        lay(flat([(x, -113), (x + 3.4, -113), (x + 9.0, -80 - k * 1.2), (x + 5.6, -80 - k * 1.2)]), VOID,
            lift=top - 0.0020, thick=0.00235, bevel=0.0003, step=0.012, corner=0.0010, deep=0.002)
        # A fin beside every slot turns the rain away.
        lay(flat([(x + 3.8, -114), (x + 5.4, -114), (x + 11.0, -79 - k * 1.2), (x + 9.4, -79 - k * 1.2)]), GUN,
            lift=top - 0.0010, thick=0.0034, bevel=0.0007, step=0.012, corner=0.0006, deep=0.003)
    return parts + details(head) + glass(head) + turret(head, bone)


def details(head):
    """Small things that tell what the mask can do, most of them on the side of the machine."""
    w = rigid(head)
    parts = []
    # The open hinge of the jaw on the right: two thin pistons and the frame they push.
    for (a0, y0), (a1, y1), r in (((-74, -52), (-41, -112), 0.0030), ((-66, -60), (-36, -118), 0.0024)):
        p, q = face_at(a0, y0, -0.004), face_at(a1, y1, -0.006)
        way = q - p
        n = float(np.linalg.norm(way))
        parts.append(turned(p, way, [(r * 1.5, 0), (r * 1.5, n * 0.46), (r * 1.2, n * 0.48), (r * 0.72, n * 0.49), (r * 0.72, n)],
                            [GRAPHITE, GUN, GUN, SILVER], w, 10))
        parts.append(turned(q - unit(way) * 0.002, way, [(r * 1.7, -0.004), (r * 1.7, 0.003), (0, 0.004)], [GUN], w, 8))
    parts.append(panel(MASK, [(-34, -122), (-39, -104), (-52, -92), (-72, -58), (-82, -58), (-60, -104), (-44, -124)], GRAPHITE, w,
                       lift=-0.016, thick=0.006, step=0.010, deep=0.008))
    # Three small sensors on the temple, on a plate of their own.
    at = MASK.flat([(-49, 60)])[0]
    parts.append(panel(MASK, [(-57, 52), (-33, 60), (-31, 70), (-36, 73), (-58, 65)], BLACK, w, lift=0.0050, thick=0.0022,
                       bevel=0.0008, step=0.010))
    for k, r in enumerate((0.0036, 0.0030, 0.0024)):
        a, y = -52 + k * 7.6, 59.5 + k * 3.0
        c, n = face_at(a, y, 0.0066), MASK.out(MASK.flat([(a, y)])[0])
        parts.append(turned(c, n, [(r, 0), (r, 0.0020), (r * 0.8, 0.0026), (r * 0.7, 0.0018), (0, 0.0026)],
                            [GUN, GUN, BLACK, DARK_GLASS], w, 12))
    # A line from the turret into the hood carries what it sees.
    parts.append(hose([face_at(-28.5, 4, 0.004), face_at(-34, 9, 0.0085), face_at(-46, 10, 0.0075), face_at(-62, 4, 0.006),
                       face_at(-84, 6, 0.006)], 0.0026, RUBBER, w, 8, 0.007))
    for a in (-46, -63):
        c = face_at(a, 10 if a > -50 else 4, 0.0062)
        parts.append(turned(c - [0, 0, 0], unit(face_at(a + 2, 8) - face_at(a - 2, 8)), [(0.0040, -0.003), (0.0040, 0.003)], [GUN], w, 8))
    # Marks around the turret, one for each step of the zoom.
    k = 1 / MASK.scale[0]
    for i, t in enumerate(np.radians([78, 66, 54, 42, 30])):
        long = 0.0062 if i % 2 == 0 else 0.0038
        way = np.array([math.cos(t), math.sin(t)])
        a, b = (MASK.flat([SEAT])[0] + way * (0.0262 + d) for d in (0, long))
        parts.append(strip(MASK, [a, b], 0.0011, SILVER, w, up=0.0082, height=0.0003, flat=True))
    # Fasteners.
    for a, y, up in ((-28, 70, 0.0066), (40, 92, 0.0064), (48, 74, 0.0074), (-14, 40, 0.0108), (-50, 38, 0.0108), (72, -24, 0.0066),
                     (30, -100, 0.0064), (56, -64, 0.0064), (-50, -2, 0.0056), (-49, -50, 0.0056), (88, 28, 0.0110)):
        parts.append(screw(MASK, (a, y), 0.0024, GUN, w, up))
    return parts


def glass(head):
    """What lies in the stroke: dark glass, and the light that is left behind it."""
    w = rigid(head)
    a = np.linspace(-60, 64, 48)
    up = [stroke(x) + np.interp(x, *zip(*UPPER)) + 2.2 for x in a]
    low = [stroke(x) - np.interp(x, *zip(*LOWER)) - 2.2 for x in a]
    rows = [face_at(x, l + (u - l) * t, 0.0018 + 0.0016 * math.sin(math.pi * t))
            for t in (0, 0.25, 0.5, 0.75, 1) for x, u, l in zip(a, up, low)]
    parts = [Shape(rows, grid_faces(5, len(a)), [DARK_GLASS] * (4 * (len(a) - 1)), w, 70)]
    # Broken lines: from, to, and how far off the middle of the stroke, in millimetres.
    for x0, x1, off, wide in ((-50, -47, 0.5, 1.6), (-44, -33, -0.6, 1.8), (-29.5, -28, -0.6, 1.8), (-24, -9, 0.8, 1.8),
                              (-5, -3, 0.8, 1.6), (4, 14.5, 4.2, 2.4), (16.8, 29, 3.0, 2.4), (13, 20.5, -4.8, 2.0),
                              (23, 24.6, -4.8, 2.0), (36, 38, 0.4, 1.8), (42, 54, -0.4, 1.8), (57, 58.6, 0.6, 1.6)):
        path = [(x, stroke(x) + off) for x in np.linspace(x0, x1, 5)]
        parts.append(strip(MASK, path, wide / 1000, ICE, w, up=0.0037, height=0.0005))
    return parts


def seat():
    """Where the turret sits, and the axis it turns about: a little further forward than the
    mask itself looks there."""
    c = face_at(*SEAT)
    n = unit(MASK.out(MASK.flat([SEAT])[0]) + [0, 0, 0.55])
    return c, n


def turret(head, bone=None):
    """Three lenses on a disc. `bone` turns it. The ring it sits in does not move."""
    return [grown(p, seat()[0], 1.10) for p in lenses(head, bone)]


def grown(shape, middle, k):
    """A part made larger around a point."""
    shape.points = middle + (shape.points - middle) * k
    return shape


def lenses(head, bone):
    fixed, moving = rigid(head), rigid(head if bone is None else bone)
    c, n = seat()
    side = unit(np.cross([0, 1.0, 0], n))
    up = np.cross(n, side)
    at = lambda x, y, z: c + side * x + up * y + n * z
    teeth = lambda t, k: 1.0 if k not in (1, 2) or (t * 24) % 1 < 0.5 else 0.955
    parts = [turned(c, n, [(0.0232, -0.006), (0.0232, 0.0062), (0.0222, 0.0072), (0.0196, 0.0072), (0.0190, 0.0064),
                           (0.0190, 0.0010), (0, 0.0010)], [GRAPHITE, GUN, GUN, BLACK, BLACK, BLACK], fixed, 40)]
    # The index: which lens is in front of the eye.
    parts.append(turned(at(0.0148, 0.0148, 0.0070), n, [(0.0021, 0), (0.0021, 0.0011), (0.0013, 0.0018), (0, 0.0018)],
                        [GUN, AMBER, AMBER], fixed, 10))
    # The disc, with teeth for the motor.
    parts.append(turned(c, n, [(0.0180, 0.0020), (0.0180, 0.0088), (0.0170, 0.0100), (0.0040, 0.0112), (0, 0.0112)],
                        [GUN, GUN, GRAPHITE, GRAPHITE], moving, 48, lambda t, k: teeth(t, k + 1) if k < 2 else 1.0))
    for turn, away, r, tall in ((98, 0.0062, 0.0098, 0.0200), (222, 0.0104, 0.0058, 0.0165), (322, 0.0112, 0.0044, 0.0145)):
        t = math.radians(turn)
        m = at(math.cos(t) * away, math.sin(t) * away, 0)
        parts.append(turned(m, n, [
            (r * 1.06, 0.0095), (r * 1.06, tall * 0.68), (r * 0.98, tall * 0.70), (r * 0.98, tall * 0.76), (r * 1.04, tall * 0.78),
            (r * 1.04, tall * 0.97), (r * 0.96, tall), (r * 0.84, tall), (r * 0.80, tall - 0.0014)],
            [GRAPHITE, BLACK, BLACK, BLACK, GRAPHITE, GUN, GUN, BLACK], moving, 22))
        # The glass bulges. It is a piece of a ball.
        ball = [(r * 0.80 * math.cos(b), tall - 0.0014 + r * 0.30 * math.sin(b)) for b in np.radians((0, 30, 60, 90))]
        ball[-1] = (0, ball[-1][1])
        parts.append(turned(m, n, ball, [EYE], moving, 22, crease=80))
    # A small lamp on the disc itself shows how far it has turned.
    t = math.radians(272)
    parts.append(turned(at(math.cos(t) * 0.0142, math.sin(t) * 0.0142, 0.0095), n,
                        [(0.0011, 0), (0.0011, 0.0014), (0, 0.0016)], [AMBER], moving, 8))
    return parts


# ------------------------------------------------------------------ the hood

HEART = np.array([0, EYES + 0.005, 0.0])   # The middle of the hood.
COWL = Facets([
    ((0.46, 0.89, -0.05), 0.1470), ((-0.40, 0.92, -0.05), 0.1470),        # Both slopes of the roof.
    ((0.86, 0.50, -0.05), 0.1240), ((-0.84, 0.54, -0.05), 0.1240),
    ((0.10, 0.88, 0.46), 0.1500), ((-0.10, 0.88, 0.46), 0.1500),          # Down towards the brow.
    ((0.985, 0.10, 0.10), 0.1100), ((-0.985, 0.10, 0.10), 0.1100),        # Sides, wider below.
    ((0.96, -0.26, 0.05), 0.1270), ((-0.96, -0.26, 0.05), 0.1270),
    ((0.10, 0.74, -0.66), 0.1500), ((-0.10, 0.74, -0.66), 0.1500),        # The back falls in two folds
    ((0.30, 0.10, -0.95), 0.1270), ((-0.30, 0.10, -0.95), 0.1270),        # that meet in a crease.
    ((0.72, 0.10, -0.68), 0.1230), ((-0.72, 0.10, -0.68), 0.1230),
    ((0.28, -0.30, -0.91), 0.1420), ((-0.28, -0.30, -0.91), 0.1420),
], 26)
# The opening, as an angle away from straight ahead, for every direction from the crown (0)
# over the left side (above 0) to the chin. It is cut deeper on the side of the turret.
RIM = [(-150, 78), (-118, 80), (-88, 77), (-62, 68), (-30, 53), (-6, 44), (6, 44), (30, 51), (62, 64), (92, 72), (122, 76), (150, 76)]


def cowl_at(turn, t, up=0.0):
    """A point on the hood: `turn` degrees from the crown to the left, and t from the rim (0)
    to the back of the head (1)."""
    f = math.radians(turn)
    rim = np.interp(turn, *zip(*RIM))
    o = math.radians(rim + (180 - rim) * t)
    way = np.array([math.sin(o) * math.sin(f), math.sin(o) * math.cos(f), math.cos(o)])
    # The rim itself is pulled forward over the brow like the peak of a cap.
    pull = max(0, 1 - t / 0.16) ** 2 * 0.008 * max(0, math.cos(f)) ** 2
    return HEART + way * (COWL.reach(way) + up) + [0, -pull * 0.2, pull]


HOOD = Surface(cowl_at, (0.0021, 0.22))


def hood(head, weigh):
    """The hood: coated cloth over a hard frame. `weigh` says how its lower end follows neck
    and shoulders."""
    turns = np.linspace(-150, 150, 61)
    downs = [0, 0.012, 0.03, 0.06, 0.10, 0.16, 0.23, 0.31, 0.40, 0.50, 0.60, 0.70, 0.80, 0.90, 0.97, 1.0]
    parts = [sheet(lambda a, t: cowl_at(a, t, 0.0), turns, downs, CLOTH, weigh, 60)]
    # Below the back of the head it closes and runs down into the collar.
    parts.append(sheet(lambda a, t: cowl_at((a + 180) % 360 - 180, t, 0.0) if abs(a) != 150 else cowl_at(a, t), np.linspace(150, 210, 11),
                       (0.40, 0.50, 0.60, 0.70, 0.80, 0.90, 1.0), CLOTH, weigh, 60))
    # The lining, and the thick edge between the two.
    parts.append(sheet(lambda a, t: cowl_at(a, t, -0.0055), turns, downs[:12], darker(CLOTH, 0.45), weigh, 60, flip=True))
    parts.append(sheet(lambda a, k: cowl_at(a, 0.0 if k != 1 else -0.012, -0.0055 * k / 2), turns, (0, 1, 2),
                       darker(CLOTH, 0.8), weigh, 40, flip=False))
    # A hard rim holds the opening in shape.
    frame = lambda a, b, tint, wide, **k: panel(HOOD, [(a, 0.004), (b, 0.004), (b, wide), (a, wide)], tint, weigh,
                                               lift=0.0004, thick=0.0034, bevel=0.0012, deep=0.004, step=0.012, **k)
    for a, b, tint in ((-128, -84, GRAPHITE), (-81, -34, GRAPHITE), (-31, -5, GRAPHITE), (-2, 40, GRAPHITE), (43, 86, GRAPHITE),
                       (89, 128, GRAPHITE)):
        parts.append(frame(a, b, tint, 0.105 if abs(a + b) < 80 else 0.085))
    # A keel from the brow to the nape, off the middle like everything else.
    for i, (t0, t1) in enumerate(((0.12, 0.27), (0.285, 0.42), (0.435, 0.56), (0.575, 0.69), (0.705, 0.80))):
        w0, w1 = 9.0 - i * 0.2, 8.6 - i * 0.2
        grow = 1 / max(0.35, math.sin(math.radians(45 + 135 * (t0 + t1) / 2)))
        a, b = w0 * grow * 0.75, w1 * grow * 0.75
        parts.append(panel(HOOD, [(-a - 2, t0 + 0.02), (-2, t0), (a - 2, t0 + 0.02), (b - 2, t1), (-b - 2, t1)], CARBON if i % 2 else GRAPHITE,
                           weigh, lift=0.0006, thick=0.0042, bevel=0.0014, crown=0.001, deep=0.0055, step=0.012))
    # Welded tape over the seams.
    for path in ([(34, 0.11), (40, 0.30), (52, 0.55), (74, 0.86)], [(-34, 0.11), (-40, 0.30), (-52, 0.55), (-74, 0.86)],
                 [(88, 0.09), (92, 0.30), (100, 0.60), (112, 0.86)], [(-88, 0.09), (-92, 0.30), (-100, 0.60), (-112, 0.86)]):
        parts.append(strip(HOOD, path, 0.0085, TAPE, weigh, up=0.0006, height=0.0005, step=0.014))
    return parts + ear(head)


def ear(head):
    """The aerial on the right side, where the line from the turret ends. It is what makes the
    outline of the head one of a kind."""
    w = rigid(head)
    side = Surface(lambda y, z, up: HEART + [-(0.1085 + up), y, z], (1, 1))
    parts = []
    def lay(outline, tint, **k):
        # Seen from the right: z runs backwards, so the outline is given as (back, up).
        parts.append(panel(side, [(b, -a) for a, b in outline], tint, w, **k))
    lay([(-0.020, 0.016), (0.012, 0.024), (0.040, 0.020), (0.046, -0.006), (0.024, -0.028), (-0.012, -0.024), (-0.024, -0.004)],
        GRAPHITE, lift=0.001, thick=0.0085, bevel=0.0022, crown=0.001, deep=0.016)
    lay([(-0.010, 0.010), (0.010, 0.015), (0.016, -0.014), (-0.006, -0.015), (-0.014, -0.002)], CARBON,
        lift=0.0095, thick=0.0030, bevel=0.0012, deep=0.004)
    # The blade of the aerial sweeps back and up.
    lay([(0.004, 0.019), (0.034, 0.020), (0.066, 0.028), (0.102, 0.042), (0.107, 0.030), (0.074, 0.013), (0.044, 0.000), (0.020, 0.003)],
        GRAPHITE, lift=0.0062, thick=0.0042, bevel=0.0016, deep=0.0042, step=0.012)
    lay([(0.050, 0.0150), (0.078, 0.0248), (0.0788, 0.0226), (0.051, 0.0128)], AMBER, lift=0.0090, thick=0.0018, bevel=0.0004, deep=0.002, step=0)
    c = HEART + [-0.1085 - 0.0125, 0.0, -0.001]
    parts.append(turned(c, [-1, 0, 0], [(0.0072, 0), (0.0072, 0.0020), (0.0060, 0.0030), (0.0040, 0.0030), (0.0036, 0.0016), (0, 0.0016)],
                        [GUN, GUN, GUN, BLACK, BLACK], w, 16))
    return parts


# ------------------------------------------------------------- neck and collar


def neck(weigh, chest, body):
    """A ribbed sleeve around the neck, a dark lining for the head, the collar, and the port in
    the nape with the lines that feed the mask."""
    parts, dark = [], rgb(0x060708, FABRIC)
    # What one sees past the mask into the hood: nothing.
    ball = lambda a, b: np.array([0.086 * math.cos(b) * math.sin(a), EYES + 0.010 + 0.120 * math.sin(b), 0.012 + 0.088 * math.cos(b) * math.cos(a)])
    parts.append(sheet(ball, np.linspace(0, 2 * math.pi, 21), np.linspace(-1.35, 1.5, 11), dark, weigh, 80))
    tube = lambda a, y: np.array([0.0670 * math.sin(a), y, -0.004 + (y - 1.40) * 0.14 + 0.070 * math.cos(a)])
    rows = np.linspace(1.36, 1.57, 12)
    parts.append(sheet(tube, np.linspace(0, 2 * math.pi, 29), rows, RUBBER, weigh, 80, [y - 1.36 for y in rows for _ in range(29)]))

    # A short mantle of the same cloth lies over the shoulders, so that the hood does not end like
    # a helmet. Between the shoulder blades it runs out into a point.
    long = [(-180, 0.86), (-150, 0.62), (-112, 0.66), (-70, 0.52), (-36, 0.44), (0, 0.38), (36, 0.46), (70, 0.60), (112, 0.72), (150, 0.70), (180, 0.86)]
    turns, downs = np.linspace(-180, 180, 61), np.linspace(0, 1, 9)
    lie = np.empty((len(downs), len(turns), 3))
    for i, t in enumerate(downs):
        for j, a in enumerate(turns):
            f, d = math.radians(a), t * np.interp(a, *zip(*long)) * 0.20
            way = np.array([math.sin(f), 0, math.cos(f)])
            # From the hood straight out and down, then onto whatever lies below.
            p = np.array([0, 1.512 - d * 0.72, -0.018]) + way * [0.098 + d * 0.86, 0, 0.092 + d * 0.62]
            spot, up, _, _ = body.tree.find_nearest(Vector(p))
            spot, up = np.array(spot), np.array(up)
            if up @ (p - [0, p[1] - 0.05, -0.018]) < 0:
                up = -up
            over = (p - spot) @ up
            lie[i, j] = p + up * max(0.0, 0.013 - over) - np.array([0, 1, 0]) * max(0.0, over - 0.030) * t * 0.7
    for _ in range(3):  # Stiff cloth bridges every hollow.
        lie[:, :-1] = (np.roll(lie[:, :-1], 1, 1) + lie[:, :-1] * 2 + np.roll(lie[:, :-1], -1, 1)) / 4
        lie[:, -1] = lie[:, 0]
        lie[1:-1] = (lie[:-2] + lie[1:-1] * 2 + lie[2:]) / 4
    rows = lie.reshape(-1, 3)
    faces = grid_faces(len(downs), len(turns))
    parts.append(Shape(rows, faces, [CLOTH] * len(faces), body.soft, 50))
    a, b, c = (rows[k] for k in faces[0][:3])
    if np.cross(b - a, c - a) @ [0, 1, 0] < 0:
        parts[-1].faces = [f[::-1] for f in faces]
    parts.append(hose(lie[-1], 0.0034, rgb(0x20242A, FABRIC), body.soft, 6, 0.016))
    for j in (4, 17, 43, 56):
        parts.append(hose(lie[1:, j] + [0, 0.0006, 0], 0.0026, TAPE, body.soft, 5, 0.03))

    # The collar stands on the shoulders. It is open in front, low on the right for the hand that
    # draws the blade, and high on the left like the guard of a fencer.
    w = rigid(chest)

    def ring(a, y, up=0.0):
        """Around the neck: degrees from the front to the left, and the height."""
        t = math.radians(a)
        k = np.clip((y - 1.40) / 0.14, -0.6, 1.4)
        wide = 0.150 - 0.034 * k + up
        deep = 0.108 - 0.012 * k + up
        return np.array([wide * math.sin(t), y, -0.020 + 0.022 * k + deep * math.cos(t)])

    collar = Surface(ring, (0.0021, 1))
    lay = lambda outline, tint, **k: parts.append(panel(collar, outline, tint, w, **k))
    lay([(46, 1.400), (52, 1.470), (64, 1.512), (100, 1.560), (134, 1.548), (150, 1.500), (152, 1.415), (100, 1.400), (60, 1.390)],
        PALE, lift=0.0, thick=0.0060, bevel=0.0018, deep=0.0080)
    lay([(58, 1.400), (66, 1.462), (96, 1.500), (128, 1.492), (134, 1.410), (90, 1.395)], GRAPHITE,
        lift=0.0060, thick=0.0048, bevel=0.0018, deep=0.0055)
    lay([(-52, 1.400), (-56, 1.450), (-74, 1.478), (-112, 1.496), (-150, 1.500), (-152, 1.415), (-100, 1.400), (-60, 1.390)],
        GRAPHITE, lift=0.0, thick=0.0060, bevel=0.0018, deep=0.0080)
    lay([(156, 1.410), (158, 1.505), (170, 1.522), (190, 1.522), (202, 1.505), (204, 1.410)], CARBON,
        lift=0.002, thick=0.0070, bevel=0.0018, deep=0.0100)
    # The edge of the high side is lined with rubber, where the chin would touch it.
    path = [ring(a, y, 0.0030) for a, y in ((52, 1.472), (64, 1.514), (100, 1.562), (134, 1.550), (149, 1.502))]
    parts.append(hose(path, 0.0034, rgb(0x15171B, FABRIC), w, 6, 0.012))

    # The port, and two lines from it to the jaw. They give when the head turns.
    c = ring(180, 1.468, 0.009)
    n = unit([0, 0.10, -1])
    parts.append(turned(c, n, [(0.0190, -0.004), (0.0190, 0.0050), (0.0175, 0.0065), (0.0130, 0.0065), (0.0120, 0.0030), (0, 0.0030)],
                        [GUN, GUN, GUN, BLACK, BLACK], w, 24))
    parts.append(turned(c, n, [(0.0070, 0.003), (0.0070, 0.0085), (0.0058, 0.0095), (0, 0.0095)], [GRAPHITE, GUN, ICE], w, 16))
    for a, y, r, x in ((-58, -88, 0.0062, 0.0), (-66, -70, 0.0044, 0.013)):
        end = face_at(a, y, -0.004)
        path = [end, end + [-0.012, -0.018 + x, -0.022], [-0.092, 1.492 + x, 0.020], [-0.100, 1.478 + x, -0.040],
                [-0.070, 1.470 + x, -0.098], [-0.026, 1.466 + x, -0.128], c + [-0.012, x * 0.5, -0.006]]
        parts.append(hose(path, r, RUBBER, weigh, 10, 0.009))
        parts.append(turned(end, end - np.array(path[1]), [(r * 1.5, -0.010), (r * 1.5, 0.004), (r * 1.2, 0.007), (0, 0.007)], [GUN], weigh, 12))
    return parts
