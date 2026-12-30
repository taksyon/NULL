"""The clip library: one animation for each thing a character can do.

Standing, walking, running, talking and sitting are Rocketbox motion capture.
The set has no combat, so aiming, striking, cowering and dying are authored
here. Those start from a mocap frame, move hands and feet to world positions
with IK, and interpolate between a few such key poses.

Positions are metres on the shared rig: +X is the character's left, +Y up and
+Z forward, with the feet near the origin. pack_actors.py calls library().
"""

import math

import numpy as np

from actor_rig import (
    HIP, INDEX, Clip, Pose, Skeleton, between, bones_world, load, sample, tween, unit)

# Centre of the left-hand foregrip relative to the pistol grip, in the weapon's
# frame (barrel along +Z). src/actor.rs models the carbine around the same point.
FORE = np.array([0.0, 0.035, 0.27])

# Avatar whose legs stand in for every woman when fitting the walk and run.
FEMALE = "Professions/Business_Female_01"


def hand(pose, s, along, thumb):
    """Orient hand s: knuckles point along one direction, thumb side to another.

    Bone axes in the source rig are arbitrary. Measuring those two directions in
    the bind pose lets us rotate the hand without knowing its axes.
    """
    base, pos = pose.s.rot, pose.s.pos
    h = INDEX[f"{s} Hand"]

    def frame(a, t):
        a, t = unit(a), np.asarray(t, float)
        t = unit(t - a * (a @ t))
        return np.stack([a, t, np.cross(a, t)], 1)

    mid, index = pos[INDEX[f"{s} Finger2"]], pos[INDEX[f"{s} Finger1"]]
    bind = frame(mid - pos[h], index - mid)
    pose.orient(f"{s} Hand", frame(along, thumb) @ bind.T @ base[h])


def frame_of(clip, i, skeleton):
    """The pose of one frame, to change it."""
    return Pose(skeleton, clip.q[i % len(clip.q)], clip.root[i % len(clip.root)])


def weapon_frame(forward, up=(0, 1, 0)):
    """Axes of a weapon whose barrel points forward, as matrix columns."""
    f, up = unit(forward), np.asarray(up, float)
    u = unit(up - f * (f @ up))
    return np.stack([np.cross(u, f), u, f], 1)


def hold(pose, grip, forward, elbows=((-0.55, -1, -0.35), (0.5, -1, -0.1))):
    """Put both hands on a carbine at `grip`, pointing `forward`.

    The right hand always has the same position relative to the weapon. The game
    can therefore attach the weapon model to that hand with one fixed offset, and
    the left hand still lands on the foregrip in every clip. `elbows` is where the
    right and the left elbow go.
    """
    w = weapon_frame(forward)
    grip = np.asarray(grip, float)
    # The joint is at the wrist, so step back from the grip to the palm centre.
    along, thumb = w @ unit([0.0, -0.28, 1]), w @ np.array([0.0, 1, 0.28])
    palm = w @ np.array([1.0, 0, 0])
    pose.arm("R", grip - along * 0.075 - palm * 0.028, elbows[0])
    hand(pose, "R", along, thumb)
    along, thumb = w @ unit([-0.62, 0.35, 0.72]), w @ unit([0.7, 0.2, 0.62])
    palm = w @ unit([0, 1, -0.2])
    at = grip + w @ FORE
    pose.arm("L", at - along * 0.075 - palm * 0.035, elbows[1])
    hand(pose, "L", along, thumb)
    pose.fist("L", 42, 18)
    pose.fist("R", 62, 28)


def bend(pose, pitch, yaw=0.0, roll=0.0, head=None):
    """Curve the upper back in degrees, leaving the pelvis and legs alone.

    Positive pitch leans forward. The turn is shared by two spine bones so the
    torso curves instead of hinging. `head` adds a separate nod.
    """
    for name, k in [("Spine1", 0.55), ("Spine2", 0.45)]:
        pose.rotate(name, (1, 0, 0), pitch * k)
        pose.rotate(name, (0, 1, 0), yaw * k)
        pose.rotate(name, (0, 0, 1), roll * k)
    if head is not None:
        pose.rotate("Head", (1, 0, 0), head)


def shared_skeleton(source, name):
    """Limb lengths used while authoring, scaled to the animation rig's height."""
    kind, body = name.split("/")
    folder = source / "Assets/Avatars" / kind / body / "Export"
    rot, pos = bones_world(load(folder / f"{body}.fbx"), False)
    return Skeleton(rot, pos * HIP / pos[0][1])


