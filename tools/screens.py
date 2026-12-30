#!/usr/bin/env python3
"""Pictures for the big screens of the city, taken with the game's own people.

    MODE=--large dev/shot people-led-      they sit for their portraits (src/tour.rs)
    python3 tools/screens.py               shots/ -> assets/screens.bin

A screen is a wall of 160 x 240 light points, and each of them gets one shade of grey here.
Colour, movement and broken modules come from city.frag. The file is small enough to be part
of the program, so nothing has to be downloaded for it.
"""
import math
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WIDE, TALL = 160, 240

# Picture, then the middle of the part that is used, and how wide it is. In pixels of a
# picture of 2560 x 1440.
PORTRAITS = [
    ("voss", 1272, 690, 380),
    ("voss-shut", 1272, 690, 380),
    ("voss-near", 1250, 666, 262),
    ("woman", 1272, 712, 290),
    ("woman-shut", 1272, 712, 290),
    ("clerk", 1240, 716, 293),
    ("hood", 1262, 706, 420),
]
# The wall of faces: three next to each other, four above each other. Two have no signal.
FACES = [
    ("clerk", 1240, 697, 302), ("face-b", 1260, 610, 340), ("face-f", 1268, 666, 300),
    ("face-a", 1272, 624, 391), None, ("woman", 1272, 694, 302),
    ("face-c", 1258, 634, 330), ("hood", 1258, 652, 380), ("voss", 1272, 660, 370),
    ("face-d", 1286, 624, 300), ("face-e", 1274, 620, 380), None,
]


def grey(name, x, y, wide, size):
    """A part of a picture as rows of numbers from 0 to 1, with more contrast than life."""
    w, h = size
    tall = round(wide * h / w)
    out = subprocess.run(
        ["magick", ROOT / f"shots/tour-people-led-{name}.jpg", "-crop",
         f"{wide}x{tall}+{x - wide // 2}+{y - tall // 2}", "+repage", "-colorspace", "Gray",
         "-filter", "Lanczos", "-resize", f"{w}x{h}!", "-unsharp", "0x1.0+0.8+0", "-level", "7%,80%",
         "-depth", "8", "gray:-"], check=True, stdout=subprocess.PIPE).stdout
    assert len(out) == w * h, name
    return [[out[r * w + c] / 255 for c in range(w)] for r in range(h)]


def portrait(name, x, y, wide):
    rows = grey(name, x, y, wide, (WIDE, TALL))
    # Somebody has cut the background away: it falls off into black around the head.
    for r, row in enumerate(rows):
        for c in range(WIDE):
            u, v = (c + 0.5) / WIDE - 0.5, (r + 0.5) / TALL - 0.46
            far = math.hypot(u / 0.54, v / (0.46 if v < 0 else 0.80))
            row[c] *= 1 - min(max((far - 0.72) / 0.36, 0), 1) ** 1.5 * 0.95
    return rows


def wall():
    rows = [[0.0] * WIDE for _ in range(TALL)]
    for n, face in enumerate(FACES):
        x0, x1 = round(n % 3 * WIDE / 3) + 1, round((n % 3 + 1) * WIDE / 3) - 1
        y0, y1 = n // 3 * TALL // 4 + 1, (n // 3 + 1) * TALL // 4 - 1
        part = grey(*face, (x1 - x0, y1 - y0)) if face else None
        for r in range(y0, y1):
            for c in range(x0, x1):
                rows[r][c] = part[r - y0][c - x0] if part else 0.05
    return rows


def main():
    layers = [portrait(*p) for p in PORTRAITS] + [wall()]
    data = bytearray()
    for rows in layers:
        # From the bottom up, as OpenGL wants it.
        for row in reversed(rows):
            data += bytes(min(255, max(0, round(x * 255))) for x in row)
    target = ROOT / "assets/screens.bin"
    target.write_bytes(data)
    print(f"{target.relative_to(ROOT)}: {len(layers)} pictures, {len(data)} bytes")


if __name__ == "__main__":
    main()
