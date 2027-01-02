"""Draw hands from all sides, without starting the game. Takes a few seconds.

    blender -b --factory-startup --disable-autoexec -P tools/hand_view.py -- [NAME ...]

NAME is one of SAMPLES below. Without names all of them are drawn. The picture is
shots/hands.jpg: one row per sample, seen from the palm, from the back, from the side of
the thumb and from the finger tips. Blue is the thing being held.

To look at your own grip while working on it, add it to SAMPLES or call sheet().
"""

from pathlib import Path
import subprocess
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import arm_climb  # noqa: E402
import arm_right  # noqa: E402
import hand_rig  # noqa: E402
from hand_rig import ALONG, CHAINS, INDEX, PALM, SIDE, cascade, unit  # noqa: E402

SHOTS = Path(__file__).resolve().parents[1] / "shots"
# Looking direction and what is up in the picture, in the hand's own directions.
VIEWS = [(-PALM, ALONG), (PALM, ALONG), (-SIDE, ALONG), (-ALONG, PALM)]


def draw(points, normals, tris, colors, ahead, up, center, size=300, wide=0.24):
    """One small picture: a plain z-buffer with a light at the camera."""
    ahead = unit(ahead)
    up = unit(up - ahead * (ahead @ up))
    right = np.cross(ahead, up)
    q = points - center
    x, y, z = (q @ right / wide + 0.5) * size, (0.5 - q @ up / wide) * size, q @ ahead
    # Light from the camera and a little from above, so that shapes can be read.
    light = np.clip(normals @ unit(-ahead + up * 0.7 + right * 0.4), 0, 1) * 0.8 + 0.12
    image, depth = np.full((size, size, 3), 0.10), np.full((size, size), 1e9)
    for t in tris:
        px, py = x[t], y[t]
        x0, x1 = max(0, int(px.min())), min(size - 1, int(px.max()) + 1)
        y0, y1 = max(0, int(py.min())), min(size - 1, int(py.max()) + 1)
        if x0 > x1 or y0 > y1:
            continue
        area = (px[1] - px[0]) * (py[2] - py[0]) - (py[1] - py[0]) * (px[2] - px[0])
        if abs(area) < 1e-9:
            continue
        gx, gy = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
        b = ((gx - px[0]) * (py[2] - py[0]) - (gy - py[0]) * (px[2] - px[0])) / area
        c = ((px[1] - px[0]) * (gy - py[0]) - (py[1] - py[0]) * (gx - px[0])) / area
        a = 1 - b - c
        far = a * z[t[0]] + b * z[t[1]] + c * z[t[2]]
        part = depth[y0:y1 + 1, x0:x1 + 1]
        hit = (a >= -1e-6) & (b >= -1e-6) & (c >= -1e-6) & (far < part)
        part[hit] = far[hit]
        shade = (a * light[t[0]] + b * light[t[1]] + c * light[t[2]])[hit]
        image[y0:y1 + 1, x0:x1 + 1][hit] = shade[:, None] * colors[t[0]]
    return image


def save(image, path):
    path.parent.mkdir(exist_ok=True)
    raw = (np.clip(image, 0, 1) ** 0.6 * 255).astype(np.uint8)
    subprocess.run(["magick", "-size", f"{raw.shape[1]}x{raw.shape[0]}", "-depth", "8", "rgb:-", str(path)],
                   input=raw.tobytes(), check=True)


def held(arms, grip, s, shape=None):
    """Points, normals, triangles and colours of a hand in a grip, in its own directions."""
    axes, wrist = arms.axes[s], arms.wrist[s]
    turns = np.repeat(np.eye(3)[None], len(hand_rig.JOINTS), 0)
    moved = np.zeros((len(hand_rig.JOINTS), 3))
    for chain in CHAINS:
        at = arms.pos[INDEX[f"{s} {chain[0]}"]]
        for k, n in enumerate(chain):
            i = INDEX[f"{s} {n}"]
            turns[i] = axes @ grip.turns[n] @ axes.T
            moved[i] = at - turns[i] @ arms.pos[i]
            if k < 2:
                j = INDEX[f"{s} {chain[k + 1]}"]
                at = at + turns[i] @ (arms.pos[j] - arms.pos[i])
    w = arms.weights[..., None]
    p = ((np.einsum("vkij,vj->vki", turns[arms.joints], arms.points) + moved[arms.joints]) * w).sum(1)
    n = (np.einsum("vkij,vj->vki", turns[arms.joints], arms.normals) * w).sum(1)
    p, n = (p - wrist) @ axes, n @ axes
    near = (np.abs(p) < 0.2).all(1) & (p[:, 0] > -0.07)
    tris = arms.tris[near[arms.tris].all(1)]
    colors = np.tile([0.80, 0.72, 0.62], (len(p), 1))
    if shape is not None:
        more = np.array(shape.outline())
        flat = unit_rows(np.cross(more[:, 1] - more[:, 0], more[:, 2] - more[:, 0]))
        flat = flat * np.sign(((more.mean(1) - shape.at) * flat).sum(1))[:, None]
        tris = np.concatenate([tris, len(p) + np.arange(len(more) * 3).reshape(-1, 3)])
        p, n = np.concatenate([p, more.reshape(-1, 3)]), np.concatenate([n, np.repeat(flat, 3, 0)])
        colors = np.concatenate([colors, np.tile([0.25, 0.45, 0.9], (len(more) * 3, 1))])
    return p, n, tris, colors


unit_rows = hand_rig.unit_rows


def sheet(arms, items, path=SHOTS / "hands.jpg", size=300):
    """`items`: (grip, shape or None, "L" or "R")."""
    rows = []
    for grip, shape, s in items:
        hand = held(arms, grip, s, shape)
        rows.append(np.concatenate([draw(*hand, a, u, ALONG * 0.08 + PALM * 0.02, size) for a, u in VIEWS], 1))
    save(np.concatenate(rows), Path(path))
    print(path)


def from_file(module, name, s):
    """A grip of arm_right.py or arm_climb.py with the thing it holds."""
    return lambda arms: (module.grips(arms)[name], module.shapes(arms).get(name), s)


SAMPLES = {
    "unposed": lambda arms: (hand_rig.Grip({n: np.eye(3) for c in CHAINS for n in c}), None, "L"),
    "straight": lambda arms: (arms.fingers([(0, 0, 0)] * 4), None, "L"),
    "rest": lambda arms: (arms.fingers(cascade((14, 34), (20, 44)), 3, (12, 0, 6, 12)), None, "L"),
    "spread": lambda arms: (arms.fingers([(0, 4, 2)] * 4, 11, (0, 22, -5, 0)), None, "L"),
    "fist": lambda arms: (arms.fingers(cascade((68, 80), (100, 100), 0.6), 0, (46, -24, 28, 46)), None, "L"),
    **{n: from_file(arm_right, n, "R") for n in ("sword", "easy", "open", "fist", "bottle", "can", "back", "flip")},
    **{n: from_file(arm_climb, n, "R") for n in ("rung", "pipe", "chain", "edge", "flat", "open")},
}


if __name__ == "__main__":
    names = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
    rig = hand_rig.Arms()
    sheet(rig, [SAMPLES[n](rig) for n in names or SAMPLES])
