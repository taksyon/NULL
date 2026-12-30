"""What people do while they do nothing: the clips of habits.nac.

Nobody stands still. People shift their weight, look around, cough, brush dust off a sleeve,
read messages, rub their hands over a fire. All of it is Rocketbox motion capture, except
for what armed guards do: their hands belong on a carbine, so those clips take the body from
a recording and get their arms here.

The recordings have one thing in common that src/habit.rs lives on. Everything done standing
begins and ends in the same posture, and everything done on a chair does as well. So any clip
can follow any other without a jump, and everybody gets an order of their own.

    blender -b -P tools/pack_actors.py -- SOURCE habits
"""

import math

import numpy as np

from actor_poses import FEMALE, bend, frame_of, hand, hold, plant, shared_skeleton
from actor_poses import CARRY_FORWARD, CARRY_GRIP
from actor_rig import INDEX, Clip, Pose, nlerp, sample, unit

# Name in the file: file of the collection, and which frames of its 30 per second are kept.
# The names say who it is for and what it is, and src/habit.rs lists the same ones.
STANDING = {
    # Long and calm. Some of these take a step to stand on the other leg.
    "m_calm1": ("m_idle_neutral_02", 3), "m_calm2": ("m_idle_neutral_03", 3),
    "m_calm3": ("m_idle_neutral_04", 3), "m_calm4": ("m_idle_neutral_09", 3),
    "m_calm5": ("m_idle_neutral_05", 3), "m_calm6": ("m_idle_neutral_07", 3),
    "m_shift1": ("m_idle_neutral_06", 3), "m_shift2": ("m_idle_neutral_08", 3),
    "m_wait1": ("m_idle_waiting_01", 3), "m_wait2": ("m_idle_waiting_02", 3),
    "m_nerve1": ("m_idle_nervous_01", 3), "m_nerve2": ("m_idle_nervous_02", 3),
    "m_nerve3": ("m_idle_nervous_03", 3),
    "f_calm1": ("f_idle_neutral_01", 3), "f_calm2": ("f_idle_neutral_03", 3),
    "f_calm3": ("f_idle_neutral_04", 3), "f_calm4": ("f_idle_neutral_05", 3),
    "f_shift1": ("f_idle_neutral_07", 3), "f_wait1": ("f_idle_waiting_01", 3),
    "f_nerve1": ("f_idle_nervous_01", 3),
    # Short: one thing, and back.
    "m_cough1": ("m_idle_cough_01", 2), "m_cough2": ("m_idle_cough_02", 2),
    "m_dust": ("m_idle_dust_01", 2), "m_look1": ("m_idle_look_around_01", 2),
    "m_look2": ("m_idle_look_around_02", 2), "m_look3": ("m_idle_look_around_03", 2),
    "m_roll": ("m_idle_roll_head_01", 2), "m_scratch": ("m_idle_scratch_head_01", 2),
    "m_shake": ("m_idle_shake_arms_01", 2), "m_leg": ("m_idle_shake_leg_01", 2),
    "m_stretch": ("m_idle_stretch_arms_01", 2), "m_face1": ("m_idle_touch_face_01", 2),
    "m_face2": ("m_idle_touch_face_02", 2), "m_hair": ("m_idle_touch_hair_01", 2),
    "m_yawn": ("m_idle_yawn_01", 2),
    "f_cough": ("f_idle_cough_01", 2), "f_dust": ("f_idle_dust_01", 2),
    "f_nail": ("f_idle_finger nail_01", 2), "f_look1": ("f_idle_look_around_01", 2),
    "f_look2": ("f_idle_look_around_02", 2), "f_roll": ("f_idle_roll_head_01", 2),
    "f_scratch": ("f_idle_scratch_head_01", 2), "f_shake": ("f_idle_shake_arms_01", 2),
    "f_leg": ("f_idle_shake_leg_01", 2), "f_stretch": ("f_idle_stretch_arms_01", 2),
    "f_face": ("f_idle_touch_face_01", 2), "f_hair": ("f_idle_touch_hair_01", 2),
    "f_yawn": ("f_idle_yawn_01", 2),
    # With a telephone in the right hand.
    "m_text": ("m_cell_phone_textmessage", 3), "f_text": ("f_cell_phone_textmessage", 3),
    "m_call": ("m_cell_phone_listen_01", 3),
    # In company.
    "m_talk1": ("m_gestic_talk_excited_01", 2), "m_talk2": ("m_gestic_talk_neutral_01", 2),
    "m_talk3": ("m_gestic_talk_neutral_02", 2), "m_hear1": ("m_gestic_listen_neutral_01", 3),
    "m_hear2": ("m_gestic_listen_accept_01", 2),
    "f_talk1": ("f_gestic_talk_neutral_02", 2), "f_talk2": ("f_gestic_talk_relaxed_01", 2),
    "f_talk3": ("f_gestic_talk_excited_01", 2), "f_hear1": ("f_gestic_listen_neutral_01", 3),
    "f_hear2": ("f_gestic_listen_accept_03", 2),
}
SEATED = {
    "m_sit1": ("m_sit_chair_idle_neutral_01", 3), "m_sit2": ("m_sit_chair_idle_neutral_02", 3),
    "m_sit3": ("m_sit_chair_idle_relaxed_01", 3), "m_sitlook": ("m_sit_chair_idle_look_around", 2),
    "m_sitscr": ("m_sit_chair_idle_scratch_head", 2), "m_sitface": ("m_sit_chair_idle_touch_face", 2),
    "m_sityawn": ("m_sit_chair_idle_yawn", 2),
    "f_sit1": ("f_sit_chair_idle_neutral_01", 3), "f_sit2": ("f_sit_chair_idle_relaxed_01", 3),
    "f_sitlook": ("f_sit_chair_idle_look_around", 2), "f_sitface": ("f_sit_chair_idle_touch_face", 2),
    "f_sithair": ("f_sit_chair_idle_touch_hair", 2),
}
# The rules move everybody by the same length of step, so all walks are fitted to it.
WALKS = {
    "m_walk1": "m_walk_neutral_02", "m_walk2": "m_walk_cool_01", "m_walk3": "m_walk_cool_02",
    "m_walk4": "m_walk_fast_01", "m_walk5": "m_walk_slow_02",
    "f_walk1": "f_walk_neutral_01", "f_walk2": "f_walk_neutral_02",
    "f_walk3": "f_walk_self-assured", "f_walk4": "f_walk_stroll_01",
}

