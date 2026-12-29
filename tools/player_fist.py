"""Closes the right glove of the first-person arms around the sword's handle, NULL.

The game's skeleton moves the middle, ring and little finger as one, with two joints.
That is enough at some distance. In front of the camera the fingers would miss the
handle. So the glove in null_arms.nac is closed here once, with every joint a real hand
has, and packed that way: its resting position is the fist.

For each finger this looks for the three angles that bring all its parts closest to the
handle without going into it.
"""

import math

import numpy as np

from actor_rig import G, INDEX, between, turn, unit
from player_poses import HANDLE, PALM, SLANT

# How deep the glove may sink into the handle's cord, in metres. Leather gives a little.
GIVE = 0.0012
# Where the three parts of the thumb point: along the hand, to the thumb's side, out of
# the palm. It closes the ring from the other side and ends on the fingers.
THUMB = ((0.55, 0.26, 0.79), (0.66, -0.10, 0.74), (0.93, -0.36, 0.06))


def close(donor, skeleton):
    """New positions for the donor's points, with the right hand in a fist."""
    arm = next(o for o in donor.source.modifiers if o.type == "ARMATURE").object
    base = np.array(arm.matrix_world)
    scale = np.linalg.norm(skeleton.pos[INDEX["R Hand"]]) / np.linalg.norm(
        G @ (base @ np.array(arm.data.bones["Bip01 R Hand"].matrix_local))[:3, 3])
    joint = lambda n: G @ (base @ np.array(arm.data.bones[f"Bip01 R {n}"].matrix_local))[:3, 3] * scale
    wrist = skeleton.pos[INDEX["R Hand"]]
    mid, index = (skeleton.pos[INDEX[f"R Finger{i}"]] for i in (2, 1))
    along = unit(mid - wrist)
    side = unit((index - mid) - along * ((index - mid) @ along))
    palm = np.cross(side, along)
    # The handle's own axes, as in player_poses.wield().
    tip, edge = unit(along * SLANT + side), unit(along - side * SLANT)
    middle = wrist + along * PALM[0] + palm * PALM[1]

    def depth(points):
        """How far the deepest of these points is inside the handle."""
        if not len(points):
            return -1.0
        q = points - middle
        x, z = q @ palm / HANDLE[0], q @ edge / HANDLE[1]
        r = np.hypot(x, z)
        return float(((1 - r) * np.where(abs(x) > abs(z), *HANDLE)).max())

    names = {g.index: g.name.removeprefix("Bip01 R ") for g in donor.source.vertex_groups}
    share = {}
    for v in donor.source.data.vertices:
        for g in v.groups:
            n = names.get(g.group, "")
            if n.startswith("Finger") and "Nub" in n:
                n = n.replace("Nub", "2")
            if g.weight > 0 and n.startswith("Finger"):
                share.setdefault(n, []).append((v.index, g.weight))
    old, new = donor.points, donor.points.copy()

    def move(name, m, at, to):
        """Add one bone's part of the movement to the points it carries."""
        i, w = (np.array(c) for c in zip(*share[name]))
        new[i] += (((old[i] - at) @ m.T + to) - old[i]) * w[:, None]

    def carried(name):
        return old[np.array([i for i, w in share[name] if w > 0.5], int)]

    for f in range(1, 5):
        chain = [f"Finger{f}", f"Finger{f}1", f"Finger{f}2"]
        at = [joint(n) for n in chain]
        axis = unit(side + tip * 1.2)  # Fingers close square to the handle.
        flesh = [carried(n) for n in chain]

        def closed(angles):
            """Turn and place of every joint, and how badly the finger fits."""
            m, place, out, cost = np.eye(3), at[0], [], 0.0
            for k, angle in enumerate(angles):
                m = turn(axis, angle) @ m
                gap = GIVE - depth((flesh[k] - at[k]) @ m.T + place)
                cost += gap if gap > 0 else -8 * gap
                out.append((m, place))
                if k + 1 < len(chain):
                    place = place + m @ (at[k + 1] - at[k])
            return cost, out

        # Coarse first, then around the best.
        best = min((closed(a)[0], a) for a in np.ndindex(9, 9, 6)
                   for a in [(28 + a[0] * 7, 20 + a[1] * 10, 10 + a[2] * 12)])[1]
        best = min((closed(a)[0], a) for a in np.ndindex(5, 5, 5)
                   for a in [tuple(b + (i - 2) * s for b, i, s in zip(best, a, (2, 3, 4)))])[1]
        cost, joints = closed(best)
        print(f"finger {f}: {best} degrees, {cost * 1000:.1f} mm off")
        for n, start, (m, place) in zip(chain, at, joints):
            move(n, m, start, place)

    chain = ["Finger0", "Finger01", "Finger02"]
    at = [joint(n) for n in chain]
    place = at[0]
    for k, n in enumerate(chain):
        now = at[min(k + 1, 2)] - at[min(k, 1)]
        to = THUMB[k]
        m = between(now, along * to[0] + side * to[1] + palm * to[2])
        move(n, m, at[k], place)
        if k < 2:
            place = place + m @ (at[k + 1] - at[k])
    return new