def library(source):
    """Build every clip, and the weapon's placement in the hand.

    Names ending _m and _f have a male and female version.
    """
    folder = source / "Assets/Animations"

    def clip(kind, name, step=1):
        return sample(folder / f"all_animations_max_motextr_{kind}" / f"{name}.max.fbx", step)

    # Slow idles are sampled at 10 or 15 Hz. Playback interpolates between frames.
    clips = {
        "idle_m": clip("static", "m_idle_neutral_01", 3),
        "idle_f": clip("static", "f_idle_neutral_02", 3),
        "walk_m": clip("xy", "m_walk_neutral"),
        "walk_f": clip("xy", "f_walk_neutral"),
        "run_m": clip("xy", "m_run_neutral"),
        "run_f": clip("xy", "f_run_neutral"),
        "talk_m": clip("static", "m_gestic_talk_relaxed_02", 2),
        "talk_f": clip("static", "f_gestic_talk_neutral_01", 2),
        "sit_m": clip("static", "m_sit_chair_breathe_01", 3),
        "sit_f": clip("static", "f_sit_chair_breathe_01", 3),
        "look": clip("static", "m_idle_look_around_03", 2),
        "repair": clip("static", "m_work_mid", 2),
    }
    crouch = clip("static", "m_crouch_idle", 3)
    skeleton = shared_skeleton(source, "Professions/Police_Male_02")
    # Women have different leg proportions, which matters where feet must land.
    female = shared_skeleton(source, FEMALE)

    def frame(c, i):
        return frame_of(c, i, skeleton)

    stand = frame(clips["idle_m"], 0)
    feet = {s: stand.at(f"{s} Foot") for s in "LR"}

    # Keep the strides in step with Act::stride in src/motion.rs, which is for an
    # average avatar. The men are 3% shorter in the leg than the animation rig.
    for name, body, stride in [
        ("walk_m", skeleton, 1.50), ("walk_f", female, 1.46),
        ("run_m", skeleton, 2.37), ("run_f", female, 2.31),
    ]:
        idle = clips["idle_" + name[-1]]
        still = Pose(body, idle.q[0], idle.root[0])
        rest = np.mean([still.at(f"{s} Toe0")[1] for s in "LR"])
        clips[name] = plant(clips[name], body, rest, stride)
    clips["carry"] = carry(stand)
    clips["aim"] = Clip(*zip(*[
        (p.q, p.root) for p in (
            aiming(stand, feet, 0.7 * math.sin(i / 40 * math.tau)) for i in range(40))]), 15, True)
    clips["strike"] = strike(stand, feet)
    clips["stagger"] = stagger(stand, feet)
    clips["sneak"] = sneak(clips["walk_m"], frame)
    clips["work"] = typing(clips["idle_m"], frame)
    clips["cower"] = cower(frame(crouch, 0))
    clips["fall"] = collapse(stand, feet)
    clips["drop"] = topple(stand, feet)
    clips["held"] = held(stand, feet)
    clips["slung"] = slung(stand)
    clips["slash"] = slash(stand, feet)
    clips["stumble"] = stumble(stand, feet)
    return clips, grip(skeleton, clips["carry"])


# Low ready: weapon across the body, muzzle down and to the left.
CARRY_GRIP, CARRY_FORWARD = np.array([-0.13, 1.10, 0.24]), (0.62, -0.42, 0.62)


