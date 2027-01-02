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
from player_poses import EYE, TURNED, blade_axes, blade_in_hand, hold, turned, untwist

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

NAMES = ["rest", "ripple", "roll", "creep", "ready", "low", "dash", "slide", "cut_a", "cut_b", "cut_c", "cut_d", "cut_e", "cut_f", "thrust", "guard",
         "choke", "bottle", "can", "wave", "turned", "loose", "skid"]

# Frames per second of the cuts. The blade covers 50 degrees in a sixtieth of a second, and the
# smear behind it (streak.rs) shows every corner of its way.
FINE = 240
# Seconds one cut takes, with the way back. CUT in src/cuts.rs.
CUT = 0.64


def shapes(arms):
    """Everything the right hand holds, and where it lies in the hand. Bottles and cans
    are thicker than the handle and therefore farther from the palm: src/arm_right.rs
    has these distances, too."""
    out = {"sword": arms.bar(HANDLE, SLANT, *PALM), "bottle": arms.bar(BOTTLE, SLANT, PALM[0]),
           "can": arms.bar(CAN, SLANT, PALM[0]), "back": arms.bar(HANDLE, slant_back(), *PALM)}
    print("  farther out than the handle: " + ", ".join(
        f"{n} {(s.at @ PALM_WAY - PALM[1]) * 1000:.1f} mm" for n, s in out.items()))
    return out


def slant_back():
    """How steeply the handle crosses the palm when the blade is held the other way round."""
    return math.tan(math.atan(SLANT) + math.radians(TURNED - 180))


def fist(arms, fingers, thumb, slant=SLANT):
    """A fist around the handle. For each finger, from the index to the little one: how far
    knuckle, middle and last joint are bent, and how much of the way (in percent) it turns
    from square to the hand to square to the handle. That much makes them lie side by side
    without a gap, in a slanting row."""
    axis = arms.bar(HANDLE, slant, *PALM).axis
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
    # The blade the other way round: the handle lies steeper across the palm. The two small
    # fingers turn less far towards it, or they would lie on top of each other, and the thumb
    # reaches less far over, because the index finger sits higher on it.
    out["back"] = fist(arms, [(44, 92, 62, 39), (67, 96, 66, 46), (69, 96, 68, 56), (64, 104, 82, 66)], (35, -8, -6, 49), slant_back())
    # While the handle turns in the hand: thumb, index and middle finger stand off and make
    # room, the two small fingers stay around it as the pivot, only a little looser.
    wide = fist(arms, [(28, 54, 30, 40), (40, 60, 32, 46), (62, 84, 56, 68), (60, 96, 74, 82)], (14, 16, -4, 20))
    out["flip"] = wide
    return out


