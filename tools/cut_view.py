"""Draw a clip of the right arm as a film strip, without starting the game. A few seconds.

    blender -b --factory-startup --disable-autoexec -P tools/cut_view.py -- CLIP [CLIP ...]

The first time it needs the folder with the raw models, the same as pack_player.py, in the
environment variable NULL_RAW. After that shots/stand.pickle is enough. With -v it also
prints the numbers.

One picture every 1/60 of a second, as the player sees it, saved as shots/cut-CLIP.png.
Written on each: the time, how far the wrist is bent (up and down, then sideways), and
how far the blade has turned since the picture before. The white side of the blade is the
edge. It is a sketch: no light, no sleeve folds. The game itself is the judge.

With numbers behind the name ("rest:0.5") the pictures are that many seconds apart, and
"cut_a:0.0167:0.3" stops after 0.3 seconds.
"""

from pathlib import Path
import math
import os
import pickle
import subprocess
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import arm_right  # noqa: E402
import hand_rig  # noqa: E402
import player_poses  # noqa: E402
from actor_rig import matrix, nlerp, unit  # noqa: E402
from hand_rig import INDEX  # noqa: E402
from player_poses import EYE  # noqa: E402

ROOT = Path(__file__).resolve().parents[1]
SHOTS = ROOT / "shots"
SOURCE = Path(os.environ.get("NULL_RAW", "."))
SIZE = (400, 225)
# Half the height of the picture one metre ahead. SLOPE in src/render.rs.
SLOPE = 0.58


def solid():
    """Points of the blade, its handle and guard, with a brightness for each."""
    y, z = np.meshgrid(np.linspace(0.066, 0.610, 260), np.linspace(-0.015, 0.016, 9))
    steel = np.stack([0 * y, y, z - 0.022 * ((y - 0.066) / 0.544) ** 2], -1).reshape(-1, 3)
    light = np.where(z.ravel() > 0.010, 1.0, np.where(z.ravel() < -0.010, 0.25, 0.55))
    a, y = np.meshgrid(np.linspace(0, math.tau, 24), np.linspace(-0.080, 0.062, 50))
    grip = np.stack([np.cos(a) * arm_right.HANDLE[0], y, np.sin(a) * arm_right.HANDLE[1]], -1).reshape(-1, 3)
    a, k = np.meshgrid(np.linspace(0, math.tau, 40), np.linspace(0, 1, 5))
    guard = np.stack([np.cos(a) * 0.011 * k, 0 * a + 0.053, np.sin(a) * 0.027 * k], -1).reshape(-1, 3)
    return (np.concatenate([steel, grip, guard]),
            np.concatenate([light, np.full(len(grip), 0.12), np.full(len(guard), 0.9)]))


class Sketch:
    def __init__(self, arms, seat):
        self.arms, self.seat = arms, seat
        own = {i for i, n in enumerate(hand_rig.JOINTS) if n.startswith("R ")}
        strongest = np.take_along_axis(arms.joints, arms.weights.argmax(1)[:, None], 1)[:, 0]
        mine = np.isin(strongest, list(own))
        self.tris = arms.tris[mine[arms.tris].all(1)]
        self.hand = np.isin(strongest, [i for i in own if i >= INDEX["R Hand"]])[self.tris[:, 0]]
        self.blade = solid()

    def look(self, pose):
        """Points as the camera sees them: right, up, ahead, and how bright they are."""
        p, n = self.arms.pose_skin(pose)
        a, b, c = (p[self.tris[:, k]] for k in range(3))
        flat = np.maximum(0, -unit_rows(np.cross(b - a, c - a)) @ unit([0.3, -0.8, 0.6])) * 0.45 + 0.18
        mix = [(1 / 3, 1 / 3, 1 / 3), (0.7, 0.15, 0.15), (0.15, 0.7, 0.15), (0.15, 0.15, 0.7), (0.5, 0.5, 0), (0, 0.5, 0.5), (0.5, 0, 0.5)]
        skin = np.concatenate([a * u + b * v + c * w for u, v, w in mix])
        tone = np.stack([flat * np.where(self.hand, 1.25, 0.8), flat * np.where(self.hand, 0.95, 0.75), flat * np.where(self.hand, 0.6, 0.8)], -1)
        turn, at = self.place(pose)
        steel = self.blade[0] @ turn.T + at
        light = self.blade[1][:, None] * [1, 1, 1]
        points = np.concatenate([skin, steel]) - EYE * self.arms.hip
        return points * [-1, 1, 1], np.concatenate([np.tile(tone, (len(mix), 1)), light])

    def place(self, pose):
        rot, pos = pose.world()
        h = INDEX["R Hand"]
        return rot[h] @ self.seat[0], pos[h] * self.arms.hip + rot[h] @ self.seat[1]

    def draw(self, pose):
        w, h = SIZE
        image, depth = np.full((h, w, 3), 0.07), np.full((h, w), 1e9)
        image[h // 2, w // 2 - 4:w // 2 + 5] = image[h // 2 - 4:h // 2 + 5, w // 2] = 0.4
        p, tone = self.look(pose)
        ok = p[:, 2] > 0.03
        p, tone = p[ok], tone[ok]
        x = p[:, 0] / p[:, 2] / SLOPE * h / 2 + w / 2
        y = h / 2 - p[:, 1] / p[:, 2] / SLOPE * h / 2
        order = np.argsort(-p[:, 2])
        for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1)):
            i, j = (y[order] + dy - 0.5).astype(int), (x[order] + dx - 0.5).astype(int)
            on = (i >= 0) & (i < h) & (j >= 0) & (j < w) & (y[order] > -5) & (x[order] > -5)
            i, j, o = i[on], j[on], order[on]
            # Far to near: the nearest one is written last.
            layer = np.full((h, w), 1e9)
            layer[i, j] = p[o, 2]
            color = np.zeros((h, w, 3))
            color[i, j] = tone[o]
            near = layer < depth
            depth[near], image[near] = layer[near], color[near]
        return image