def plant(clip, skeleton, rest, stride):
    """Lock the feet to the ground through a walk or run cycle.

    Mocap steps are never perfectly even, and closing the loop bends the last
    few frames towards the first. Either one drags a foot that should be still.
    So for each foot we find the frames where the ball of the foot is down, pick
    one spot on the ground for all of them, and use IK to hold it there. While
    the foot is in the air the correction fades from one footfall to the next.

    rest     height of the ball joint when standing, in metres
    stride   metres per loop the result should cover. Everybody shares one value
             per pace, because the simulation does not know who is walking
    """
    n = len(clip.q)
    root = clip.root.copy()
    poses = [Pose(skeleton, clip.q[i], root[i]) for i in range(n)]
    joints = np.array([p.world()[1] for p in poses])
    down, move = {}, {}
    for s in "LR":
        ball = joints[:, INDEX[f"{s} Toe0"]]
        low = ball[:, 1] < ball[:, 1].min() + 0.022
        # Contact is one unbroken run of frames, which may wrap past the end.
        start = [i for i in range(n) if low[i] and not low[i - 1]]
        assert len(start) == 1, f"foot {s} lands {len(start)} times"
        down[s] = [(start[0] + k) % n for k in range(int(low.sum()))]
    # Sink or raise the whole body first, so IK only has to fix what differs
    # between frames and the knees keep their natural bend.
    root[:, 1] += rest - np.mean([
        joints[i, INDEX[f"{s} Toe0"], 1] for s in "LR" for i in down[s]])
    raised = root[0, 1] - clip.root[0, 1]
    for s in "LR":
        ball = joints[:, INDEX[f"{s} Toe0"]] + [0, raised, 0]
        first, count = down[s][0], len(down[s])
        # Unroll the loop from this foot's landing, so time never wraps below.
        order = [(first + k) % n for k in range(n)]
        # The ground slides back under a body that stays in place.
        ground = np.arange(n)[:, None] * [0, 0, stride / n]
        # Scaling about the body fits the step to the requested stride.
        path = ball[order] * [1, 1, stride / clip.stride] + ground
        spot = path[:count].mean(0)
        spot[1] = rest
        fix = np.zeros((n, 3))
        fix[:count] = spot - path[:count]
        for k in range(count, n):
            t = (k - count + 1) / (n - count + 1)
            t = t * t * (3 - 2 * t)
            fix[k] = fix[count - 1] * (1 - t) + fix[0] * t
        fix += path - ground - ball[order]
        move[s] = dict(zip(order, fix))
    q = []
    for i, p in enumerate(poses):
        p.root = root[i]
        rot, pos = p.world()
        for s in "LR":
            hip, knee, foot = (pos[INDEX[f"{s} {b}"]] for b in ("Thigh", "Calf", "Foot"))
            # Keep the knee pointing where the actor had it.
            p.leg(s, foot + move[s][i], knee - (hip + foot) / 2 + [0, 0, 0.02])
            p.orient(f"{s} Foot", rot[INDEX[f"{s} Foot"]])
        q.append(p.q)
    return Clip(q, root, clip.fps, True, stride)


def carry(stand):
    """Low ready, a single frame.

    The game copies only the arms from it, over the walking and idle clips of
    armed characters.
    """
    p = stand.copy()
    hold(p, CARRY_GRIP, CARRY_FORWARD)
    return Clip([p.q], [p.root], 30, True)


def grip(skeleton, clip):
    """The weapon's axes and origin in the right hand's own frame.

    The game multiplies the hand by this to find the weapon. It is measured in
    the carry pose, but hold() makes it the same in every armed clip.
    """
    rot, pos = Pose(skeleton, clip.q[0], clip.root[0]).world()
    h = INDEX["R Hand"]
    return rot[h].T @ weapon_frame(CARRY_FORWARD), rot[h].T @ (CARRY_GRIP - pos[h])


def aiming(stand, feet, sway):
    """Stock in the right shoulder, left foot forward. `sway` is breathing."""
    p = stand.copy()
    p.root = np.array([0.0, HIP - 0.055, -0.02])
    p.rotate("Pelvis", (0, 1, 0), -24)
    p.leg("L", (0.13, feet["L"][1], 0.17), (0.2, 0, 1))
    p.leg("R", (-0.16, feet["R"][1] + 0.006, -0.17), (-0.5, 0, 1))
    p.rotate("R Foot", (0, 1, 0), -22)
    bend(p, 9 + sway, 9)
    # Turn the head back to the target and tilt it onto the stock.
    p.rotate("Head", (0, 1, 0), 13)
    p.rotate("Head", (0, 0, 1), -9)
    p.rotate("Head", (1, 0, 0), 2 - sway)
    p.rotate("R Clavicle", (0, 1, 0), -8)
    hold(p, (-0.105, 1.395 + sway * 0.004, 0.31), (0.0, sway * 0.004, 1))
    return p


def footwork(pose, feet, left, right, lift=(0.0, 0.0)):
    """Both feet on the floor at (x, z), with a heel up if it is `lift`ed."""
    pose.leg("L", (left[0], feet["L"][1] + lift[0], left[1]), (0.25, 0, 1))
    pose.leg("R", (right[0], feet["R"][1] + lift[1], right[1]), (-0.5, 0, 1))
    for side, up in zip("LR", lift):
        if up:
            # Rolled onto the ball of the foot. It lies 13 cm in front of the ankle, and
            # without this the whole sole would hover.
            roll = np.degrees(np.arcsin(up / 0.13))
            pose.rotate(f"{side} Foot", (1, 0, 0), roll)
            pose.rotate(f"{side} Toe0", (1, 0, 0), -roll)


