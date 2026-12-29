"""The right arm in front of the camera: the blade, bottles and cans.

pack_player.py writes these clips to null_right.nac, src/arm_right.rs plays them. Both
sides list the names in the same order. Only the right arm counts: whatever the left one
does here is never seen, it has its own file (arm_left.py), and so do both hands on a
ladder (arm_climb.py).

Do not call a clip "sneak", "run" or another gait: src/actor.rs checks the length of
their steps.

    blender -b --factory-startup --disable-autoexec -P tools/pack_player.py -- SOURCE right

Places are in metres from the eye: x to the left (so the right arm is at minus), y up,
z ahead. EYE in player_poses.py is where the camera sits.
"""

import numpy as np

from actor_poses import hand
from actor_rig import tween, unit
from hand_rig import PALM as PALM_WAY, cascade
from player_poses import EYE, blade_axes, blade_in_hand, hold, untwist

# How the handle lies in the hand. A sword is not held at a right angle to the forearm:
# the handle crosses the palm diagonally, by SLANT. PALM is the way from the wrist to the
# middle of the grip: along the hand, and out of the palm. It is the thickness of the
# hand plus half a handle, so the handle rests on the skin.
SLANT = 0.24
PALM = (0.076, 0.034)
# Half the thickness and half the depth of the handle, as in razor() in src/arsenal.rs.
HANDLE = (0.0100, 0.0135)
# The neck of a bottle, and a can (src/pickups.rs).
BOTTLE, CAN = 0.0185, 0.0332
# Where the elbow points.
ELBOW = (-0.55, -1, -0.15)

NAMES = ["rest", "creep", "ready", "low", "dash", "cut_a", "cut_b", "guard", "choke", "bottle", "can", "wave"]


def shapes(arms):
    """Everything the right hand holds, and where it lies in the hand. Bottles and cans
    are thicker than the handle and therefore farther from the palm: src/arm_right.rs
    has these distances, too."""
    out = {"sword": arms.bar(HANDLE, SLANT, *PALM), "bottle": arms.bar(BOTTLE, SLANT, PALM[0]),
           "can": arms.bar(CAN, SLANT, PALM[0])}
    print("  farther out than the handle: " + ", ".join(
        f"{n} {(s.at @ PALM_WAY - PALM[1]) * 1000:.1f} mm" for n, s in out.items()))
    return out


def grips(arms):
    """The fingers around all of that."""
    out = {name: arms.wrap(shape) for name, shape in shapes(arms).items()}
    out["fist"] = arms.fingers(cascade((70, 78), (96, 100), 0.62), 0, (46, -20, 26, 44))
    return out


def wield(p, grip, blade, edge, fingers, pole=ELBOW):
    """Put the right fist around the handle at `grip`, tip along `blade`, the cutting
    edge towards `edge`. `fingers` is a Grip.

    The hand always sits the same way on the handle. The game can therefore attach the
    blade to that hand with one fixed offset.
    """
    w = blade_axes(blade, edge)
    along = w @ unit([0, SLANT, 1])
    thumb = w @ unit([0, 1, -SLANT])
    palm = np.cross(thumb, along)
    p.arm("R", np.asarray(grip, float) - along * PALM[0] - palm * PALM[1], pole)
    hand(p, "R", along, thumb)
    untwist(p, "R")
    p.fingers("R", fingers)


def wave(arms, held, grip):
    """One finger after the other lifts off the handle and comes back, from the index to
    the little finger, the thumb last. Only for looking at the joints: hands-wave-right."""
    keys = [(0, held), (0.2, held)]
    for f in (1, 2, 3, 4, 0):
        p = held.copy()
        p.fingers("R", grip.with_finger(f, arms.fingers([(8, 14, 9)] * 4, 0, (30, 25, 0, 0))))
        keys.append((0.35 + 0.4 * ((f - 1) % 5), p))
    return tween(keys + [(2.35, held)], 2.4, 30, True)