def unit_rows(v):
    return v / np.maximum(1e-9, np.linalg.norm(v, axis=1, keepdims=True))


def wrist(arms, pose):
    """How far the hand is bent away from the forearm, in degrees: towards the little
    finger (towards the thumb below zero), and towards the palm (backwards below zero).
    Real wrists reach about 40 and -25, and 70 each way."""
    rot, pos = pose.world()
    h, f = INDEX["R Hand"], INDEX["R Forearm"]
    way = unit(pos[h] - pos[f])
    # The hand's own directions as they are now.
    now = rot[h] @ arms.rot[h].T @ arms.axes["R"]
    a = now.T @ way
    return math.degrees(math.atan2(a[1], a[0])), -math.degrees(math.asin(np.clip(a[2], -1, 1)))


def at(clip, seconds, like):
    """The pose of a clip at some moment, as the game mixes it."""
    f = min(seconds * clip.fps, len(clip.q) - 1)
    i = int(f)
    j = min(i + 1, len(clip.q) - 1)
    p = like.copy()
    p.q, p.root = nlerp(clip.q[i], clip.q[j], f - i), clip.root[i]
    return p


def strip(sketch, clip, like, name, step=1 / 60, until=9.0, columns=6):
    frames, last, elbow = [], None, None
    count = max(1, min(48, int(min(until, (len(clip.q) - 1) / clip.fps) / step + 1.001)))
    for k in range(count):
        p = at(clip, k * step, like)
        turn, where = sketch.place(p)
        moved = 0 if last is None else math.degrees(math.acos(np.clip(turn[:, 1] @ last, -1, 1)))
        last = turn[:, 1]
        bent = wrist(sketch.arms, p)
        rot, pos = p.world()
        e = pos[INDEX["R Forearm"]] - EYE
        file = SHOTS / f"_{name}{k:02}.png"
        raw = (np.clip(sketch.draw(p), 0, 1) ** 0.7 * 255).astype(np.uint8)
        text = f"{k * step * 1000:.0f} ms  wrist {bent[0]:.0f} {bent[1]:.0f}  turn {moved:.0f}"
        subprocess.run(["magick", "-size", f"{SIZE[0]}x{SIZE[1]}", "-depth", "8", "rgb:-", "-fill", "#8cf", "-pointsize", "13",
                        "-annotate", "+4+14", text, str(file)], input=raw.tobytes(), check=True)
        frames.append(str(file))
        if "-v" in sys.argv:
            print(f"{name} {text}  elbow {np.round(e, 2)}  tip {np.round(last * [-1, 1, 1], 2)}  edge {np.round(turn[:, 2] * [-1, 1, 1], 2)}")
    out = SHOTS / f"cut-{name}.png"
    subprocess.run(["magick", "montage", *frames, "-tile", f"{columns}x", "-geometry", "+2+2", "-background", "#333", str(out)], check=True)
    for f in frames:
        Path(f).unlink()
    print(out)


if __name__ == "__main__":
    SHOTS.mkdir(exist_ok=True)
    arms = hand_rig.Arms()
    # The standing body takes a moment to read, and stays the same.
    kept = SHOTS / "stand.pickle"
    if kept.exists():
        like = pickle.loads(kept.read_bytes())
    else:
        like = player_poses.standing(SOURCE, arms.hip)[2]
        kept.write_bytes(pickle.dumps(like))
    stand = player_poses.in_front(arms, like)
    names = [n for n in sys.argv[sys.argv.index("--") + 1:] if n != "-v"]
    clips, seat = arm_right.clips(arms, stand, [n.partition(":")[0] for n in names])
    sketch = Sketch(arms, seat)
    for name in names:
        name, *numbers = name.split(":")
        strip(sketch, clips[name], stand, name, *map(float, numbers))