def strike(stand, feet):
    """The butt of the weapon in the face: a hook that begins in the back foot.

    Contact is at 0.30 s. How long the wind-up takes is up to src/drill.rs, which plays
    everything before the contact slower or faster. Afterwards the weight has to go
    somewhere, so the body turns on and is caught by the front leg.
    """
    ready = aiming(stand, feet, 0)
    # The weight goes back first, the weapon leaves the shoulder.
    load = ready.copy()
    load.root = np.array([-0.03, HIP - 0.09, -0.06])
    footwork(load, feet, (0.13, 0.17), (-0.17, -0.18))
    bend(load, 3, -20)
    load.rotate("Head", (0, 1, 0), 17)
    hold(load, (-0.24, 1.26, 0.17), (0.12, 0.42, 0.90))
    wind = ready.copy()
    wind.root = np.array([-0.05, HIP - 0.125, -0.09])
    wind.rotate("Pelvis", (0, 1, 0), -14)
    footwork(wind, feet, (0.13, 0.17), (-0.17, -0.18))
    bend(wind, 2, -36, 5)
    wind.rotate("Head", (0, 1, 0), 44)
    hold(wind, (-0.31, 1.17, 0.02), (0.22, 0.72, 0.66), ((-0.8, -0.3, -0.9), (0.6, -1, 0.1)))
    # The butt arrives where the face of the other one is, the hips are there before it.
    hit = ready.copy()
    hit.root = np.array([0.04, HIP - 0.115, 0.17])
    hit.rotate("Pelvis", (0, 1, 0), 38)
    footwork(hit, feet, (0.12, 0.36), (-0.15, -0.14), (0, 0.045))
    bend(hit, 10, 34, -5)
    hit.rotate("Head", (0, 1, 0), -44)
    hold(hit, (-0.04, 1.42, 0.55), (0.66, 0.30, -0.62), ((-1, 0.35, 0.1), (1, -0.5, 0.3)))
    past = hit.copy()
    past.root = np.array([0.07, HIP - 0.135, 0.20])
    past.rotate("Pelvis", (0, 1, 0), 10)
    footwork(past, feet, (0.12, 0.36), (-0.13, -0.10), (0, 0.06))
    bend(past, 7, 16, -4)
    past.rotate("Head", (0, 1, 0), -18)
    hold(past, (0.17, 1.33, 0.47), (0.52, 0.22, -0.82), ((-0.9, 0.2, 0.5), (1, -0.6, -0.2)))
    # Caught, still low, the weapon on its way back.
    caught = ready.copy()
    caught.root = np.array([0.04, HIP - 0.12, 0.12])
    footwork(caught, feet, (0.13, 0.32), (-0.16, -0.14), (0, 0.02))
    bend(caught, 12, 14)
    caught.rotate("Head", (0, 1, 0), -8)
    hold(caught, (0.0, 1.20, 0.36), (0.74, -0.05, 0.62))
    return tween([(0, ready), (0.10, load), (0.21, wind, "out"), (0.30, hit, "in"), (0.37, past, "out"),
                  (0.43, past), (0.72, caught), (1.15, ready)], 1.15, 60)


