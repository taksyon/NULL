"""The left arm in front of the camera: at rest, the launcher, and the powers.

pack_player.py writes these clips to null_left.nac, src/arm_left.rs plays them. Both
sides list the names in the same order. Only the left arm counts: the right one has its
own file (arm_right.py), and so do both hands on a ladder (arm_climb.py).

    blender -b --factory-startup --disable-autoexec -P tools/pack_player.py -- SOURCE left

Places are in metres from the eye: x to the left, y up, z ahead. EYE in player_poses.py is
where the camera sits. Impulse is not in here: src/shove.rs makes its gesture from code.

How a gesture is made
    An `Arm` says where the wrist is and which way the hand points. `shape()` says what
    the fingers do. A gesture is two lists of them with times, one for the arm and one for
    the fingers, and flow() draws soft curves through both. They are separate because in a
    living hand the fingers arrive a little later than the wrist.
    The game slides from whatever the arm was doing into the first moment of a gesture
    within a few hundredths of a second (see `takeover` in src/arm_left.rs).
"""

import math

import numpy as np

from actor_poses import hand
from actor_rig import Clip, tween, unit
from hand_rig import FAN, cascade
from player_poses import EYE, hold, untwist

NAMES = ["rest", "low", "dash", "slide", "creep", "aside", "guard", "fire", "show", "aim", "cast", "grab", "thread",
         "curtain", "arc", "shake", "roll", "stretch", "rub", "glance", "dry", "choke", "wave"]
FPS = 60
# The hand at rest: how far it is rolled inwards, in degrees from a palm that looks up. An arm
# that hangs by itself would roll to about 130. The forearm goes back from there by SHARE
# times as much as the hand, so that the launcher on its inner side stays in sight.
ROLL, SHARE = 112, 1.8


class Arm:
    """Where the left arm is: the wrist, the way the knuckles point, the side the thumb is
    on, the way the elbow hangs, and how much of the hand's turn the forearm shares."""

    def __init__(self, at, along, thumb, pole=(0.7, -1, 0.0), share=0.8):
        self.v = np.array([*at, *unit(along), *unit(thumb), *pole, share], float)

    def moved(self, x=0.0, y=0.0, z=0.0):
        """The same arm with the wrist somewhere else."""
        out = Arm.__new__(Arm)
        out.v = self.v.copy()
        out.v[:3] += (x, y, z)
        return out


def lay(p, v):
    """Put the left arm of a pose where the numbers of an `Arm` say."""
    p.arm("L", EYE + v[:3], v[9:12])
    hand(p, "L", v[3:6], v[6:9])
    untwist(p, "L", v[12])


def offer(stand, at, roll, back=18, side=0, pole=(0.7, -1, 0.0)):
    """An arm with the inside of the wrist on show, where the launcher sits.

    `roll` 0 turns the palm straight up, 90 to the right. `back` bends the hand away
    from the palm, out of the line of fire, and `side` towards the thumb. All in
    degrees. The forearm turns with the hand, so the launcher never slides around it.
    """
    p = stand.copy()
    p.arm("L", EYE + np.asarray(at, float), pole)
    ahead = unit(p.at("L Hand") - p.at("L Forearm"))
    up = unit(np.array([0, 1.0, 0]) - ahead * ahead[1])
    inward = np.cross(ahead, up)  # To the character's right.
    a, b, c = (math.radians(v) for v in (roll, back, side))
    palm = up * math.cos(a) + inward * math.sin(a)
    thumb = np.cross(palm, ahead)
    along = ahead * math.cos(b) - palm * math.sin(b) + thumb * math.sin(c)
    return Arm(at, along, thumb, pole, 1.0)


def shape(angles, spread=0.0, thumb=(0, 0, 0, 0)):
    """The fingers as plain numbers: angles as in Arms.fingers(), index finger first, then
    how far each one leans to its side, then the thumb."""
    fan = spread if np.ndim(spread) else np.multiply(FAN, spread)
    return np.array([*np.ravel(angles), *fan, *thumb], float)


