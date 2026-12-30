"""Hands with five real fingers, for the arms in front of the camera.

The people of the game share a skeleton with six finger bones per hand (BONES in
actor_rig.py): thumb, index finger, and one claw for the other three. That is fine at
some distance. The first-person arms (suit_arms.nac) have all fifteen joints of each
hand. This file knows those joints and has the tools to pose them.

Everything about a hand is measured in the hand's own directions, from the wrist:

    along   towards the knuckle of the middle finger
    side    towards the thumb
    palm    out of the palm

They are the same for both hands. A pose of the fingers (a `Grip`) made for one hand
therefore fits the other one, mirrored.

How to pose a hand:

    arms = Arms()                      the packed mesh and its skeleton
    g = arms.fingers(cascade((12, 30), (20, 42)), spread=4, thumb=(10, 0, 5, 10))
    g = arms.wrap(arms.bar(0.0175))    closed around a ladder rung 3.5 cm thick
    p = arms.stand(stand)              a pose of the shared skeleton, with real fingers
    p.fingers("L", g)                  put the fingers on the left hand of a pose
    p.fingers("L", g, 0.5)             or half of the way there

Angles are what they are on your own hand: 0 is a straight finger in line with the palm,
90 a joint bent at a right angle. The order is always knuckle, middle joint, last joint,
and index, middle, ring, little finger.

To see a hand without starting the game, from four sides:

    blender -b --factory-startup --disable-autoexec -P tools/hand_view.py -- rest

What to look out for:
    A hand at rest is never even. The index finger is bent least, the little finger most:
    use cascade() instead of four equal fingers.
    The last joint cannot bend alone. It follows the middle joint at about two thirds.
    The skin is stretched between joints, it does not know about muscles. Beyond about
    110 degrees a joint starts to look like a folded hose.
"""

import math
from pathlib import Path
import struct

import numpy as np

import actor_rig
from actor_rig import BONES, Pose, Skeleton, between, matrix, nlerp, quat, turn, unit

ARMS = Path(__file__).resolve().parents[1] / "assets/packed/suit_arms.nac"

# The three joints of every finger, thumb first. The names are those of the donor's rig.
CHAINS = [(f"Finger{f}", f"Finger{f}1", f"Finger{f}2") for f in range(5)]
THUMB, INDEX_FINGER, MIDDLE, RING, LITTLE = range(5)
# Joints the shared skeleton does not have. They come after its 34 bones.
# src/arms.rs has the same list.
NEW = [n for chain in CHAINS for n in chain if f"L {n}" not in actor_rig.INDEX]
JOINTS = BONES + [f"{s} {n}" for s in "LR" for n in NEW]
INDEX = {n: i for i, n in enumerate(JOINTS)}
PARENT = dict(actor_rig.PARENT)
for _s in "LR":
    for _chain in CHAINS:
        for _bone, _up in zip(_chain, ("Hand", *_chain)):
            PARENT[f"{_s} {_bone}"] = f"{_s} {_up}"
PARENTS = [-1 if PARENT[n] is None else INDEX[PARENT[n]] for n in JOINTS]
assert all(p < i for i, p in enumerate(PARENTS)), "parents must come first"

ALONG, SIDE, PALM = np.eye(3)
# How deep the glove may sink into something hard, in metres. Leather gives a little.
GIVE = 0.0012
# How much each finger takes part when the hand is spread.
FAN = (0.6, 0.0, -0.5, -1.1)


def bone(name):
    """Index of the joint that moves the points weighted to the donor's `name`."""
    n = name.removeprefix("Bip01 ").replace("Nub", "2")
    return INDEX[n] if n in INDEX else actor_rig.runtime_bone(name)


# ---------------------------------------------------------------- finger angles


def cascade(knuckle, middle, tip=2 / 3):
    """Angles for four fingers, from the index finger to the little finger.

    `knuckle` and `middle` are pairs: how far the index and the little finger are bent
    at that joint. The two in between follow. `tip` is the share of the middle joint
    that the last joint takes over.
    """
    out = []
    for t in (0.0, 0.36, 0.70, 1.0):
        k, m = (a + (b - a) * t for a, b in (knuckle, middle))
        out.append((k, m, m * tip))
    return out