def slash(stand, feet):
    """The same for whoever has a blade or claws instead: one long cut from the right
    shoulder down to the left hip, the other hand in front of the body."""
    def body(root, turn, pitch, yaw, roll=0.0):
        p = stand.copy()
        p.root = np.array(root)
        p.rotate("Pelvis", (0, 1, 0), turn)
        bend(p, pitch, yaw, roll)
        p.rotate("Head", (0, 1, 0), -(turn + yaw) * 0.85)
        p.rotate("Head", (1, 0, 0), -pitch * 0.5)
        return p

    def right(p, at, along, thumb, elbow):
        p.arm("R", at, elbow)
        hand(p, "R", unit(along), unit(thumb))
        p.fist("R", 52, 24)

    def left(p, at, along, elbow=(0.8, -0.8, -0.3)):
        p.arm("L", at, elbow)
        hand(p, "L", unit(along), unit([-0.3, 0.9, 0.2]))
        p.fist("L", 22, 10)

    ready = body([0.0, HIP - 0.07, 0.0], -16, 14, -4)
    footwork(ready, feet, (0.13, 0.17), (-0.16, -0.17))
    right(ready, (-0.27, 1.10, 0.27), (0.25, 0.10, 0.95), (0.35, 0.90, -0.1), (-0.8, -0.7, -0.4))
    left(ready, (0.17, 1.22, 0.33), (-0.35, 0.55, 0.75))
    wind = body([-0.04, HIP - 0.13, -0.08], -30, 4, -34, 8)
    footwork(wind, feet, (0.13, 0.19), (-0.17, -0.19))
    right(wind, (-0.42, 1.60, -0.08), (-0.10, 0.80, -0.35), (0.45, 0.35, -0.80), (-1, 0.1, -0.5))
    left(wind, (0.12, 1.32, 0.42), (-0.2, 0.35, 0.9))
    hit = body([0.03, HIP - 0.13, 0.19], 24, 18, 26, -8)
    footwork(hit, feet, (0.12, 0.40), (-0.15, -0.12), (0, 0.05))
    right(hit, (0.02, 1.26, 0.64), (0.62, -0.30, 0.70), (-0.40, 0.60, 0.66), (-0.9, 0.3, 0.1))
    left(hit, (0.31, 1.10, 0.10), (0.1, -0.2, 0.95), (0.7, -0.6, -1))
    past = body([0.06, HIP - 0.17, 0.22], 34, 24, 38, -10)
    footwork(past, feet, (0.12, 0.40), (-0.13, -0.08), (0, 0.07))
    right(past, (0.40, 0.88, 0.40), (0.80, -0.55, -0.10), (0.20, 0.10, 0.97), (-0.6, 0.2, 0.9))
    left(past, (0.36, 1.08, -0.06), (0.2, -0.4, 0.85), (0.7, -0.4, -1))
    caught = body([0.03, HIP - 0.12, 0.12], 4, 18, 8)
    footwork(caught, feet, (0.13, 0.32), (-0.16, -0.14), (0, 0.02))
    right(caught, (0.06, 0.98, 0.44), (0.75, -0.10, 0.60), (0.0, 0.80, 0.4), (-0.8, -0.5, 0.2))
    left(caught, (0.24, 1.16, 0.26), (-0.2, 0.3, 0.9))
    return tween([(0, ready), (0.20, wind, "out"), (0.30, hit, "in"), (0.36, past, "out"),
                  (0.43, past), (0.74, caught), (1.15, ready)], 1.15, 60)


def stagger(stand, feet):
    """Thrown back: the head whips, one foot has to catch the body, the arms fly up, and
    then the knees take the weight. Not quite straight again at the end."""
    jolt = stand.copy()
    jolt.root = np.array([0.02, HIP - 0.035, -0.07])
    footwork(jolt, feet, (0.12, 0.03), (-0.14, -0.13), (0, 0.07))
    bend(jolt, -17, 15, 5, head=20)
    jolt.arm("L", (0.40, 1.16, 0.30), (0.8, -0.6, -0.3))
    jolt.arm("R", (-0.42, 1.10, 0.24), (-0.8, -0.6, -0.3))
    reel = stand.copy()
    reel.root = np.array([0.03, HIP - 0.09, -0.19])
    footwork(reel, feet, (0.12, 0.03), (-0.17, -0.39))
    bend(reel, -23, 22, 9, head=-15)
    reel.arm("L", (0.52, 1.30, 0.10), (0.6, -0.9, -0.5))
    reel.arm("R", (-0.47, 1.15, 0.02), (-0.6, -0.8, -0.6))
    sag = stand.copy()
    sag.root = np.array([0.01, HIP - 0.17, -0.20])
    footwork(sag, feet, (0.12, 0.01), (-0.17, -0.39))
    bend(sag, 24, 4, 3, head=14)
    sag.arm("L", (0.34, 0.97, 0.20), (0.7, -0.8, -0.5))
    sag.arm("R", (-0.33, 0.93, 0.18), (-0.7, -0.8, -0.5))
    up = stand.copy()
    up.root = np.array([0.01, HIP - 0.05, -0.05])
    footwork(up, feet, (0.12, 0.02), (-0.14, -0.10))
    bend(up, 10, 3, 1, head=4)
    up.arm("L", (0.29, 0.93, 0.13), (0.7, -0.8, -0.5))
    up.arm("R", (-0.29, 0.92, 0.13), (-0.7, -0.8, -0.5))
    for p in (jolt, reel, sag, up):
        p.fist("L", 26, 12)
        p.fist("R", 58, 26)
    return tween([(0, stand), (0.07, jolt, "out"), (0.20, reel, "out"), (0.46, sag), (0.62, sag),
                  (1.05, up)], 1.05, 60)