def curve(times, values, t):
    """A soft curve through some points. It slows down where the values turn round and
    runs straight through where they go on, and it never swings past a point."""
    times, values = np.asarray(times, float), np.asarray(values, float)
    if len(times) == 1 or t <= times[0]:
        return values[0]
    if t >= times[-1]:
        return values[-1]
    h = np.diff(times)[:, None]
    slope = np.diff(values, axis=0) / h
    speed = np.zeros_like(values)
    for i in range(1, len(times) - 1):
        a, b = slope[i - 1], slope[i]
        w1, w2 = 2 * h[i] + h[i - 1], h[i] + 2 * h[i - 1]
        with np.errstate(divide="ignore", invalid="ignore"):
            speed[i] = np.where(a * b > 0, (w1 + w2) / (w1 / a + w2 / b), 0.0)
    i = int(np.searchsorted(times, t, "right")) - 1
    u, d = (t - times[i]) / h[i, 0], h[i, 0]
    return ((1 + 2 * u) * (1 - u) ** 2 * values[i] + u * (1 - u) ** 2 * d * speed[i]
            + u * u * (3 - 2 * u) * values[i + 1] + u * u * (u - 1) * d * speed[i + 1])


def wave(arms, rest):
    """One finger after the other bends and stretches again, from the index to the little
    finger, the thumb last. Only for looking at the joints: film hands-wave 0.1 24."""
    keys = [(0, rest), (0.2, rest)]
    for f in (1, 2, 3, 4, 0):
        angles = [(4, 8, 4)] * 4
        if f:
            angles[f - 1] = (72, 88, 56)
        p = rest.copy()
        p.fingers("L", arms.fingers(angles, 6, (0, 14, 0, 0) if f else (48, -16, 30, 40)))
        keys.append((0.35 + 0.4 * ((f - 1) % 5), p))
    return tween(keys + [(2.35, rest)], 2.4, 30, True)


# ----------------------------------------------------------------- finger shapes

# Nothing to do: the fingers close together and half closed, the index finger least, the little
# finger most, the thumb beside the index finger.
LOOSE = shape([(34, 42, 24), (43, 50, 28), (45, 53, 30), (48, 57, 33)], (-3.0, 0.5, 2.0, 5.0), (10, -22, 8, 16))
# Shaken open by a blow.
FLUNG = shape([(-12, 10, 6), (-4, 16, 10), (2, 20, 12), (-6, 24, 14)], (10, 1, -7, -15), (-16, 28, -6, -4))
# Awake, but not doing anything yet.
KEEN = shape(cascade((14, 34), (24, 38), 0.55), (3, 0, -2, -5), (-2, 14, 2, 8))
# The same, half closed: while the next round slides in, the lights of the launcher are to be
# seen, and not the whole palm.
WAITING = shape([(30, 42, 24), (38, 48, 28), (42, 52, 30), (46, 56, 32)], (-1, 0, 1, 2), (10, -8, 8, 14))
# An open palm, the fingers never quite straight and never all the same.
OPEN = shape([(2, 9, 6), (5, 13, 9), (9, 16, 11), (12, 20, 14)], (6, 1, -5, -12), (-10, 20, -4, 0))
FIST = shape(cascade((64, 78), (92, 104), 0.62), 0, (44, -20, 28, 44))


# Braced on the floor in a slide: flat, and spread as far as a hand goes.
BRACED = shape([(-6, 8, 5), (-4, 10, 6), (-3, 12, 8), (-6, 14, 10)], (17, 4, -10, -24), (-18, 26, -6, -4))
# Where the wrist is at a sprint and where the elbow hangs, and the same for the hand on the
# floor in a slide, with its roll (180 is a palm that looks straight down), how far it is bent
# back and how far to the thumb.
DASH_AT, DASH_POLE = (0.158, -0.285, 0.440), (-0.8, -1, -0.3)
SLIDE_AT, SLIDE_TURN = (0.345, -0.212, 0.475), (160, 30, 0)


