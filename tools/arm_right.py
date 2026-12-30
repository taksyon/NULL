"""The right arm in front of the camera: the blade, bottles and cans.

pack_player.py writes these clips to null_right.nac, src/arm_right.rs plays them. Both
sides list the names in the same order. Only the right arm counts: whatever the left one
does here is never seen, it has its own file (arm_left.py), and so do both hands on a
ladder (arm_climb.py).

Do not call a clip "sneak", "run" or another gait: src/actor.rs checks the length of
their steps.

    blender -b --factory-startup --disable-autoexec -P tools/pack_player.py -- SOURCE right

To see a clip as a film strip without starting the game:

    blender -b --factory-startup --disable-autoexec -P tools/cut_view.py -- cut_a

Places are in metres from the eye: x to the left (so the right arm is at minus), y up,
z ahead. EYE in player_poses.py is where the camera sits.

How a pose is made: we say where the fist is, where the blade points and where the elbow
is. The hand then turns around the handle until the wrist is as straight as it can be,
because that is what a hand does by itself. A real wrist reaches about 40 degrees towards
the little finger and 25 towards the thumb. cut_view.py prints both for every picture:
beyond that the arm looks broken, however good the blade looks.
"""

import math

import numpy as np

from actor_poses import hand
from actor_rig import INDEX, Clip, between, tween, turn, unit
from hand_rig import PALM as PALM_WAY, Grip, cascade
from player_poses import EYE, blade_axes, blade_in_hand, hold, untwist

# How the handle lies in the hand: diagonally, from the root of the index finger to the
# heel. SLANT is the tangent of that angle. With a straight wrist the blade then stands at
# about 113 degrees to the forearm, and in a cut it reaches out along the arm. PALM is the
# way from the wrist to the middle of the grip: along the hand, and out of the palm. The
# handle lies half in the flesh, close to the roots of the fingers: that gives way in a firm
# grip, and only from there do the fingers reach all the way round and back to the palm.
SLANT = 0.42
PALM = (0.084, 0.0235)
# Half the thickness and half the depth of the handle, as in razor() in src/arsenal.rs.
HANDLE = (0.0088, 0.0118)
# The neck of a bottle, and a can (src/pickups.rs). They are held straighter.
BOTTLE, CAN = 0.0185, 0.0332

NAMES = ["rest", "ripple", "roll", "creep", "ready", "low", "dash", "cut_a", "cut_b", "cut_c", "cut_d", "thrust", "guard", "choke",
         "bottle", "can", "wave"]

# Frames per second of the cuts. The blade covers 50 degrees in a sixtieth of a second, and the
# smear behind it (streak.rs) shows every corner of its way.
FINE = 240
# Seconds one cut takes, with the way back. CUT in src/hero.rs.
CUT = 0.70


def shapes(arms):
    """Everything the right hand holds, and where it lies in the hand. Bottles and cans
    are thicker than the handle and therefore farther from the palm: src/arm_right.rs
    has these distances, too."""
    out = {"sword": arms.bar(HANDLE, SLANT, *PALM), "bottle": arms.bar(BOTTLE, SLANT, PALM[0]),
           "can": arms.bar(CAN, SLANT, PALM[0])}
    print("  farther out than the handle: " + ", ".join(
        f"{n} {(s.at @ PALM_WAY - PALM[1]) * 1000:.1f} mm" for n, s in out.items()))
    return out


def fist(arms, fingers, thumb):
    """A fist around the handle. For each finger, from the index to the little one: how far
    knuckle, middle and last joint are bent, and how much of the way (in percent) it turns
    from square to the hand to square to the handle. That much makes them lie side by side
    without a gap, in a slanting row."""
    axis = shapes_axis(arms)
    out = arms.thumb(*thumb)
    for f, (*angles, square) in enumerate(fingers, 1):
        own, t = arms.straight[f][0], square / 100
        out |= arms.finger(f, angles, axis=unit(own * (1 - t) + axis * np.sign(axis @ own) * t))
    return Grip(out)


def shapes_axis(arms):
    return arms.bar(HANDLE, SLANT, *PALM).axis