def stumble(stand, feet):
    """Hit from behind: the back arches first, then a long step saves the balance."""
    arch = stand.copy()
    arch.root = np.array([0.0, HIP - 0.03, 0.09])
    footwork(arch, feet, (0.12, 0.10), (-0.12, 0.0), (0.06, 0.03))
    bend(arch, -20, -8, 0, head=-20)
    arch.arm("L", (0.46, 1.10, -0.06), (0.6, -0.5, -0.9))
    arch.arm("R", (-0.45, 1.06, -0.04), (-0.6, -0.5, -0.9))
    pitch = stand.copy()
    pitch.root = np.array([0.0, HIP - 0.13, 0.24])
    footwork(pitch, feet, (0.13, 0.44), (-0.13, -0.06), (0, 0.08))
    bend(pitch, 32, 8, 2, head=-14)
    pitch.arm("L", (0.34, 1.04, 0.70), (0.8, -0.4, -0.3))
    pitch.arm("R", (-0.36, 0.98, 0.58), (-0.8, -0.4, -0.3))
    sag = stand.copy()
    sag.root = np.array([0.0, HIP - 0.17, 0.21])
    footwork(sag, feet, (0.13, 0.44), (-0.14, 0.02), (0, 0.04))
    bend(sag, 27, 2, 0, head=6)
    sag.arm("L", (0.32, 0.94, 0.42), (0.7, -0.8, -0.5))
    sag.arm("R", (-0.32, 0.93, 0.38), (-0.7, -0.8, -0.5))
    up = stand.copy()
    up.root = np.array([0.0, HIP - 0.05, 0.06])
    footwork(up, feet, (0.12, 0.15), (-0.12, 0.0))
    bend(up, 10, 0, 0, head=2)
    up.arm("L", (0.29, 0.93, 0.20), (0.7, -0.8, -0.5))
    up.arm("R", (-0.29, 0.92, 0.18), (-0.7, -0.8, -0.5))
    for p in (arch, pitch, sag, up):
        p.fist("L", 26, 12)
        p.fist("R", 58, 26)
    return tween([(0, stand), (0.08, arch, "out"), (0.26, pitch), (0.44, sag, "out"), (0.60, sag),
                  (1.05, up)], 1.05, 60)


def sneak(walk, frame):
    """The mocap walk with sunken hips and a rounded back.

    IK returns the feet to their original path, so the crouched walk keeps the
    timing and stride of the real one.
    """
    q, root = [], []
    for i in range(len(walk.q)):
        p = frame(walk, i)
        rot, pos = p.world()
        p.root = p.root + [0, -0.235, -0.02]
        for s, x in (("L", 1), ("R", -1)):
            k = INDEX[f"{s} Foot"]
            p.leg(s, pos[k] + [x * 0.035, 0, 0], (x * 0.25, 0, 1))
            p.orient(f"{s} Foot", rot[k])
        bend(p, 30, head=-24)
        for s, x in (("L", 1), ("R", -1)):
            # Hands forward for balance, with a third of the normal arm swing.
            swing = p.at(f"{s} Hand")[2]
            p.arm(s, (x * 0.25, 0.98, 0.26 + 0.35 * (swing - 0.08)), (x * 0.8, -1, -0.6))
        q.append(p.q)
        root.append(p.root)
    return Clip(q, root, 30, True, walk.stride)


def typing(idle, frame):
    """Working at a console about 1.05 m high, with the screen above it."""
    q, root = [], []
    for i in range(60):
        t = i / 60 * math.tau
        p = frame(idle, i)
        bend(p, 7, 3 * math.sin(t), head=13)
        p.rotate("Head", (0, 1, 0), 9 * math.sin(t))
        for s, x in (("L", 1), ("R", -1)):
            # Whole numbers of taps per loop keep it seamless. The hands use
            # different counts so they do not move in step.
            tap = 0.012 * max(0, math.sin(t * (6 if x > 0 else 7) + x))
            slide = 0.05 * math.sin(t * 2 + x)
            p.arm(s, (x * 0.13 + slide, 1.075 + tap, 0.33 + 0.02 * math.cos(t * 3 + x)),
                  (x * 0.7, -1, -0.4))
            hand(p, s, (-x * 0.18, -0.14, 1), (-x, 0.15, 0))
            p.fist(s, 16 + 200 * tap, 8)
        q.append(p.q)
        root.append(p.root)
    return Clip(q, root, 10, True)


