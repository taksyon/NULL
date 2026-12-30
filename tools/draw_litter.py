#!/usr/bin/env python3
"""Draw the paper and cardboard that lies on the streets, for tools/pack_street.py.

    tools/draw_litter.py          writes assets/source/extras/street/Litter*

A newspaper that nobody bought twice, and two pieces of a cardboard box. The cardboard is cut
out of the photograph that also wraps the boxes of the game (Poly Haven, cardboard_box_01,
CC0). The newspaper is set in the typeface of the signs. Both get creases: a crumpled sheet is
made of flat pieces that meet in straight lines, so its height is a sum of folds.
"""
import math
import random
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = (ROOT / "assets" / "source").resolve()
STORE = SOURCE / "extras" / "street"
BOLD = str(SOURCE / "fonts" / "BarlowCondensed-Bold.ttf")
PLAIN = str(SOURCE / "fonts" / "BarlowCondensed-Medium.ttf")
SIDE = 512


def run(*args):
    subprocess.run(["magick", *map(str, args)], check=True)


def grey(path, rows):
    path.write_bytes(b"P5 %d %d 255\n" % (len(rows[0]), len(rows)) + bytes(max(0, min(255, round(v))) for row in rows for v in row))


def creases(folder, seed, folds, strength):
    """A normal map of a sheet that was crumpled and trodden flat, and where its creases are."""
    dice = random.Random(seed)
    lines = []
    for _ in range(folds):
        a = dice.random() * math.tau
        lines.append((math.cos(a), math.sin(a), dice.uniform(0.1, 0.9) * SIDE, dice.uniform(0.1, 0.9) * SIDE, dice.uniform(-1, 1), dice.uniform(50, 170)))
    slopes = []
    for y in range(SIDE):
        row = []
        for x in range(SIDE):
            gx = gy = edge = 0.0
            for c, s, px, py, how, wide in lines:
                d = (x - px) * c + (y - py) * s
                along = (y - py) * c - (x - px) * s
                near = math.exp(-(along * along + d * d) / (wide * wide))
                turn = math.tanh(d / 2.5) * how * near
                gx += c * turn
                gy += s * turn
                edge += math.exp(-d * d / 3.0) * abs(how) * near
            row.append((gx, gy, edge))
        slopes.append(row)
    work = folder / "NormalGL.ppm"
    work.write_bytes(b"P6 %d %d 255\n" % (SIDE, SIDE) + bytes(max(0, min(255, round(v))) for row in slopes for gx, gy, _ in row for v in (128 - gx * strength, 128 + gy * strength, 235)))
    run(work, folder / "NormalGL.jpg")
    work.unlink()
    grey(folder / "edges.pgm", [[255 - 62 * min(1, e) for _, _, e in row] for row in slopes])


def ragged(folder, corners, seed, rough):
    """The outline: a polygon whose sides were torn and not cut."""
    dice = random.Random(seed)
    points = []
    for (x0, y0), (x1, y1) in zip(corners, corners[1:] + corners[:1], strict=True):
        steps = max(2, int(math.hypot(x1 - x0, y1 - y0) / 7))
        for k in range(steps):
            t = k / steps
            points.append(f"{x0 + (x1 - x0) * t + dice.gauss(0, rough):.1f},{y0 + (y1 - y0) * t + dice.gauss(0, rough):.1f}")
    run("-size", f"{SIDE}x{SIDE}", "xc:black", "-fill", "white", "-draw", "polygon " + " ".join(points), folder / "Opacity.jpg")


