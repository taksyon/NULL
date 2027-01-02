"""Every animation of the player's body, NULL. Written by pack_player.py.

Walking, running and standing start from Rocketbox motion capture. The rest is
posed here with the same tools as actor_poses.py: hands and feet are sent to
places in the world, and IK finds the joints in between.

Two kinds of clips come out:

  whole body    idle, the four gaits, crouching, air, slide, climb
  upper body    blade, launcher, powers. src/hero.rs lays these over whatever the
                legs are doing

The same actions as seen through NULL's own eyes are in arm_right.py, arm_left.py and
arm_climb.py. Those arms have five real fingers per hand (hand_rig.py).

Positions are metres on the shared rig: +X is the character's left, +Y up, +Z
forward, feet near the origin.
"""

import math

import numpy as np

from actor_poses import bend, hand, plant, shared_skeleton
from actor_rig import HIP, INDEX, Clip, Pose, between, nlerp, quat, sample, tween, turn, unit

# Where the camera is on the rig. src/hero.rs hangs the arms from the same point.
EYE = np.array([0.0, 1.62, 0.09])

# Metres per two steps. src/motion.rs has the same numbers in Act::stride, which
# apply after the rig is scaled to this body.
STRIDES = {"walk": 1.46, "run": 2.31, "jog": 3.10, "sprint": 4.20, "prowl": 1.50}

# How the handle lies in the right hand. A sword is not held at a right angle to the
# forearm: the handle crosses the palm diagonally, by SLANT. PALM is the way from the
# wrist to the middle of the grip: along the hand, and out of the palm. It is the
# thickness of the hand plus half a handle, so the handle rests on the skin.
SLANT = 0.24
PALM = (0.076, 0.034)
# Degrees of the first and second joint of a finger, away from the unposed hand. The
# index finger lies higher, right under the guard. Found by trying which angles touch
# the handle all around without going into it.
INDEX_CURL = (48, 100)
FINGER_CURL = (52, 80)
# Where the two parts of the thumb point: along the hand, to the thumb's side, out of
# the palm. It closes the ring from the other side and lies over the index finger.
THUMB = ((0.62, 0.20, 0.76), (0.80, -0.30, 0.52))


# The other way of holding it, for a sprint: the blade leaves the fist at the little finger and
# lies back along the outside of the forearm, its blunt back towards the arm and the edge
# away from it. Seen from the blade held as always it has gone half way round the hand, the
# point down past the back of the hand, and then leans on by the rest of TURNED degrees:
# the handle lies steeper across the palm, from the root of the index finger to the heel of
# the hand. With the wrist bent towards the little finger that lays the blade along the arm.
# turned() in src/arms.rs does the same turn little by little, and the fingers for it are the
# grips "back" and "flip" of arm_right.py.
TURNED = 205.0


def turned():
    """The blade held the other way round, seen from the blade held as always: columns as in
    blade_axes()."""
    a = math.radians(TURNED)
    return np.array([[1, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]]) @ np.diag([-1.0, 1, -1])


def blade_axes(blade, edge):
    """Matrix columns of the blade: flat side, tip direction, cutting edge."""
    y = unit(blade)
    z = np.asarray(edge, float)
    z = unit(z - y * (y @ z))
    return np.stack([np.cross(y, z), y, z], 1)


def wield(p, grip, blade, edge, pole=(-0.7, -1, -0.35)):
    """Put the right fist around the handle at `grip`, tip along `blade`.

    The hand always sits the same way on the handle. The game can therefore attach
    the blade to that hand with one fixed offset.
    """
    w = blade_axes(blade, edge)
    along = w @ unit([0, SLANT, 1])
    thumb = w @ unit([0, 1, -SLANT])
    palm = np.cross(thumb, along)
    p.arm("R", np.asarray(grip, float) - along * PALM[0] - palm * PALM[1], pole)
    hand(p, "R", along, thumb)
    untwist(p, "R")
    unposed(p)
    grasp(p, along, thumb, palm)


def unposed(p):
    """Undo everything the fingers of the right hand were doing."""
    loose = p.s.rot
    for b, parent in (("Finger0", "Hand"), ("Finger01", "Finger0"), ("Finger1", "Hand"),
                      ("Finger11", "Finger1"), ("Finger2", "Hand"), ("Finger21", "Finger2")):
        p.q[INDEX[f"R {b}"]] = quat(loose[INDEX[f"R {parent}"]].T @ loose[INDEX[f"R {b}"]])


def grasp(p, along, thumb, palm):
    """Close the unposed right hand around the handle.

    It starts from the unposed hand every time. The fist is therefore the same in all
    clips, whatever the fingers were doing in the pose before.
    """
    for finger, (first, second) in (("Finger1", INDEX_CURL), ("Finger2", FINGER_CURL)):
        p.rotate(f"R {finger}", thumb, first)
        p.rotate(f"R {finger}1", thumb, second)
    # Both parts of the thumb point the same way in the unposed hand.
    now = unit(p.at("R Finger01") - p.at("R Finger0"))
    for name, to in zip(("Finger0", "Finger01"), THUMB):
        goal = unit(along * to[0] + thumb * to[1] + palm * to[2])
        p.orient(f"R {name}", between(now, goal) @ p.world()[0][INDEX[f"R {name}"]])
        now = goal