def grips(arms):
    """The fingers around all of that."""
    held = shapes(arms)
    # A can is too thick for the thumb to reach the fingers: it lies on the front of it.
    out = {"bottle": arms.wrap(held["bottle"]), "can": arms.wrap(held["can"], goal=np.array([0.066, 0.040, 0.088]))}
    # Tight: the cord sinks into the roots of the fingers, their tips come all the way round
    # and press into the palm. The two at the top lie more across the hand than square to the
    # handle, or they would be out of the thumb's reach: it comes round the other side, goes
    # over the index finger and holds the middle one down with its tip.
    out["sword"] = fist(arms, [(44, 92, 62, 39), (67, 96, 66, 46), (69, 96, 68, 68), (64, 104, 82, 82)], (44, -3, -7, 52))
    # At ease the same hand with a little less strength. A cut closes it.
    out["easy"] = fist(arms, [(42, 90, 60, 39), (65, 94, 63, 46), (66, 94, 64, 68), (61, 103, 80, 82)], (45, -1, -9, 55))
    # Every finger lifted off the handle, to be used one at a time and in part.
    out["open"] = fist(arms, [(24, 62, 32, 40), (44, 68, 36, 46), (50, 66, 36, 66), (40, 72, 38, 76)], (22, 18, -6, 38))
    out["fist"] = arms.fingers(cascade((70, 78), (96, 100), 0.62), 0, (46, -20, 26, 44))
    return out


def wield(p, grip, blade, elbow, twist=0.0, shoulder=None, fingers=None, edge=None):
    """Put the right fist around the handle at `grip`, with the tip along `blade`.

    `elbow` is the way from the arm to the elbow. The hand turns around the handle so that
    the wrist bends only sideways, towards the thumb or the little finger. `twist` turns
    it on from there, in degrees: that much the wrist then bends up or down. `shoulder`
    moves the shoulder, which nobody ever sees, to give the arm more reach.
    `fingers` is a Grip. `edge` says where the edge looks and leaves the wrist no choice:
    needed when the blade points the same way as the arm, because then the hand could turn
    around it freely.

    The hand always sits the same way on the handle. The game can therefore attach the
    blade to that hand with one fixed offset.
    """
    grip, blade = np.asarray(grip, float), unit(blade)
    if shoulder is not None:
        neck, now = p.at("R Clavicle"), p.at("R UpperArm")
        p.orient("R Clavicle", between(now - neck, now + shoulder - neck) @ p.world()[0][INDEX["R Clavicle"]])
    ahead = unit(grip - p.at("R UpperArm"))
    for _ in range(7):
        # The edge looks where the forearm points.
        way = turn(blade, twist) @ (ahead - blade * (ahead @ blade)) if edge is None else edge
        w = blade_axes(blade, way)
        along, thumb = w @ unit([0, SLANT, 1]), w @ unit([0, 1, -SLANT])
        palm = np.cross(thumb, along)
        p.arm("R", grip - along * PALM[0] - palm * PALM[1], elbow)
        ahead = unit(p.at("R Hand") - p.at("R Forearm"))
    hand(p, "R", along, thumb)
    untwist(p, "R")
    if fingers is not None:
        p.fingers("R", fingers)
    return w[:, 2]


def glide(times, values):
    """A smooth way through some values. It never overshoots them: where the values turn
    around, it stops for an instant. Returns a function of time."""
    t, v = np.asarray(times, float), np.asarray(values, float)
    v = v.reshape(len(t), -1)
    step = np.diff(t)[:, None]
    slope = np.diff(v, axis=0) / step
    m = np.zeros_like(v)
    for i in range(1, len(t) - 1):
        a, b, h, k = slope[i - 1], slope[i], step[i - 1], step[i]
        same = a * b > 0
        w1, w2 = 2 * k + h, k + 2 * h
        m[i][same] = ((w1 + w2) / (w1 / np.where(same, a, 1) + w2 / np.where(same, b, 1)))[same]

    def at(x):
        i = int(np.clip(np.searchsorted(t, x, "right") - 1, 0, len(t) - 2))
        h = t[i + 1] - t[i]
        u = np.clip((x - t[i]) / h, 0, 1)
        return ((1 + 2 * u) * (1 - u) ** 2 * v[i] + u * (1 - u) ** 2 * h * m[i]
                + u * u * (3 - 2 * u) * v[i + 1] - u * u * (1 - u) * h * m[i + 1])

    return at


