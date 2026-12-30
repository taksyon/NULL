"""How people walk and run: the clips of gaits.nac.

A person does not have one walk, but one that changes with the pace: slow, usual, hurried, and
then the runs. src/gaits.rs mixes two neighbours of such a row, and src/tread.rs keeps the feet
where they came down. That only works if all recordings agree about when a foot lands. So every
one of them is stretched here until the left foot lands at the beginning of the loop and the right
one in the middle of it, and turned from seconds into metres: the clip says where the body is when
it has come so far, and a foot on the ground stays there exactly as it did in the studio.

    blender -b --factory-startup --disable-autoexec -P tools/pack_actors.py -- SOURCE gaits

prints the table PACES of src/tread.rs as well. The two belong together: the simulation advances
the legs without seeing the file.
"""

import numpy as np

from actor_poses import FEMALE, shared_skeleton
from actor_rig import INDEX, PARENTS, Clip, Pose, bones_world, load, nlerp, quat

# Name in the file: the recording. The first letter says whose body it was.
GAITS = {
    "m_stroll": "m_walk_stroll_01", "m_slow1": "m_walk_slow_01", "m_slow2": "m_walk_slow_02",
    "m_plain0": "m_walk_neutral", "m_plain1": "m_walk_neutral_01", "m_plain2": "m_walk_neutral_02",
    "m_brisk1": "m_walk_fast_01", "m_brisk2": "m_walk_fast_02",
    "m_cool1": "m_walk_cool_01", "m_cool2": "m_walk_cool_02",
    "m_hurt": "m_walk_bruised", "m_drunk": "m_walk_drunk",
    "m_trot1": "m_run_slow_01", "m_trot2": "m_run_slow_02",
    "m_run0": "m_run_neutral", "m_run1": "m_run_neutral_01", "m_race": "m_run_fast_01",
    "f_stroll": "f_walk_stroll_01", "f_slow1": "f_walk_slow_01", "f_slow2": "f_walk_slow_02",
    "f_plain0": "f_walk_neutral", "f_plain1": "f_walk_neutral_01", "f_plain2": "f_walk_neutral_02",
    "f_plain3": "f_walk_neutral_03", "f_brisk1": "f_walk_fast_01", "f_brisk2": "f_walk_fast_02",
    "f_cool1": "f_walk_cool_01", "f_proud": "f_walk_self-assured",
    "f_hurt": "f_walk_bruised", "f_drunk": "f_walk_drunk",
    "f_trot1": "f_run_slow_01", "f_trot2": "f_run_slow_02",
    "f_run0": "f_run_neutral", "f_run1": "f_run_neutral_01", "f_race": "f_run_fast_01",
}
# Stored steps per double step, and how fast the recordings run.
FRAMES, FPS = 32, 30
# A foot slower than this stands: in metres per second, or as a share of the pace of the body.
# Somebody who sprints rolls over the foot without ever quite resting on it.
STILL, ROLLING = 0.45, 0.25


def record(path):
    """Rotations and pelvis of every frame, with the way through the studio left in."""
    import bpy
    arm = load(path)
    first, end = (int(x) for x in arm.animation_data.action.frame_range)
    q, root = [], []
    for f in range(first, end + 1):
        bpy.context.scene.frame_set(f)
        rot, pos = bones_world(arm, True)
        q.append([quat(rot[i] if p < 0 else rot[p].T @ rot[i]) for i, p in enumerate(PARENTS)])
        root.append(pos[0])
    q, root = np.array(q), np.array(root)
    for i in range(1, len(q)):
        q[i] *= np.where((q[i] * q[i - 1]).sum(-1, keepdims=True) < 0, -1, 1)
    return q, root