ARMS = slice(INDEX["L Clavicle"], INDEX["L Thigh"])
LEFT = slice(INDEX["L Clavicle"], INDEX["R Clavicle"])


def ease(t):
    """0 to 1 without a jerk at either end."""
    t = min(1.0, max(0.0, t))
    return t * t * (3 - 2 * t)


def track(t, keys):
    """A number that moves from key to key: (seconds, value)."""
    for (a, x), (b, y) in zip(keys, keys[1:]):
        if t < b:
            return x + (y - x) * ease((t - a) / (b - a))
    return keys[-1][1]


def armed(base, stand, seconds, moves, keys, head, chest=((0, 0), (1, 0))):
    """A clip for somebody with a carbine in both hands.

    base    the recording that moves the body meanwhile
    moves   for each name the change it makes to the resting pose with the weapon
    keys    (seconds, name) of the arms, "" being the rest
    head    (seconds, degrees down), chest the same"""
    rest = stand.copy()
    hold(rest, CARRY_GRIP, CARRY_FORWARD)
    poses = {"": rest.q[ARMS]}
    for name, move in moves.items():
        p = rest.copy()
        move(p)
        poses[name] = p.q[ARMS]
    q, root = [], []
    for i in range(int(seconds * base.fps)):
        t = i / base.fps
        p = frame_of(base, i, stand.s)
        k = max(j for j, key in enumerate(keys) if key[0] <= t)
        a, b = keys[k], keys[min(k + 1, len(keys) - 1)]
        w = ease((t - a[0]) / (b[0] - a[0])) if b[0] > a[0] else 0.0
        # The first and the last third of a second belong to the clips before and after.
        p.q[ARMS] = nlerp(poses[a[1]], poses[b[1]], w)
        nod = track(t, head)
        for bone, share in (("Neck", 0.4), ("Head", 0.6)):
            p.rotate(bone, (1, 0, 0), nod * share)
        lean = track(t, chest)
        if lean:
            p.rotate("Spine1", (1, 0, 0), lean)
        q.append(p.q)
        root.append(p.root)
    # Back into the posture in which every clip begins.
    n = len(q)
    for k in range(5):
        w = ease((k + 1) / 5)
        i = n - 5 + k
        keep = np.array(q[i])
        q[i] = nlerp(q[i], np.array(base.q[0]), w)
        q[i][ARMS] = keep[ARMS]
        root[i] = root[i] * (1 - w) + base.root[0] * w
    return Clip(q, root, base.fps, True)