def untwist(p, s, share=0.7):
    """Let the forearm take part in turning the hand, as real forearms do.

    IK leaves the forearm's roll alone, so all of a hand's roll would happen at the
    wrist and wring the sleeve like a towel.
    """
    f, h = INDEX[f"{s} Forearm"], INDEX[f"{s} Hand"]
    rot, pos = p.world()
    axis = unit(pos[h] - pos[f])
    natural = rot[f] @ p.s.rot[f].T @ p.s.rot[h]
    q = quat(rot[h] @ natural.T)
    roll = math.degrees(2 * math.atan2(q[:3] @ axis, q[3]))
    roll = (roll + 180) % 360 - 180
    p.orient(f"{s} Forearm", turn(axis, roll * share) @ rot[f])
    p.orient(f"{s} Hand", rot[h])


def blade_in_hand(p, grip, blade, edge):
    """The blade's rotation and origin in the right hand's own frame."""
    rot, pos = p.world()
    h = INDEX["R Hand"]
    return rot[h].T @ blade_axes(blade, edge), rot[h].T @ (np.asarray(grip) - pos[h])


def left(p, at, along, thumb, curl, pole=(0.6, -1, -0.3), grip=20):
    """Left wrist to a place. Knuckles point `along`, `thumb` says where the thumb is."""
    p.arm("L", at, pole)
    hand(p, "L", along, thumb)
    untwist(p, "L")
    p.fist("L", curl, grip)


def relax(p, index=(8, 12), others=(18, 22), thumb=(0, 0)):
    """An open left hand: every finger bent a little more than its neighbour. Two
    angles each, for the knuckle and the joints after it, on top of the rig's own
    slight bend."""
    along = unit(p.at("L Finger2") - p.at("L Hand"))
    knuckles = unit(p.at("L Finger1") - p.at("L Finger2"))
    curl = np.cross(along, np.cross(knuckles, along))
    reach = p.at("L Finger21") - p.at("L Finger2")
    curl = unit(curl) * np.sign(np.cross(along, reach) @ curl)
    for name, angles in (("1", index), ("2", others)):
        p.rotate(f"L Finger{name}", curl, angles[0])
        p.rotate(f"L Finger{name}1", curl, angles[1])
    palm = np.cross(curl, along)
    p.rotate("L Finger0", palm, thumb[0])
    p.rotate("L Finger01", curl, thumb[1])


def right(p, at, along, thumb, curl, pole=(-0.6, -1, -0.3), grip=20):
    p.arm("R", at, pole)
    hand(p, "R", along, thumb)
    untwist(p, "R")
    p.fist("R", curl, grip)


def splay(p, s, degrees):
    """Spread thumb and fingers of an open hand."""
    rot, _ = p.world()
    away = {"L": 1, "R": -1}[s]
    normal = unit(np.cross(p.at(f"{s} Finger2") - p.at(f"{s} Hand"),
                           p.at(f"{s} Finger1") - p.at(f"{s} Hand"))) * away
    p.rotate(f"{s} Finger1", normal, degrees * 0.5)
    p.rotate(f"{s} Finger2", normal, -degrees * 0.45)
    p.rotate(f"{s} Finger0", normal, degrees)


def bigger(clip, frame, gains):
    """Enlarge the swing of some joints around their average over the cycle.

    A jog shows the same movement as a run, only with less reach. Enlarging it
    keeps the character of the motion capture.
    """
    q = clip.q.copy()
    for name, k in gains.items():
        i = INDEX[name]
        turns = clip.q[:, i]
        turns = np.where((turns * turns[:1]).sum(-1, keepdims=True) < 0, -turns, turns)
        mean = unit(turns.mean(0))
        inverse = mean * [-1, -1, -1, 1]
        for f, t in enumerate(turns):
            d = product(inverse, t)
            angle = 2 * math.atan2(np.linalg.norm(d[:3]), abs(d[3])) * k
            axis = unit(d[:3]) * (1 if d[3] >= 0 else -1)
            q[f, i] = product(mean, np.array([*(axis * math.sin(angle / 2)), math.cos(angle / 2)]))
    return Clip(q, clip.root.copy(), clip.fps, True, clip.stride)


def product(a, b):
    """Quaternion product: b first, then a."""
    ax, ay, az, aw = a
    bx, by, bz, bw = b
    return np.array([aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
                     aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz])


def lean(p, forward, head=None):
    """Lean the whole trunk, keeping the hips over the feet."""
    bend(p, forward, head=-forward * 0.8 if head is None else head)