class Grip:
    """The fingers of one hand: how far every joint is turned away from the unposed
    glove, as a rotation in the hand's own directions."""

    def __init__(self, turns):
        self.turns = turns  # Name of the joint without "L" or "R": 3x3 matrix.

    def mix(self, other, t):
        """Something between two grips."""
        return Grip({n: matrix(nlerp(quat(m), quat(other.turns[n]), t)) for n, m in self.turns.items()})

    def __repr__(self):
        return f"Grip({', '.join(self.turns)})"

    def with_finger(self, f, other):
        """This hand with one finger of another grip. 0 is the thumb, 4 the little finger."""
        return Grip({n: (other if n in CHAINS[f] else self).turns[n] for n in self.turns})


class ArmPose(Pose):
    """A pose of the arms' own skeleton. `arms` is where the fingers were measured."""

    arms = None

    def copy(self):
        p = super().copy()
        p.arms = self.arms
        return p

    def fingers(self, s, grip, amount=1.0):
        """Put the fingers of hand s into a grip, or part of the way there."""
        axes, rot = self.arms.axes[s], self.arms.rot
        up = np.eye(3)
        for chain in CHAINS:
            before, above = up, rot[INDEX[f"{s} Hand"]]
            for n in chain:
                i = INDEX[f"{s} {n}"]
                now = axes @ grip.turns[n] @ axes.T
                goal = quat((before @ above).T @ (now @ rot[i]))
                self.q[i] = nlerp(self.q[i], goal, amount)
                before, above = now, rot[i]

    def fist(self, s, degrees, thumb=25):
        raise TypeError("the arms have real fingers: use fingers(s, grip)")


# ---------------------------------------------------------------------- shapes
#
# Things to hold on to, in the hand's own directions and in metres. depth() says how far
# the deepest of some points is inside; below zero it is the distance.


class Bar:
    """A long round or oval bar: a handle, a rung, a pipe."""

    def __init__(self, at, axis, half):
        """`at` is the middle, `axis` the way the bar runs. `half` is half the thickness,
        out of the palm and along the hand. One number for a round bar."""
        self.at, self.axis = np.asarray(at, float), unit(axis)
        self.half = np.broadcast_to(half, 2).astype(float)
        self.up = unit(PALM - self.axis * (self.axis @ PALM))
        self.across = np.cross(self.axis, self.up)

    def depth(self, q):
        q = np.atleast_2d(q) - self.at
        x, z = np.abs(q @ self.up), np.abs(q @ self.across)
        r = np.hypot(x / self.half[0], z / self.half[1])
        thick = np.where(x > z, *self.half)
        return float(((1 - r) * thick).max())

    def outline(self):
        """Triangles for hand_view.py."""
        a = np.linspace(0, math.tau, 25)
        ring = np.outer(np.cos(a), self.up * self.half[0]) + np.outer(np.sin(a), self.across * self.half[1])
        ends = [self.at + self.axis * z + ring for z in (-0.09, 0.09)]
        caps = [(self.at + self.axis * z, e[i], e[i + 1]) for z, e in zip((-0.09, 0.09), ends) for i in range(24)]
        return caps + [t for i in range(24) for t in ((ends[0][i], ends[0][i + 1], ends[1][i + 1]),
                                                      (ends[0][i], ends[1][i + 1], ends[1][i]))]


class Edge:
    """The edge of a roof or a crate: solid behind two faces that meet at a corner."""

    def __init__(self, at, top, front):
        """`at` is a point on the corner, `top` and `front` point out of the two faces."""
        self.at, self.top, self.front = np.asarray(at, float), unit(top), unit(front)

    def depth(self, q):
        q = np.atleast_2d(q) - self.at
        return float((-np.maximum(q @ self.top, q @ self.front)).max())

    @property
    def axis(self):
        return unit(np.cross(self.top, self.front))

    def outline(self):
        a = self.axis * 0.09
        out = []
        for n, other in ((self.top, self.front), (self.front, self.top)):
            into = -unit(other - n * (n @ other)) * 0.10
            p = [self.at - a, self.at + a, self.at + a + into, self.at - a + into]
            out += [(p[0], p[1], p[2]), (p[0], p[2], p[3])]
        return out


# ------------------------------------------------------------------------ arms