def on_guard(base, stand):
    """The clips of the guards. A hand leaves the weapon and comes back to it."""
    chest = stand.at("Neck")

    def radio(p):
        # The box on the left strap: thumb on the button, elbow out.
        at = np.array([0.135, 1.385, 0.165])
        along, thumb = unit([-0.35, 0.86, -0.25]), unit([-0.75, -0.1, 0.6])
        p.arm("L", at - along * 0.095 + [0.01, 0, 0.035], (0.9, -0.8, 0.1))
        hand(p, "L", along, thumb)
        p.fist("L", 46, 30)

    def wipe(x):
        def move(p):
            # The back of the glove goes across the glass.
            at = p.at("Head") + [x, 0.095, 0.185]
            along, thumb = unit([-0.96, 0.22, 0.05]), unit([0.2, 0.95, -0.1])
            p.arm("L", at - along * 0.085, (0.8, -0.6, 0.3))
            hand(p, "L", along, thumb)
            p.fist("L", 24, 12)
        return move

    def look(p):
        # The weapon comes up and over, to look into the chamber.
        hold(p, CARRY_GRIP + [0.05, 0.10, 0.07], (0.80, 0.16, 0.42))

    def tap(p):
        look(p)
        # A flat hand against the bottom of the magazine.
        w = p.at("R Hand")
        along = unit([-0.35, 0.55, 0.6])
        p.arm("L", w + [0.10, -0.10, 0.05], (0.6, -1, -0.2))
        hand(p, "L", along, unit([0.8, 0.1, 0.4]))
        p.fist("L", 18, 8)

    def loose(turn):
        def move(p):
            # Fingers that have been closed for hours.
            p.arm("L", chest + [0.30, -0.48 + 0.02 * turn, 0.17], (0.7, -1, -0.5))
            hand(p, "L", unit([0.25, -0.75, 0.6]), unit([-0.3 - 0.7 * turn, 0.1, 0.7]))
            p.fist("L", 8 + 16 * turn, 4)
        return move

    moves = {
        "radio": radio, "wipe1": wipe(0.055), "wipe2": wipe(-0.075), "look": look, "tap": tap,
        "loose1": loose(0), "loose2": loose(1),
    }
    pick = lambda *names: {n: moves[n] for n in names}  # noqa: E731
    return {
        "g_radio": armed(base, stand, 5.2, pick("radio"),
                         [(0, ""), (0.4, ""), (1.15, "radio"), (3.9, "radio"), (4.7, "")],
                         [(0, 0), (0.5, 0), (1.2, 13), (3.0, 9), (3.8, 13), (4.6, 0)]),
        "g_visor": armed(base, stand, 4.0, pick("wipe1", "wipe2"),
                         [(0, ""), (0.35, ""), (1.05, "wipe1"), (1.5, "wipe2"), (1.95, "wipe1"),
                          (2.4, "wipe2"), (3.25, "")],
                         [(0, 0), (0.4, 0), (1.0, 11), (2.4, 9), (3.2, 0)]),
        "g_check": armed(base, stand, 6.4, pick("look", "tap"),
                         [(0, ""), (0.4, ""), (1.2, "look"), (2.6, "look"), (3.05, "tap"),
                          (3.25, "look"), (3.5, "tap"), (3.8, "look"), (4.7, "look"), (5.6, "")],
                         [(0, 0), (0.5, 0), (1.2, 27), (4.6, 25), (5.4, 0)]),
        "g_loose": armed(base, stand, 5.0, pick("loose1", "loose2"),
                         [(0, ""), (0.4, ""), (1.1, "loose1"), (1.45, "loose2"), (1.8, "loose1"),
                          (2.15, "loose2"), (2.5, "loose1"), (3.0, "loose2"), (3.6, "loose1"), (4.4, "")],
                         [(0, 0), (0.6, 0), (1.2, 8), (2.4, 8), (3.4, 0)]),
    }