def gaits(clips, frame, skeleton, rest):
    """Walk, run, jog and sprint, all locked to the ground at their own stride."""
    out = {}
    walk, run = clips["walk"], clips["run"]
    legs = lambda t, c: {"L Thigh": t, "R Thigh": t, "L Calf": c, "R Calf": c}
    arms = lambda u, f: {"L UpperArm": u, "R UpperArm": u, "L Forearm": f, "R Forearm": f}
    sources = {
        "walk": (walk, {}, 3, 0.0), "run": (run, arms(1.05, 1.0), 6, 0.0),
        "jog": (run, {**legs(1.22, 1.12), **arms(1.25, 1.1)}, 10, -0.010),
        "sprint": (run, {**legs(1.62, 1.34), **arms(1.85, 1.3), "Spine1": 1.5, "Spine2": 1.5}, 25, -0.034),
    }
    for name, (source, gains, forward, drop) in sources.items():
        c = bigger(source, frame, gains)
        q = []
        for i in range(len(c.q)):
            p = Pose(skeleton, c.q[i], c.root[i])
            lean(p, forward)
            for s in "LR":
                p.fist(s, 38 if name != "walk" else 24, 14)
            q.append(p.q)
        c = Clip(q, c.root + [0, drop, 0], c.fps, True, c.stride)
        # plant() wants the stride on the rig, which is 1/scale of the body's.
        c = out[name] = plant(c, skeleton, rest, STRIDES[name] / skeleton.scale)
        # Longer steps made the flight between them higher, too. Bring it back down,
        # or a fast run looks like bouncing on the moon.
        for i in range(len(c.q)):
            p = Pose(skeleton, c.q[i], c.root[i])
            clear = min(p.at("L Toe0")[1], p.at("R Toe0")[1]) - rest
            c.root[i][1] -= 0.8 * max(0.0, clear - 0.035)
    return out


def stance(frame, idle, i):
    """Standing ready: feet apart, weight low, hands loose but not at rest."""
    p = frame(idle, i)
    rot, pos = p.world()
    feet = {s: pos[INDEX[f"{s} Foot"]] for s in "LR"}
    p.root = p.root + [0.01, -0.034, 0.0]
    p.rotate("Pelvis", (0, 1, 0), -10)
    p.leg("L", feet["L"] + [0.035, 0, 0.075], (0.3, 0, 1))
    p.leg("R", feet["R"] + [-0.045, 0, -0.085], (-0.45, 0, 1))
    p.rotate("L Foot", (0, 1, 0), 8)
    p.rotate("R Foot", (0, 1, 0), -20)
    bend(p, 6, 8, head=-3)
    sway = 0.006 * math.sin(i / len(idle.q) * math.tau * 3)
    p.arm("L", (0.275, 0.885 + sway, 0.10), (0.35, -0.2, -1))
    p.arm("R", (-0.285, 0.875 + sway, 0.02), (-0.35, -0.2, -1))
    hand(p, "L", (0.02, -1, 0.22), (-0.35, 0.2, 1))
    hand(p, "R", (-0.02, -1, 0.18), (0.35, 0.2, 1))
    p.fist("L", 34, 16)
    p.fist("R", 38, 16)
    return p


def prowl(walk, frame):
    """Moving in a deep crouch: hips low, back flat, eyes forward."""
    q, root = [], []
    n = len(walk.q)
    for i in range(n):
        p = frame(walk, i)
        rot, pos = p.world()
        p.root = p.root * [1, 1, 1] + [0, -0.315, -0.05]
        for s, x in (("L", 1), ("R", -1)):
            k = INDEX[f"{s} Foot"]
            p.leg(s, pos[k] + [x * 0.045, 0, 0], (x * 0.42, 0, 1))
            p.orient(f"{s} Foot", rot[k])
        bend(p, 44, head=-38)
        for s, x in (("L", 1), ("R", -1)):
            swing = pos[INDEX[f"{s} Hand"]][2] - 0.08
            # The hands stay close over the knees and the wrists straight: an arm held out
            # ahead with the hand hanging from it looks like begging, not like stalking.
            p.arm(s, (x * 0.27, 0.58 + 0.10 * abs(swing), 0.27 + 0.42 * swing), (x * 0.9, -0.4, -0.7))
            hand(p, s, (-x * 0.12, -0.38, 0.92), (-x, 0.2, 0.2))
            p.fist(s, 34, 16)
        q.append(p.q)
        root.append(p.root)
    return Clip(q, root, walk.fps, True, walk.stride)


def lurk(stand, feet, breath):
    """Crouched and still, one arm on the knee."""
    p = stand.copy()
    p.root = np.array([0.0, 0.525 + 0.004 * breath, -0.05])
    p.rotate("Pelvis", (0, 1, 0), -14)
    p.leg("L", (0.17, feet["L"][1], 0.25), (0.32, 0.2, 1))
    p.leg("R", (-0.17, feet["R"][1] + 0.075, -0.27), (-0.40, 0, 1))
    p.rotate("R Foot", (1, 0, 0), 34)
    bend(p, 30 + breath, 14, head=-24)
    # The wrist lies on the knee and the fingers go down over it. Farther ahead the hand hung
    # in the air in front of the shin.
    left(p, (0.19, 0.63, 0.30), (-0.2, -0.85, 0.45), (-0.8, 0.3, 0.3), 30, (0.9, -0.2, -0.6))
    right(p, (-0.31, 0.52, 0.10), (0, -0.9, 0.45), (0.4, 0.4, 0.9), 36, (-0.9, -0.1, -0.8))
    return p