def roll_over(blades, edges, soft=2.0):
    """The same edge directions, with every quick turn around the blade spread over `soft`
    pictures of the clip before and after it."""
    side, angles, sides = edges[0], [], []
    for i, (b, e) in enumerate(zip(blades, edges)):
        if i:
            side = between(blades[i - 1], b) @ side
        side = unit(side - b * (side @ b))
        sides.append(side)
        angles.append(math.atan2(e @ np.cross(b, side), e @ side))
    angles = np.unwrap(angles)
    reach = int(3 * soft)
    bell = np.exp(-0.5 * (np.arange(-reach, reach + 1) / soft) ** 2)
    angles = np.convolve(np.pad(angles, reach, "edge"), bell / bell.sum(), "valid")
    return [turn(b, math.degrees(a)) @ s for b, a, s in zip(blades, angles, sides)]


def flick(grip, blade, edge, strength, most=44.0):
    """Where the edge looks if the flat of the blade is kept turned towards the eye. On the
    way back from a cut the fist rolls over, and in between the blade is only a thin line.
    This stays on either side of that moment for longer and passes it quickly."""
    x = blade_axes(blade, edge)[:, 0]
    ray = unit(grip - EYE + unit(blade) * 0.35)
    u, v = ray @ x, ray @ np.cross(blade, x)
    face = math.degrees(math.asin(np.clip(u, -1, 1)))
    if strength <= 0 or abs(face) >= most:
        return edge
    wide = most * math.tanh(2.3 * face / most) / math.tanh(2.3)
    aim = math.radians(face + (wide - face) * strength)
    here, off = math.atan2(v, u), math.acos(np.clip(math.sin(aim) / math.hypot(u, v), -1, 1))
    return turn(blade, math.degrees(min(here - off, here + off, key=abs))) @ edge


# How far the fist used to be turned around the handle when the ends of the cuts were drawn.
DRAWN = 38


def homeward(keys):
    """The end of a cut leads into the pose at rest. The fist is turned less there than when
    the cuts were drawn, so the last keys take that over little by little."""
    share = lambda t: float(np.clip((t - 0.30) / 0.24, 0, 1))
    return [(*k[:4], k[4] + (REST[3] - DRAWN) * share(k[0]) * (k[1:] != REST), k[5]) for k in keys]


def stroke(stand, keys, fingers, duration=CUT, fps=FINE, loop=False, edges=None, quick=None):
    """A movement of the blade as one flowing line.

    Every key is (seconds, grip, blade, elbow, twist, shoulder), see wield(). In between
    all of them move on smooth curves, and the arm is worked out anew for every frame.
    So the fist, the wrist and the tip each have their own path, and the arm follows.
    While the blade is speeding up the elbow is a little ahead of the fist, and the fist
    ahead of the tip, like a whip. `edges` are optional: (seconds, where the edge looks).
    `quick` are the seconds between which the fist rolls over with a flick().
    """
    times = [k[0] for k in keys]
    line = [glide(times, [k[i] for k in keys]) for i in range(1, 6)]
    # By how many seconds each part is ahead: fist, blade, elbow, wrist, shoulder.
    ahead = np.array([0.005, 0, 0.010, 0, 0.014])
    look = glide(*zip(*edges)) if edges else lambda t: None
    moments = []
    for i in range(int(round(duration * fps)) + (0 if loop else 1)):
        t = i / fps
        whip = 0 if loop else math.sin(math.pi * np.clip((t - 0.02) / 0.12, 0, 1)) ** 2
        grip, blade, elbow, twist, shoulder = (f(t + whip * a) for f, a in zip(line, ahead))
        moments.append((EYE + grip, unit(blade), elbow, float(twist[0]), shoulder, fingers, look(t)))
    out = []
    for soft in (False, True):
        out = [stand.copy() for _ in moments]
        found = [wield(p, *m) for p, m in zip(out, moments)]
        if soft:
            break
        # Where the blade passes the line of the forearm, the fist rolls over. Without this
        # it would do so between two pictures.
        # A slow movement gets a tenth of a second for it, or the wrist snaps round. What goes
        # round and round is laid out three times, so that its end fits its beginning.
        times = 3 if loop else 1
        rolled = roll_over([m[1] for m in moments] * times, found * times, 2.0 * fps / 120 if fps >= 120 else 0.10 * fps)
        rolled = rolled[len(moments):2 * len(moments)] if loop else rolled
        if quick:
            strength = glide((0, quick[0], quick[0] + 0.05, quick[1] - 0.05, quick[1], duration), (0, 0, 1, 1, 0, 0))
            rolled = [flick(m[0], m[1], e, float(strength(i / fps)[0])) for i, (m, e) in enumerate(zip(moments, rolled))]
        moments = [(*m[:6], e) for m, e in zip(moments, rolled)]
    return Clip([p.q for p in out], [p.root for p in out], fps, loop)


