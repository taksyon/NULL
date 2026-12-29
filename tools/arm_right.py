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
# way from the wrist to the middle of the grip: along the hand, and out of the palm. It is
# the thickness of the hand plus half a handle, so the handle rests on the skin.
SLANT = 0.42
PALM = (0.080, 0.034)
# Half the thickness and half the depth of the handle, as in razor() in src/arsenal.rs.
HANDLE = (0.0100, 0.0135)
# The neck of a bottle, and a can (src/pickups.rs). They are held straighter.
BOTTLE, CAN = 0.0185, 0.0332

NAMES = ["rest", "ripple", "roll", "creep", "ready", "low", "dash", "cut_a", "cut_b", "cut_c", "cut_d", "thrust", "guard", "choke",
         "bottle", "can", "wave"]

# Frames per second of the cuts. The blade covers 25 degrees in a sixtieth of a second.
FINE = 120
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


def fist(arms, knuckle, middle, thumb, tip=0.62):
    """A fist around the handle, from the angles of index and little finger. The fingers
    go around the handle square to it, not square to the hand."""
    axis = shapes_axis(arms)
    out = arms.thumb(*thumb)
    for f, angles in enumerate(cascade(knuckle, middle, tip), 1):
        own = arms.straight[f][0]
        out |= arms.finger(f, angles, axis=unit(own * 0.45 + axis * np.sign(axis @ own) * 0.55))
    return Grip(out)


def shapes_axis(arms):
    return arms.bar(HANDLE, SLANT, *PALM).axis