def airborne(stand):
    """Pushing off, then falling."""
    rise = stand.copy()
    rise.root = np.array([0, HIP + 0.02, 0])
    rise.leg("L", (0.12, 0.50, 0.14), (0.15, 0, 1))
    rise.rotate("L Foot", (1, 0, 0), 24)
    rise.leg("R", (-0.10, 0.15, -0.27), (-0.1, 0, 1))
    rise.rotate("R Foot", (1, 0, 0), 48)
    bend(rise, 14, 10, head=-14)
    left(rise, (0.34, 1.18, 0.34), (-0.2, 0.3, 1), (-0.6, 1, 0), 40, (0.8, -1, -0.2))
    right(rise, (-0.44, 1.05, -0.16), (-0.2, -1, -0.2), (0.3, 0, 1), 40, (-0.6, 0, -1))
    drop = stand.copy()
    drop.root = np.array([0, HIP, 0])
    drop.leg("L", (0.17, 0.33, 0.20), (0.4, 0, 1))
    drop.rotate("L Foot", (1, 0, 0), 14)
    drop.leg("R", (-0.17, 0.22, -0.17), (-0.4, 0, 1))
    drop.rotate("R Foot", (1, 0, 0), 34)
    bend(drop, 17, -4, head=4)
    left(drop, (0.60, 1.33, 0.12), (1, 0.1, 0.35), (-0.1, 0.4, 1), 18, (0.2, -1, -0.8))
    right(drop, (-0.58, 1.24, -0.04), (-1, 0, 0.25), (0.1, 0.4, 1), 18, (-0.2, -1, -0.8))
    return rise, drop


def landed(stand, feet):
    """The deepest point after a fall."""
    p = stand.copy()
    p.root = np.array([0, 0.55, -0.07])
    p.leg("L", (0.19, feet["L"][1], 0.16), (0.45, 0, 1))
    p.leg("R", (-0.19, feet["R"][1] + 0.05, -0.18), (-0.5, 0, 1))
    p.rotate("R Foot", (1, 0, 0), 24)
    bend(p, 48, 6, head=-30)
    left(p, (0.24, 0.42, 0.44), (0, -0.9, 0.5), (-1, 0.1, 0.3), 14, (0.9, 0, -0.6))
    right(p, (-0.48, 0.74, -0.10), (-0.4, -0.8, -0.3), (0.2, 0.2, 1), 34, (-0.7, 0, -1))
    return p


def slide(stand, feet):
    """Feet first along the floor, in five pictures that src/glide.rs mixes: lying back at
    full speed, sitting up as it slows, the drop into it, and the two ways out: up into the
    run, and over the folded leg onto the feet, crouched. Neither is a clip with a time of
    its own, because a slide can end whenever a wall says so."""
    floor = feet["L"][1]

    turned_ones = []

    def pose(root, pitch, yaw, lead, fold, back, trail, blade, foot=-26):
        p = stand.copy()
        p.root = np.array(root, float)
        p.rotate("Pelvis", (1, 0, 0), pitch)
        p.rotate("Pelvis", (0, 1, 0), yaw)
        p.leg("L", *lead)
        p.leg("R", *fold)
        p.rotate("L Foot", (1, 0, 0), foot)
        bend(p, *back[:3], head=back[3])
        left(p, *trail)
        wield(p, *blade)
        # The same once more with the blade held the other way round, as it is after a sprint:
        # see along() for where it lies then.
        q = p.copy()
        along(q, blade[0], blade[3])
        turned_ones.append(q)
        return p

    # The blade lies back along the thigh, edge out, ready to come up: never upright like a flag.
    fast = pose((-0.02, 0.215, -0.20), -60, 18, ((0.08, 0.115, 0.645), (0.25, 1, 0.1)), ((-0.17, 0.10, 0.13), (-1, 0.42, 0.4)),
                (12, -16, -6, 52), ((0.40, 0.085, -0.58), (0.35, -0.25, -0.9), (0.5, 0.3, 0.8), 6, (0.7, 0.5, -1)),
                ((-0.36, 0.40, 0.02), (-0.30, -0.08, -0.95), (-0.9, -0.3, 0.2), (-1, 0.1, -0.6)))
    slow = pose((-0.02, 0.27, -0.15), -40, 14, ((0.10, 0.125, 0.575), (0.35, 1, 0.1)), ((-0.16, 0.115, 0.20), (-1, 0.55, 0.3)),
                (18, -14, -5, 30), ((0.41, 0.12, -0.40), (0.3, -0.4, -0.8), (0.5, 0.2, 0.9), 8, (0.7, 0.4, -1)),
                ((-0.35, 0.50, 0.10), (-0.32, 0.10, -0.94), (-0.9, -0.3, 0.2), (-1, 0, -0.6)))
    # Half way down: the hips fall behind the leg that shoots ahead, the hand looks for the floor.
    drop = pose((0.0, 0.47, -0.13), -24, 10, ((0.09, 0.21, 0.61), (0.2, 1, 0.3)), ((-0.15, floor + 0.03, -0.08), (-0.6, 0.2, 1)),
                (14, -10, -2, 4), ((0.38, 0.34, -0.24), (0.25, -0.8, -0.5), (0.7, 0.1, 0.7), 10, (0.8, 0.1, -1)),
                ((-0.37, 0.66, 0.02), (-0.30, 0.28, -0.90), (-0.9, -0.3, 0.2), (-1, -0.2, -0.7)), -12)
    # Up into the run: the folded leg is under the body and pushes, the hand has left the floor.
    rise = pose((0.0, 0.56, 0.04), 12, 4, ((0.11, floor, 0.36), (0.2, 0.3, 1)), ((-0.13, floor + 0.05, -0.16), (-0.3, 0, 1)),
                (30, 8, 0, -22), ((0.34, 0.50, -0.20), (0.1, -0.8, -0.6), (0.8, 0, 0.5), 30, (0.8, -0.2, -1)),
                ((-0.36, 0.72, 0.16), (-0.26, -0.20, 0.94), (0.1, -0.9, -0.4), (-1, -0.2, -0.9)), 0)
    rise.rotate("R Foot", (1, 0, 0), 30)
    # Onto the feet, staying low: over the folded knee, the free hand on the floor for a moment.
    roll = pose((-0.03, 0.44, -0.03), -4, -10, ((0.16, floor, 0.27), (0.32, 0.3, 1)), ((-0.17, floor + 0.07, -0.24), (-0.5, -0.1, 1)),
                (34, 10, 0, -24), ((0.30, 0.20, 0.22), (0.1, -0.9, 0.4), (-0.8, 0.1, 0.4), 12, (0.9, 0, -0.6)),
                ((-0.35, 0.50, 0.10), (-0.28, -0.05, -0.95), (-0.9, -0.3, 0.2), (-1, 0, -0.7)), 0)
    roll.rotate("R Foot", (1, 0, 0), 32)
    # Pictures 5 to 9 are the first five with the blade turned in the hand. src/hero.rs lays
    # their right arm over the others by how far the blade is drawn and turned, so a slide
    # with the blade put away has nothing to do with them.
    keys = [fast, slow, drop, rise, roll] + turned_ones
    return Clip([p.q for p in keys], [p.root for p in keys], 30, False)