# ------------------------------------------------------------------- the poses
#
# (grip, blade, elbow, twist, shoulder)

# Low at the right edge, the forearm coming out of the corner. The blade stands up,
# leaning ahead and to the middle.
REST = ((-0.250, -0.190, 0.425), (0.31, 0.80, 0.50), (-0.80, -1, -0.10), 22, (-0.02, 0, 0))
# Sneaking: lower and closer to the body, the blade almost lies down.
CREEP = ((-0.225, -0.198, 0.390), (0.66, 0.50, 0.56), (-0.80, -1, -0.10), -6, (-0.02, -0.02, 0))
# In a fight it comes up, with the point towards the enemy.
READY = ((-0.215, -0.150, 0.440), (0.32, 0.68, 0.66), (-0.90, -1, -0.10), 24, (-0.02, 0, 0.02))
# Out of the way.
LOW = ((-0.30, -0.36, 0.30), (0.25, 0.55, 0.80), (-0.4, -1, -0.10), 0, (0, 0, 0))
# Across the picture, the edge up and out against the blow.
GUARD = ((-0.225, -0.135, 0.410), (0.82, 0.50, 0.28), (-1, -0.6, 0.1), -28, (0, 0, 0.03))

# The cuts. Each ends where the next one begins, so that they flow into each other:
# down from the upper right, back from the left, down over the head, up from below.
#
# All of them have the same beat, and it is a hard one. 0.05 s to coil, with the whole arm
# drawn back past the edge of the picture. Then the fist itself is thrown across, three
# quarters of a metre in 0.06 s, with the edge in the middle at 0.088 s. It tears on past the
# other edge of the picture, turns around out there and is back in a tenth of a second. Until
# 0.40 s, when the next cut may come, it stays on the side it went to, still moving: there the
# next one finds it. If there is none, one snap brings it home.
# The shoulder goes along with all of this. Nobody sees it, and without it the arm would be
# too short.

