"""Rounder outlines for photographed people.

The scans of Rocketbox have about six thousand triangles each, and one sees it: skulls,
shoulders and collars have corners. Every edge that bends gets a new point in its middle,
lifted onto the round surface that the light directions at both ends describe. Flat cloth
stays as it is, so a person grows to about twice as many triangles and not to four times.
Whoever stands far away is still drawn with the old ones.

Hair of the scans is a scalp with sheets of paper on it that carry pictures of strands. Many
sheets dip into the scalp and come out again, which leaves slits and flaps. `comb` lays them on
top of it, one on the other.

Used by pack_actors.py and pack_guards.py.
"""

import numpy as np


def share_out(names, amounts):
    """The four strongest bones and their weights as bytes that make 255 together."""
    share = {}
    for bone, w in zip(names, amounts):
        share[int(bone)] = share.get(int(bone), 0) + float(w)
    top = sorted(share.items(), key=lambda t: -t[1])[:4]
    top += [(0, 0)] * (4 - len(top))
    w = np.array([t[1] for t in top], float)
    w = np.floor(w / w.sum() * 255)
    w[0] += 255 - w.sum()
    return tuple(t[0] for t in top), tuple(int(k) for k in w)


def places(corners):
    """The number of the place where each corner is. Corners with different light directions or
    different places in the picture often share one, and cracks would open if they moved apart."""
    names = {}
    return [names.setdefault(tuple(p), len(names)) for p in np.round([k[:3] for k in corners], 5)]