# How far the blade held the other way round stands off the forearm at its point, in degrees,
# and to which side of the arm its edge looks in a slide: out to the right and a little up,
# so that it shows from the right side and from behind and never cuts into the thigh.
GAP = 12.0
SLIDE_EDGE = (-1.0, 0.35, -0.1)


def along(p, fist, pole, edge=SLIDE_EDGE, gap=GAP):
    """The right fist at `fist` with the blade held the other way round: it lies back along the
    forearm, on the side `edge` looks to. The wrist is found by trying, because where the
    forearm points depends on where the hand sits."""
    fist, edge, gap = np.asarray(fist, float), np.asarray(edge, float), math.radians(gap)
    ahead = unit(fist - p.at("R UpperArm"))
    for _ in range(7):
        out = unit(edge - ahead * (edge @ ahead))
        w = blade_axes(-ahead * math.cos(gap) + out * math.sin(gap), out) @ turned().T
        wield(p, fist, w[:, 1], w[:, 2], pole)
        ahead = unit(p.at("R Hand") - p.at("R Forearm"))


def dash(stand):
    """The blade arm of a sprint: the blade is held the other way round and lies back along
    the outside of the forearm (TURNED). The arm itself is left to the recording of the run
    for the most part, so it pumps: what counts here is how the hand sits on the forearm."""
    p = stand.copy()
    bend(p, 8, -10)
    along(p, (-0.27, 1.06, 0.20), (-0.5, -0.5, -1), (-1.0, -0.3, 0.0))
    return p


def climb(stand, feet):
    """Up a ledge. Frame i shows the ledge at height LEDGE * (1 - i / 19) above the
    feet, so the game picks the frame by how far there is still to go and the
    hands stay on the edge."""
    keys = []

    def key(h, root, pitch, hands_z, l_foot, r_foot, head, curl=30):
        p = stand.copy()
        p.root = np.array(root)
        for s, x, foot in (("L", 1, l_foot), ("R", -1, r_foot)):
            p.leg(s, (x * 0.12, foot[0], foot[1]), (x * 0.35, 0.1, 1))
            p.rotate(f"{s} Foot", (1, 0, 0), foot[2])
        bend(p, pitch, head=head)
        for s, x in (("L", 1), ("R", -1)):
            p.arm(s, (x * 0.25, h + 0.05, hands_z - 0.08), (x * 1.0, -0.5, -0.7))
            hand(p, s, (-x * 0.1, 0.05, 1), (-x, 0, 0.1))
            p.fist(s, curl, 10)
        keys.append((h, p))

    key(LEDGE, (0, HIP + 0.01, -0.02), 2, 0.36, (0.16, 0.05, 20), (0.12, -0.08, 34), 24)
    key(1.45, (0, HIP - 0.01, 0.0), 8, 0.36, (0.44, 0.24, 20), (0.16, -0.06, 34), 10)
    key(1.00, (0, HIP - 0.02, 0.04), 26, 0.36, (0.52, 0.28, 12), (0.18, -0.10, 40), -12)
    key(0.55, (0, 0.80, 0.02), 50, 0.42, (0.60, 0.34, 0), (0.20, -0.10, 40), -34)
    key(0.22, (0, 0.62, 0.0), 58, 0.42, (0.30, 0.26, 0), (0.24, -0.12, 30), -40, 12)
    key(0.0, (0, 0.56, -0.02), 44, 0.40, (0.105, 0.20, 0), (0.15, -0.20, 26), -30, 12)
    n = 20
    return tween([((LEDGE - h) / LEDGE, p) for h, p in keys], 1.0, n - 1)


