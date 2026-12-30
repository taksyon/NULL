"""The machines of the company: surveillance cameras, sentry guns and drones, made of the same
shapes and paints as the gear of its guards (guard_forms.py, guard_paint.py).

A machine looks along +Z, +Y is up, and everything is in metres. Parts that turn have numbers,
which take the place of bones. src/machines.rs turns them.

camera  0 the foot under the ceiling, 1 the housing. The origin is the joint between them
turret  0 the stand, 1 the fork that turns, 2 the gun, whose hinge is at height 1.02
drone   0 everything but the rotors, 1 to 4 the rotors

Used by pack_machines.py.
"""

import math

import numpy as np

from guard_forms import (
    TAU, X, Y, Z, block, curve, extrude, frame, grid, lathe, loft, rod, rounded, screw, tube, unit, v3)
from guard_shapes import Body, between, lamp, lampbar, lens, on, row, side, slots

# Frames for turned parts whose axis is +Z, -Z or +X.
AHEAD = np.stack([X, Z, np.cross(X, Z)])
BACK = np.stack([X, -Z, np.cross(X, -Z)])
ACROSS = np.stack([Y, X, np.cross(Y, X)])
OUTWARD = np.stack([Y, -X, np.cross(Y, -X)])

DARK = ("polymer", {"color": 0x17181a, "wear": 0.6})
RED = 0xff3a28
STATE = 0xffffff    # A white lamp shows what a machine is up to: src/machines.rs gives it a colour.


class Machine(Body):
    """Something to hang parts on that is nobody's body."""

    def __init__(self):
        self.officer, self.parts, self.under = None, [], []


def around(count, r, y, turn=0.0):
    """Places on a circle and the ways outwards."""
    for i in range(count):
        a = (i + turn) / count * TAU
        way = v3(math.cos(a), 0, math.sin(a))
        yield way * r + Y * y, way


def bulb(at, out, r, high, color=STATE, sides=8):
    """A small light diode."""
    x = unit(np.cross(out, Y if abs(unit(out)[1]) < 0.9 else X))
    f = lathe("lamp", [(r, 0), (r * 0.8, high * 0.7), (1e-5, high)], sides, np.stack([x, unit(out), np.cross(x, unit(out))]), at, 80, (False, False))
    f.kind, f.tint = "lamp", color
    return f


def nut(at, r=0.0125, high=0.012, stud=0.022):
    """An anchor bolt in a floor: washer, nut and the end of the thread."""
    at = np.asarray(at, float)
    return [lathe("steel", [(r * 1.5, 0), (r * 1.5, 0.0025), (r * 1.3, 0.0032)], 14, None, at, 35, (False, True)),
            lathe("steel", [(r, 0.003), (r, 0.003 + high * 0.9), (r * 0.86, 0.003 + high)], 6, None, at, 20, (False, True)),
            rod("steel", at + Y * high, at + Y * stud, r * 0.52, None, 8, 0.001)]


# ------------------------------------------------------------------ camera