CUT_A = [(0.000, *REST),
         (0.046, (-0.335, 0.095, 0.310), (-0.55, 0.66, -0.50), (-1, -0.35, -0.3), 0, (-0.06, 0.04, -0.04)),
         (0.064, (-0.300, 0.090, 0.370), (-0.30, 0.93, 0.20), (-0.6, -0.8, -0.1), 0, (-0.05, 0.05, 0.02)),
         (0.088, (-0.135, -0.040, 0.430), (0.56, 0.62, 0.55), (0.1, -1, 0.1), 12, (0.02, 0.01, 0.06)),
         (0.108, (0.095, -0.135, 0.435), (0.96, 0.06, 0.27), (0, -1, 0), 12, (0.13, -0.02, 0.09)),
         (0.130, (0.265, -0.205, 0.385), (0.92, -0.38, 0.00), (-0.7, -1, -0.1), 5, (0.18, -0.05, 0.07)),
         (0.152, (0.310, -0.228, 0.360), (0.84, -0.52, -0.16), (-0.6, -1, -0.1), 0, (0.20, -0.06, 0.05)),
         (0.198, (0.215, -0.190, 0.382), (0.94, -0.24, 0.26), (-0.6, -1, -0.1), 3, (0.14, -0.05, 0.04)),
         (0.262, (0.085, -0.172, 0.402), (0.92, 0.10, 0.38), (-0.7, -1, -0.1), 10, (0.08, -0.03, 0.03)),
         (0.390, (-0.050, -0.176, 0.418), (0.79, 0.40, 0.46), (-0.8, -1, -0.1), 22, (0.02, -0.02, 0.01)),
         (0.455, (-0.225, -0.170, 0.430), (0.38, 0.79, 0.48), (-0.8, -1, -0.1), 34, (-0.01, 0, 0)),
         (0.505, (-0.270, -0.182, 0.425), (0.17, 0.87, 0.47), (-0.8, -1, -0.1), 40, (-0.02, 0, 0)),
         (0.600, *REST),
         (CUT, *REST)]
# The arm lies across the chest and whips open.
CUT_B = [(0.000, (0.020, -0.190, 0.405), (0.88, 0.28, 0.40), (-0.8, -1, -0.1), 15, (0.06, -0.02, 0.01)),
         (0.046, (0.265, -0.120, 0.330), (0.90, 0.12, -0.40), (-0.5, -0.8, 0.4), 0, (0.18, 0, 0.05)),
         (0.064, (0.205, -0.100, 0.385), (0.96, 0.22, 0.18), (0.1, -1, 0.2), 0, (0.20, -0.01, 0.06)),
         (0.088, (-0.030, -0.085, 0.440), (0.52, 0.42, 0.74), (0.5, -1, 0), 0, (0.17, -0.02, 0.07)),
         (0.108, (-0.205, -0.050, 0.430), (-0.45, 0.54, 0.71), (0.4, -1, 0), 0, (0.08, -0.01, 0.06)),
         (0.130, (-0.335, -0.030, 0.380), (-0.93, 0.36, 0.10), (0.1, -1, 0), 0, (-0.02, 0, 0.03)),
         (0.152, (-0.385, -0.015, 0.345), (-0.90, 0.38, -0.22), (-0.2, -1, 0), 0, (-0.05, 0.01, 0)),
         (0.198, (-0.340, -0.055, 0.372), (-0.78, 0.62, -0.02), (-0.4, -1, 0), 6, (-0.04, 0.01, 0)),
         (0.275, (-0.282, -0.142, 0.406), (-0.18, 0.94, 0.30), (-0.6, -1, 0), 20, (-0.03, 0, 0)),
         (0.350, (-0.246, -0.190, 0.428), (0.30, 0.79, 0.53), (-0.7, -1, -0.1), 36, (-0.02, 0, 0)),
         (0.410, (-0.238, -0.200, 0.430), (0.42, 0.72, 0.55), (-0.8, -1, -0.1), 41, (-0.02, 0, 0)),
         (0.520, *REST),
         (CUT, *REST)]