LEDGE = 1.9


def attacks(stand):
    """The blade at the side, seven cuts, and the guard. The cuts go the same ways as in
    front of the player's own eyes, see arm_right.py and src/cuts.rs."""
    low = stand.copy()
    bend(low, 6)
    wield(low, (-0.33, 0.86, 0.22), (-0.22, -0.42, 0.88), (0.1, -0.9, -0.45), (-1, -0.2, -0.9))

    def swing(yaw, pitch, *blade, off=(0.33, 1.12, 0.14), drop=0.0, pole=(-0.7, -1, -0.35)):
        p = stand.copy()
        p.root = p.root + [0, drop, 0]
        bend(p, pitch, yaw, head=-pitch * 0.7)
        p.rotate("Head", (0, 1, 0), -yaw * 0.8)
        left(p, off, (0.1, -0.3, 1), (-0.6, 1, 0.2), 48, (0.8, -1, -0.5))
        wield(p, *blade, pole)
        return p

    ready = swing(-8, 8, (-0.27, 1.13, 0.30), (-0.05, 0.62, 0.78), (0.1, -0.8, 0.6))
    # Each one: the arm drawn back, the edge at the enemy, how far it carries on, and
    # where the arm hangs before it comes home.
    out = {
        # From the upper right down to the left hip.
        "cut_a": [swing(-46, -3, (-0.42, 1.64, -0.04), (-0.35, 0.72, -0.60), (0.2, 0.6, 0.75), off=(0.24, 1.22, 0.34), pole=(-1, 0, -0.4)),
                  swing(4, 14, (-0.04, 1.36, 0.53), (0.34, 0.22, 0.92), (0.75, -0.65, -0.1), off=(0.36, 1.10, 0.10), pole=(-1, -0.2, 0)),
                  swing(54, 25, (0.36, 0.94, 0.26), (0.80, -0.58, -0.08), (-0.1, -0.6, -0.8), off=(0.44, 1.06, -0.20)),
                  swing(30, 15, (0.18, 0.98, 0.36), (0.88, -0.20, 0.42), (0.1, -0.9, 0.3), off=(0.40, 1.06, -0.06))],
        # Back from the left at the height of the throat.
        "cut_b": [swing(54, 11, (0.27, 1.26, 0.22), (0.80, 0.24, -0.55), (0.4, 0.1, 0.9), off=(0.38, 1.06, 0.02)),
                  swing(-2, 12, (-0.07, 1.36, 0.54), (0.02, 0.14, 0.99), (-0.95, 0.15, 0.0), off=(0.30, 1.14, 0.22)),
                  swing(-58, 4, (-0.54, 1.44, 0.06), (-0.76, 0.34, -0.56), (-0.4, 0.2, -0.9), off=(0.22, 1.20, 0.34)),
                  swing(-30, 7, (-0.44, 1.26, 0.22), (-0.60, 0.76, 0.05), (-0.5, 0.2, 0.8), off=(0.28, 1.16, 0.26))],
        # Low from the right to the left with the point hanging down, as at the end of a fall.
        "cut_c": [swing(-50, 4, (-0.48, 1.52, 0.04), (-0.62, -0.50, -0.30), (0.5, 0.0, 0.85), off=(0.24, 1.20, 0.34), pole=(-1, 0.3, -0.2)),
                  swing(6, 24, (-0.06, 1.16, 0.55), (0.10, -0.55, 0.83), (0.95, -0.1, -0.1), off=(0.36, 1.08, 0.10), drop=-0.05, pole=(-1, 0.2, 0)),
                  swing(60, 26, (0.38, 0.98, 0.22), (0.84, -0.42, -0.30), (-0.2, 0.3, -0.9), off=(0.44, 1.04, -0.20), drop=-0.06),
                  swing(40, 18, (0.27, 1.00, 0.32), (0.92, -0.28, 0.20), (0.0, 0.3, 0.9), off=(0.41, 1.05, -0.10), drop=-0.03)],
        # From the left hip up past the right ear.
        "cut_d": [swing(52, 23, (0.28, 0.90, 0.26), (0.80, -0.55, -0.22), (0.3, 0.2, 0.9), off=(0.40, 1.02, -0.06), drop=-0.04),
                  swing(-2, 10, (-0.07, 1.26, 0.54), (0.16, 0.10, 0.98), (-0.75, 0.65, 0.0), off=(0.30, 1.12, 0.20)),
                  swing(-52, -9, (-0.48, 1.78, 0.06), (-0.54, 0.66, -0.52), (-0.5, 0.0, -0.85), off=(0.22, 1.16, 0.32), pole=(-1, -0.3, 0)),
                  swing(-26, 2, (-0.40, 1.42, 0.20), (-0.44, 0.88, -0.16), (0.1, 0.2, 0.97), off=(0.28, 1.14, 0.24))],
        # Over the head and down in front, the knees giving way a little.
        "cut_e": [swing(-24, -13, (-0.22, 1.88, -0.06), (-0.06, 0.20, -0.98), (0.05, 0.98, 0.2), off=(0.24, 1.36, 0.32), pole=(-1, 0.4, 0.4)),
                  swing(2, 14, (-0.10, 1.48, 0.54), (0.08, 0.40, 0.91), (0.1, -0.9, 0.4), off=(0.34, 1.14, 0.12), drop=-0.02, pole=(-1, 0, 0)),
                  swing(22, 40, (0.10, 0.80, 0.40), (0.34, -0.88, 0.30), (0.0, -0.4, -0.9), off=(0.42, 1.02, 0.00), drop=-0.09),
                  swing(14, 20, (0.02, 0.94, 0.42), (0.62, -0.20, 0.76), (0.1, -0.95, 0.0), off=(0.38, 1.04, -0.02), drop=-0.03)],
        # The wrist rolls, and it falls from over the left shoulder to the right hip.
        "cut_f": [swing(44, 0, (0.24, 1.58, 0.18), (0.62, 0.62, -0.48), (0.5, 0.0, 0.85), off=(0.38, 1.08, 0.02)),
                  swing(0, 14, (-0.07, 1.34, 0.54), (0.06, 0.20, 0.98), (-0.75, -0.65, 0.0), off=(0.30, 1.12, 0.20)),
                  swing(-54, 22, (-0.50, 0.96, 0.16), (-0.72, -0.60, -0.34), (-0.3, -0.5, -0.8), off=(0.24, 1.18, 0.32), drop=-0.04),
                  swing(-32, 14, (-0.42, 1.02, 0.26), (-0.60, -0.10, 0.78), (-0.6, -0.7, 0.1), off=(0.28, 1.14, 0.24), drop=-0.02)],
        # Straight ahead with the whole shoulder behind it.
        "thrust": [swing(-48, 4, (-0.36, 1.24, 0.08), (0.10, 0.10, 0.99), (0.9, -0.3, 0.0), off=(0.20, 1.24, 0.36), pole=(-1, 0, -0.6)),
                   swing(36, 20, (-0.04, 1.36, 0.76), (0.02, 0.06, 1.0), (0.95, -0.2, 0.0), off=(0.40, 1.08, -0.16), drop=-0.03, pole=(-1, -0.2, 0)),
                   swing(26, 16, (-0.05, 1.35, 0.68), (0.03, 0.05, 1.0), (0.95, -0.2, 0.0), off=(0.40, 1.08, -0.16), drop=-0.03, pole=(-1, -0.2, 0)),
                   swing(-4, 10, (-0.24, 1.18, 0.36), (0.10, 0.30, 0.95), (0.6, -0.7, 0.2), off=(0.34, 1.12, 0.10))],
    }
    # The edge is at the enemy after 0.05 seconds, as CROSS in src/cuts.rs says. The same beat
    # as in arm_right.py: coiled and across in five pictures, held for a blink, home in one snap.
    cuts = [tween([(0, ready), (0.022, a, "out"), (0.050, b, "in"), (0.080, c, "out"), (0.16, c),
                   (0.34, d), (0.50, ready), (0.60, ready)], 0.60, 120) for a, b, c, d in out.values()]
    guard = stand.copy()
    bend(guard, 9, -12, head=-4)
    guard.rotate("Head", (0, 1, 0), 10)
    wield(guard, (-0.20, 1.24, 0.38), (0.82, 0.56, 0.05), (0.0, 0.1, 1), (-1, -0.8, 0))
    left(guard, (0.20, 1.36, 0.34), (-0.5, 0.75, 0.3), (-0.6, -0.4, 0.6), 24, (0.9, -1, 0))
    return hold(low), *cuts, hold(guard)