def wield(p, grip, blade, elbow, twist=0.0, shoulder=None, fingers=None, edge=None, back=False):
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

    `back` holds the blade the other way round, along the forearm (TURNED). Then `grip` is
    still the middle of the fist, `blade` is where the edge looks, which is also the side of
    the arm the blade lies on, and `twist` is by how many degrees the blade stands away from
    the arm. Nothing else is left to say: the point is at the elbow.
    """
    grip, blade = np.asarray(grip, float), unit(blade)
    if shoulder is not None:
        neck, now = p.at("R Clavicle"), p.at("R UpperArm")
        p.orient("R Clavicle", between(now - neck, now + shoulder - neck) @ p.world()[0][INDEX["R Clavicle"]])
    ahead = unit(grip - p.at("R UpperArm"))
    for _ in range(7):
        # The edge looks where the forearm points.
        if back:
            out = unit(blade - ahead * (blade @ ahead))
            lies = -ahead * math.cos(math.radians(twist)) + out * math.sin(math.radians(twist))
            w = blade_axes(lies, out) @ turned().T
        else:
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


def narrow(grip, blade, show):
    """Where the edge looks if the eye is to see the blade from its back, as a line: the edge
    away from the eye and to the outside, the flat turned towards the eye by only `show`
    degrees, which is enough for a glint along it."""
    blade = unit(blade)
    ray = unit(grip - EYE + blade * 0.35)
    return turn(blade, show) @ unit(ray - blade * (ray @ blade))


# How far the fist used to be turned around the handle when the ends of the cuts were drawn.
DRAWN = 38


def homeward(keys):
    """The end of a cut leads into the pose at rest. The fist is turned less there than when
    the cuts were drawn, so the last keys take that over little by little."""
    share = lambda t: float(np.clip((t - 0.17) / 0.39, 0, 1))
    return [(*k[:4], k[4] + (REST[3] - DRAWN) * share(k[0]) * (k[1:] != REST), k[5]) for k in keys]


def stroke(stand, keys, fingers, duration=CUT, fps=FINE, loop=False, edges=None, quick=None, slim=None, back=False):
    """A movement of the blade as one flowing line.

    Every key is (seconds, grip, blade, elbow, twist, shoulder), see wield(). In between
    all of them move on smooth curves, and the arm is worked out anew for every frame.
    So the fist, the wrist and the tip each have their own path, and the arm follows.
    While the blade is speeding up the elbow is a little ahead of the fist, and the fist
    ahead of the tip, like a whip. `edges` are optional: (seconds, where the edge looks).
    `quick` are the seconds between which the fist rolls over with a flick(). `slim` keeps the
    blade a line for the eye all the way, see narrow(): (degrees of the flat that show, 1 or -1
    for the side the edge is on).
    """
    times = [k[0] for k in keys]
    line = [glide(times, [k[i] for k in keys]) for i in range(1, 6)]
    # By how many seconds each part is ahead: fist, blade, elbow, wrist, shoulder.
    ahead = np.array([0.003, 0, 0.006, 0, 0.008])
    look = glide(*zip(*edges)) if edges else lambda t: None
    moments = []
    for i in range(int(round(duration * fps)) + (0 if loop else 1)):
        t = i / fps
        whip = 0 if loop else math.sin(math.pi * np.clip((t - 0.012) / 0.07, 0, 1)) ** 2
        grip, blade, elbow, twist, shoulder = (f(t + whip * a) for f, a in zip(line, ahead))
        edge = look(t) if slim is None else narrow(EYE + grip, blade, slim[0]) * slim[1]
        moments.append((EYE + grip, unit(blade), elbow, float(twist[0]), shoulder, fingers, edge, back))
    out = []
    for soft in (False, True):
        out = [stand.copy() for _ in moments]
        found = [wield(p, *m) for p, m in zip(out, moments)]
        if soft or back:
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
        moments = [(*m[:6], e, back) for m, e in zip(moments, rolled)]
    return Clip([p.q for p in out], [p.root for p in out], fps, loop)


# ------------------------------------------------------------------- the poses
#
# (grip, blade, elbow, twist, shoulder)

# Low at the right edge, the forearm coming out of the corner. The blade stands up,
# leaning ahead and to the middle.
REST = ((-0.250, -0.190, 0.425), (0.31, 0.80, 0.50), (-0.80, -1, -0.10), 22, (-0.02, 0, 0))
# Sneaking: lower and closer to the body, the blade points ahead and a little up, so that it
# stays in the lower right of the picture and its point well beside the crosshair. Further from
# REST than this and the point moves too fast for a test when the crouch begins.
CREEP = ((-0.232, -0.210, 0.387), (0.08, 0.22, 0.97), (-0.80, -1, -0.10), 30, (-0.02, -0.02, 0))
# In a fight it comes up, with the point towards the enemy.
READY = ((-0.215, -0.150, 0.440), (0.32, 0.68, 0.66), (-0.90, -1, -0.10), 24, (-0.02, 0, 0.02))
# Out of the way.
LOW = ((-0.30, -0.36, 0.30), (0.25, 0.55, 0.80), (-0.4, -1, -0.10), 0, (0, 0, 0))
# Across the picture, the edge up and out against the blow.
GUARD = ((-0.225, -0.135, 0.410), (0.82, 0.50, 0.28), (-1, -0.6, 0.1), -28, (0, 0, 0.03))

# The cuts. Each ends where the next one begins, so that they flow into each other (src/cuts.rs has
# the order): falling to the left, back at the throat, low to the left with the blade hanging down,
# rising to the right, over the head, and falling to the right.
#
# All of them are made after the cut at the end of a fall (src/raised.rs), because that one is
# swift. What makes it so: nothing happens before it, the fist itself crosses the view at 10 m/s an
# arm's length ahead, the point overtakes it at 2400 degrees a second, and then the arm stands in the
# picture, on the other side, for everybody to see. So: 0.022 s to coil, and that is the
# beginning of the way, not a pose. The edge is in the middle at 0.050 s and through at 0.080 s.
# There it is held for a blink. Until 0.36 s, and the next cut may come after 0.31 s, it hardly moves: there the
# next one finds it. If there is none, one snap brings it home.
# The shoulder goes along with all of this. Nobody sees it, and without it the arm would be
# too short.


def cut_keys(start, way, held):
    """The keys of a cut. `start` is where the one before has ended, `way` the four keys that count,
    `held` the pose at the end of it, which sinks a little until the arm goes home."""
    grip, blade, elbow, twist, shoulder = held
    grip, rest = np.asarray(grip, float), np.asarray(REST[0], float)
    sunk = lambda k, drop: (tuple(grip + (rest - grip) * k - [0, drop, 0]), tuple(unit(blade) * (1 - k) + unit(REST[1]) * k),
                            elbow, twist, tuple(np.asarray(shoulder, float) * (1 - k)))
    return [(0.000, *start), *way, (0.100, *held), (0.170, *sunk(0.06, 0.008)), (0.360, *sunk(0.26, 0.020)),
            (0.455, *sunk(0.62, 0.016)), (0.560, *REST), (CUT, *REST)]


# Where each of them ends, and is held.
END_A = ((0.215, -0.135, 0.415), (0.88, -0.34, 0.30), (-0.7, -1, -0.1), 5, (0.17, -0.04, 0.07))
END_B = ((-0.300, 0.000, 0.400), (-0.86, 0.42, 0.28), (0.1, -1, 0), 0, (-0.02, 0, 0.03))
END_C = ((0.235, -0.115, 0.400), (0.92, -0.30, 0.20), (-0.7, -0.8, -0.1), 0, (0.17, -0.03, 0.06))
END_D = ((-0.255, 0.105, 0.400), (-0.54, 0.83, 0.04), (0.0, -1, 0), 0, (0.03, 0.03, 0.03))
END_E = ((0.030, -0.180, 0.420), (0.54, -0.60, 0.58), (-0.8, -1, 0), 0, (0.06, -0.03, 0.06))
END_F = ((-0.270, -0.145, 0.410), (-0.80, -0.42, 0.42), (-0.3, -1, 0), 0, (-0.02, -0.01, 0.03))

# From the upper right down to the lower left.
CUT_A = cut_keys(REST, [
    (0.022, (-0.310, 0.080, 0.345), (-0.20, 0.88, -0.38), (-0.9, -0.6, -0.2), 0, (-0.05, 0.05, -0.02)),
    (0.036, (-0.245, 0.055, 0.405), (0.36, 0.90, 0.02), (-0.9, -0.7, 0), 0, (-0.02, 0.05, 0.03)),
    (0.050, (-0.100, -0.030, 0.445), (0.74, 0.54, 0.40), (-0.6, -1, 0), 4, (0.04, 0.01, 0.06)),
    (0.064, (0.075, -0.115, 0.440), (0.96, 0.02, 0.27), (-0.5, -1, 0), 4, (0.12, -0.02, 0.09)),
    (0.080, (0.200, -0.130, 0.420), (0.91, -0.30, 0.24), (-0.6, -1, -0.1), 5, (0.17, -0.04, 0.07))], END_A)
# Back at the height of the throat, from the left to the right. The arm whips open.
CUT_B = cut_keys(END_A, [
    (0.022, (0.245, -0.095, 0.365), (0.93, 0.12, -0.25), (-0.4, -0.9, 0.3), 0, (0.18, 0, 0.05)),
    (0.036, (0.165, -0.070, 0.415), (0.94, 0.20, 0.28), (0.1, -1, 0.2), 0, (0.19, -0.01, 0.06)),
    (0.050, (-0.030, -0.055, 0.450), (0.42, 0.34, 0.84), (0.5, -1, 0), 0, (0.16, -0.02, 0.07)),
    (0.064, (-0.190, -0.030, 0.440), (-0.48, 0.42, 0.77), (0.4, -1, 0), 0, (0.08, -0.01, 0.06)),
    (0.080, (-0.285, -0.005, 0.405), (-0.84, 0.42, 0.34), (0.1, -1, 0), 0, (0, 0, 0.04))], END_B)
# Low from the right to the left with the point hanging down, like the cut at the end of a fall:
# the wrist turns over and the back of the hand comes first.
CUT_C = cut_keys(END_B, [
    (0.022, (-0.335, 0.075, 0.345), (-0.66, -0.34, 0.66), (-1, 0.2, 0), 0, (-0.04, 0.06, 0.02)),
    (0.036, (-0.260, 0.040, 0.425), (-0.62, -0.48, 0.62), (-1, 0.1, 0), 0, (0, 0.05, 0.06)),
    (0.050, (-0.085, -0.020, 0.480), (0.06, -0.58, 0.81), (-1, -0.1, 0), 0, (0.07, 0.03, 0.10)),
    (0.064, (0.100, -0.070, 0.455), (0.76, -0.46, 0.46), (-1, -0.4, 0), 0, (0.14, 0, 0.09)),
    (0.080, (0.215, -0.105, 0.410), (0.93, -0.32, 0.18), (-0.8, -0.7, -0.1), 0, (0.17, -0.03, 0.07))], END_C)
# From below on the left up past the right ear.
CUT_D = cut_keys(END_C, [
    (0.022, (0.215, -0.200, 0.370), (0.90, -0.42, 0.05), (-0.4, -1, 0.3), 0, (0.17, -0.05, 0.05)),
    (0.036, (0.140, -0.170, 0.420), (0.93, -0.14, 0.34), (0.1, -1, 0.2), 0, (0.20, -0.05, 0.06)),
    (0.050, (-0.035, -0.075, 0.450), (0.70, 0.38, 0.60), (0.6, -1, 0), 0, (0.19, -0.04, 0.07)),
    (0.064, (-0.160, 0.035, 0.440), (0.16, 0.94, 0.28), (0.4, -1, 0), 0, (0.13, 0, 0.06)),
    (0.080, (-0.240, 0.095, 0.405), (-0.44, 0.89, 0.04), (0.1, -1, 0), 0, (0.05, 0.03, 0.04))], END_D)
# Over the head and down through the middle, almost straight.
CUT_E = cut_keys(END_D, [
    (0.022, (-0.165, 0.135, 0.350), (-0.10, 0.88, -0.46), (-0.8, -0.7, 0.2), 0, (-0.02, 0.09, 0)),
    (0.036, (-0.140, 0.110, 0.410), (0.00, 0.99, 0.08), (-1, -0.2, 0), 0, (-0.01, 0.08, 0.04)),
    (0.050, (-0.080, -0.005, 0.450), (0.20, 0.70, 0.66), (-0.8, -0.9, 0), 8, (0.02, 0.04, 0.08)),
    (0.064, (-0.020, -0.115, 0.450), (0.36, -0.02, 0.93), (-0.6, -1, 0), 8, (0.04, 0, 0.08)),
    (0.080, (0.020, -0.170, 0.425), (0.50, -0.52, 0.69), (-0.8, -1, 0), 0, (0.06, -0.03, 0.06))], END_E)
# The wrist rolls once, and the blade falls from the upper left to the lower right.
CUT_F = cut_keys(END_E, [
    (0.022, (0.150, 0.045, 0.355), (0.78, 0.60, -0.15), (-0.2, -1, 0.2), 0, (0.16, 0.04, 0.05)),
    (0.036, (0.105, 0.045, 0.415), (0.70, 0.66, 0.28), (0.2, -1, 0.1), 0, (0.17, 0.03, 0.06)),
    (0.050, (-0.040, -0.030, 0.450), (0.26, 0.46, 0.85), (0.4, -1, 0), 0, (0.13, 0.01, 0.07)),
    (0.064, (-0.170, -0.095, 0.440), (-0.42, 0.02, 0.90), (0.3, -1, 0), 0, (0.06, 0, 0.06)),
    (0.080, (-0.255, -0.135, 0.415), (-0.74, -0.32, 0.59), (-0.1, -1, 0), 0, (0, -0.01, 0.04))], END_F)
# Drawn back to the ribs until only the point is in the picture, then the whole shoulder is
# thrown behind it along the blade's own line. It comes from the lower right and slides through
# the middle: seen from right behind, a blade is only a dot. The fist rolls over on the way,
# and the steel is torn out to the right.
THRUST = [(0.000, *REST),
          (0.024, (-0.390, -0.185, 0.230), (0.44, 0.24, 0.86), (-1, 0.00, -0.1), 0, (-0.12, 0, -0.06)),
          (0.037, (-0.280, -0.155, 0.380), (0.44, 0.24, 0.86), (-1, 0.10, -0.1), 0, (-0.12, 0, 0.08)),
          (0.050, (-0.115, -0.105, 0.560), (0.42, 0.21, 0.88), (-1, 0.10, 0.0), 0, (-0.08, 0, 0.22)),
          (0.064, (-0.060, -0.082, 0.610), (0.39, 0.20, 0.90), (-1, 0.10, 0.0), 0, (-0.05, 0.01, 0.28)),
          (0.110, (-0.064, -0.086, 0.602), (0.41, 0.17, 0.90), (-1, 0.10, 0.0), 0, (-0.05, 0.01, 0.27)),
          (0.152, (-0.200, -0.110, 0.460), (0.32, 0.28, 0.90), (-1, -0.20, 0.1), 0, (-0.09, 0, 0.12)),
          (0.200, (-0.320, -0.120, 0.355), (0.00, 0.60, 0.80), (-1, -0.70, 0.1), 0, (-0.07, 0, 0)),
          (0.280, (-0.295, -0.155, 0.385), (0.10, 0.78, 0.61), (-0.9, -0.85, 0), 0, (-0.03, 0, 0)),
          (0.360, (-0.252, -0.188, 0.422), (0.30, 0.79, 0.52), (-0.85, -1, -0.1), 0, (-0.02, 0, 0)),
          (0.450, *REST), (CUT, *REST)]

# Sprinting: the blade is held the other way round and lies back along the outside of the
# forearm, so nothing stands in front of the face and the arm is free to drive the run. It
# pumps as the left one does, one time for two steps and the other way round: the fist comes
# up into the lower right of the picture on one step and goes back low along the ribs on the
# other, and the steel is a line along the arm behind it. Every key is (part of the round,
# fist, where the edge looks, elbow, degrees between blade and arm, shoulder), see wield().
PUMP = [(0.00, (-0.165, -0.095, 0.500), (-0.6, 1, 0), (-1, -0.55, -0.05), 8, (0, 0, 0.04)),
        (0.12, (-0.168, -0.093, 0.495), (-0.6, 1, 0), (-1, -0.55, -0.05), 8, (0, 0, 0.04)),
        (0.35, (-0.215, -0.140, 0.420), (-0.6, 1, 0), (-1, -0.58, -0.12), 8, (-0.01, 0, 0)),
        (0.52, (-0.245, -0.172, 0.365), (-0.6, 1, 0), (-1, -0.60, -0.20), 8, (-0.02, 0, -0.03)),
        (0.66, (-0.242, -0.168, 0.372), (-0.6, 1, 0), (-1, -0.60, -0.20), 8, (-0.02, 0, -0.03)),
        (0.84, (-0.195, -0.120, 0.452), (-0.6, 1, 0), (-1, -0.58, -0.12), 8, (-0.01, 0, 0.01))]

# Sliding over the floor: the blade lies ready across the lower part of the picture, the edge
# ahead, and whoever is in the way meets it first. The floor shakes it a little, never the
# same way twice in a row.
SKID = [(0.00, (-0.235, -0.212, 0.410), (0.74, -0.03, 0.67), (-1, -0.6, 0.1), -6, (0, 0, 0.03)),
        (0.22, (-0.238, -0.218, 0.406), (0.75, -0.06, 0.66), (-1, -0.6, 0.1), -7, (0, 0, 0.03)),
        (0.47, (-0.232, -0.210, 0.412), (0.73, -0.01, 0.68), (-1, -0.6, 0.1), -5, (0, 0, 0.03)),
        (0.74, (-0.237, -0.216, 0.408), (0.75, -0.04, 0.66), (-1, -0.6, 0.1), -7, (0, 0, 0.03))]

# The same slide out of a sprint, where the blade lies along the forearm and stays there: the
# forearm is held low on the right as a bar, the edge ahead. The fist stands just right of the
# row of powers and covers none of them, at every field of view; the forearm and the blade
# run on under the ammunition line, which may be touched. Further right or lower and the fist
# leaves the picture, further left and it is in the powers. Keys as in PUMP.
BAR = [(0.00, (-0.162, -0.172, 0.435), (0, 0.8, 0.6), (-1, -0.36, 0.02), 8, (0, 0, 0.04)),
       (0.22, (-0.165, -0.178, 0.431), (0, 0.8, 0.6), (-1, -0.36, 0.02), 8, (0, 0, 0.04)),
       (0.47, (-0.159, -0.170, 0.437), (0, 0.8, 0.6), (-1, -0.36, 0.02), 8, (0, 0, 0.04)),
       (0.74, (-0.164, -0.176, 0.433), (0, 0.8, 0.6), (-1, -0.36, 0.02), 8, (0, 0, 0.04))]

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
    left = [(0, home), (0.024, (0.70, -0.65, -0.20)), (0.037, (0.80, -0.55, -0.25)), (0.064, (0.90, 0.10, -0.42)),
            (0.110, (0.90, 0.10, -0.42)), (0.200, (0.90, -0.35, 0.10)), (0.360, home), (CUT, home)]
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
    skid = [*SKID, (1.0, *SKID[0][1:])]
    bar = [*BAR, (1.0, *BAR[0][1:])]
    out = {"rest": hold(rest), "ripple": ripple(rest, easy, held["open"]),
           "roll": stroke(stand, ROLL, easy, ROLL[-1][0], 30), "creep": hold(pose(*CREEP, easy)), "ready": hold(pose(*READY)), "low": hold(pose(*LOW, easy)),
           "dash": stroke(stand, pump, held["back"], 1.0, 24, True, back=True), "slide": stroke(stand, skid, tight, 1.0, 24, True), "cut_a": cut("cut_a", CUT_A), "cut_b": cut("cut_b", CUT_B), "cut_c": cut("cut_c", CUT_C),
           "cut_d": cut("cut_d", CUT_D), "cut_e": cut("cut_e", CUT_E), "cut_f": cut("cut_f", CUT_F), "thrust": cut("thrust", THRUST, left), "guard": hold(pose(*GUARD)), "choke": hold(choke),
           "bottle": hold(bottle), "can": hold(can),
           "wave": wave(arms, pose((-0.135, -0.100, 0.330), (0.10, 0.80, 0.50), (-0.5, -1, 0), 0, (0, 0, 0)), tight),
           # Only the fingers of these two count: the fist around the blade held the other way
           # round, and the hand while the handle turns in it.
           "turned": hold(pose(*REST, held["back"])), "loose": hold(pose(*REST, held["flip"])),
           "skid": stroke(stand, bar, held["back"], 1.0, 24, True, back=True)}
    assert list(out) == NAMES
    # Measured once. wield() makes it the same in every clip.
    p = stand.copy()
    at = (np.array([-0.2, 1.2, 0.3]), (0, 1, 0))
    edge = wield(p, *at, (-0.5, -1, 0), fingers=tight)
    return out, blade_in_hand(p, *at, edge)