def cower(crouch):
    """Kneeling with the hands over the head, trembling."""
    s0 = crouch.s
    q, root = [], []
    for i in range(48):
        t = i / 48 * math.tau
        shiver = 0.004 * math.sin(t * 17) + 0.003 * math.sin(t * 23)
        p = crouch.copy()
        bend(p, 24 + 1.5 * math.sin(t), head=22)
        # Place the hands in the head's frame so they stay on it as it moves.
        head = p.at("Head")
        turn_ = p.world()[0][INDEX["Head"]] @ s0.rot[INDEX["Head"]].T
        for s, x in (("L", 1), ("R", -1)):
            p.arm(s, head + turn_ @ np.array([x * 0.115, 0.135 + shiver, 0.02 - x * 0.02]),
                  turn_ @ np.array([x * 0.9, -0.5, 1.0]))
            hand(p, s, turn_ @ np.array([-x * 0.55, 0.45, -0.75]),
                 turn_ @ np.array([-x * 0.2, -0.8, -0.5]))
            p.fist(s, 24, 10)
        q.append(p.q)
        root.append(p.root + [shiver, 0, 0])
    return Clip(q, root, 16, True)


def lying(stand, back):
    """Flat on the floor with loose limbs, face down or on the back.

    The body is centred on the origin, so it stays inside the actor's collider
    better than if it fell away from the feet.
    """
    p = Pose(stand.s, stand.q, [0, 0.13, -0.05 if back else 0.12])
    p.rotate("Pelvis", (1, 0, 0), -88 if back else 86)
    z = 1 if back else -1  # Which way the feet point.
    p.leg("L", p.root + [0.20, -0.03, z * 0.79], (0.4, 1 if back else -0.3, 0))
    p.leg("R", p.root + [-0.13, -0.02, z * 0.70], (-1, 0.7 if back else -0.2, 0))
    for s, x in (("L", 1), ("R", -1)):
        toe = p.at(f"{s} Toe0") - p.at(f"{s} Foot")
        aim = (x * 0.55, 0.9, 0.35) if back else (x * 0.35, -0.28, -1)
        p.orient(f"{s} Foot", between(toe, aim) @ p.world()[0][INDEX[f"{s} Foot"]])
    bend(p, -3 if back else 2, 0, 4)
    p.rotate("Head", (0, 0, 1), 34)  # The spine lies along Z, so this turns the face aside.
    chest = p.at("Neck")
    if back:
        p.arm("L", chest + [0.46, -0.10, -0.02], (0.2, 0.2, 1))
        p.arm("R", chest + [-0.38, -0.09, 0.34], (-1, 0.2, 0))
        hand(p, "L", (1, -0.1, -0.2), (0.2, 0.1, -1))
        hand(p, "R", (-0.4, -0.1, 0.9), (-0.9, 0.2, -0.3))
    else:
        p.arm("L", chest + [0.36, -0.10, 0.28], (1, 0.1, -0.6))
        p.arm("R", chest + [-0.34, -0.09, -0.34], (-1, 0.15, 0.2))
        hand(p, "L", (0.1, -0.05, 1), (-1, 0, 0.1))
        hand(p, "R", (-0.2, -0.05, -1), (-0.7, -0.1, 0.4))
    p.fist("L", 26, 14)
    p.fist("R", 30, 14)
    return p