def bent(fingers, *more):
    """The same fingers, each bent by some degrees more: index to little finger."""
    out = fingers.copy()
    for f, by in enumerate(more):
        out[f * 3:f * 3 + 3] += (by, by * 0.9, by * 0.55)
    return out


def clips(arms, stand):
    """Every clip of the left arm by name."""
    def pose(arm, fingers):
        p = stand.copy()
        lay(p, arm.v if isinstance(arm, Arm) else arm)
        p.fingers("L", arms.fingers(np.reshape(fingers[:12], (4, 3)), fingers[12:16], fingers[16:]))
        return p

    def still(arm, fingers):
        return hold(pose(arm, fingers))

    def flow(arm, fingers, duration):
        """A gesture: (seconds, Arm) and (seconds, shape) with soft curves in between."""
        (ta, a), (tf, f) = ([k[0] for k in arm], [k[1].v for k in arm]), zip(*fingers)
        frames = [pose(curve(ta, a, i / FPS), curve(tf, f, i / FPS)) for i in range(round(duration * FPS) + 1)]
        return Clip([p.q for p in frames], [p.root for p in frames], FPS, False)

    def give(at, roll, back=0, side=0, pole=(0.7, -1, 0.0), share=1.0):
        arm = offer(stand, at, roll, back, side, pole)
        arm.v[12] = share
        return arm

    def hang(at=(0.195, -0.148, 0.400), roll=0.0, back=0.0, side=0.0, pole=(0.7, -1, 0.0)):
        """The hand of somebody who does nothing with it: rolled inwards, so that its back and
        the thumb are on top and the palm looks at the ground. The last three are by how much
        a pose differs from that."""
        return give(at, ROLL + roll, -14 + back, -16 + side, pole, share=SHARE)

    # ------------------------------------------------------------------ at rest
    #
    # The arm hangs low and the hand drops a little at the wrist.
    lazy = hang()
    out = {}
    n, breaths = 60, []
    for i in range(n):
        b = math.sin(i / n * math.tau)
        late = math.sin(i / n * math.tau - 0.8)
        a = hang((0.195, -0.148 + 0.002 * b, 0.400 + 0.001 * late), 1.2 * b, 1.8 * late, 0.8 * b)
        breaths.append(pose(a, bent(LOOSE, 1.0 * late, 1.6 * late, 2.0 * b, 2.4 * b)))
    out["rest"] = Clip([p.q for p in breaths], [p.root for p in breaths], 14, True)
    out["low"] = still(hang((0.27, -0.36, 0.30), -10, 8, 8), bent(LOOSE, 4, 4, 4, 4))
    # At a sprint the elbow is tucked in under the wrist, so the forearm comes up from below
    # the picture between the bars of VITAL, FLUX and LIGHT and the row of the powers. With
    # the elbow out to the side it lay across the bars and the word beside them.
    out["dash"] = still(hang(DASH_AT, 0, 10, 12, DASH_POLE), bent(LOOSE, 20, 18, 16, 14))
    # Sliding over the floor: the hand goes out to the side and down, the palm to the ground and
    # the fingers spread, ready to catch the body or to push it up again.
    # The back of the hand is on top, so that all five fingers are to be seen from the eyes.
    out["slide"] = still(give(SLIDE_AT, *SLIDE_TURN), BRACED)
    out["creep"] = still(hang((0.160, -0.165, 0.360), -4, -4, 4), bent(LOOSE, 5, 5, 4, 3))
    # Out of the way while the other hand cuts, and while it blocks.
    out["aside"] = still(hang((0.245, -0.235, 0.34), -6, 8, 8), bent(LOOSE, 8, 8, 7, 6))
    out["guard"] = still(hang((0.20, -0.22, 0.33), 0, 8, 12), bent(LOOSE, 20, 20, 18, 14))

    # ------------------------------------------------------------- the launcher
    #
    # A straight punch at the target. The forearm lies in the line of sight, the inside of the
    # wrist with the launcher is turned to the middle, and the hand is bent back out of the way
    # of the round. The arm is there after 0.04 s and stands still, the fingers half open.
    # At SHUT the fist slams shut, and that is the shot (REACH in src/trigger.rs). The blow runs
    # up the arm: back and up, once too far down, still. The fist stays closed and out for half
    # a second, because the next shot may follow, and then everything lets go.
    SHUT = 8 / 120
    def aimed(at, roll, back, side=0, rise=2.1):
        """The forearm points at something ten metres ahead, whatever the elbow has to do.
        A little above it: with the elbow right beside the face there would be nothing to
        see but a sleeve."""
        best = max((math.cos(a) * np.array([1, 0, 0]) + math.sin(a) * np.array([0, 1, 0]) for a in np.linspace(-1.6, 1.6, 65)),
                   key=lambda pole: reach_line(at, pole, rise))
        return give(at, roll, back, side, tuple(best))
    def reach_line(at, pole, rise=0):
        p = stand.copy()
        p.arm("L", EYE + np.asarray(at, float), pole)
        elbow, wrist = (p.at(n) - EYE for n in ("L Forearm", "L Hand"))
        return unit(wrist - elbow) @ unit(np.array([0, rise, 10.0]) - wrist)
    OUT = (0.122, -0.092, 0.480)
    locked = aimed(OUT, 68, 12, 14)
    print("forearm off the line of sight, degrees:", math.degrees(math.acos(reach_line(OUT, locked.v[9:12]))))
    # Half open, and nothing about it is soft: every finger is bent like a spring.
    grip = shape(cascade((20, 30), (44, 54), 0.6), (5, 1, -3, -8), (8, 8, 10, 18))
    # As hard as it goes, and the last bit harder: the knuckles stand out.
    tight = shape(cascade((70, 82), (100, 108), 0.62), 0, (50, -24, 32, 48))
    crush = bent(tight, 5, 5, 5, 5)
    kicked = aimed((0.132, -0.060, 0.415), 62, 30, 27, 3.6)
    punch = [(0, aimed((0.156, -0.130, 0.360), 80, 2, 6)), (0.040, aimed((0.121, -0.090, 0.488), 67, 10, 12)), (0.052, locked), (SHUT, locked)]
    home = [(1.00, locked.moved(0.004, -0.008, -0.030)), (1.32, hang((0.180, -0.140, 0.400), -16, 12, 8)),
            (1.56, hang((0.200, -0.160, 0.398), 8, -6, -5)), (1.78, hang((0.194, -0.145, 0.401), -3, 2, 2)), (2.00, lazy)]
    out["fire"] = flow(
        punch + [(SHUT + 0.030, kicked), (SHUT + 0.050, kicked.moved(0, 0.002, -0.004)),
                 (SHUT + 0.120, aimed((0.123, -0.100, 0.476), 70, 9, 10)), (SHUT + 0.190, aimed((0.122, -0.090, 0.468), 68, 13, 15)),
                 (0.60, aimed((0.123, -0.094, 0.466), 69, 11, 13))] + home,
        [(0, grip), (0.050, bent(grip, -5, -5, -5, -5)), (SHUT, tight), (SHUT + 0.030, crush), (SHUT + 0.20, crush), (0.62, tight),
         (0.95, bent(tight, -14, -12, -10, -8)), (1.25, bent(LOOSE, -8, -8, -8, -8)), (1.55, bent(LOOSE, 5, 7, 8, 9)), (2.00, LOOSE)], 2.0)
    # Nothing left to fire. The fist closes just as hard and only a click answers. It opens,
    # closes once more to be sure, and sinks.
    dry = flow(
        punch + [(0.17, locked.moved(0, -0.002, -0.004)), (0.30, locked.moved(0, 0.003, 0.004)), (0.45, locked.moved(0, -0.006, -0.012))] + home,
        [(0, grip), (0.050, bent(grip, -5, -5, -5, -5)), (SHUT, tight), (0.13, tight), (0.22, grip), (0.285, tight), (0.50, tight),
         (0.75, bent(grip, 6, 6, 6, 6)), (1.25, bent(LOOSE, -8, -8, -8, -8)), (1.55, bent(LOOSE, 5, 7, 8, 9)), (2.00, LOOSE)], 2.0)
    # The wrist turns and shows the lights of the launcher.
    out["show"] = still(give((0.142, -0.074, 0.368), 30, 10, -4), bent(KEEN, 4, 8, 10, 10))

    # ------------------------------------------------------------------- powers
    #
    # GLITCH: the open hand is held up, draws back and pushes through.
    def palm(at, along):
        return Arm(at, along, (-1, 0.12, 0.10), share=0.7)
    raised = palm((0.170, -0.150, 0.370), (0.06, 0.93, 0.34))
    out["aim"] = still(raised, OPEN)
    thrust = palm((0.090, -0.105, 0.475), (0.0, 0.86, 0.50))
    out["cast"] = flow(
        [(0, raised), (0.05, palm((0.22, -0.18, 0.26), (0.06, 0.98, 0.10))), (0.13, thrust), (0.27, thrust), (0.75, lazy)],
        [(0, OPEN), (0.05, bent(OPEN, 8, 10, 12, 14)), (0.13, bent(OPEN, -8, -8, -8, -8)), (0.28, OPEN),
         (0.75, LOOSE)], 0.75)

    # OVERCLOCK: take hold of a wheel in the air and stop it with a quarter turn.
    def wheel(at, turn):
        """The palm looks ahead. `turn` 0: the thumb points right. 90: it points up."""
        a = math.radians(turn)
        along = (math.sin(a) * 0.46 + 0.08, math.cos(a) * 0.95 + 0.12, 0.42 + 0.16 * max(0, math.sin(a)))
        return Arm(at, along, (-math.cos(a), math.sin(a), 0.1), (0.9, -1, 0.0), 0.85)
    closed = shape([(44, 62, 38), (50, 66, 40), (54, 68, 42), (56, 66, 42)], (6, 1, -4, -10), (22, 6, 20, 34))
    out["grab"] = flow(
        [(0, wheel((0.118, -0.082, 0.370), 6)), (0.09, wheel((0.084, -0.056, 0.428), -2)),
         (0.17, wheel((0.085, -0.060, 0.412), -8)), (0.36, wheel((0.116, -0.082, 0.388), 94)),
         (0.42, wheel((0.112, -0.078, 0.394), 85)), (0.48, wheel((0.115, -0.081, 0.390), 91)),
         (0.58, wheel((0.114, -0.080, 0.391), 89)), (0.80, hang((0.184, -0.130, 0.398), -26, 20, 12)), (1.00, lazy)],
        [(0, OPEN), (0.08, bent(OPEN, -6, -6, -6, -6)), (0.17, closed), (0.38, bent(closed, 6, 6, 6, 6)), (0.55, closed),
         (0.66, bent(OPEN, 0, 2, 4, 4)), (0.86, bent(LOOSE, 4, 6, 8, 8)), (1.00, LOOSE)], 1.0)

    # GHOSTWIRE: two fingers reach out, hook a thread and draw it in.
    point = shape([(0, 4, 2), (4, 6, 3), (72, 84, 50), (78, 88, 52)], (3, -3, 0, 0), (40, -14, 26, 34))
    hook = shape([(26, 58, 36), (30, 60, 38), (74, 86, 52), (80, 90, 54)], (2, -2, 0, 0), (38, -8, 22, 30))
    out["thread"] = flow(
        [(0, Arm((0.180, -0.095, 0.340), (-0.50, 0.30, 0.8), (-0.30, 0.9, -0.2))),
         (0.11, Arm((0.150, -0.066, 0.405), (-0.48, 0.27, 0.8), (-0.38, 0.8, -0.2))),
         (0.23, Arm((0.152, -0.068, 0.400), (-0.48, 0.30, 0.8), (-0.35, 0.8, -0.2))),
         (0.40, Arm((0.200, -0.092, 0.285), (-0.42, 0.58, 0.7), (-0.05, 1, -0.45))),
         (0.54, Arm((0.196, -0.094, 0.295), (-0.44, 0.54, 0.7), (-0.10, 1, -0.4))),
         (0.74, hang((0.194, -0.132, 0.385), -16, 12, 10)), (0.95, lazy)],
        [(0, point), (0.20, point), (0.32, hook), (0.52, hook), (0.70, bent(LOOSE, 6, 2, 10, 10)), (0.95, LOOSE)], 0.95)

    # BLACKOUT: the open hand is drawn past the face like a curtain, from left to right,
    # and closes one finger after the other.
    def drawn(k):
        """The little finger closes first. `k` counts the closed fingers."""
        share = [min(1, max(0, k - i)) for i in (3, 2, 1, 0)]
        out = OPEN.copy()
        for f, s in enumerate(share):
            out[f * 3:f * 3 + 3] += (FIST[f * 3:f * 3 + 3] - out[f * 3:f * 3 + 3]) * s
        out[-4:] += (FIST[-4:] - OPEN[-4:]) * min(1, max(0, k - 3))
        return out
    side = lambda x, y, z, lean, turn: Arm((x, y, z), (lean, 1, 0.12), (turn, 0.1, -0.45), (0.9, -1, 0.1), 0.7)
    out["curtain"] = flow(
        [(0, side(0.270, -0.100, 0.330, 0.30, -0.5)), (0.10, side(0.255, -0.060, 0.330, 0.28, -0.5)),
         (0.34, side(0.060, -0.058, 0.340, 0.02, -0.7)), (0.50, side(-0.050, -0.092, 0.330, -0.28, -0.8)),
         (0.61, side(-0.056, -0.112, 0.330, -0.36, -0.8)), (0.86, hang((0.165, -0.168, 0.385), 6, 0, 6)), (1.10, lazy)],
        [(0, OPEN), (0.12, OPEN), (0.20, drawn(0.8)), (0.30, drawn(1.9)), (0.40, drawn(3.0)), (0.50, drawn(4.0)),
         (0.66, drawn(3.6)), (0.90, bent(LOOSE, 8, 10, 10, 10)), (1.10, LOOSE)], 1.1)

    # ARC: the same fist, clenched for as long as the current pushes against it.
    frames = [pose(aimed((0.123, -0.092, 0.470), 66, 14, 15), tight), pose(aimed((0.129, -0.080, 0.445), 63, 20, 20, 2.8), crush)]
    out["arc"] = Clip([p.q for p in frames], [p.root for p in frames], 1, False)
    # Afterwards the hand is shaken out once.
    out["shake"] = flow(
        [(0, give((0.162, -0.118, 0.410), 44, 30, 6)), (0.12, give((0.176, -0.112, 0.380), 58, -26, -8)),
         (0.22, give((0.180, -0.120, 0.385), 74, 34, 4)), (0.33, give((0.184, -0.122, 0.385), 84, -30, -10)),
         (0.45, give((0.188, -0.130, 0.392), 92, 16, -2)), (0.60, hang((0.192, -0.142, 0.397), -4, -8, -4)), (0.85, lazy)],
        [(0, bent(OPEN, 6, 6, 6, 6)), (0.15, bent(LOOSE, 26, 28, 28, 26)), (0.25, FLUNG), (0.36, bent(LOOSE, 22, 24, 24, 20)),
         (0.48, bent(OPEN, 4, 4, 4, 4)), (0.64, bent(LOOSE, 8, 8, 8, 8)), (0.85, LOOSE)], 0.85)

    # --------------------------------------------------------- nothing better to do
    #
    # The fingers close one after the other, starting with the little one, and open again.
    def rolling(t):
        bump = lambda t: math.sin(math.pi * min(1, max(0, t / 0.42))) ** 2
        return bent(LOOSE, *(a * bump(t - 0.08 - 0.10 * (3 - f)) for f, a in enumerate((44, 46, 44, 38))))
    turned = hang((0.192, -0.134, 0.402), -14, 6, 8)
    out["roll"] = flow([(0, lazy), (0.35, turned), (0.70, turned), (1.15, lazy)],
                       [(i / 20, rolling(i / 20)) for i in range(24)], 1.15)
    # The whole hand is stretched, held for a moment and let go.
    wide = shape([(-14, 4, 2), (-12, 5, 3), (-12, 6, 4), (-16, 6, 4)], (13, 3, -8, -19), (-14, 20, -6, -4))
    strain = hang((0.182, -0.122, 0.412), 10, 0, 4)
    out["stretch"] = flow([(0, lazy), (0.55, strain), (1.05, strain.moved(0, 0.002, 0.004)), (1.60, hang((0.197, -0.154, 0.397), 6, -6, -5)), (2.0, lazy)],
                          [(0, LOOSE), (0.12, bent(LOOSE, 8, 8, 8, 8)), (0.62, wide), (1.05, wide), (1.55, bent(LOOSE, 6, 8, 9, 9)), (2.0, LOOSE)], 2.0)
    # The thumb rubs over the tips of the first two fingers: at -1 it touches the index
    # finger, at 1 the middle one.
    def rubbing(s):
        return shape([(48 + 4 * s, 52 - 6 * s, 32), (50 - 3 * s, 56 + 4 * s, 34), (48, 58, 34), (50, 60, 36)],
                     (0, 0, 0, -2), (62 + 12 * s, 21 - 3 * s, 14 - 8 * s, 20 - 12 * s))
    look = hang((0.186, -0.126, 0.392), -26, 14, 8)
    out["rub"] = flow([(0, lazy), (0.45, look), (1.6, look), (2.2, lazy)],
                      [(0, LOOSE), (0.40, rubbing(-1)), (0.62, rubbing(1)), (0.84, rubbing(-1)), (1.06, rubbing(1)),
                       (1.28, rubbing(-1)), (1.50, rubbing(0.6)), (2.05, LOOSE)], 2.2)
    # A glance at the lights of the launcher.
    seen = give((0.160, -0.098, 0.380), 38, 4, -8)
    out["glance"] = flow([(0, lazy), (0.45, seen), (0.80, give((0.158, -0.096, 0.378), 29, 8, -10)),
                          (1.25, give((0.161, -0.099, 0.381), 42, 2, -8)), (1.85, hang((0.198, -0.155, 0.398), 8, -4, -5)), (2.2, lazy)],
                         [(0, LOOSE), (0.5, bent(LOOSE, 6, 10, 12, 12)), (1.2, bent(LOOSE, 2, 8, 10, 12)), (2.2, LOOSE)], 2.2)

    # ------------------------------------------------------------------- the rest
    #
    # Pulling on the other arm, around somebody's throat.
    out["dry"] = dry
    out["choke"] = still(Arm((0.15, -0.13, 0.34), (-0.85, 0.35, 0.2), (-math.cos(1.1), math.sin(1.1), 0), share=0.7),
                         shape(cascade((66, 78), (96, 104), 0.62), 0, (46, -22, 28, 46)))
    out["wave"] = wave(arms, pose(palm((0.115, -0.135, 0.330), (0.10, 0.95, 0.15)), shape(cascade((6, 14), (12, 20)), 9, (-8, 16, -4, 0))))
    assert list(out) == NAMES
    return out