def newspaper():
    folder = STORE / "LitterNews"
    folder.mkdir(parents=True, exist_ok=True)
    creases(folder, 5, 34, 15)
    ragged(folder, [(20, 74), (494, 66), (490, 300), (505, 436), (260, 446), (22, 440), (28, 230)], 3, 1.6)
    text = ("The company said again that nobody loses what was never recorded. Residents of the lower "
            "district were asked to bring their receipts. Rain is expected until the end of the month. ") * 3
    column = lambda x, y, w, h: ["(", "-size", f"{w}x{h}", "-background", "none", "-fill", "#3a372f", "-font", PLAIN, "-pointsize", "8.5", "-interline-spacing", "-1", f"caption:{text}",
                                 "-crop", f"{w}x{h}+0+0", "+repage", ")", "-geometry", f"+{x}+{y}", "-composite"]
    line = lambda x0, y0, x1, y1: ["-draw", f"line {x0},{y0} {x1},{y1}"]
    run("-size", f"{SIDE}x{SIDE}", "xc:#aaa38f", "-gravity", "NorthWest", "-fill", "#2c2923", "-font", BOLD, "-pointsize", "39", "-annotate", "+274+84", "MERIDIAN POST",
        "-pointsize", "11", "-annotate", "+276+132", "LATE EDITION     THREE CREDITS     WEATHER: RAIN", "-stroke", "#2c2923", *line(272, 128, 492, 128), *line(272, 146, 492, 146), *line(262, 74, 262, 440), "-stroke", "none",
        "-pointsize", "27", "-annotate", "+274+152", "NOBODY REMEMBERS", "-annotate", "+274+180", "THE ELEVENTH FLOOR",
        "-pointsize", "24", "-annotate", "+36+84", "RENTS TO RISE AGAIN", "-annotate", "+36+262", "LOST AND NOT FOUND",
        *column(274, 216, 66, 220), *column(348, 326, 66, 112), *column(422, 326, 66, 112), *column(36, 116, 70, 140), *column(112, 116, 70, 140), *column(188, 116, 66, 140),
        *column(36, 296, 70, 140), *column(112, 296, 70, 140),
        # A photograph of a tower in the rain, as coarse as newsprint is.
        "(", "-size", "142x104", "gradient:#8f8b7d-#4c4940", "-fill", "#26241f", "-draw", "polygon 50,104 54,26 88,20 94,104", "-draw", "polygon 104,104 104,52 128,50 128,104", "-draw", "polygon 8,104 8,62 36,60 38,104",
        "-attenuate", "0.5", "+noise", "Gaussian", "-colorspace", "Gray", "-fill", "#b0a88f", "-tint", "60", ")", "-geometry", "+348+216", "-composite",
        "(", "-size", "66x140", "gradient:#7b7768-#58544a", "-attenuate", "0.5", "+noise", "Gaussian", "-colorspace", "Gray", ")", "-geometry", "+188+296", "-composite",
        # Soaked in places, and grey where shoes went over it.
        "(", "-size", f"{SIDE}x{SIDE}", "-seed", "11", "plasma:white-black", "-colorspace", "Gray", "-blur", "0x12", "-auto-level", "+level-colors", "#7d735f,white", ")", "-compose", "multiply", "-composite",
        "(", folder / "edges.pgm", ")", "-compose", "multiply", "-composite", "-blur", "0x0.4", folder / "Color.jpg")
    run("-size", f"{SIDE}x{SIDE}", "xc:gray(66%)", folder / "Roughness.jpg")


def cardboard(name, corners, seed):
    folder = STORE / name
    folder.mkdir(parents=True, exist_ok=True)
    photo = SOURCE / "clutter" / "cardboard_box_01" / "textures"
    xs, ys = [c[0] for c in corners], [c[1] for c in corners]
    side = max(max(xs) - min(xs), max(ys) - min(ys)) + 16
    left, top = (min(xs) + max(xs) - side) / 2, (min(ys) + max(ys) - side) / 2
    cut = ["-crop", f"{side:.0f}x{side:.0f}{left:+.0f}{top:+.0f}", "+repage", "-resize", f"{SIDE}x{SIDE}!"]
    k = SIDE / side
    ragged(folder, [((x - left) * k, (y - top) * k) for x, y in corners], seed, 1.1)
    run(photo / "cardboard_box_01_diff_1k.jpg", *cut, "-modulate", "78,80", "(", "-size", f"{SIDE}x{SIDE}", "-seed", seed, "plasma:white-black", "-colorspace", "Gray", "-blur", "0x14", "-auto-level", "+level-colors", "#5f5342,white", ")", "-compose", "multiply", "-composite", folder / "Color.jpg")
    run(photo / "cardboard_box_01_nor_gl_1k.jpg", *cut, folder / "NormalGL.jpg")
    run(photo / "cardboard_box_01_arm_1k.jpg", *cut, "-channel", "G", "-separate", folder / "Roughness.jpg")


def leaves():
    """Where the heap in ScatteredLeaves003 (ambientCG, CC0) begins, brown and wet."""
    folder = STORE / "LitterLeaves"
    folder.mkdir(parents=True, exist_ok=True)
    for part in ("Color", "NormalGL", "Roughness", "Opacity"):
        more = ["-modulate", "52,62,92"] if part == "Color" else []
        run(STORE / "ScatteredLeaves003" / f"{part}.jpg", "-crop", "400x400+520+300", "+repage", "-resize", f"{SIDE}x{SIDE}!", *more, folder / f"{part}.jpg")


def main():
    newspaper()
    # Corners in the photograph of 1024 pixels: the box as it was glued together, unfolded.
    cardboard("LitterCarton", [(8, 248), (238, 8), (360, 95), (478, 205), (565, 325), (640, 392), (826, 222), (1004, 440), (818, 600), (1000, 780), (780, 1000), (548, 830), (520, 836), (318, 1000), (172, 775), (366, 640), (225, 436), (118, 345)], 4)
    cardboard("LitterPiece", [(118, 345), (232, 226), (356, 108), (476, 205), (566, 322), (640, 396), (505, 520), (372, 628), (300, 530), (222, 436)], 9)
    leaves()
    for name in ("LitterNews", "LitterCarton", "LitterPiece", "LitterLeaves"):
        (STORE / name / "done").touch()


if __name__ == "__main__":
    main()