class Arms:
    """The packed arms: mesh, skeleton, and both hands measured."""

    def __init__(self, path=ARMS):
        data = Path(path).read_bytes()
        points, corners, bones, *_ = struct.unpack_from("<6I", data, 4)
        if data[:4] != b"NAC2" or bones != len(JOINTS):
            raise SystemExit(f"{path} has no real fingers yet. Build it first: pack_player.py ... arms")
        self.hip, _ = struct.unpack_from("<2f", data, 28)
        rig = np.frombuffer(data, "<f4", bones * 15, 36).reshape(bones, 15).astype(float)
        # Lengths are those of the player's body, in metres.
        self.rot, self.pos = rig[:, :9].reshape(-1, 3, 3), rig[:, 9:12]
        at = 36 + bones * 60
        chains, links = struct.unpack_from("<2I", data, at)
        at += 8 + chains * (links + 1) * 12
        raw = np.frombuffer(data, np.dtype([("f", "<f4", 8), ("j", "u1", 4), ("w", "u1", 4), ("t", "u1", 4)]), points, at)
        self.points, self.normals = raw["f"][:, :3].astype(float), raw["f"][:, 3:6].astype(float)
        self.joints, self.weights, self.tint = raw["j"].astype(int), raw["w"] / 255.0, raw["t"]
        self.tris = np.frombuffer(data, "<u4", corners, at + points * 44).reshape(-1, 3)
        # Directions of each hand as the columns of a matrix. The left one is a mirror
        # image, which is why grips fit both.
        self.wrist, self.axes = {}, {}
        for s in "LR":
            wrist, index, middle = (self.pos[INDEX[f"{s} {n}"]] for n in ("Hand", "Finger1", "Finger2"))
            along = unit(middle - wrist)
            side = unit((index - middle) - along * ((index - middle) @ along))
            palm = np.cross(along, side) if s == "L" else np.cross(side, along)
            self.wrist[s], self.axes[s] = wrist, np.stack([along, side, palm], 1)
        self.measure()

    def measure(self):
        """Joints, bend and skin of the unposed fingers. Both hands are alike, so the
        right one stands for both."""
        s = "R"
        place = lambda p: (p - self.wrist[s]) @ self.axes[s]
        self.joint = {n: place(self.pos[INDEX[f"{s} {n}"]]) for chain in CHAINS for n in chain}
        strongest = np.take_along_axis(self.joints, self.weights.argmax(1)[:, None], 1)[:, 0]
        held = self.weights.max(1) > 0.5
        bare = self.tint[:, 3] == 0  # Without the armour.
        self.flesh = {n: place(self.points[held & bare & (strongest == INDEX[f"{s} {n}"])])
                      for n in [*self.joint, "Hand"]}
        self.tip, self.straight = {}, {}
        for f, chain in enumerate(CHAINS):
            last = self.joint[chain[2]]
            way = unit(last - self.joint[chain[1]])
            skin = self.flesh[chain[2]]
            self.tip[f] = last + way * ((skin - last) @ way).max()
            if f == THUMB:
                continue
            # A straight finger lies in the plane of the palm. `axis` is what it bends
            # about. The unposed finger is bent a little: take that away first.
            ends = [self.joint[n] for n in chain] + [self.tip[f]]
            first = ends[1] - ends[0]
            way = unit(first - PALM * (first @ PALM))
            axis = np.cross(way, PALM)
            bent = [math.degrees(math.atan2((b - a) @ PALM, (b - a) @ way)) for a, b in zip(ends, ends[1:])]
            self.straight[f] = (axis, bent)
        a, b, c = (self.joint[n] for n in CHAINS[THUMB])
        self.thumb_axis = unit(np.cross(b - a, self.tip[THUMB] - c))

    # ------------------------------------------------------------------- fingers

    def finger(self, f, angles, spread=0.0, axis=None):
        """Turns of one finger's three joints. `axis` replaces the one it bends about."""
        own, bent = self.straight[f]
        axis = own if axis is None else axis
        fan = turn(np.cross(ALONG, SIDE), spread)
        out, total = {}, 0.0
        for n, angle, was in zip(CHAINS[f], angles, bent):
            total += angle
            out[n] = fan @ turn(axis, total) @ turn(own, -was)
        return out

    def thumb(self, over=0.0, away=0.0, middle=0.0, tip=0.0):
        """Turns of the thumb's joints, away from the unposed glove: `over` sweeps it in
        front of the palm, `away` spreads it from the index finger, `middle` and `tip`
        bend its two outer joints."""
        root = turn(np.cross(SIDE, PALM), over) @ turn(np.cross(ALONG, SIDE), away)
        a, b, c = CHAINS[THUMB]
        return {a: root, b: root @ turn(self.thumb_axis, middle), c: root @ turn(self.thumb_axis, middle + tip)}

    def fingers(self, angles, spread=0.0, thumb=(0, 0, 0, 0)):
        """A whole hand from angles, see cascade(). `spread` fans the fingers out, in
        degrees between neighbours, more or less. `thumb` as in thumb()."""
        out = self.thumb(*thumb)
        fan = np.broadcast_to(spread, 4) if np.ndim(spread) else np.multiply(FAN, spread)
        for f, (a, k) in enumerate(zip(angles, fan), 1):
            out |= self.finger(f, a, k)
        return Grip(out)

    def spots(self, turns, f):
        """Where the joints and the tip of a finger are after some turns."""
        chain = CHAINS[f]
        ends = [self.joint[n] for n in chain] + [self.tip[f]]
        out = [ends[0]]
        for n, a, b in zip(chain, ends, ends[1:]):
            out.append(out[-1] + turns[n] @ (b - a))
        return out

    def skin(self, turns, f):
        """The points of a finger's three parts after some turns."""
        spots = self.spots(turns, f)
        return [(self.flesh[n] - self.joint[n]) @ turns[n].T + at for n, at in zip(CHAINS[f], spots)]

    # ---------------------------------------------------------------- holding on

    def bar(self, half, slant=0.0, at=0.076, lift=None):
        """A bar that lies on the palm. `half` is half its thickness, a pair for an oval
        one, see Bar. `at` is how far from the wrist. `slant` tilts it: 0 is straight
        across the hand, 0.24 the diagonal of a sword. `lift` is the way from the bones
        to the middle of the bar. Without it, the bar is put right on the skin."""
        axis = unit(ALONG * slant + SIDE)
        make = lambda up: Bar(ALONG * at + PALM * up, axis, half)
        if lift is None:
            low, high = 0.0, 0.2
            palm = self.flesh["Hand"]
            for _ in range(30):
                lift = (low + high) / 2
                low, high = (lift, high) if make(lift).depth(palm) > GIVE else (low, lift)
        return make(lift)

    def wrap(self, shape, thumb=True, square=0.55, loose=0.0, goal=None):
        """Close the hand around a shape until the skin touches it, without going in.

        `square` is how much the fingers turn to meet the bar at a right angle. `loose`
        opens every joint again by a few degrees. `thumb` False leaves the thumb as it
        is in the unposed glove. `goal` is where its tip should go, otherwise it closes
        the ring from the other side.
        """
        out, before = {}, None
        for f in (MIDDLE, INDEX_FINGER, RING, LITTLE):
            own = self.straight[f][0]
            along = shape.axis * np.sign(shape.axis @ own)
            axis = unit(own * (1 - square) + along * square)

            def angles(best):
                """Knuckle and middle joint, and the share of it the last joint takes."""
                return best[0], best[1], best[1] * best[2]

            def cost(best):
                turns = self.finger(f, angles(best), axis=axis)
                # Millimetres of air between the skin and the shape, most of all at the
                # last two parts. The joints should share the work.
                bad = 0.003 * max(0, 0.35 - best[2], best[2] - 0.95) + 1e-3 * abs(best[2] - 0.66)
                bad += 1e-3 * max(0, -15 - best[0], best[0] - 92, -best[1], best[1] - 112)
                # Fingers side by side do much the same.
                bad += 8e-5 * sum(max(0, abs(a - b) - 12) for a, b in zip(best, before or best))
                for k, skin in enumerate(self.skin(turns, f)):
                    gap = GIVE - shape.depth(skin)
                    bad += gap * (0.5, 1, 2)[k] if gap > 0 else -12 * gap
                return bad

            best = min(((a, b, c) for a in range(-10, 95, 7) for b in range(0, 113, 7) for c in (0.4, 0.66, 0.9)), key=cost)
            for step in ((4, 4, 0.1), (4, 4, 0.1), (2, 2, 0.05), (2, 2, 0.05), (1, 1, 0.03), (1, 1, 0.03)):
                best = min((tuple(x + (i - 1) * s for x, i, s in zip(best, near, step))
                            for near in np.ndindex(3, 3, 3)), key=cost)
            print(f"  finger {f}: {[round(a) for a in angles(best)]} degrees, {cost(best) * 1000:.1f} mm off")
            out |= self.finger(f, [a - loose for a in angles(best)], axis=axis)
            before = before if f == INDEX_FINGER else best
        out |= self.close_thumb(shape, out, goal) if thumb else self.thumb()
        return Grip(out)

    def close_thumb(self, shape, fingers, goal=None):
        """Bring the thumb round the other side, until it rests on the shape or on the
        fingers. Bones are treated as rods: a finger is about 8 mm thick on each side."""
        rods = []
        for f in (INDEX_FINGER, MIDDLE, RING, LITTLE):
            spots = self.spots(fingers, f)
            rods += list(zip(spots, spots[1:]))
        a = np.array([r[0] for r in rods])
        way = np.array([r[1] for r in rods]) - a
        long = (way * way).sum(1)
        if goal is None:
            # On top of the first two fingers, where they come round the bar. A thumb
            # does not get that far around a pipe: it lies on it, pointing to the side.
            goal = (self.spots(fingers, 1)[2] + self.spots(fingers, 2)[2]) / 2 + PALM * 0.012
            half = getattr(shape, "half", (0, 0))[1]
            if half > 0.03:
                goal = self.joint["Finger0"] + unit(ALONG * 0.55 + SIDE + PALM * 0.12) * 0.084
        thick = 0.0085 + 0.0095

        def cost(angles):
            turns = self.thumb(*angles)
            spots = self.spots(turns, THUMB)
            bad = 0.25 * np.linalg.norm(spots[3] - goal) + 2e-6 * abs(angles[1]) + 2e-6 * abs(angles[3] - angles[2])
            for k, skin in enumerate(self.skin(turns, THUMB)):
                gap = GIVE - shape.depth(skin)
                if k:
                    rod = spots[k] + np.outer(np.linspace(0.1, 0.92, 5), spots[k + 1] - spots[k])
                    d = rod[:, None] - a
                    t = np.clip((d * way).sum(2) / long, 0, 1)
                    near = np.linalg.norm(d - t[..., None] * way, axis=2).min() - thick
                    bad += 9 * max(0, -near) + 0.6 * max(0, min(gap, near))
                    # Nor may it go through the palm.
                    bad += 9 * max(0, 0.017 - rod[:, 2].min()) * (rod[:, 1].min() < 0.024)
                bad += (9 if k else 1.5) * max(0, -gap)  # The ball of the thumb is soft.
            # What a thumb can do.
            reach = zip(angles, (-15, -45, -15, -15), (95, 50, 50, 75))
            return bad + sum(0.001 * max(0, low - a, a - high) for a, low, high in reach)

        # Several good beginnings, because the best one often leads to a dead end.
        start = sorted(((a, b, c, d) for a in range(-15, 100, 15) for b in range(-45, 52, 16)
                        for c in range(-15, 50, 16) for d in range(-15, 75, 22)), key=cost)[:60:12]

        def better(best):
            for step in ((7, 7, 7, 8), (7, 7, 7, 8), (3, 3, 3, 4), (3, 3, 3, 4), (1, 1, 1, 2), (1, 1, 1, 2)):
                best = min((tuple(x + (i - 1) * s for x, i, s in zip(best, near, step))
                            for near in np.ndindex(3, 3, 3, 3)), key=cost)
            return best

        best = min((better(s) for s in start), key=cost)
        print(f"  thumb: {best} degrees, {cost(best) * 1000:.1f}")
        return self.thumb(*best)

    # --------------------------------------------------------------------- poses

    def stand(self, pose):
        """A pose of the shared skeleton as one of the arms, with unposed fingers."""
        rig = Skeleton(self.rot, self.pos / self.hip, INDEX, PARENTS)
        rest = [quat(self.rot[i] if p < 0 else self.rot[p].T @ self.rot[i]) for i, p in enumerate(PARENTS)]
        out = ArmPose(rig, [*pose.q, *rest[len(BONES):]], pose.root)
        out.arms = self
        return out

    def pose_skin(self, pose):
        """All points of the mesh in a pose, as the graphics card will place them, and
        their normals. In metres, the pelvis where the pose has it."""
        rot, pos = pose.world()
        turns = np.einsum("nij,nkj->nik", rot, self.rot)
        away = pos * self.hip - np.einsum("nij,nj->ni", turns, self.pos)
        p = np.einsum("vkij,vj->vki", turns[self.joints], self.points) + away[self.joints]
        n = np.einsum("vkij,vj->vki", turns[self.joints], self.normals)
        w = self.weights[..., None]
        return (p * w).sum(1), unit_rows((n * w).sum(1))


def unit_rows(v):
    return v / np.maximum(1e-9, np.linalg.norm(v, axis=1, keepdims=True))