def grips(arms):
    """The fingers around all of that."""
    held = shapes(arms)
    out = {name: arms.wrap(held[name]) for name in ("bottle", "can")}
    # Tight: the thumb closes the ring over the index and the middle finger.
    out["sword"] = fist(arms, (54, 70), (80, 86), (48, 18, 13, 43))
    # At ease the little finger still holds on, the index finger and the thumb hardly do.
    out["easy"] = fist(arms, (42, 69), (68, 86), (44, 22, 9, 34), 0.58)
    # Every finger lifted a little off the handle, to be used one at a time.
    out["open"] = fist(arms, (18, 40), (44, 58), (30, 34, 0, 16), 0.5)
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
    pictures before and after it."""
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
        if soft or loop:
            break
        # Where the blade passes the line of the forearm, the fist rolls over. Without this
        # it would do so between two pictures.
        rolled = roll_over([m[1] for m in moments], found)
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
REST = ((-0.250, -0.190, 0.425), (0.31, 0.80, 0.50), (-0.80, -1, -0.10), 38, (-0.02, 0, 0))
# Sneaking: lower and closer to the body, the blade almost lies down.
CREEP = ((-0.225, -0.198, 0.390), (0.66, 0.50, 0.56), (-0.80, -1, -0.10), -6, (-0.02, -0.02, 0))
# In a fight it comes up, with the point towards the enemy.
READY = ((-0.215, -0.150, 0.440), (0.32, 0.68, 0.66), (-0.90, -1, -0.10), 42, (-0.02, 0, 0.02))
# Out of the way.
LOW = ((-0.30, -0.36, 0.30), (0.25, 0.55, 0.80), (-0.4, -1, -0.10), 0, (0, 0, 0))
# Across the picture, the edge up and out against the blow.
GUARD = ((-0.225, -0.135, 0.410), (0.82, 0.50, 0.28), (-1, -0.6, 0.1), -28, (0, 0, 0.03))

# The cuts. Each ends where the next one begins, so that they flow into each other:
# down from the upper right, back from the left, down over the head, up from below.
# The edge crosses the middle of the picture at 0.088 s. After that nothing ever stands
# still: when the fist turns around, the blade is still going, and the elbow is later than
# both.

CUT_A = [(0.000, *REST),
         (0.038, (-0.285, -0.030, 0.350), (-0.38, 0.90, -0.10), (-1, -0.45, -0.3), 0, (0, 0, 0)),
         (0.066, (-0.210, -0.020, 0.410), (-0.02, 0.94, 0.33), (-1, -0.30, -0.2), 0, (-0.02, 0.02, 0.00)),
         (0.088, (-0.105, -0.070, 0.430), (0.54, 0.63, 0.55), (-1, -0.60, -0.2), 25, (-0.02, 0.01, 0.01)),
         (0.112, (-0.010, -0.120, 0.430), (0.90, 0.16, 0.40), (-0.9, -0.9, -0.1), 25, (0.02, -0.01, 0.02)),
         (0.150, (0.050, -0.150, 0.415), (0.96, -0.20, 0.20), (-0.7, -1, -0.1), 10, (0.05, -0.03, 0.03)),
         (0.190, (0.066, -0.163, 0.405), (0.93, -0.35, 0.12), (-0.7, -1, -0.1), 5, (0.06, -0.04, 0.03)),
         (0.240, (0.045, -0.178, 0.402), (0.95, -0.24, 0.18), (-0.7, -1, -0.1), 5, (0.05, -0.04, 0.02)),
         (0.320, (-0.050, -0.196, 0.405), (0.90, 0.10, 0.42), (-0.8, -1, -0.1), 12, (0.02, -0.03, 0.01)),
         (0.430, (-0.190, -0.198, 0.416), (0.58, 0.64, 0.50), (-0.8, -1, -0.1), 28, (0, -0.01, 0)),
         (0.540, (-0.256, -0.186, 0.427), (0.28, 0.82, 0.50), (-0.8, -1, -0.1), 39, (-0.02, 0, 0)),
         (CUT, *REST)]
# The arm lies across the chest and whips open.
CUT_B = [(0.000, (-0.100, -0.198, 0.405), (0.82, 0.30, 0.46), (-0.8, -1, -0.1), 15, (0.02, -0.02, 0.01)),
         (0.040, (0.070, -0.120, 0.375), (0.90, 0.20, -0.14), (-0.5, -0.8, 0.4), 0, (0.10, 0, 0.05)),
         (0.066, (0.030, -0.100, 0.420), (0.90, 0.30, 0.34), (0.1, -1, 0.2), 0, (0.14, -0.01, 0.05)),
         (0.088, (-0.060, -0.100, 0.440), (0.44, 0.52, 0.73), (0.5, -1, 0), 0, (0.15, -0.02, 0.05)),
         (0.112, (-0.170, -0.092, 0.440), (-0.36, 0.56, 0.74), (0.4, -1, 0), 0, (0.10, -0.02, 0.04)),
         (0.150, (-0.255, -0.080, 0.420), (-0.84, 0.46, 0.28), (0.1, -1, 0), 0, (0.03, -0.01, 0.02)),
         (0.190, (-0.284, -0.070, 0.405), (-0.89, 0.44, 0.02), (-0.2, -1, 0), 0, (0, 0, 0)),
         (0.240, (-0.290, -0.076, 0.396), (-0.80, 0.60, -0.08), (-0.4, -1, 0), 4, (-0.01, 0, 0)),
         (0.320, (-0.284, -0.110, 0.396), (-0.46, 0.88, 0.12), (-0.6, -1, 0), 14, (-0.02, 0, 0)),
         (0.430, (-0.268, -0.165, 0.412), (0.06, 0.90, 0.42), (-0.7, -1, -0.1), 30, (-0.02, 0, 0)),
         (0.540, (-0.254, -0.196, 0.425), (0.35, 0.77, 0.53), (-0.8, -1, -0.1), 39, (-0.02, 0, 0)),
         (CUT, *REST)]
# Over the head and down through the middle, almost straight.
CUT_C = [(0.000, *REST),
         (0.042, (-0.195, 0.045, 0.335), (-0.10, 0.82, -0.52), (-1, -0.1, 0.1), 0, (-0.02, 0.04, 0)),
         (0.066, (-0.160, 0.040, 0.405), (0.04, 0.99, 0.12), (-1, -0.2, 0), 0, (-0.02, 0.05, 0.01)),
         (0.088, (-0.105, -0.040, 0.430), (0.30, 0.78, 0.55), (-0.8, -0.9, 0), 12, (-0.01, 0.03, 0.02)),
         (0.112, (-0.060, -0.112, 0.435), (0.60, 0.14, 0.78), (-0.6, -1, 0), 12, (0.01, 0.02, 0.03)),
         (0.150, (-0.015, -0.158, 0.415), (0.78, -0.36, 0.51), (-0.9, -0.9, 0), 5, (0.03, -0.01, 0.03)),
         (0.190, (0.005, -0.176, 0.405), (0.84, -0.48, 0.25), (-0.8, -1, 0), 0, (0.04, -0.03, 0.02)),
         (0.240, (0.000, -0.190, 0.402), (0.90, -0.34, 0.26), (-0.8, -1, 0), 0, (0.04, -0.04, 0.02)),
         (0.320, (-0.070, -0.200, 0.405), (0.88, 0.08, 0.46), (-0.8, -1, 0), 10, (0.02, -0.03, 0.01)),
         (0.430, (-0.200, -0.200, 0.416), (0.57, 0.64, 0.51), (-0.8, -1, -0.1), 28, (0, -0.01, 0)),
         (0.540, (-0.256, -0.187, 0.427), (0.28, 0.82, 0.50), (-0.8, -1, -0.1), 39, (-0.02, 0, 0)),
         (CUT, *REST)]
# From below on the left up past the right ear.
CUT_D = [(0.000, (-0.110, -0.202, 0.405), (0.82, 0.28, 0.48), (-0.8, -1, -0.1), 14, (0.01, -0.02, 0)),
         (0.042, (0.060, -0.180, 0.385), (0.90, -0.42, 0.06), (-0.5, -1, 0.3), 0, (0.10, -0.02, 0.05)),
         (0.066, (0.015, -0.155, 0.420), (0.92, -0.04, 0.38), (0.1, -1, 0.2), 0, (0.14, -0.03, 0.05)),
         (0.088, (-0.070, -0.110, 0.438), (0.56, 0.46, 0.68), (0.5, -1, 0), 0, (0.15, -0.04, 0.05)),
         (0.112, (-0.165, -0.040, 0.430), (-0.08, 0.86, 0.50), (-0.2, -1, 0), 0, (0.11, -0.03, 0.04)),
         (0.150, (-0.240, 0.020, 0.405), (-0.52, 0.85, 0.04), (-0.3, -1, 0), 0, (0.04, 0, 0.02)),
         (0.190, (-0.264, 0.036, 0.392), (-0.60, 0.76, -0.24), (-0.4, -1, 0), 0, (0, 0.02, 0)),
         (0.240, (-0.274, 0.022, 0.386), (-0.54, 0.80, -0.26), (-0.5, -1, 0), 4, (-0.01, 0.02, 0)),
         (0.320, (-0.276, -0.045, 0.390), (-0.32, 0.94, -0.02), (-0.6, -1, 0), 14, (-0.02, 0.02, 0)),
         (0.430, (-0.266, -0.145, 0.410), (0.08, 0.91, 0.39), (-0.7, -1, -0.1), 30, (-0.02, 0, 0)),
         (0.540, (-0.254, -0.195, 0.425), (0.34, 0.78, 0.52), (-0.8, -1, -0.1), 39, (-0.02, 0, 0)),
         (CUT, *REST)]
# Drawn back to the ribs until only the point is in the picture, then forward along the
# blade's own line. It comes from the lower right and slides through the middle: seen from
# right behind, a blade is only a dot. The fist rolls over on the way, and the steel is
# torn out to the right.
THRUST = [(0.000, *REST),
          (0.045, (-0.385, -0.190, 0.270), (0.44, 0.24, 0.86), (-1, -0.60, 0), 0, (-0.10, 0, -0.02)),
          (0.066, (-0.285, -0.165, 0.365), (0.44, 0.24, 0.86), (-1, -0.50, 0.2), 0, (-0.11, 0, 0.06)),
          (0.088, (-0.165, -0.125, 0.470), (0.42, 0.22, 0.88), (-1, -0.45, 0.4), 0, (-0.10, 0, 0.14)),
          (0.112, (-0.108, -0.106, 0.485), (0.39, 0.21, 0.89), (-1, -0.45, 0.4), 0, (-0.08, 0.01, 0.18)),
          (0.138, (-0.098, -0.108, 0.490), (0.41, 0.19, 0.89), (-1, -0.45, 0.4), 0, (-0.08, 0.01, 0.18)),
          (0.196, (-0.190, -0.125, 0.430), (0.34, 0.27, 0.90), (-1, -0.55, 0.3), 0, (-0.09, 0, 0.10)),
          (0.265, (-0.275, -0.140, 0.385), (0.10, 0.50, 0.86), (-1, -0.70, 0.1), 0, (-0.06, 0, 0.02)),
          (0.340, (-0.286, -0.160, 0.385), (0.08, 0.72, 0.69), (-0.9, -0.85, 0), 0, (-0.03, 0, 0)),
          (0.450, (-0.262, -0.184, 0.412), (0.22, 0.81, 0.54), (-0.85, -1, -0.1), 0, (-0.02, 0, 0)),
          (CUT, *REST)]

# Sprinting: the arm pumps with the steps, one time for two of them. The fist draws an
# egg: forward and up to the middle, back low along the ribs. The tip nods after it.
PUMP = [(0.00, (-0.215, -0.165, 0.455), (0.34, 0.62, 0.70), (-0.7, -1, -0.10), 34, (0, 0, 0.03)),
        (0.12, (-0.215, -0.160, 0.450), (0.36, 0.70, 0.62), (-0.7, -1, -0.10), 34, (0, 0, 0.03)),
        (0.35, (-0.262, -0.205, 0.365), (0.34, 0.84, 0.42), (-0.8, -1, -0.15), 38, (-0.01, 0, -0.01)),
        (0.52, (-0.285, -0.232, 0.310), (0.30, 0.83, 0.47), (-0.8, -1, -0.20), 40, (-0.02, 0, -0.04)),
        (0.66, (-0.282, -0.226, 0.318), (0.27, 0.76, 0.59), (-0.8, -1, -0.20), 40, (-0.02, 0, -0.04)),
        (0.84, (-0.240, -0.186, 0.405), (0.29, 0.64, 0.71), (-0.8, -1, -0.15), 36, (-0.01, 0, 0))]

# Once in a while, at ease: the wrist rolls once and the tip draws a circle.
ROLL = [(0.00, *REST),
        (0.22, (-0.248, -0.188, 0.425), (0.16, 0.83, 0.53), (-0.80, -1, -0.10), 38, (-0.02, 0, 0)),
        (0.50, (-0.244, -0.184, 0.428), (0.12, 0.66, 0.74), (-0.82, -1, -0.10), 38, (-0.02, 0, 0)),
        (0.78, (-0.238, -0.180, 0.430), (0.32, 0.55, 0.77), (-0.85, -1, -0.10), 44, (-0.02, 0, 0)),
        (1.02, (-0.240, -0.182, 0.428), (0.51, 0.65, 0.56), (-0.85, -1, -0.10), 50, (-0.02, 0, 0)),
        (1.26, (-0.248, -0.188, 0.425), (0.42, 0.82, 0.38), (-0.82, -1, -0.10), 44, (-0.02, 0, 0)),
        (1.55, (-0.250, -0.191, 0.425), (0.28, 0.82, 0.50), (-0.80, -1, -0.10), 39, (-0.02, 0, 0)),
        (1.80, *REST)]


def ripple(rest, easy, loose):
    """Once in a while, at ease: the fingers let go and close again, one after the other
    from the little finger to the index, and the thumb settles last."""
    out = []
    lift = lambda t, at: math.sin(math.pi * np.clip((t - at) / 0.62, 0, 1)) ** 2
    for i in range(43):
        t = i / 30
        grip = easy
        for f, at in ((4, 0.04), (3, 0.17), (2, 0.30), (1, 0.43), (0, 0.62)):
            grip = grip.with_finger(f, easy.mix(loose, lift(t, at) * (0.55 if f else 0.7)))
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
    left = [(0, home), (0.045, (0.70, -0.65, -0.20)), (0.066, (0.80, -0.55, -0.25)), (0.112, (0.90, 0.10, -0.42)),
            (0.138, (0.90, 0.10, -0.42)), (0.265, (0.90, -0.35, 0.10)), (0.450, home), (CUT, home)]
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
        stroke(stand, keys, tight, edges=edges, quick=quick) if only is None or name in only else None)
    pump = [*PUMP, (1.0, *PUMP[0][1:])]
    out = {"rest": hold(rest), "ripple": ripple(rest, easy, held["open"]),
           "roll": stroke(stand, ROLL, easy, ROLL[-1][0], 30), "creep": hold(pose(*CREEP, easy)), "ready": hold(pose(*READY)), "low": hold(pose(*LOW, easy)),
           "dash": stroke(stand, pump, tight, 1.0, 24, True), "cut_a": cut("cut_a", CUT_A, quick=(0.30, 0.56)), "cut_b": cut("cut_b", CUT_B), "cut_c": cut("cut_c", CUT_C, quick=(0.30, 0.56)),
           "cut_d": cut("cut_d", CUT_D), "thrust": cut("thrust", THRUST, left), "guard": hold(pose(*GUARD)), "choke": hold(choke),
           "bottle": hold(bottle), "can": hold(can),
           "wave": wave(arms, pose((-0.135, -0.100, 0.330), (0.10, 0.80, 0.50), (-0.5, -1, 0), 0, (0, 0, 0)), tight)}
    assert list(out) == NAMES
    # Measured once. wield() makes it the same in every clip.
    p = stand.copy()
    at = (np.array([-0.2, 1.2, 0.3]), (0, 1, 0))
    edge = wield(p, *at, (-0.5, -1, 0), fingers=tight)
    return out, blade_in_hand(p, *at, edge)