# Over the head and down through the middle, almost straight.
CUT_C = [(0.000, *REST),
         (0.046, (-0.180, 0.145, 0.300), (-0.16, 0.72, -0.68), (-0.7, -1, 0.3), 0, (-0.03, 0.09, -0.02)),
         (0.064, (-0.155, 0.135, 0.385), (-0.04, 0.99, 0.08), (-1, -0.2, 0), 0, (-0.02, 0.09, 0.03)),
         (0.088, (-0.090, -0.010, 0.445), (0.26, 0.66, 0.70), (-0.8, -0.9, 0), 8, (0.01, 0.04, 0.08)),
         (0.108, (-0.020, -0.130, 0.440), (0.48, -0.02, 0.88), (-0.6, -1, 0), 8, (0.04, 0, 0.08)),
         (0.130, (0.030, -0.215, 0.395), (0.62, -0.68, 0.39), (-0.8, -1, 0), 0, (0.06, -0.04, 0.06)),
         (0.152, (0.055, -0.245, 0.370), (0.70, -0.70, 0.12), (-0.8, -1, 0), 0, (0.08, -0.06, 0.04)),
         (0.198, (0.040, -0.208, 0.386), (0.89, -0.32, 0.30), (-0.8, -1, 0), 0, (0.07, -0.05, 0.03)),
         (0.262, (-0.015, -0.184, 0.404), (0.90, 0.08, 0.42), (-0.8, -1, 0), 8, (0.04, -0.04, 0.02)),
         (0.390, (-0.100, -0.186, 0.416), (0.78, 0.40, 0.48), (-0.8, -1, -0.1), 20, (0.01, -0.02, 0.01)),
         (0.455, (-0.230, -0.174, 0.428), (0.39, 0.78, 0.49), (-0.8, -1, -0.1), 34, (-0.01, 0, 0)),
         (0.505, (-0.268, -0.182, 0.426), (0.18, 0.87, 0.47), (-0.8, -1, -0.1), 40, (-0.02, 0, 0)),
         (0.600, *REST),
         (CUT, *REST)]
# From below on the left up past the right ear.
CUT_D = [(0.000, (-0.020, -0.210, 0.400), (0.88, 0.20, 0.44), (-0.8, -1, -0.1), 12, (0.04, -0.03, 0.01)),
         (0.046, (0.215, -0.225, 0.345), (0.88, -0.46, -0.10), (-0.5, -1, 0.3), 0, (0.16, -0.05, 0.05)),
         (0.064, (0.165, -0.200, 0.395), (0.93, -0.28, 0.24), (0.1, -1, 0.2), 0, (0.20, -0.05, 0.06)),
         (0.088, (-0.045, -0.095, 0.440), (0.72, 0.36, 0.60), (0.6, -1, 0), 0, (0.20, -0.05, 0.07)),
         (0.108, (-0.180, 0.040, 0.430), (0.05, 0.86, 0.51), (0.8, -1, 0), 0, (0.14, 0, 0.06)),
         (0.130, (-0.295, 0.130, 0.370), (-0.64, 0.76, -0.12), (0.25, -1, 0), 0, (0.03, 0.04, 0.02)),
         (0.152, (-0.345, 0.162, 0.330), (-0.70, 0.62, -0.36), (-0.3, -1, 0), 0, (-0.03, 0.06, 0)),
         (0.198, (-0.330, 0.090, 0.355), (-0.60, 0.79, -0.10), (-0.5, -1, 0), 4, (-0.04, 0.05, 0)),
         (0.275, (-0.280, -0.090, 0.402), (-0.12, 0.95, 0.29), (-0.6, -1, 0), 20, (-0.03, 0.02, 0)),
         (0.350, (-0.246, -0.186, 0.428), (0.30, 0.80, 0.52), (-0.7, -1, -0.1), 36, (-0.02, 0, 0)),
         (0.410, (-0.238, -0.201, 0.430), (0.42, 0.72, 0.55), (-0.8, -1, -0.1), 41, (-0.02, 0, 0)),
         (0.520, *REST),
         (CUT, *REST)]