def camera():
    """A housing for all weathers under a tin roof, with a ring of diodes around the lens."""
    m = Machine()
    coat = ("coated", {"color": 0x6f716b, "wear": 0.55, "dirt": 0.95, "stain": 0.75, "rough": 0.6, "under": "primer", "age": 0.8})
    foot = [lathe(coat, [(0.0125, 0.284), (0.028, 0.290), (0.058, 0.303), (0.0605, 0.307), (0.0605, 0.320)], 24, None, (0, 0, 0), 35, (False, False)),
            rod(coat, (0, 0.028, 0), (0, 0.290, 0), 0.0125, None, 14),
            lathe("steel", [(0.0125, 0.046), (0.0190, 0.046), (0.0196, 0.048), (0.0196, 0.067), (0.0190, 0.069), (0.0125, 0.069)], 18, None, (0, 0, 0), 35, (False, False)),
            screw((0.0193, 0.0575, 0), X, 0.0050, high=0.004)]
    for at, way in around(4, 0.044, 0.2968, 0.5):
        foot.append(screw(at, way * 0.42 - Y, 0.0058, high=0.003))
    # The fork at its end, the bolt through it, and a knob to fix it.
    foot.append(block("steel", (0.054, 0.010, 0.030), (0, 0.0290, 0), None, 0.002, 1))
    for s in (1, -1):
        foot.append(extrude("steel", rounded(0.028, 0.050, 0.0120, 4), 0.0068, frame(X), (s * 0.0236, 0.0075, 0), 0.0012, 1))
    foot.append(rod("steel", (-0.034, 0, 0), (0.030, 0, 0), 0.0058, None, 10))
    foot.append(lathe("steel", [(0.0105, 0), (0.0105, 0.0055), (0.0090, 0.0065)], 6, ACROSS, (0.0272, 0, 0), 20, (False, True)))
    knob = lathe("polymer", [(0.0140, 0), (0.0150, 0.002), (0.0150, 0.012), (0.0130, 0.0145)], 16, OUTWARD, (-0.0272, 0, 0), 35, (False, True))
    foot.append(knob)
    m.add(on(0, *foot))

    y = -0.072      # the middle of the housing
    top = []
    top.append(block("steel", (0.034, 0.034, 0.030), (0, -0.0060, 0), None, 0.006, 2))
    top.append(block(coat, (0.072, 0.007, 0.112), (0, -0.0225, 0), None, 0.0015, 1))
    for a in (1, -1):
        for b in (1, -1):
            top.append(screw((a * 0.028, -0.0190, b * 0.046), Y, 0.0050, high=0.003))
    shell = extrude(coat, rounded(0.100, 0.094, 0.014, 3), 0.420, None, (0, y, 0.110), 0.0020, 1)
    shell.sign("VNS  CAM 07", (0.0500, y + 0.014, 0.150), X, 0.0125, 0x1d1e1f, 0.35)
    shell.sign("FEED IS STORED FOR 90 DAYS", (0.0500, y - 0.004, 0.150), X, 0.0058, 0x1d1e1f, 0.35)
    shell.sign("VNS SECURITY", (-0.0500, y + 0.006, 0.150), -X, 0.0125, 0x1d1e1f, 0.4)
    top.append(shell)
    # Seals between the parts of the housing. They stand out by less than a millimetre.
    for z in (-0.066, 0.268):
        top.append(extrude("rubber", rounded(0.1016, 0.0956, 0.0145, 3), 0.0036, None, (0, y, z), 0))
    # The front: a deep frame, a black plate in it, the lens, and the diodes around it.
    bezel = extrude(DARK, rounded(0.107, 0.101, 0.017, 3), 0.036, None, (0, y, 0.334), 0.0024, 2)
    bezel.cut(extrude("polymer", rounded(0.088, 0.082, 0.010, 3), 0.040, None, (0, y, 0.350), 0))
    top.append(bezel)
    top.append(extrude(("polymer", {"color": 0x0c0c0d, "wear": 0.2}), rounded(0.0885, 0.0825, 0.010, 3), 0.004, None, (0, y, 0.329), 0))
    top += lens((0, y, 0.330), Z, 0.0185, 0.019, 0x0e1a20)
    for i in range(18):
        a = i / 18 * TAU
        top.append(bulb((0.0325 * math.cos(a), y + 0.0315 * math.sin(a), 0.331), Z, 0.0037, 0.0035))
    for a in (1, -1):
        for b in (1, -1):
            top.append(screw((a * 0.0478, y + b * 0.0448, 0.3515), Z, 0.0030))
    # A wiper that was meant to keep the rain off.
    top.append(rod("polymer", (0.036, y - 0.052, 0.330), (0.036, y - 0.052, 0.359), 0.0075, None, 12, 0.0015))
    top.append(rod("steel", (0.036, y - 0.051, 0.3565), (-0.006, y - 0.0445, 0.3565), 0.0017, None, 6))
    top.append(block("rubber", (0.064, 0.0045, 0.0050), (-0.006, y - 0.0410, 0.3540), None, 0.0008, 1))
    # The tin roof on its two spacers.

    def roof(u, v):
        a = u * math.radians(84)
        bend = lambda t: math.copysign(abs(t) ** 0.55, t)
        # Somebody has hit it with something, and its front corner was bent up by a ladder.
        dent = 0.0085 * math.exp(-((u - 0.62) / 0.26) ** 2 - ((v + 0.35) / 0.16) ** 2)
        lift = 0.010 * max(0.0, -u - 0.55) * max(0.0, v - 0.55) / 0.2
        return v3((0.0610 - dent) * bend(math.sin(a)), -0.0480 + (0.0365 - dent * 0.7) * bend(math.cos(a)) + lift, 0.032 + 0.378 * (v + 1) / 2)
    tin = grid(("coated", {"color": 0x676963, "wear": 0.9, "dirt": 1.0, "stain": 1.0, "under": "primer", "age": 1.0}), roof, 26, 22, size=(0.17, 0.378))
    top.append(tin.thick(0.0018, True))
    for z in (0.090, 0.290):
        top.append(rod("steel", (0, -0.0265, z), (0, -0.0125, z), 0.0060, None, 10))
        top.append(screw((0, -0.0115, z), Y, 0.0056, high=0.0032))
    # Cooling fins, the lid at the back, the latch and the cable.
    for s in (1, -1):
        top.append(row(block(coat, (0.012, 0.064, 0.0024), (s * 0.0505, y, -0.0560), None, 0), Z * 0.0078, 10))
        top.append(block("steel", (0.0045, 0.020, 0.034), (s * 0.0515, y - 0.012, 0.248), None, 0.0012, 1))
        top.append(screw((s * 0.0538, y - 0.012, 0.257), X * s, 0.0036))
    top.append(extrude(DARK, rounded(0.105, 0.099, 0.016, 3), 0.020, None, (0, y, -0.108), 0.0030, 2))
    top.append(lathe("polymer", [(0.0120, 0), (0.0120, 0.009), (0.0098, 0.010), (0.0098, 0.016), (0.0060, 0.022)], 12, BACK, (0.018, y - 0.018, -0.117), 30, (False, False)))
    m.add(on(1, *top, dense=1.15))
    wire = curve([(0.018, y - 0.018, -0.132), (0.021, y - 0.012, -0.168), (0.031, -0.028, -0.172), (0.030, 0.060, -0.092), (0.0185, 0.112, -0.026), (0.0165, 0.150, 0.002),
                  (0.0166, 0.220, 0.000), (0.0170, 0.292, 0.002)], 7)
    m.add(tube("rubber", wire, 0.0043, 8).on(between(1, 0, (0.02, -0.050, -0.160), (0.019, 0.090, -0.040))))
    for h in (0.158, 0.236):
        tie = [v3(0.0052 + 0.0178 * math.cos(a), h + 0.002 * math.sin(a * 2), 0.0140 * math.sin(a)) for a in (i / 16 * TAU for i in range(16))]
        m.add(on(0, tube("polymer", tie, 0.0016, 5, True), block("polymer", (0.007, 0.006, 0.005), (0.0225, h, 0.005), None, 0.001, 1)))
    return m


