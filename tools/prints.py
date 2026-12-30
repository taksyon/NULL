"""Flat things for the packs of furniture: signs, posters, stains, drawings on the floor.

tools/extras.py asks here for every entry of assets/extras/LANE.json that has a "print". Such an
entry is a rectangle cut from a picture in assets/extras/textures/, for example

    "name_a": {"print": "under_signs", "cut": [0, 0, 1024, 176], "size": [2.7, 0.46], "thick": 0.015}

    cut     left, top, width and height in pixels of the picture, which is 1024 by 1024
    size    width and height in metres
    lies    true for something on the floor
    thick   metres: enamel, a board, a box
    curl    metres: how far paper has come off the wall at its corners
    lift    metres in front of the wall, if 0.006 is not enough: paint on ribbed steel

The pictures are drawn by a tool of their own (tools/draw_under.py) and are part of the
repository, so nobody has to draw them again.
"""
import math
from pathlib import Path

FOLDER = Path(__file__).resolve().parents[1] / "assets" / "extras"
PIXELS = 1024


def shape(name, w):
    """One print in the form `pack_clutter.shape` returns."""
    sheet, (left, top, wide_px, tall_px), (wide, tall) = w["print"], w["cut"], w["size"]
    mat = {"name": sheet, "alphaMode": "MASK", "cavities": False, "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicRoughnessTexture": {"index": 1}}}
    # The second picture says how dull it is.
    doc = {"textures": [{"source": 0}, {"source": 1}], "images": [{"uri": f"{sheet}.png"}, {"uri": f"{sheet}_finish.png"}]}
    thick, curl = w.get("thick", 0.0) + w.get("lift", 0.006) - 0.006, w.get("curl", 0.0)
    box = w.get("thick", 0.0) > 0
    n, m = (10, 12) if curl else (1, 1)
    points, normals, uv, order = [], [], [], []

    def lift(s, t):
        """How far a point is off the wall, by its distance to two of the corners."""
        if not curl:
            return 0.006 + thick
        low = max(0.0, 1 - math.hypot((s - 1) * wide, t * tall) / (0.42 * wide))
        high = max(0.0, 1 - math.hypot(s * wide, (1 - t) * tall) / (0.3 * wide))
        wave = 0.0035 * (1 + math.sin(s * 9 + t * 4) * math.sin(t * 7))
        return 0.004 + wave + curl * low ** 1.6 + 0.6 * curl * high ** 1.6

    def place(s, t):
        return [(s - 0.5) * wide, (t - 0.5) * tall, lift(s, t)]

    def cut(s, t):
        edge = 1.0
        return ((left + edge + s * (wide_px - 2 * edge)) / PIXELS, (top + edge + (1 - t) * (tall_px - 2 * edge)) / PIXELS)

    for j in range(m + 1):
        for i in range(n + 1):
            s, t, e = i / n, j / m, 1e-3
            points.append(place(s, t))
            dx, dy = ((lift(s + e, t) - lift(s - e, t)) / (2 * e * wide), (lift(s, t + e) - lift(s, t - e)) / (2 * e * tall)) if curl else (0, 0)
            long = math.sqrt(dx * dx + dy * dy + 1)
            normals.append([-dx / long, -dy / long, 1 / long])
            uv.append(cut(s, t))
    for j in range(m):
        for i in range(n):
            a = j * (n + 1) + i
            order += [a, a + 1, a + n + 2, a, a + n + 2, a + n + 1]
    if box:
        # The four narrow sides show the colour of the rim.
        for (s0, t0), (s1, t1), side in [((0, 0), (1, 0), [0, -1, 0]), ((1, 0), (1, 1), [1, 0, 0]), ((1, 1), (0, 1), [0, 1, 0]), ((0, 1), (0, 0), [-1, 0, 0])]:
            a = len(points)
            for s, t, z in [(s0, t0, 0.0), (s1, t1, 0.0), (s1, t1, 0.006 + thick), (s0, t0, 0.006 + thick)]:
                points.append([(s - 0.5) * wide, (t - 0.5) * tall, z])
                normals.append(side)
                uv.append(cut(min(max(s, 0.004), 0.996), min(max(t, 0.01), 0.99)))
            order += [a, a + 1, a + 2, a, a + 2, a + 3]
    if w.get("lies"):
        # Laid down: what was up on the picture points north.
        points = [[x, z, -y] for x, y, z in points]
        normals = [[x, z, -y] for x, y, z in normals]
    low, high = ([f(p[k] for p in points) for k in range(3)] for f in (min, max))
    if w.get("lies"):
        low[1] = 0.0
    else:
        low[2] = 0.0
    return name, [(mat, points, normals, uv, order, doc)], 1, [0, 0, 0], low, high