def hold(p):
    """A clip of a single pose."""
    return Clip([p.q], [p.root], 30, True)


def powers(stand):
    """Left arm: palm out for Glitch, a thrust for a cast, and the launcher."""
    palm = lambda p, at, along=(0.05, 0.96, 0.25): (
        left(p, at, along, (-1, 0.05, 0.05), 5, (0.8, -1, -0.1), -14), splay(p, "L", 13))
    aim = stand.copy()
    bend(aim, 5, -20, head=-2)
    aim.rotate("Head", (0, 1, 0), 18)
    palm(aim, (0.17, 1.40, 0.44))
    back = stand.copy()
    bend(back, 2, 16)
    back.rotate("Head", (0, 1, 0), -14)
    palm(back, (0.30, 1.30, 0.22), (0.05, 0.98, 0.0))
    thrust = stand.copy()
    bend(thrust, 13, -32, head=-8)
    thrust.rotate("Head", (0, 1, 0), 28)
    palm(thrust, (0.08, 1.40, 0.56), (0, 0.90, 0.42))
    cast = tween([(0, aim), (0.06, back, "out"), (0.15, thrust, "in"), (0.30, thrust), (0.55, aim)],
                 0.55, 60)

    def launcher(at, up, yaw, pitch):
        p = stand.copy()
        bend(p, pitch, yaw, head=-3)
        p.rotate("Head", (0, 1, 0), -yaw * 0.9)
        # Palm up, the hand bent down and away from the muzzle under its heel.
        p.arm("L", at, (0.9, -0.75, 0))
        hand(p, "L", (-0.05, up, 1), (1, 0.15, 0))
        untwist(p, "L", 1.0)
        relax(p, (4, 8), (26, 34))
        return p

    level = launcher((0.13, 1.395, 0.50), -0.38, -26, 6)
    kick = launcher((0.17, 1.455, 0.43), -0.95, -18, -2)
    fire = tween([(0, level), (0.035, kick, "out"), (0.22, level), (0.60, level)], 0.60, 60)
    return hold(aim), cast, fire


