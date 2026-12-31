"""How people set off, stop and turn round on the spot: the clips of steps.nac.

gaits.nac has people who are walking already. Between standing and walking, and while somebody
turns round, the legs do something else in every moment, and no walk contains it: the head goes
first, the shoulders follow, then the weight goes onto one leg and the other one steps round. These
are recordings of that. They begin and end in the posture everybody stands in (habits.nac).

    blender -b --factory-startup --disable-autoexec -P tools/pack_actors.py -- SOURCE steps

prints the table TAKES of src/footwork.rs as well. The two belong together: the simulation decides
where somebody is and which way they look, and it knows from the table which foot is due then.

The rules turn and move the body, and src/gaits.rs turns the hips and puts the feet down. So all of
that is taken out of the recordings here: the hips and the chest look straight ahead in every
frame, every foot points where the hips do, and nobody gets anywhere. What is left is what the
numbers do not know: how the weight shifts, how the knees bend, how a foot peels off the floor,
what the arms do, and how far the head is ahead of the shoulders.
"""

import numpy as np

from actor_gaits import record
from actor_poses import FEMALE, shared_skeleton
from actor_rig import INDEX, Clip, Pose, matrix, quat

XY, XYZ = "all_animations_max_motextr_xy", "all_animations_max_motextr_xyz"
FPS = 30
# Points of every curve in the table.
POINTS = 17
# These two are seen in a mirror: nobody was recorded stopping on the other foot.
MIRRORED = {"m_stop_r", "f_stop_l"}
# Name in the file: folder, recording, first and last frame, and in which frames each foot leaves the
# floor and lands on it. Read off the heights and speeds of the feet. Before the first frame and
# after the last one people only stand.
TAKES = {
    "m_left90": (XYZ, "m_turn_left_90", 7, 62, {"L": [(15, 23)], "R": [(33, 46)]}),
    "m_right90": (XYZ, "m_turn_right_90", 0, 54, {"L": [(27, 37)], "R": [(9, 19)]}),
    "m_left180": (XYZ, "m_turn_left_180", 0, 64, {"L": [(5, 16), (41, 47)], "R": [(20, 38)]}),
    "m_right180": (XYZ, "m_turn_right_180", 3, 72, {"L": [(32, 41), (64, 70)], "R": [(15, 23), (48, 60)]}),
    "m_start": (XY, "m_walk_start", 0, 30, {"L": [(25, 30)], "R": [(5, 20)]}),
    # From the moment the foot in front has landed. A name that ends in _r has the right foot follow.
    "m_stop_l": (XY, "m_walk_stop", 24, 50, {"L": [(25, 34)], "R": []}),
    "m_stop_r": (XY, "m_walk_stop", 24, 50, {"L": [(25, 34)], "R": []}),
    "f_left90": (XYZ, "f_turn_left_90", 7, 62, {"L": [(20, 31)], "R": [(37, 49)]}),
    "f_right90": (XYZ, "f_turn_right_90", 5, 62, {"L": [(33, 48)], "R": [(16, 25)]}),
    "f_left180": (XYZ, "f_turn_left_180", 0, 54, {"L": [(18, 25)], "R": [(3, 13), (37, 46)]}),
    "f_right180": (XYZ, "f_turn_right_180", 0, 52, {"L": [(3, 15), (32, 43)], "R": [(17, 29)]}),
    "f_start": (XY, "f_walk_start", 0, 28, {"L": [(18, 28)], "R": [(1, 14)]}),
    "f_stop_l": (XY, "f_walk_stop", 8, 42, {"L": [], "R": [(10, 23)]}),
    "f_stop_r": (XY, "f_walk_stop", 8, 42, {"L": [], "R": [(10, 23)]}),
}


def around(angle):
    """Turn about the vertical axis, from +Z towards +X."""
    s, c = np.sin(angle), np.cos(angle)
    return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])


def bearing(across):
    """Which way somebody looks whose left side lies in these directions, without jumps."""
    return np.unwrap(np.arctan2(-across[:, 2], across[:, 0]))


def mirrored(q, root, skeleton):
    """The same movement with left and right exchanged."""
    other = [INDEX[{"L ": "R ", "R ": "L "}.get(n[:2], n[:2]) + n[2:]] for n in INDEX]
    flip = np.diag([-1.0, 1.0, 1.0])
    out = []
    for a, b in zip(q, root):
        rot, _ = Pose(skeleton, a, b).world()
        # How far a bone is from the posture in which the skeleton was built, which is symmetrical.
        moved = [r @ skeleton.rot[i].T for i, r in enumerate(rot)]
        world = [flip @ moved[k] @ flip @ skeleton.rot[i] for i, k in enumerate(other)]
        out.append([quat(world[i] if p < 0 else world[p].T @ world[i]) for i, p in enumerate(skeleton.parents)])
    return np.array(out), root * [-1, 1, 1]


def rising(curve):
    """The share of the whole that is done, which never goes back."""
    share = np.clip((curve - curve[0]) / (curve[-1] - curve[0]), 0, 1)
    return np.maximum.accumulate(share)


