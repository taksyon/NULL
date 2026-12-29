"""Better sleeves and gloves for the arms in front of the camera. Used by pack_player.py.

The donor's sleeve is that of a hoodie: a wide smooth barrel. In front of the eyes it
has to look like cloth on an arm. This makes it narrower towards the wrist and lays it in
folds: rings where it is pushed together above the cuff, diagonal ones around the elbow,
long ones in between. The same function gives the shape and, with finer detail, the maps,
so light and shape agree.

The gloves lose the hems of the donor's half fingers and get rounder, tapering fingers.
"""

import math

import numpy as np

from hand_rig import CHAINS, INDEX, unit


def step(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def noise(q, seed):
    """Soft random numbers in space, -1..1. One blotch is about one unit wide."""
    q = np.asarray(q, float) + seed * 17.31
    i = np.floor(q).astype(np.int64)
    f = q - i
    f = f * f * (3 - 2 * f)
    out = np.zeros(len(q))
    for corner in np.ndindex(2, 2, 2):
        k = i + corner
        h = (k[:, 0] * 73856093 ^ k[:, 1] * 19349663 ^ k[:, 2] * 83492791 ^ seed * 2654435) & 0xFFFFFF
        h = (h * 1103515245 + 12345 >> 8) & 0xFFFF
        w = np.prod(np.where(corner, f, 1 - f), 1)
        out += w * (h / 32767.5 - 1)
    return out


class Sleeve:
    """One arm as a line from the shoulder over the elbow to the wrist."""

    # Where the sleeve gets narrower: along the forearm (0 elbow, 1 wrist, below 0 the
    # upper arm), and by how much. The left one stays wider: the launcher's straps are
    # made for it (src/arsenal.rs).
    NARROW = {"R": ([-1.0, -0.6, -0.1, 0.4, 0.85, 1.1], [0.82, 0.78, 0.80, 0.82, 0.78, 0.78]),
              "L": ([-1.0, -0.6, -0.1, 0.4, 0.85, 1.1], [0.84, 0.82, 0.88, 0.96, 1.0, 1.0])}

    def __init__(self, pos, s):
        self.s = s
        self.shoulder, self.elbow, self.wrist = (pos[INDEX[f"{s} {n}"]] for n in ("UpperArm", "Forearm", "Hand"))
        self.ahead = unit(self.wrist - self.elbow)
        # Folds are deepest where the arm bends: on the side of the biceps.
        self.inner = unit(np.array([0, 0, 1.0]) - self.ahead * self.ahead[2])
        self.other = np.cross(self.ahead, self.inner)

    def measure(self, p):
        """Along the forearm (0 elbow, 1 wrist), the nearest point of the bone, and the
        way out from it."""
        up = unit(self.elbow - self.shoulder)
        fore, back = (p - self.elbow) @ self.ahead, (p - self.elbow) @ up
        low = step(fore, -0.03, 0.03)[:, None]
        middle = low * (self.elbow + np.outer(fore, self.ahead)) + (1 - low) * (self.elbow + np.outer(back, up))
        out = p - middle
        r = np.linalg.norm(out, axis=1)
        return fore / np.linalg.norm(self.wrist - self.elbow), middle, out / np.maximum(r, 1e-6)[:, None], r

    def folds(self, p, fine=False):
        """Height of the cloth at some points, in metres. Rounded backs, narrow valleys.
        `fine` adds creases that are too small for the shape."""
        t, middle, out, _ = self.measure(p)
        z = t * 267  # Millimetres.
        turn = np.arctan2(out @ self.other, out @ self.inner)
        q = p * 1000
        bend = noise(q / 55, 3) * 1.5 + noise(q / 23, 5) * 0.55
        ridge = lambda x: 1 - np.abs(np.cos(x)) ** 1.6 * 1.7  # Slightly below zero in the valleys.
        # Pushed together above the cuff.
        cuff = step(t, 0.52, 0.86) * (1 - step(t, 0.93, 1.0))
        h = cuff * 2.2 * ridge(z / 15 + 0.9 * np.sin(turn + 0.6) + bend)
        # Around the elbow: a fan of folds that starts on the inner side.
        elbow = step(t, -0.42, -0.10) * (1 - step(t, 0.16, 0.48))
        inner = 0.45 + 0.55 * step(np.cos(turn), -0.5, 0.7)
        h += elbow * inner * 3.4 * ridge(z / 19 * (1 + 0.25 * np.cos(turn)) + 1.3 * np.cos(turn + 0.5) + bend * 1.2)
        # Pulled long and slanting in between.
        rest = step(t, 0.05, 0.32) * (1 - step(t, 0.66, 0.92))
        h += rest * 1.8 * ridge(turn * 1.5 + z / 47 + bend * 1.5)
        h += 1.2 * noise(q / 34, 7) * step(t, -1.0, -0.2) * (1 - step(t, 0.93, 1.0))
        if fine:
            crease = 1 - np.abs(noise(q * [1, 1, 1] / 9 + bend[:, None] * 0.6, 11))
            h += 0.5 * crease ** 6 * (0.35 + cuff + elbow) * (1 - step(t, 0.95, 1.0))
        return h / 1000

    def shape(self, p):
        """New places for the points of the sleeve."""
        t, middle, out, r = self.measure(p)
        slim = r * np.interp(t, *self.NARROW[self.s])
        # It never gets thinner than the glove's own cuff underneath.
        slim = np.where(r > 0.040, np.maximum(slim, 0.0375), np.minimum(r, slim + 0.004))
        h = self.folds(p)
        if self.s == "L":
            # Straps hold it down under the launcher.
            h = h * (1 - 0.65 * step(t, 0.25, 0.45))
        plate = 1 - 0.35 * step(t, 0.10, 0.2)
        return middle + out * (slim + h * plate)[:, None]


def sides(points, middle=0.0):
    """Which points belong to the left and to the right arm."""
    return (("L", points[:, 0] > middle), ("R", points[:, 0] <= middle))


def sleeves(pos):
    """The change of shape for refine() in pack_player.py."""
    def shape(points, bones, weights):
        out = points.copy()
        for s, own in sides(points):
            out[own] = Sleeve(pos, s).shape(points[own])
        return out
    return shape


def fingers(pos, tips):
    """The change of shape for the gloves: no hems, a taper, thicker joints.

    `tips` is the end of each finger by name."""
    def shape(points, bones, weights):
        out = points.copy()
        total = np.zeros((len(points), len(INDEX)))
        np.put_along_axis(total, bones, weights / 255, 1)
        for s in "LR":
            for f, chain in enumerate(CHAINS):
                own = total[:, [INDEX[f"{s} {n}"] for n in chain]].sum(1)
                joint = [pos[INDEX[f"{s} {n}"]] for n in chain] + [tips[f"{s} {f}"]]
                rows = np.where(own > 0.02)[0]
                p = points[rows]
                # Along the finger, bone after bone: 1.4 is the second bone, 0.4 of its
                # length from the middle joint.
                best, along, middle = np.full(len(p), 9.0), np.zeros(len(p)), np.zeros((len(p), 3))
                for k, (a, b) in enumerate(zip(joint, joint[1:])):
                    d = b - a
                    t = (p - a) @ d / (d @ d)
                    t = np.clip(t, 0 if k else -1, 1)
                    spot = a + t[:, None] * d
                    far = np.linalg.norm(p - spot, axis=1)
                    near = far < best
                    best[near], along[near], middle[near] = far[near], k + t[near], spot[near]
                out_ = p - middle
                r = np.linalg.norm(out_, axis=1)
                # The flesh is not centred on the bone: more of it is on the palm side.
                # Find its middle at every place along the finger.
                off = np.zeros_like(p)
                for i, a in enumerate(along):
                    w = np.exp(-((along - a) / 0.16) ** 2)
                    off[i] = (out_ * w[:, None]).sum(0) / w.sum()
                way = joint[3] - joint[2]
                flat = lambda v: v - np.outer(v @ unit(way), unit(way))
                off = np.where((along > 2.4)[:, None], flat(off), off)
                side = out_ - off
                r = np.linalg.norm(side, axis=1)
                if f:
                    want = np.interp(along, [0.4, 0.75, 1.0, 1.45, 2.0, 2.4, 2.75, 3.0],
                                     [10.8, 10.3, 10.3, 9.2, 9.3, 8.6, 7.7, 6.2]) * (0, 1.0, 1.02, 0.97, 0.89)[f]
                    begin = step(along, 0.55, 1.0)
                else:
                    # The first bone of the thumb is inside the palm.
                    want = np.interp(along, [1.0, 1.5, 2.0, 2.4, 2.75, 3.0], [12.4, 10.7, 10.5, 9.6, 8.0, 6.2])
                    begin = step(along, 1.15, 1.6)
                want = want / 1000
                # The end stays as round as it is, only the hem goes.
                take = begin * (1 - step(along, 2.62, 2.92)) * step(own[rows], 0.5, 0.95)
                r_new = r + (want * 0.92 + 0.08 * r - r) * take * 0.85
                out[rows] = middle + off + side * (r_new / np.maximum(r, 1e-6))[:, None]
        return out
    return shape


def cloth(pos, where, known, images):
    """Paint the sleeves: matt cloth, dark in the valleys of the folds, worn on their
    backs. `where` says which place on the arm every pixel shows, `images` are colour and
    surface of the arms' maps."""
    paint, surface = images
    height, small = np.zeros(known.shape), np.zeros(known.shape)
    for s, own in sides(where[known]):
        sleeve = Sleeve(pos, s)
        rows, cols = (k[own] for k in np.where(known))
        p = where[rows, cols]
        big = sleeve.folds(p) * 1000
        height[rows, cols] = big
        small[rows, cols] = sleeve.folds(p, fine=True) * 1000 - big
        # Threads, uneven like anything that was worn for years.
        q = p * 1000
        small[rows, cols] += 0.10 * noise(q / 1.6, 21) + 0.16 * noise(q / 4.5, 22)
    deep = 0.50 + 0.50 * step(height, -2.0, 0.8)
    worn = step(height, 1.0, 3.4)
    old = paint[..., :3][known]
    # The scan's own light and shadow would lie across our folds. Keep only a little.
    grey = old.mean(1, keepdims=True)
    flat = grey ** 0.45 * np.median(grey[grey > 0.02]) ** 0.55
    tone = flat * deep[known][:, None] * (1 + 0.35 * worn[known][:, None])
    paint[..., :3][known] = tone * np.array([0.93, 0.97, 1.06])
    dy, dx = np.gradient(small)
    for channel, slope in ((3, -dx), (1, dy)):
        was = surface[..., channel] - 0.5
        surface[..., channel][known] = np.clip(0.5 + was * 0.62 + np.clip(slope * 0.75, -0.5, 0.5) * 0.5, 0.1, 0.9)[known]
    # Above 0.95 cloth soaks up the rain instead of shining with it, see actor.frag.
    surface[..., 0][known] = np.clip(0.955 - 0.05 * worn, 0, 1)[known]