def clips(arms, stand):
    """Every clip of the right arm by name, and the blade's place in the hand."""
    held = grips(arms)

    def pose(grip, tip, edge):
        p = stand.copy()
        wield(p, EYE + np.asarray(grip, float), tip, edge, held["sword"])
        return p

    # Low at the right edge, seen from the side of the thumb. The blade rises out of the
    # fist, leaning forward and to the left, with the edge down and forward.
    rest = pose((-0.250, -0.172, 0.415), (0.27, 0.55, 0.79), (0.42, -0.68, 0.56))
    # Sneaking: lower, closer to the body, and the blade almost lies down.
    sneak = pose((-0.250, -0.180, 0.375), (0.33, 0.27, 0.90), (0.42, -0.80, 0.30))
    # In a fight it comes up, with the point towards the enemy.
    ready = pose((-0.215, -0.135, 0.445), (0.20, 0.38, 0.90), (0.36, -0.78, 0.36))
    low = pose((-0.30, -0.36, 0.30), (0.25, 0.55, 0.80), (0.42, -0.45, 0.80))
    dash = pose((-0.265, -0.205, 0.400), (0.42, 0.62, 0.62), (0.42, -0.45, 0.80))
    guard = pose((-0.225, -0.135, 0.410), (0.82, 0.50, 0.28), (-0.30, 0.62, 0.72))
    # Each cut: winding up, two moments of the arc, where it runs out, and the way back,
    # which passes below the picture's middle and not along the cut.
    cuts_a = [((-0.275, -0.035, 0.360), (-0.20, 0.93, -0.05), (0.30, 0.10, 0.90)),
              ((-0.150, -0.045, 0.470), (0.10, 0.72, 0.68), (0.62, -0.60, 0.50)),
              ((-0.020, -0.120, 0.500), (0.58, 0.26, 0.77), (0.60, -0.75, -0.10)),
              ((0.085, -0.158, 0.440), (0.88, 0.06, 0.47), (0.25, -0.93, -0.25)),
              ((-0.110, -0.205, 0.390), (0.62, 0.34, 0.71), (0.36, -0.82, 0.38))]
    cuts_b = [((0.070, -0.150, 0.390), (0.93, 0.34, -0.02), (0.10, 0.20, 0.95)),
              ((-0.010, -0.115, 0.470), (0.62, 0.34, 0.70), (-0.50, 0.10, 0.85)),
              ((-0.110, -0.110, 0.500), (0.05, 0.30, 0.95), (-0.95, 0.25, 0.10)),
              ((-0.310, -0.120, 0.420), (-0.62, 0.55, 0.55), (-0.60, -0.10, -0.75)),
              ((-0.300, -0.195, 0.390), (0.02, 0.66, 0.75), (0.58, -0.55, 0.50))]

    def cut(k):
        a, b, c, d, back = (pose(*x) for x in k)
        return tween([(0, rest), (0.05, a, "out"), (0.092, b, "in"), (0.132, c, "even"), (0.20, d, "out"),
                      (0.25, d), (0.35, back), (0.46, rest)], 0.46, 60)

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
    out = {"rest": hold(rest), "creep": hold(sneak), "ready": hold(ready), "low": hold(low),
           "dash": hold(dash), "cut_a": cut(cuts_a), "cut_b": cut(cuts_b), "guard": hold(guard),
           "choke": hold(choke), "bottle": hold(bottle), "can": hold(can), 
           "wave": wave(arms, pose((-0.135, -0.100, 0.330), (0.10, 0.80, 0.50), (0.42, -0.45, 0.70)), held["sword"])}
    assert list(out) == NAMES
    # Measured once. wield() makes it the same in every clip.
    p = stand.copy()
    at = (np.array([-0.2, 1.2, 0.3]), (0, 1, 0), (0, 0, 1))
    wield(p, *at, held["sword"])
    return out, blade_in_hand(p, *at)