# Drawn back to the ribs until only the point is in the picture, then the whole shoulder is
# thrown behind it along the blade's own line. It comes from the lower right and slides through
# the middle: seen from right behind, a blade is only a dot. The fist rolls over on the way,
# and the steel is torn out to the right.
THRUST = [(0.000, *REST),
          (0.048, (-0.420, -0.190, 0.200), (0.44, 0.24, 0.86), (-1, 0.00, -0.1), 0, (-0.12, 0, -0.08)),
          (0.066, (-0.300, -0.160, 0.350), (0.44, 0.24, 0.86), (-1, 0.10, -0.1), 0, (-0.12, 0, 0.06)),
          (0.088, (-0.115, -0.105, 0.560), (0.42, 0.21, 0.88), (-1, 0.10, 0.0), 0, (-0.08, 0, 0.22)),
          (0.108, (-0.060, -0.082, 0.610), (0.39, 0.20, 0.90), (-1, 0.10, 0.0), 0, (-0.05, 0.01, 0.28)),
          (0.122, (-0.062, -0.086, 0.605), (0.41, 0.17, 0.90), (-1, 0.10, 0.0), 0, (-0.05, 0.01, 0.27)),
          (0.168, (-0.215, -0.115, 0.440), (0.30, 0.30, 0.90), (-1, -0.20, 0.1), 0, (-0.09, 0, 0.10)),
          (0.220, (-0.330, -0.120, 0.345), (-0.06, 0.62, 0.78), (-1, -0.70, 0.1), 0, (-0.07, 0, 0)),
          (0.300, (-0.300, -0.155, 0.380), (0.04, 0.80, 0.60), (-0.9, -0.85, 0), 0, (-0.03, 0, 0)),
          (0.390, (-0.252, -0.188, 0.422), (0.30, 0.79, 0.52), (-0.85, -1, -0.1), 0, (-0.02, 0, 0)),
          (0.500, *REST), (CUT, *REST)]

# Sprinting: the arm pumps with the steps, one time for two of them. The fist draws an
# egg: forward and up to the middle, back low along the ribs. The tip nods after it.
PUMP = [(0.00, (-0.215, -0.165, 0.455), (0.34, 0.62, 0.70), (-0.7, -1, -0.10), 20, (0, 0, 0.03)),
        (0.12, (-0.215, -0.160, 0.450), (0.36, 0.70, 0.62), (-0.7, -1, -0.10), 20, (0, 0, 0.03)),
        (0.35, (-0.262, -0.205, 0.365), (0.34, 0.84, 0.42), (-0.8, -1, -0.15), 22, (-0.01, 0, -0.01)),
        (0.52, (-0.285, -0.232, 0.310), (0.30, 0.83, 0.47), (-0.8, -1, -0.20), 24, (-0.02, 0, -0.04)),
        (0.66, (-0.282, -0.226, 0.318), (0.27, 0.76, 0.59), (-0.8, -1, -0.20), 24, (-0.02, 0, -0.04)),
        (0.84, (-0.240, -0.186, 0.405), (0.29, 0.64, 0.71), (-0.8, -1, -0.15), 21, (-0.01, 0, 0))]

# Once in a while, at ease: the wrist rolls once and the tip draws a circle.
ROLL = [(0.00, *REST),
        (0.22, (-0.248, -0.188, 0.425), (0.16, 0.83, 0.53), (-0.80, -1, -0.10), 22, (-0.02, 0, 0)),
        (0.50, (-0.244, -0.184, 0.428), (0.12, 0.66, 0.74), (-0.82, -1, -0.10), 22, (-0.02, 0, 0)),
        (0.78, (-0.238, -0.180, 0.430), (0.32, 0.55, 0.77), (-0.85, -1, -0.10), 28, (-0.02, 0, 0)),
        (1.02, (-0.240, -0.182, 0.428), (0.51, 0.65, 0.56), (-0.85, -1, -0.10), 34, (-0.02, 0, 0)),
        (1.26, (-0.248, -0.188, 0.425), (0.42, 0.82, 0.38), (-0.82, -1, -0.10), 28, (-0.02, 0, 0)),
        (1.55, (-0.250, -0.191, 0.425), (0.28, 0.82, 0.50), (-0.80, -1, -0.10), 23, (-0.02, 0, 0)),
        (1.80, *REST)]


def ripple(rest, easy, loose):
    """Once in a while, at ease: the fingers let go and close again, one after the other
    from the little finger to the index."""
    out = []
    lift = lambda t, at: math.sin(math.pi * np.clip((t - at) / 0.62, 0, 1)) ** 2
    for i in range(43):
        t = i / 30
        grip = easy
        # The thumb lies on the first two fingers and has to make room for them.
        for f, at, much in ((4, 0.04, 0.6), (3, 0.17, 0.55), (2, 0.30, 0.4), (1, 0.43, 0.4), (0, 0.36, 0.55)):
            grip = grip.with_finger(f, easy.mix(loose, lift(t, at) * much))
        p = rest.copy()
        p.fingers("R", grip)
        out.append(p)
    return Clip([p.q for p in out], [p.root for p in out], 30, False)