def take(q, root, skeleton, still, turns, stops, steps):
    """One clip and its line of the table."""
    # The moment at which they stand like everybody.
    rest = root[-1] if stops else root[0]
    poses = [Pose(skeleton, a, b) for a, b in zip(q, root)]
    worlds = [p.world() for p in poses]
    at = np.array([w[1] for w in worlds])
    side = lambda bone: at[:, INDEX[f"L {bone}"]] - at[:, INDEX[f"R {bone}"]]
    hips, chest = bearing(side("Thigh")), bearing(side("UpperArm"))
    hips, chest = hips - hips[0], chest - chest[0]
    n = len(q)
    time = np.linspace(0, 1, n)
    if turns:
        way, done = chest[-1], rising(chest)
        # The body turns above one leg and then the other, and ends up beside where it was. In the
        # game it stays where it is.
        ease = time * time * (3 - 2 * time)
        drift = ease[:, None] * (root[-1] - root[0]) * [1, 0, 1]
    else:
        way, done = root[-1][2] - root[0][2], rising(root[:, 2])
        drift = np.stack([time * (root[-1][0] - root[0][0]), 0 * time, root[:, 2] - root[0][2]], 1)
        # The sway of somebody who walks stays in the picture, like in all walks.
        hips, chest = hips * 0, chest * 0
    lines, legs = {}, {}
    for s in "LR":
        foot = at[:, INDEX[f"{s} Foot"]]
        # By the axis it rolls about: a foot that stands on its toes has no front.
        turned = np.array([w[0][INDEX[f"{s} Foot"]] @ worlds[0][0][INDEX[f"{s} Foot"]].T for w in worlds])
        points = bearing(turned[:, :, 0])
        points -= points[0]
        if not turns:
            # Toes that turn in or out while somebody sets off do that in the picture alone.
            points = points * 0
        legs[s] = points - hips
        lines[s] = []
        for lift, land in steps[s]:
            # Where it lands, seen from the hips. A start counts from where the body stood.
            k = min(land + 1, n - 1)
            place = foot[k] - root[0] - (drift[k] if turns else 0)
            place = around(-hips[k]) @ (place * [1, 0, 1])
            lines[s].append([lift / (n - 1), land / (n - 1), place[0], place[2], points[k] - hips[k]])
        while len(lines[s]) < 2:
            lines[s].append([2, 2, 0, 0, 0])
    out, roots = [], []
    for i, p in enumerate(poses):
        rot, _ = worlds[i]
        p.root = around(-hips[i]) @ (p.root - drift[i] - rest * [1, 0, 1] + (drift[-1] if stops else 0)) + still.root * [1, 0, 1]
        p.root[1] += still.root[1] - rest[1]
        p.orient("Pelvis", around(-hips[i]) @ rot[0])
        p.orient("Spine", around(-hips[i]) @ rot[INDEX["Spine"]])
        p.orient("Spine1", around(-chest[i]) @ rot[INDEX["Spine1"]])
        # src/gaits.rs turns a leg by half of the angle of its foot and the foot by the rest.
        for s in "LR":
            for bone, share in (("Thigh", 0.5), ("Calf", 0.5), ("Foot", 1), ("Toe0", 1)):
                p.orient(f"{s} {bone}", around(-hips[i] - legs[s][i] * share) @ rot[INDEX[f"{s} {bone}"]])
        out.append(p.q)
        roots.append(p.root)
    out = np.array(out)
    for i in range(1, n):
        out[i] *= np.where((out[i] * out[i - 1]).sum(-1, keepdims=True) < 0, -1, 1)
    curve = lambda series: np.interp(np.linspace(0, 1, POINTS), time, series)
    return Clip(out, roots, FPS, False), way, curve(done), curve(hips), lines


def takes(source, usual):
    """Every clip of the file, by name. `usual` are the clips of habits.nac to stand like."""
    body = {"m": shared_skeleton(source, "Professions/Police_Male_02"), "f": shared_skeleton(source, FEMALE)}
    clips = {}
    print("TAKES")
    row = lambda numbers: "[" + ", ".join(f"{x + 0:.3f}" for x in numbers) + "]"
    for name, (folder, of, first, last, steps) in TAKES.items():
        sex = name[0]
        still = Pose(body[sex], usual[sex].q[0], usual[sex].root[0])
        q, root = record(source / "Assets/Animations" / folder / f"{of}.max.fbx")
        last = min(last, len(q) - 1)
        steps = {s: [(a - first, min(b, last) - first) for a, b in all_] for s, all_ in steps.items()}
        q, root = q[first:last + 1], root[first:last + 1]
        if name in MIRRORED:
            q, root = mirrored(q, root, body[sex])
            steps = {"L": steps["R"], "R": steps["L"]}
        clip, way, done, hips, feet = take(q, root, body[sex], still, folder == XYZ, "stop" in name, steps)
        clips[name] = clip
        print(f'    Take {{\n        name: "{name}",\n        seconds: {(last - first) / FPS:.3f},\n        way: {way:.3f},')
        print(f"        done: {row(done)},\n        hips: {row(hips)},")
        for s, field in (("L", "left"), ("R", "right")):
            print(f"        {field}: [{', '.join('step(' + row(line) + ')' for line in feet[s])}],")
        print("    },")
    return clips