# ------------------------------------------------------------------ sentry gun

def turret():
    """Two barrels on a bolted stand, with eyes of its own."""
    m = Machine()
    coat = ("coated", {"color": 0x41464a, "wear": 0.8, "dirt": 0.9, "stain": 0.5, "scratch": 0.9, "age": 0.6})
    dull = ("coated", {"color": 0x24272a, "wear": 0.7, "dirt": 0.9, "age": 0.35})
    flat = frame(Y, Z)      # outlines (x, y) lie on the floor
    a, c = 0.300, 0.062
    plate = extrude(coat, [(a - c, -a), (a, -a + c), (a, a - c), (a - c, a), (-a + c, a), (-a, a - c), (-a, -a + c), (-a + c, -a)], 0.020, flat, (0, 0.010, 0), 0.0030, 1)
    stand = [plate]
    # A band of warning paint around it, half of it walked off.
    for k in range(4):
        black = extrude(("coated", {"color": 0x101112, "wear": 1.0, "dirt": 1.0}), [(-0.215, -0.290), (0.215, -0.290), (0.215, -0.250), (-0.215, -0.250)], 0.0012, flat, (0, 0.0203, 0), 0)
        yellow = row(extrude(("coated", {"color": 0x9a7418, "wear": 1.0, "dirt": 1.0}), [(-0.212, -0.2895), (-0.186, -0.2895), (-0.160, -0.2505), (-0.186, -0.2505)], 0.0012, flat, (0, 0.0208, 0), 0), X * 0.0535, 7)
        stand += [black.spin(Y, 90 * k), yellow.spin(Y, 90 * k)]
    for x, z in ((1, 0), (0, 1), (-1, 0), (0, -1), (0.76, 0.76), (-0.76, 0.76), (-0.76, -0.76), (0.76, -0.76)):
        stand += nut((x * 0.226, 0.020, z * 0.226))
    column = lathe(coat, [(0.152, 0.020), (0.152, 0.034), (0.108, 0.041), (0.099, 0.054), (0.093, 0.100), (0.089, 0.655), (0.098, 0.695), (0.131, 0.716), (0.136, 0.722), (0.136, 0.752), (0.128, 0.757)], 36, None, (0, 0, 0), 35, (False, True))
    column.sign("SG-2", (0, 0.520, 0.0910), Z, 0.044, 0xb9b7ad, 0.55)
    column.sign("SENTRY 04", (0, 0.480, 0.0912), Z, 0.018, 0xb9b7ad, 0.5)
    column.sign("KEEP 3 M AWAY", (0, 0.446, 0.0915), Z, 0.012, 0xb08a20, 0.5)
    stand.append(column)
    for k in range(4):
        rib = side(coat, [(0.085, 0.018), (0.212, 0.018), (0.212, 0.042), (0.104, 0.300), (0.085, 0.300)], 0.014, bevel=0.0020)
        stand.append(rib.spin(Y, 45 + 90 * k))
    for at, way in around(14, 0.1360, 0.737):
        stand.append(screw(at, way, 0.0070, high=0.004))
    # Papers of people who had to sign that it works.
    paper = grid(("polymer", {"color": 0x8d8a7c, "wear": 0.8, "dirt": 1.0, "pebble": 0.0}), lambda u, v: v3(0.0913 * math.sin(u * 0.40), 0.3615 + 0.031 * v, 0.0913 * math.cos(u * 0.40)), 12, 2, size=(0.073, 0.062))
    paper.sign("INSPECTED", (0, 0.380, 0.0905), Z, 0.0088, 0x1d1e1f, 0.2)
    paper.sign("11.2187  R.K.", (0, 0.3655, 0.0905), Z, 0.0088, 0x26324a, 0.2)
    paper.sign("NEXT  05.2188", (0, 0.351, 0.0905), Z, 0.0088, 0x1d1e1f, 0.2)
    paper.sign("OVERDUE", (0, 0.3385, 0.0905), Z, 0.0088, 0x6a1a12, 0.25)
    stand.append(paper)
    # A box for the mains at the back, and its cables.
    box = block(dull, (0.150, 0.230, 0.082), (0, 0.400, -0.126), None, 0.0040, 2)
    lid = block(coat, (0.138, 0.218, 0.008), (0, 0.400, -0.169), None, 0.0024, 1)
    lid.sign("440 V", (0, 0.436, -0.1732), -Z, 0.036, 0xb08a20, 0.4)
    lid.sign("DANGER OF DEATH", (0, 0.404, -0.1732), -Z, 0.0125, 0xb9b7ad, 0.4)
    lid.sign("ISOLATE BEFORE OPENING", (0, 0.386, -0.1732), -Z, 0.0085, 0xb9b7ad, 0.4)
    stand += [box, lid]
    for x in (1, -1):
        for h in (1, -1):
            stand.append(screw((x * 0.060, 0.400 + h * 0.100, -0.1730), -Z, 0.0055, high=0.003))
    for path, r in (([(-0.040, 0.292, -0.130), (-0.041, 0.190, -0.136), (-0.050, 0.075, -0.176), (-0.058, 0.018, -0.200)], 0.0130),
                    ([(-0.005, 0.292, -0.130), (-0.003, 0.200, -0.133), (0.012, 0.085, -0.172), (0.016, 0.018, -0.205)], 0.0095),
                    ([(0.032, 0.508, -0.128), (0.040, 0.570, -0.134), (0.044, 0.640, -0.122), (0.040, 0.705, -0.104)], 0.0105)):
        stand.append(tube(("rubber", {"ribs": 0.0070}), curve(path, 8), r, 12))
        for end, way in ((path[0], np.subtract(path[0], path[1])), (path[-1], np.subtract(path[-1], path[-2]))):
            x = unit(np.cross(way, X))
            stand.append(lathe("steel", [(r * 1.5, -0.012), (r * 1.5, 0.004), (r * 1.2, 0.007)], 10, np.stack([x, unit(way), np.cross(x, unit(way))]), end, 25, (True, True)))
    m.add(on(0, *stand, dense=0.85))

    # What turns: a disc, a cross plate and two cheeks.
    fork = [lathe("steel", [(0.112, 0.755), (0.123, 0.759), (0.123, 0.782), (0.114, 0.788)], 36, None, (0, 0, 0), 35, (False, True)),
            block(coat, (0.334, 0.020, 0.176), (0, 0.798, 0), None, 0.0030, 1)]
    for s in (1, -1):
        cheek = side(coat, [(-0.086, 0.790), (0.086, 0.790), (0.062, 0.955), (0.054, 1.046), (0.032, 1.074), (-0.032, 1.074), (-0.054, 1.046), (-0.062, 0.955)], 0.018, (s * 0.156, 0, 0), 0.0024)
        cheek.cut(side("polymer", [(-0.046, 0.832), (0.046, 0.832), (0.032, 0.930), (-0.032, 0.930)], 0.060, (s * 0.156, 0, 0), 0))
        fork.append(cheek)
        axes = ACROSS if s > 0 else OUTWARD
        fork.append(lathe("steel", [(0.047, 0), (0.047, 0.010), (0.041, 0.014), (0.021, 0.014), (0.018, 0.023)], 24, axes, (s * 0.165, 1.020, 0), 35, (False, True)))
        for at, _ in around(6, 0.0315, 0):
            fork.append(screw((s * 0.1790, 1.020 + at[0], at[2]), X * s, 0.0046, high=0.003))
        for z in (0.058, -0.058):
            fork.append(screw((s * 0.1650, 0.812, z), X * s, 0.0070, high=0.004))
    fins = [(0.036, 0.0), (0.036, 0.008)]
    for k in range(7):
        fins += [(0.030, 0.0085 + k * 0.0095), (0.030, 0.0125 + k * 0.0095), (0.036, 0.0130 + k * 0.0095), (0.036, 0.0180 + k * 0.0095)]
    fork.append(lathe(dull, fins + [(0.031, 0.079)], 20, ACROSS, (0.165, 0.898, 0.006), 30, (False, True)))
    fork.append(tube("rubber", curve([(0.232, 0.868, 0.004), (0.238, 0.820, -0.008), (0.190, 0.806, -0.040), (0.120, 0.812, -0.060)], 6), 0.0055, 8))
    # The can with the ammunition hangs outside on the other cheek.
    can = block(("coated", {"color": 0x33372c, "wear": 0.85, "dirt": 0.9, "age": 0.7}), (0.108, 0.176, 0.250), (-0.250, 0.985, -0.030), None, 0.0060, 2)
    can.sign("4.6 x 900", (-0.3042, 1.000, -0.030), -X, 0.026, 0xb9b7ad, 0.45)
    can.sign("VNS LOT 2188-11", (-0.3042, 0.968, -0.030), -X, 0.0125, 0xb9b7ad, 0.45)
    fork += [can, block(coat, (0.130, 0.012, 0.190), (-0.226, 0.890, -0.030), None, 0.0020, 1),
             block(("coated", {"color": 0x2c3026, "wear": 0.9, "age": 0.6}), (0.114, 0.018, 0.256), (-0.250, 1.072, -0.030), None, 0.0040, 2),
             block("steel", (0.0060, 0.034, 0.030), (-0.3060, 1.058, 0.050), None, 0.0015, 1),
             tube("steel", curve([(-0.3050, 0.945, -0.090), (-0.3220, 0.940, -0.070), (-0.3220, 0.940, 0.010), (-0.3050, 0.945, 0.030)], 5), 0.0035, 6)]
    m.add(on(1, *fork, dense=0.95))

    # The gun itself.
    h = 1.020
    round_ = [(-0.092, h - 0.064), (0.092, h - 0.064), (0.112, h - 0.034), (0.112, h + 0.040), (0.086, h + 0.072), (-0.086, h + 0.072), (-0.112, h + 0.040), (-0.112, h - 0.034)]
    body = extrude(coat, round_, 0.420, None, (0, 0, -0.010), 0.0040, 2)
    body.cut(slots((0.112, h - 0.002, -0.186), (0.018, 0.034, 0.0075), Z * 0.0150, 7))
    body.cut(slots((-0.112, h - 0.002, -0.186), (0.018, 0.034, 0.0075), Z * 0.0150, 7))
    body.sign("SG-2", (0.1125, h + 0.006, 0.106), X, 0.034, 0xb9b7ad, 0.45)
    body.sign("FIRES WITHOUT WARNING", (0.1125, h - 0.018, 0.106), X, 0.0095, 0xb08a20, 0.4)
    gun = [body, block(dull, (0.146, 0.009, 0.196), (0, h + 0.0740, -0.092), None, 0.0022, 1)]
    for x in (1, -1):
        for z in (-0.180, -0.092, -0.004):
            gun.append(screw((x * 0.063, h + 0.0785, z), Y, 0.0050, high=0.003))
    gun.append(row(block("steel", (0.0055, 0.104, 0.040), (-0.0675, h + 0.004, -0.236), None, 0), X * 0.0150, 10))
    gun.append(extrude("steel", [(x * 0.95, h + (y - h) * 0.95) for x, y in round_], 0.014, None, (0, 0, 0.206), 0.0020, 1))
    for s in (1, -1):
        x = s * 0.048
        jacket = lathe(dull, [(0.0310, 0.205), (0.0310, 0.222), (0.0270, 0.226), (0.0270, 0.470), (0.0240, 0.478), (0.0140, 0.478)], 22, AHEAD, (x, h - 0.004, 0), 35, (False, False))
        jacket.mod("SOLIDIFY", thickness=0.0030, offset=-1.0)
        holes = slots((x, h - 0.004, 0.252), (0.090, 0.0090, 0.024), Z * 0.037, 6)
        holes.join(slots((x, h - 0.004, 0.252), (0.0090, 0.090, 0.024), Z * 0.037, 6))
        jacket.cut(holes)
        gun.append(jacket)
        gun.append(rod("steel", (x, h - 0.004, 0.206), (x, h - 0.004, 0.660), 0.0125, None, 14))
        brake = lathe(("steel", {"color": 0x202124, "wear": 0.9}), [(0.0125, 0.640), (0.0190, 0.643), (0.0200, 0.648), (0.0200, 0.712), (0.0175, 0.718), (0.0085, 0.718), (0.0080, 0.700), (1e-5, 0.699)], 18, AHEAD, (x, h - 0.004, 0), 35, (False, False))
        brake.cut(slots((x, h - 0.002, 0.662), (0.06, 0.0130, 0.0080), Z * 0.0150, 3))
        gun.append(brake)
    gun.append(block("steel", (0.150, 0.024, 0.018), (0, h - 0.004, 0.484), None, 0.0030, 1))
    for x in (0.0, 0.066, -0.066):
        gun.append(screw((x, h - 0.004, 0.4932), Z, 0.0042, high=0.003))
    # Its eyes, in a housing of their own on top.
    e = h + 0.118
    head = block(dull, (0.150, 0.080, 0.148), (0, e, 0.072), None, 0.0080, 2)
    head.sign("CLASS 4 LASER", (0.0752, e, 0.072), X, 0.0110, 0xb08a20, 0.4)
    gun += [head, block(coat, (0.160, 0.0050, 0.172), (0, e + 0.0440, 0.084), None, 0.0015, 1), block("rubber", (0.110, 0.010, 0.100), (0, h + 0.0760, 0.072), None, 0)]
    gun += lens((-0.036, e, 0.144), Z, 0.0250, 0.024, 0x2a0808)
    gun += lens((0.034, e + 0.014, 0.144), Z, 0.0140, 0.016, 0x101a20)
    gun += lamp((0.034, e - 0.020, 0.147), Z, STATE, 0.0100)
    gun += lamp((0.058, h + 0.0730, -0.196), Y, STATE, 0.0062)
    for x in (0.030, 0.045):
        gun.append(tube("rubber", curve([(x, e + 0.006, 0.000), (x, e + 0.004, -0.026), (x * 1.1, e - 0.018, -0.044), (x * 1.1, h + 0.074, -0.052)], 6), 0.0042, 8))
    for a_ in (1, -1):
        for b_ in (1, -1):
            gun.append(screw((a_ * 0.0665, e + b_ * 0.0315, 0.1460), Z, 0.0032))
    gun.append(lathe("polymer", [(0.0090, 0), (0.0090, 0.010), (0.0055, 0.022), (0.0035, 0.040)], 10, None, (-0.062, h + 0.0720, -0.196), 30, (False, True)))
    gun.append(rod("polymer", (-0.062, h + 0.105, -0.196), (-0.071, h + 0.330, -0.222), 0.0024, 0.0015, 6))
    m.add(on(2, *gun))
    # Links of a belt under a bent cover, from the can to the gun.
    path = curve([(-0.250, 1.078, -0.030), (-0.248, 1.128, -0.030), (-0.205, 1.156, -0.026), (-0.140, 1.132, -0.022), (-0.096, 1.078, -0.020)], 5)
    for i in range(len(path) - 1):
        way = path[i + 1] - path[i]
        link = block(("steel", {"color": 0x2a2b2d, "wear": 0.9}), (0.070, 0.020, np.linalg.norm(way) * 0.80), (path[i] + path[i + 1]) / 2, frame(way, np.cross(way, Z)), 0.0022, 1)
        m.add(link.on(between(1, 2, (-0.24, 1.09, -0.03), (-0.10, 1.09, -0.02))))
    return m