def wave(arms, held, grip):
    """One finger after the other lifts off the handle and comes back, from the index to
    the little finger, the thumb last. Only for looking at the joints: hands-wave-right."""
    keys = [(0, held), (0.2, held)]
    for f in (1, 2, 3, 4, 0):
        p = held.copy()
        p.fingers("R", grip.with_finger(f, arms.fingers([(8, 14, 9)] * 4, 0, (30, 25, 0, 0))))
        keys.append((0.35 + 0.4 * ((f - 1) % 5), p))
    return tween(keys + [(2.35, held)], 2.4, 30, True)


def clips(arms, stand, only=None):
    """Every clip of the right arm by name, and the blade's place in the hand. `only` leaves
    out the slow ones that are not in this list, for cut_view.py."""
    held = grips(arms)
    tight, easy = held["sword"], held["easy"]

    def pose(grip, blade, elbow, twist, shoulder, fingers=tight):
        p = stand.copy()
        wield(p, EYE + np.asarray(grip, float), blade, elbow, twist, np.asarray(shoulder, float), fingers)
        return p

    rest = pose(*REST, easy)
    # Where the edge looks in the pose at rest, and during a thrust: to the left.
    home = wield(stand.copy(), EYE + np.asarray(REST[0]), *REST[1:4], np.asarray(REST[4], float))
    left = [(0, home), (0.048, (0.70, -0.65, -0.20)), (0.066, (0.80, -0.55, -0.25)), (0.108, (0.90, 0.10, -0.42)),
            (0.122, (0.90, 0.10, -0.42)), (0.220, (0.90, -0.35, 0.10)), (0.390, home), (CUT, home)]
    # Around somebody's throat.
    choke = stand.copy()
    choke.arm("R", EYE + [0.03, -0.23, 0.44], (-1, -0.5, 0.3))
    hand(choke, "R", (0.95, 0.2, 0.1), (0.05, 1, 0.1))
    untwist(choke, "R")
    choke.fingers("R", held["fist"])
    # Only the fingers of these two are used, on top of whatever the arm is doing.
    bottle, can = rest.copy(), rest.copy()
    bottle.fingers("R", held["bottle"])
    can.fingers("R", held["can"])
    cut = lambda name, keys, edges=None, quick=None: (
        stroke(stand, homeward(keys), tight, edges=edges, quick=quick) if only is None or name in only else None)
    pump = [*PUMP, (1.0, *PUMP[0][1:])]
    out = {"rest": hold(rest), "ripple": ripple(rest, easy, held["open"]),
           "roll": stroke(stand, ROLL, easy, ROLL[-1][0], 30), "creep": hold(pose(*CREEP, easy)), "ready": hold(pose(*READY)), "low": hold(pose(*LOW, easy)),
           "dash": stroke(stand, pump, tight, 1.0, 24, True), "cut_a": cut("cut_a", CUT_A, quick=(0.27, 0.52)), "cut_b": cut("cut_b", CUT_B), "cut_c": cut("cut_c", CUT_C, quick=(0.27, 0.52)),
           "cut_d": cut("cut_d", CUT_D), "thrust": cut("thrust", THRUST, left), "guard": hold(pose(*GUARD)), "choke": hold(choke),
           "bottle": hold(bottle), "can": hold(can),
           "wave": wave(arms, pose((-0.135, -0.100, 0.330), (0.10, 0.80, 0.50), (-0.5, -1, 0), 0, (0, 0, 0)), tight)}
    assert list(out) == NAMES
    # Measured once. wield() makes it the same in every clip.
    p = stand.copy()
    at = (np.array([-0.2, 1.2, 0.3]), (0, 1, 0))
    edge = wield(p, *at, (-0.5, -1, 0), fingers=tight)
    return out, blade_in_hand(p, *at, edge)