class Track:
    """An endless walk made of one recording: frame n is frame 0 again, one length further on."""

    def __init__(self, q, root, skeleton):
        self.n = n = len(q) - 1
        self.way = np.array([root[-1][0] - root[0][0], 0, root[-1][2] - root[0][2]])
        # What does not close is spread over the whole loop, where nobody sees it.
        rise = root[-1][1] - root[0][1]
        self.root = root[:-1] - np.arange(n)[:, None] / n * [0, rise, 0]
        last = q[-1] * np.where((q[-1] * q[0]).sum(-1, keepdims=True) < 0, -1, 1)
        self.q = []
        for i in range(n):
            # Half of the gap at either end, falling off within five frames.
            w = max(0, 1 - i / 5) * 0.5 if i < 5 else -max(0, 1 - (n - i) / 5) * 0.5
            to = last if w > 0 else q[0]
            self.q.append(nlerp(q[i], q[i] + (to - (q[0] if w > 0 else last)), abs(w)))
        self.q = np.array(self.q)
        self.s = skeleton
        joints = np.array([Pose(skeleton, a, b).world()[1] for a, b in zip(self.q, self.root)])
        self.ankle = {s: joints[:, INDEX[f"{s} Foot"]] for s in "LR"}
        self.toe = {s: joints[:, INDEX[f"{s} Toe0"]] for s in "LR"}

    def value(self, series, t):
        """A series of places at frame t, which may lie anywhere on the endless walk."""
        lap, t = divmod(t, self.n)
        i = int(t)
        a = series[i]
        b = series[i + 1] if i + 1 < self.n else series[0] + self.way
        return a * (1 - (t - i)) + b * (t - i) + self.way * lap

    def pose(self, t):
        t %= self.n
        i = int(t)
        a, b = self.q[i], self.q[(i + 1) % self.n]
        return nlerp(a, b * np.where((a * b).sum(-1, keepdims=True) < 0, -1, 1), t - i)

    def contacts(self, side):
        """Frames in which a foot lands and leaves, one pair for every step it takes."""
        fine = np.arange(0, self.n, 0.25)
        def pace(series):
            return np.array([np.linalg.norm((self.value(series, t + 0.5) - self.value(series, t - 0.5))[[0, 2]]) * FPS for t in fine])
        still = np.minimum(pace(self.toe[side]), pace(self.ankle[side])) < max(STILL, ROLLING * self.way[2] / self.n * FPS)
        # Gaps and touches of less than a tenth of a second are noise.
        m = len(still)
        for want in (True, False):
            runs, i = [], next(k for k in range(m) if still[k] != still[k - 1])
            end = i + m
            while i < end:
                j = i
                while j < end and still[j % m] == still[i % m]:
                    j += 1
                runs.append((i, j))
                i = j
            for a, b in runs:
                if still[a % m] != want and b - a < 12:
                    for k in range(a, b):
                        still[k % m] = want
        lands = [k for k in range(m) if still[k] and not still[k - 1]]
        out = []
        for k in lands:
            j = k
            while still[j % m]:
                j += 1
            out.append((fine[k], fine[k] + (j - k) * 0.25))
        return out