def warming(base, skeleton):
    """Hands over the coals, and now and then rubbed together."""
    q, root = [], []
    n = len(base.q)
    for i in range(n):
        t = i / base.fps
        p = frame_of(base, i, skeleton)
        # Two rounds of rubbing in this clip, about three seconds each.
        rub = max(ease((t - s) / 0.7) * ease((s + 3.4 - t) / 0.7) for s in (6.0, 21.5))
        bend(p, 9 - 2 * rub, 2 * math.sin(t * 0.4), head=11)
        for s, x in (("L", 1), ("R", -1)):
            slide = math.sin(t * 9.0) * x
            open_ = np.array([x * (0.135 + 0.02 * math.sin(t * 0.7 + x)), 1.045 + 0.015 * math.sin(t * 0.9 + 2 * x), 0.37])
            close = np.array([x * 0.045, 1.10, 0.27 + 0.035 * slide])
            p.arm(s, open_ * (1 - rub) + close * rub, (x * 0.75, -1, -0.45))
            along = unit(np.array([-x * 0.12, 0.10, 1]) * (1 - rub) + np.array([-x * 0.35, 0.45, 0.8]) * rub)
            thumb = unit(np.array([-x, 0.25, 0]) * (1 - rub) + np.array([-x * 0.2, 1, -0.4]) * rub)
            hand(p, s, along, thumb)
            p.fist(s, 9 + 5 * math.sin(t * 0.8 + x) * (1 - rub), 6)
        q.append(p.q)
        root.append(p.root)
    return Clip(q, root, base.fps, True)


def landing(clip, skeleton):
    """The frame in which the left foot comes down, as a share of the loop."""
    low = np.array([Pose(skeleton, q, r).at("L Toe0")[1] for q, r in zip(clip.q, clip.root)])
    down = low < low.min() + 0.022
    return next(i for i in range(len(low)) if down[i] and not down[i - 1]) / len(low)


def habits(source, usual):
    """Every clip of the file, by name. `usual` are the clips of the common library."""
    folder = source / "Assets/Animations"

    def clip(kind, name, step=1):
        return sample(folder / f"all_animations_max_motextr_{kind}" / f"{name}.max.fbx", step)

    clips = {name: clip("static", *of) for name, of in {**STANDING, **SEATED}.items()}
    male = shared_skeleton(source, "Professions/Police_Male_02")
    female = shared_skeleton(source, FEMALE)
    for name, of in WALKS.items():
        body = male if name[0] == "m" else female
        calm = clips[name[0] + "_calm1"]
        still = Pose(body, calm.q[0], calm.root[0])
        rest = np.mean([still.at(f"{s} Toe0")[1] for s in "LR"])
        walk = plant(clip("xy", of), body, rest, 1.50 if name[0] == "m" else 1.46)
        # Left and right have to agree with the common walk, because people change over to
        # the common run in the middle of a step.
        late = landing(walk, body) - landing(usual["walk_" + name[0]], body)
        late = -round(late * len(walk.q))
        clips[name] = Clip(np.roll(walk.q, late, 0), np.roll(walk.root, late, 0), walk.fps, True, walk.stride)
    stand = frame_of(clips["m_calm1"], 0, male)
    clips |= on_guard(clip("static", "m_idle_neutral_02", 2), stand)
    clips["warm"] = warming(clips["m_calm3"], male)
    return clips