# ------------------------------------------------------------------ drone

ROTORS = [(-0.46, -0.38), (0.46, -0.38), (-0.46, 0.38), (0.46, 0.38)]     # as in src/machines.rs


def drone():
    """About a metre across: a hull, four rotors in cages, a camera, a lamp and a gun below."""
    m = Machine()
    dull = ("coated", {"color": 0x26292c, "wear": 0.7, "dirt": 0.8, "under": "resin"})
    n = 28
    stations = [(-0.252, 0.040, 0.026, -0.004), (-0.238, 0.074, 0.043, 0.000), (-0.160, 0.104, 0.058, 0.005), (-0.020, 0.118, 0.064, 0.008), (0.120, 0.108, 0.059, 0.006), (0.210, 0.084, 0.047, 0.000), (0.250, 0.056, 0.033, -0.004)]
    bend = lambda t: math.copysign(abs(t) ** 0.72, t)
    rings = [[v3(w * bend(math.cos(i / n * TAU)), y + h * bend(math.sin(i / n * TAU)), z) for i in range(n)] for z, w, h, y in stations]
    long = sum(np.linalg.norm(rings[0][i] - rings[0][(i + 1) % n]) for i in range(n))
    hull = loft(("coated", {"color": 0x4a4f53, "wear": 0.7, "dirt": 0.85, "stain": 0.4, "under": "resin", "age": 0.25, "seams": (("v", 0.105), ("v", 0.335), ("u", 0.0008), ("u", long / 2))}), rings)
    hull.subdivide(1)
    hull.sign("VNS", (0.1165, 0.022, -0.020), X, 0.032, 0xb9b7ad, 0.45)
    hull.sign("UNIT 07", (0.1165, -0.016, -0.020), X, 0.0135, 0xb9b7ad, 0.45)
    hull.sign("VNS", (-0.1165, 0.022, -0.020), -X, 0.032, 0xb9b7ad, 0.45)
    all_ = [hull]
    # The battery on its back, with ribs, a latch and a loop to pull it out.
    pack = block(dull, (0.112, 0.040, 0.196), (0, 0.080, -0.056), None, 0.0060, 2)
    pack.sign("22.2 V  16 AH", (0.0562, 0.080, -0.056), X, 0.0125, 0xb9b7ad, 0.4)
    all_ += [pack, row(block(dull, (0.090, 0.004, 0.0060), (0, 0.1010, -0.132), None, 0.001, 1), Z * 0.0130, 9),
             block("steel", (0.036, 0.016, 0.0080), (0, 0.080, 0.0450), None, 0.0018, 1),
             tube("webbing", curve([(-0.020, 0.088, -0.154), (-0.016, 0.092, -0.178), (0.016, 0.092, -0.178), (0.020, 0.088, -0.154)], 5), 0.0036, 6)]
    all_.append(lathe(("polymer", {"color": 0x4c4e50, "wear": 0.7}), [(0.028, -0.004), (0.031, 0.002), (0.031, 0.011), (0.026, 0.016)], 20, None, (0, 0.066, 0.118), 35, (False, True)))
    for x in (1, -1):
        all_.append(lathe("polymer", [(0.0060, 0), (0.0060, 0.012), (0.0035, 0.020)], 8, None, (x * 0.048, 0.046, -0.216), 30, (False, True)))
        all_.append(rod("polymer", (x * 0.048, 0.062, -0.216), (x * 0.092, 0.196, -0.282), 0.0022, 0.0018, 6))
        all_.append(rod("rubber", (x * 0.0905, 0.1915, -0.2798), (x * 0.0935, 0.2005, -0.2842), 0.0036, None, 8, 0.001))
        # Holes that let the air in, behind a mesh.
        all_.append(row(block("rubber", (0.0040, 0.026, 0.0050), (x * 0.1105, 0.006, 0.0700), frame(Z, (x * 0.12, 1, 0)), 0.0012, 1), Z * 0.0110, 5))
    cages = []
    for sx, sz in ROTORS:
        a, b = v3(math.copysign(0.078, sx), 0.006, math.copysign(0.086, sz)), v3(sx, 0.010, sz)
        way = unit(b - a)
        axes = frame(way)
        all_.append(rod(("carbon", {"wear": 0.7}), a, b, 0.0130, None, 14))
        for t in (0.075, 0.135):
            all_.append(extrude(dull, rounded(0.036, 0.036, 0.009, 2), 0.018, axes, a + way * (0.47 * t + 0.012), 0.0020, 1))
            all_.append(screw(a + way * (0.47 * t + 0.012) + Y * 0.0180, Y, 0.0040, high=0.003))
        wire = curve([a + way * 0.060 - Y * 0.012, a + way * 0.160 - Y * 0.0170, a + way * 0.300 - Y * 0.0165, b - way * 0.040 - Y * 0.0140], 5)
        all_.append(tube("rubber", wire, 0.0032, 6))
        for t in (0.170, 0.330):
            ring = [a + way * t + axes[0] * (0.0150 * math.cos(q)) + axes[1] * (0.0165 * math.sin(q) - 0.0020) for q in (i / 12 * TAU for i in range(12))]
            all_.append(tube("polymer", ring, 0.0014, 5, True))
        at = v3(sx, 0, sz)
        all_.append(lathe(dull, [(0.012, -0.044), (0.026, -0.040), (0.0335, -0.030), (0.0335, 0.016), (0.0300, 0.020)], 22, None, at, 35, (True, True)))
        bell = lathe("steel", [(0.0320, 0.0220), (0.0320, 0.0440), (0.0285, 0.0500), (0.0100, 0.0515)], 22, None, at, 35, (False, True))
        all_.append(bell)
        for p, out in around(3, 0.0338, -0.012):
            all_.append(screw(at + p, out, 0.0034))
        # The cage around the rotor.
        # One of them has met a wall.
        knock = lambda q: math.exp(-((q - 2.3) / 0.22) ** 2) if (sx, sz) == ROTORS[2] else 0.0
        circle = [at + v3((0.250 - 0.017 * knock(q)) * math.cos(q), 0.050 + 0.011 * knock(q), (0.250 - 0.017 * knock(q)) * math.sin(q)) for q in (i / 44 * TAU for i in range(44))]
        cages.append(tube(("polymer", {"color": 0x1a1b1d, "wear": 1.0}), circle, 0.0062, 7, True))
        for p, out in around(5, 1.0, 0, 0.25 if sx > 0 else 0.75):
            bow = curve([at + out * 0.032 - Y * 0.018, at + out * 0.110 - Y * 0.022, at + out * 0.200 + Y * 0.008, at + out * 0.2480 + Y * 0.046], 4)
            all_.append(tube(("polymer", {"color": 0x1a1b1d, "wear": 0.9}), bow, 0.0032, 6))
    # Runners.
    for x in (1, -1):
        for z in (1, -1):
            all_.append(tube(dull, curve([(x * 0.066, -0.040, z * 0.088), (x * 0.104, -0.086, z * 0.100), (x * 0.140, -0.140, z * 0.116), (x * 0.152, -0.166, z * 0.122)], 5), 0.0068, 8))
        all_.append(rod(("carbon", {}), (x * 0.152, -0.171, -0.170), (x * 0.152, -0.171, 0.170), 0.0075, None, 10))
        for z in (1, -1):
            all_.append(rod("rubber", (x * 0.152, -0.171, z * 0.130), (x * 0.152, -0.171, z * 0.192), 0.0108, None, 10, 0.003))
    # The camera in its cradle.
    all_ += [block(dull, (0.060, 0.022, 0.060), (0, -0.056, 0.158), None, 0.0040, 1), rod("steel", (0, -0.064, 0.158), (0, -0.078, 0.158), 0.0150, None, 14)]
    for x in (1, -1):
        all_.append(extrude(dull, rounded(0.030, 0.064, 0.012, 3), 0.0080, frame(X), (x * 0.0530, -0.1040, 0.158), 0.0018, 1))
        all_.append(screw((x * 0.0572, -0.1160, 0.158), X * x, 0.0060, high=0.003))
    all_.append(block(dull, (0.114, 0.010, 0.030), (0, -0.0780, 0.158), None, 0.0025, 1))
    ball = lathe(("polymer", {"color": 0x202124, "wear": 0.6}), [(0.0460 * math.cos(math.radians(q)), 0.0460 * math.sin(math.radians(q))) for q in range(-90, 91, 12)], 24, AHEAD, (0, -0.1160, 0.158), 60, (False, False))
    all_.append(ball)
    all_ += lens((0, -0.1240, 0.1920), unit((0, -0.22, 1)), 0.0245, 0.020, 0x0c1e24)
    # A gun on one side, a lamp on the other.
    gun = [block(dull, (0.034, 0.044, 0.150), (-0.074, -0.082, 0.010), None, 0.0040, 1), rod("steel", (-0.074, -0.078, 0.080), (-0.074, -0.078, 0.300), 0.0068, None, 12),
           lathe("steel", [(0.0068, 0.262), (0.0110, 0.265), (0.0110, 0.318), (0.0092, 0.322), (0.0050, 0.322), (0.0046, 0.308), (1e-5, 0.307)], 14, AHEAD, (-0.074, -0.078, 0), 35, (False, False)),
           side(DARK, [(-0.030, -0.100), (0.012, -0.100), (0.022, -0.150), (-0.018, -0.152)], 0.022, (-0.074, 0, 0), 0.0025),
           block("steel", (0.012, 0.020, 0.100), (-0.074, -0.054, 0.010), None, 0.0015, 1)]
    light = [lathe(dull, [(0.0180, -0.060), (0.0200, -0.010), (0.0245, 0.010), (0.0245, 0.040), (0.0215, 0.040), (0.0205, 0.032)], 20, AHEAD, (0.074, -0.076, 0.060), 35, (True, False)),
             block("steel", (0.012, 0.026, 0.050), (0.074, -0.052, 0.040), None, 0.0015, 1)]
    glass = lathe("glass", [(0.0210, 0.0330), (0.0120, 0.0365), (1e-5, 0.0375)], 18, AHEAD, (0.074, -0.076, 0.060), 70, (False, False))
    glass.kind, glass.tint = "glass", 0xd8d2c0
    all_ += gun + light + [glass]
    # Red ahead, as with everybody who is dangerous, and amber behind.
    all_ += lampbar((0, 0.004, 0.2535), Z, X, STATE, (0.034, 0.0070))
    all_ += lamp((0, 0.044, -0.226), unit((0, 0.65, -0.75)), 0xffb340, 0.0068)
    m.add(on(0, *all_))
    m.add(on(0, *cages, dense=0.42))
    for k, (sx, sz) in enumerate(ROTORS):
        at = v3(sx, 0.0640, sz)
        m.add(on(k + 1, lathe("steel", [(0.0090, -0.010), (0.0125, -0.006), (0.0125, 0.004), (0.0060, 0.012)], 14, None, at, 35, (False, True))))
        for turn in (0, 180):
            def blade(u, v, s=1 if k in (0, 3) else -1):
                r = 0.012 + 0.222 * (v + 1) / 2
                t = (r - 0.012) / 0.222
                wide = 0.0150 * (0.55 + 2.2 * t * (1 - t) ** 1.4 + 0.30 * (1 - t)) * (1 - 0.55 * max(0, t - 0.88) / 0.12)
                lean = math.radians(24 - 16 * t) * s
                return v3(r, u * wide * math.sin(lean), u * wide * math.cos(lean))
            f = grid(("carbon", {"wear": 0.8}), blade, 4, 14, size=(0.03, 0.222)).thick(0.0020, True).spin(Y, turn + 40 * k).move(at)
            f.kind = "blade"
            m.add(on(k + 1, f))
        for flip in (False, True):
            haze = grid("polymer", lambda u, v: at + v3(math.cos(u * TAU), 0, math.sin(u * TAU)) * (0.020 + 0.214 * v), 30, 1, (0, 1), (0, 1), closed=True, flip=flip)
            haze.kind = "blur"
            m.add(on(k + 1, haze, dense=0.05))
    return m


KINDS = {"camera": camera, "turret": turret, "drone": drone}