def split(corners, faces, middle):
    """Cut every edge in two for which `middle(a, b)` knows a new place, and return the new
    faces. It has to give the same answer for both directions of an edge.

    A corner is a list that begins with position, light direction and place in the picture
    (8 numbers), then 4 bones and 4 weights, then whatever its owner needs."""
    made, out = {}, []

    def new(a, b):
        key = (min(a, b), max(a, b))
        if key not in made:
            p, q = corners[a], corners[b]
            n = np.array(p[3:6]) + np.array(q[3:6])
            n /= max(1e-9, np.linalg.norm(n))
            bones, weights = share_out((*p[8:12], *q[8:12]), (*p[12:16], *q[12:16]))
            uv = [(p[6] + q[6]) / 2, (p[7] + q[7]) / 2]
            rest = [(x + y) // 2 for x, y in zip(p[16:], q[16:])]
            corners.append((*middle(a, b), *n, *uv, *bones, *weights, *rest))
            made[key] = len(corners) - 1
        return made[key]
    for f in faces:
        cut = [middle(f[i], f[(i + 1) % 3]) is not None for i in range(3)]
        count = sum(cut)
        if count == 0:
            out.append(list(f))
            continue
        # Turn the triangle so that the cut edges come first.
        k = cut.index(True) if count < 3 else 0
        if count == 2:
            k = (cut.index(False) + 1) % 3
        a, b, d = (f[(k + i) % 3] for i in range(3))
        m = new(a, b)
        if count == 1:
            out += [[a, m, d], [m, b, d]]
        elif count == 2:
            n = new(b, d)
            out += [[m, b, n], [a, m, n], [a, n, d]]
        else:
            n, o = new(b, d), new(d, a)
            out += [[a, m, o], [m, b, n], [o, n, d], [m, n, o]]
    return out


def round_off(corners, faces, least=0.0013):
    """Add corners to `corners` and return the new faces. `least` says how far, in metres, the
    middle of an edge has to rise before it gets a corner of its own."""
    at = np.array([k[:3] for k in corners], float)
    place = places(corners)
    total = np.zeros((max(place) + 1, 3))
    np.add.at(total, place, np.array([k[3:6] for k in corners], float))
    shared = (total / np.maximum(1e-9, np.linalg.norm(total, axis=1, keepdims=True)))[place]
    middles = {}

    def middle(a, b):
        key = (min(place[a], place[b]), max(place[a], place[b]))
        if key not in middles:
            i, j = (a, b) if place[a] <= place[b] else (b, a)
            d = at[j] - at[i]
            bend = ((d @ shared[j]) * shared[j] - (d @ shared[i]) * shared[i]) / 8
            # Hard corners of buckles and soles are meant to be hard.
            hard = shared[i] @ shared[j] < 0.25 or np.linalg.norm(bend) > 0.35 * np.linalg.norm(d)
            middles[key] = None if hard or np.linalg.norm(bend) < least else (at[i] + at[j]) / 2 + bend
        return middles[key]
    return split(corners, faces, middle)


# Sheets of hair closer to the scalp than this lie on it, in metres.
CLOSE = 0.014


def comb(corners, faces, border):
    """Lay every sheet of hair that is close to the scalp onto it, and return the new faces.
    `border` is the width of a square in the picture: the head has the second one, the sheets
    are to the right of it."""
    from mathutils import Vector
    from mathutils.bvhtree import BVHTree
    from mathutils.geometry import barycentric_transform

    kind = [corners[f[0]][6] / border for f in faces]
    scalp = [tuple(f) for f, k in zip(faces, kind) if 1 < k <= 2]
    hair = [f for f, k in zip(faces, kind) if k > 2]
    rest_ = [f for f, k in zip(faces, kind) if k <= 2]
    if not scalp or not hair:
        return faces
    at = [Vector(k[:3]) for k in corners]
    tree = BVHTree.FromPolygons(at, scalp)
    place = places(corners)
    total = {}
    for k, p in zip(corners, place):
        total[p] = total.get(p, Vector((0, 0, 0))) + Vector(k[3:6])
    round_ = [total[p].normalized() for p in place]

    def below(p):
        """The scalp below a place: where, which way is out, and how high the place is."""
        ground, out, face, far = tree.find_nearest(p)
        high = far if (p - ground).dot(out) > 0 else -far
        a, b, c = scalp[face]
        out = barycentric_transform(ground, at[a], at[b], at[c], round_[a], round_[b], round_[c])
        return ground, out.normalized(), high

    # Small enough to follow the skull. An edge that runs from border to border is cut as well:
    # with a corner in its middle a sheet has an inside, and can grow thin towards its border
    # (`fray` in actor.rs).
    for turn in range(3):
        spot = places(corners)
        here = [Vector(k[:3]) for k in corners]
        count = {}
        for f in {tuple(sorted(spot[i] for i in f)) for f in hair}:    # front and back are one
            for e in ((f[0], f[1]), (f[1], f[2]), (f[0], f[2])):
                count[e] = count.get(e, 0) + 1
        rim = {p for e, n in count.items() if n == 1 for p in e}
        close = {}

        def middle(a, b):
            key = (min(spot[a], spot[b]), max(spot[a], spot[b]))
            if key not in close:
                bare = turn == 0 and count[key] > 1 and key[0] in rim and key[1] in rim
                long = (here[a] - here[b]).length > 0.011 and all(abs(below(here[i])[2]) < CLOSE for i in (a, b))
                close[key] = (here[a] + here[b]) / 2 if bare or long else None
            return close[key]
        hair = split(corners, hair, middle)
    for i in {i for f in hair for i in f}:
        p = Vector(corners[i][:3])
        ground, out, high = below(p)
        if not -0.008 < high < CLOSE:
            continue
        # What lies deepest comes to rest a good millimetre above the skin, and the order stays.
        rest = 0.0014 + max(0, high + 0.004) * 0.3
        if high > 0.006:
            rest += (high - 0.006) / (CLOSE - 0.006) * (CLOSE - rest)
        # It also gets the light of the skull. Paper that bends its own way would show as paper.
        own = Vector(corners[i][3:6])
        n = out.lerp(own if own.dot(out) > 0 else -own, max(0, min(1, (high - 0.004) / (CLOSE - 0.004)))).normalized()
        corners[i] = (*(ground + out * rest), *n, *corners[i][6:])
    return rest_ + hair