def pin(q, root, skeleton, stride, laps):
    """Hold every sole still while it carries the body.

    In the studio a shoe gives a little, and closing the loop bends the first and the last frames.
    One spot on the ground is chosen for the ball of the foot each time it is down, and the leg is
    bent until it stays there. In the air the correction fades from one spot to the next."""
    n = len(q)
    poses = [Pose(skeleton, a, b) for a, b in zip(q, root)]
    joints = np.array([p.world()[1] for p in poses])
    ground = np.arange(n)[:, None] / n * [0, 0, stride * laps]
    fixes = {}
    for s in "LR":
        ball = joints[:, INDEX[f"{s} Toe0"]]
        pace = np.linalg.norm(((np.roll(ball, -1, 0) - np.roll(ball, 1, 0)) / 2 + [0, 0, stride / FRAMES])[:, [0, 2]], axis=1)
        # The way back to the start of the loop is not a movement.
        down = (ball[:, 1] < ball[:, 1].min() + 0.020) & (pace < 0.55 * stride / FRAMES)
        for want in (True, False):  # No gaps or touches of a single frame.
            for i in range(n):
                if down[i] != want and down[i - 1] == want and down[(i + 1) % n] == want:
                    down[i] = want
        fix = np.full((n, 3), np.nan)
        for i in [i for i in range(n) if down[i] and not down[i - 1]]:
            run = [i]
            while down[(run[-1] + 1) % n]:
                run.append((run[-1] + 1) % n)
            path = np.array([ball[k] + [0, 0, stride * laps * (i + j) / n] for j, k in enumerate(run)])
            core = path[len(path) // 4: max(len(path) // 4 + 1, len(path) * 3 // 4)]
            spot = core.mean(0)
            for k, at in zip(run, path):
                fix[k] = [spot[0] - at[0], 0, spot[2] - at[2]]
        known = [i for i in range(n) if not np.isnan(fix[i][0])]
        for a, b in zip(known, known[1:] + [known[0] + n]):
            for i in range(a + 1, b):
                t = (i - a) / (b - a)
                t = t * t * (3 - 2 * t)
                fix[i % n] = fix[a] * (1 - t) + fix[b % n] * t
        fixes[s] = fix
    out = []
    for i, p in enumerate(poses):
        rot, pos = p.world()
        for s in "LR":
            hip, knee, foot = (pos[INDEX[f"{s} {b}"]] for b in ("Thigh", "Calf", "Foot"))
            p.leg(s, foot + fixes[s][i], knee - (hip + foot) / 2 + [0, 0, 0.02])
            p.orient(f"{s} Foot", rot[INDEX[f"{s} Foot"]])
        out.append(p.q)
    print(f"// moved by up to {max(np.linalg.norm(f, axis=1).max() for f in fixes.values()) * 100:.1f} cm")
    return np.array(out)


def gait(track, rest, stand):
    """One clip and its line of the table. `rest` is the height of a standing ball of the foot,
    `stand` where the pelvis is above two feet that stand."""
    left, right = track.contacts("L"), track.contacts("R")
    assert len(left) == len(right), (left, right)
    laps = len(left)
    # Landings in the order of time: left, right, left ...
    knots = []
    for k, (land, _) in enumerate(left):
        after = min(((r - land) % track.n, r) for r, _ in right)[0]
        knots += [land, land + after]
    knots.append(knots[0] + track.n)
    assert all(a < b for a, b in zip(knots, knots[1:])), knots
    total = track.way[2]
    stride = total / laps

    def when(phase):
        """The frame of the recording at a phase, 0 to `laps`."""
        i = min(int(phase * 2), 2 * laps - 1)
        return knots[i] + (knots[i + 1] - knots[i]) * (phase * 2 - i)

    phases = np.arange(FRAMES * laps) / FRAMES
    root = np.array([track.value(track.root, when(p)) - [0, 0, stride * p] for p in phases])
    q = np.array([track.pose(when(p)) for p in phases])
    for i in range(1, len(q)):
        q[i] *= np.where((q[i] * q[i - 1]).sum(-1, keepdims=True) < 0, -1, 1)
    middle = np.array([root[:, 0].mean(), 0, root[:, 2].mean() - stand[2]])
    root -= middle
    low = np.mean([track.toe[s][int(t) % track.n][1] for s, all_ in (("L", left), ("R", right))
                   for a, b in all_ for t in np.arange(a + 2, b - 2)] or [min(track.toe[s][:, 1].min() for s in "LR")])
    root[:, 1] += rest - low
    q = pin(q, root, track.s, stride, laps)
    for i in range(1, len(q)):
        q[i] *= np.where((q[i] * q[i - 1]).sum(-1, keepdims=True) < 0, -1, 1)
    # What src/tread.rs has to know: where a foot is when it lands, and how long it stays.
    ahead, wide, duty = [], [], []
    for s, all_, half in (("L", left, 0.0), ("R", right, 0.5)):
        for k, (land, leave) in enumerate(all_):
            at = lambda t, p: track.value(track.ankle[s], t) - [0, 0, stride * p] - middle
            lap = knots.index(land) / 2 if land in knots else min(range(1, 2 * laps, 2), key=lambda i: abs((knots[i] - land + track.n / 2) % track.n - track.n / 2)) / 2
            t0 = knots[int(lap * 2)]
            t1 = t0 + leave - land
            i = max(j for j in range(2 * laps) if knots[j] <= t1) if t1 < knots[-1] else 2 * laps - 1
            p1 = i / 2 + (t1 - knots[i]) / (knots[i + 1] - knots[i]) / 2 if t1 < knots[-1] else laps + (t1 - knots[-1]) / (knots[1] - knots[0]) / 2
            a = at(t0, lap)
            ahead.append(a[2])
            wide.append(abs(a[0]))
            duty.append(p1 - lap)
    line = [stride / (track.n / laps / FPS), stride, *(float(np.mean(x)) for x in (ahead, wide, duty))]
    return Clip(q, root, FPS, True, stride), line, laps


def gaits(source, usual):
    """Every clip of the file, by name. `usual` are the clips of habits.nac to stand like."""
    folder = source / "Assets/Animations/all_animations_max_motextr_xy"
    body = {"m": shared_skeleton(source, "Professions/Police_Male_02"), "f": shared_skeleton(source, FEMALE)}
    clips = {}
    print("PACES")
    for sex in "mf":
        still = Pose(body[sex], usual[sex].q[0], usual[sex].root[0])
        feet = [still.at(f"{s} Foot") for s in "LR"]
        print(f"// {sex} stands: ankles {feet[0].round(3)} {feet[1].round(3)}, pelvis {still.root.round(3)}")
        rest = np.mean([still.at(f"{s} Toe0")[1] for s in "LR"])
        # Feet of somebody who walks pass each other below the pelvis.
        for name, of in GAITS.items():
            if name[0] != sex:
                continue
            q, root = record(folder / f"{of}.max.fbx")
            clips[name], line, laps = gait(Track(q, root, body[sex]), rest, still.root)
            numbers = ", ".join(f"{x:.3f}" for x in line)
            print(f'    pace("{name}", {laps}, [{numbers}]),')
    return clips