def collapse(stand, feet):
    """Death, forwards: a jolt, down to the knees, then onto the chest."""
    jolt = stand.copy()
    jolt.root = np.array([0.02, HIP - 0.06, -0.03])
    knees = stand.copy()
    knees.root = np.array([0.02, 0.50, 0.06])
    flat = lying(stand, False)
    dive = flat.copy()
    dive.root = np.array([0.01, 0.31, 0.12])
    dive.rotate("Pelvis", (1, 0, 0), -34)
    for s, x in (("L", 1), ("R", -1)):
        jolt.leg(s, feet[s])
        knees.leg(s, (x * 0.13, 0.12, -0.32 - x * 0.03), (x * 0.25, -0.1, 1))
        knees.rotate(f"{s} Foot", (1, 0, 0), 62)
        dive.leg(s, (x * 0.15, 0.10, -0.55), (x * 0.3, -1, 0.4))
    bend(jolt, -10, 8, head=-12)
    bend(knees, 30, -6, 5, head=30)
    knees.arm("L", (0.30, 0.62, 0.14), (0.6, 0, -1))
    knees.arm("R", (-0.30, 0.60, 0.10), (-0.6, 0, -1))
    dive.arm("L", (0.34, 0.34, 0.78), (1, 0, -0.6))
    dive.arm("R", (-0.32, 0.30, 0.55), (-1, 0, -0.4))
    slump = flat.copy()
    slump.rotate("Head", (0, 0, 1), 8)
    return tween([(0, stand), (0.16, jolt, "out"), (0.52, knees, "in"), (0.86, dive, "in"),
                  (1.04, flat, "in"), (1.3, slump)], 1.3)


def topple(stand, feet):
    """Death, backwards: thrown off balance, sitting down hard, then flat."""
    jolt = stand.copy()
    jolt.root = np.array([0.0, HIP - 0.08, -0.12])
    jolt.leg("L", feet["L"] + [0, 0, 0.02])
    jolt.leg("R", feet["R"] + [0, 0.02, -0.14])
    bend(jolt, -22, -10, head=16)
    jolt.arm("L", (0.42, 1.28, 0.34), (0.6, -1, -0.3))
    jolt.arm("R", (-0.44, 1.20, 0.28), (-0.6, -1, -0.3))
    flat = lying(stand, True)
    sit = flat.copy()
    sit.root = np.array([0.0, 0.36, -0.20])
    sit.rotate("Pelvis", (1, 0, 0), 38)
    for s, x in (("L", 1), ("R", -1)):
        sit.leg(s, (x * 0.15, 0.13, 0.36), (x * 0.3, 1, 0.4))
    sit.arm("L", (0.50, 0.62, -0.30), (0.7, 0, -1))
    sit.arm("R", (-0.52, 0.55, -0.24), (-0.7, 0, -1))
    slump = flat.copy()
    slump.rotate("Head", (0, 0, 1), 6)
    return tween([(0, stand), (0.18, jolt, "out"), (0.62, sit, "in"), (0.88, flat, "in"),
                  (1.15, slump)], 1.15)


def held(stand, feet):
    """In a sleeper hold from behind: bent back, both hands at the arm on the throat."""
    q, root = [], []
    for i in range(24):
        t = i / 24 * math.tau
        p = stand.copy()
        p.root = np.array([0.012 * math.sin(t), HIP - 0.10, 0.05])
        p.leg("L", (0.13, feet["L"][1] + 0.03 * max(0, math.sin(t)), 0.20), (0.3, 0, 1))
        p.leg("R", (-0.14, feet["R"][1] + 0.03 * max(0, -math.sin(t)), 0.12), (-0.3, 0, 1))
        bend(p, -14, 7 * math.sin(t), 3 * math.cos(t), head=-10)
        throat = p.at("Neck") + [0, 0.0, 0.11]
        for s, x in (("L", 1), ("R", -1)):
            p.arm(s, throat + [x * 0.07, 0.015 * math.sin(2 * t + x), 0.04], (x * 0.9, -1, 0.2))
            hand(p, s, (-x * 0.75, 0.55, -0.35), (-x * 0.2, 0.3, 0.9))
            p.fist(s, 46, 20)
        q.append(p.q)
        root.append(p.root)
    return Clip(q, root, 18, True)


def slung(stand):
    """Limp over somebody's left shoulder. The origin is at the carrier's feet, who
    faces +Z, so the hips lie on the shoulder and the head hangs down behind."""
    p = Pose(stand.s, stand.q, [0.19, 1.56, 0.02])
    p.rotate("Pelvis", (1, 0, 0), 118)
    p.rotate("Pelvis", (0, 1, 0), 180)
    bend(p, 34, 0, 4, head=22)
    for s, x in (("L", -1), ("R", 1)):  # Facing backwards swaps left and right.
        p.leg(s, (0.19 + x * 0.09, 0.93, 0.36), (0, 0.2, 1))
        p.arm(s, (0.19 + x * 0.15, 0.78, -0.42), (x, 0, -0.5))
        p.fist(s, 24, 10)
    return Clip([p.q], [p.root], 30, True)