def handling(stand, feet):
    """A sleeper hold, a body over the left shoulder, and a flinch."""
    choke = []
    for i in range(24):
        t = i / 24 * math.tau
        p = stand.copy()
        p.root = p.root + [0.0, -0.05, -0.03 + 0.012 * math.sin(t)]
        p.leg("L", (0.16, feet["L"][1], 0.10), (0.4, 0, 1))
        p.leg("R", (-0.17, feet["R"][1], -0.22), (-0.5, 0, 1))
        bend(p, -6 + 2 * math.sin(t), 6 * math.sin(t), head=8)
        right(p, (0.07, 1.37, 0.40), (0.9, 0.25, -0.35), (0.1, 1, 0.2), 58, (-1, -0.35, 0.6), 30)
        left(p, (0.10, 1.47, 0.30), (-0.8, 0.55, -0.2), (0.1, 0.4, -0.9), 30, (1, -0.4, 0.4))
        choke.append(p)
    carry = stand.copy()
    bend(carry, 12, 0, -7, head=-10)
    left(carry, (0.17, 1.34, 0.30), (-0.7, 0.2, -0.5), (0, 1, 0.1), 34, (1, -0.5, 0.5))
    flinch = stand.copy()
    bend(flinch, 20, 16, 10, head=16)
    left(flinch, (0.24, 1.22, 0.24), (-0.3, 0.6, 0.6), (-0.7, 0, 0.2), 40, (0.9, -1, 0))
    right(flinch, (-0.24, 1.10, 0.20), (0.4, 0.3, 0.8), (0.4, 1, 0), 40, (-0.9, -1, 0))
    return Clip([p.q for p in choke], [p.root for p in choke], 16, True), hold(carry), hold(flinch)


def standing(source, scale):
    """The skeleton, the idle clip, and its first frame: where every pose begins."""
    skeleton = shared_skeleton(source, "Adults/Male_Adult_18")
    skeleton.scale = scale
    folder = source / "Assets/Animations/all_animations_max_motextr_static"
    idle = sample(folder / "m_idle_neutral_01.max.fbx", 3)
    return skeleton, idle, Pose(skeleton, idle.q[0], idle.root[0])


def in_front(arms, stand):
    """The standing body as the arms in front of the camera need it. Its shoulders are
    forward: nobody notices, and the elbows stay out of the picture."""
    p = arms.stand(stand)
    p.rotate("L Clavicle", (0, 1, 0), -10)
    p.rotate("R Clavicle", (0, 1, 0), 10)
    return p


def library(source, scale):
    """Every clip by name, and the blade's place in the right hand.

    `scale` is this body's size relative to the shared rig.
    """
    folder = source / "Assets/Animations"

    def clip(kind, name, step=1):
        return sample(folder / f"all_animations_max_motextr_{kind}" / f"{name}.max.fbx", step)

    skeleton, idle, stand = standing(source, scale)
    frame = lambda c, i: Pose(skeleton, c.q[i % len(c.q)], c.root[i % len(c.root)])
    rest = np.mean([stand.at(f"{s} Toe0")[1] for s in "LR"])
    feet = {s: stand.at(f"{s} Foot") for s in "LR"}
    raw = {"walk": clip("xy", "m_walk_neutral"), "run": clip("xy", "m_run_neutral")}

    ready = [stance(frame, idle, i) for i in range(len(idle.q))]
    out = {"idle": Clip([p.q for p in ready], [p.root for p in ready], idle.fps, True)}
    out |= gaits(raw, frame, skeleton, rest)
    creep = plant(raw["walk"], skeleton, rest, STRIDES["prowl"] / scale)
    out["prowl"] = prowl(creep, frame)
    still = [lurk(stand, feet, math.sin(i / 40 * math.tau)) for i in range(40)]
    out["lurk"] = Clip([p.q for p in still], [p.root for p in still], 10, True)
    rise, drop = airborne(stand)
    out |= {"rise": hold(rise), "drop": hold(drop), "land": hold(landed(stand, feet)),
            "slide": slide(stand, feet), "climb": climb(stand, feet)}
    base = ready[0]
    (out["armed"], out["cut_a"], out["cut_b"], out["cut_c"], out["cut_d"], out["cut_e"], out["cut_f"], out["thrust"],
     out["guard"]) = attacks(base)
    out["aim"], out["cast"], out["fire"] = powers(base)
    out["choke"], out["carry"], out["flinch"] = handling(base, feet)
    out["dash"] = hold(dash(base))
    # Measured once. wield() makes it the same in every clip.
    p = stand.copy()
    at = (np.array([-0.2, 1.2, 0.3]), (0, 1, 0), (0, 0, 1))
    wield(p, *at)
    return out, blade_in_hand(p, *at)
