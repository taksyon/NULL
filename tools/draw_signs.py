"""Bend the neon signs of the city, and put them all into one picture.

    nix-shell -p librsvg 'python3.withPackages(p: [p.numpy p.scipy p.pillow])' \
        --run 'python3 -B tools/draw_signs.py [PREVIEW.png]'

Every sign is a small vector drawing: lettering in free typefaces (assets/source/signs,
see assets/licenses/README.md) and icons made of lines as thick as a glass tube. The
result does not hold colours. For every pixel it holds four numbers, from which
src/neon.frag makes light:

    R  how far the nearest edge of a tube is (128 is the edge, more is inside), which
       stays sharp from any distance
    G  the glow around the tubes, for the wall behind them
    B  which of the two colours of the sign belongs here
    A  how much of the pixel is a burning tube, for signs far away. Zero inside a tube
       means that this one is dead.

assets/packed/signs.nsg, little endian:
    b"NSG1", u32 width, u32 height, u32 number of signs
    per sign: u32 length of its name, the name (UTF-8), u32 style (0 tube, 1 flat face),
        f32 x4  left, top, right, bottom in the picture (0..1), including a margin
        f32 x3  width and height without the margin, and the margin, in rows of 100 units
    width * height * 4 bytes
"""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import io
import os
import struct
import subprocess
import sys
import tempfile

import numpy as np
from PIL import Image, ImageFont
from scipy import ndimage

ROOT = Path(__file__).resolve().parents[1] / "assets"
FONTS = ROOT / "source/signs"
WIDTH = 2048
FINE = 4             # drawn this much larger, for exact distances
REACH = 10           # pixels of distance to each side of an edge
A, B, DEAD = "#ff0000", "#00ff00", "#0000ff"   # first colour, second colour, broken tube

# name used here: file, family for the vector drawing, weight, height of a capital
FACES = {
    "tube": ("TiltNeon.ttf", "Tilt Neon", 400, .70),
    "wide": ("Michroma-Regular.ttf", "Michroma", 400, .73),
    "disco": ("Monoton-Regular.ttf", "Monoton", 400, .77),
    "script": ("Sacramento-Regular.ttf", "Sacramento", 400, .62),
    "slab": ("DelaGothicOne-Regular.ttf", "Dela Gothic One", 400, .74),
}


def long(face, size, words, gap=0.):
    """Width of a line of text."""
    font = ImageFont.truetype(str(FONTS / FACES[face][0]), 200)
    return font.getlength(words) * size / 200 + gap * max(len(words) - 1, 0)


def text(face, size, x, y, words, ink=A, gap=0., outline=0.):
    """A line of text with its baseline at y, starting at x."""
    _, family, weight, _ = FACES[face]
    paint = f'fill="none" stroke="{ink}" stroke-width="{outline}" stroke-linejoin="round"' if outline else f'fill="{ink}"'
    words = words.replace("&", "&amp;")
    return (f'<text x="{x}" y="{y}" font-family="{family}" font-weight="{weight}" font-size="{size}" '
            f'letter-spacing="{gap}" {paint}>{words}</text>')


def middle(face, size, x, y, words, ink=A, gap=0., outline=0.):
    return text(face, size, x - long(face, size, words, gap) / 2, y, words, ink, gap, outline)


def fit(face, x, y, w, h, words, ink=A, outline=0.):
    """A line of text that fills a box w wide and h high (x, y is its lower left corner): as
    high as it can be, and the letters move apart until it is as wide."""
    size = min(h / FACES[face][3], w / long(face, 1, words))
    gap = (w - long(face, size, words)) / max(len(words) - 1, 1)
    # A short word is not torn to pieces.
    loose = min(gap, size * .3)
    return text(face, size, x + (gap - loose) * (len(words) - 1) / 2, y - (h - size * FACES[face][3]) / 2, words, ink, loose, outline)


def climbing(tall, lines):
    """Lines of text that run down a column 136 wide and `tall` high, from where the icon ends:
    (face, words, how much of the width, colour). One reads them with the head to the right."""
    room, d, y = tall - 22 - 112 - 14, "", 0
    whole = 100
    for face, words, share, ink in reversed(lines):
        high = whole * share
        d += fit(face, 0, -y, room, high - (10 if len(lines) > 1 else 0), words, ink)
        y += high
    return f'<g transform="translate(18 {22 + 112}) rotate(90)">{d}</g>'


def line(d, ink=A, w=6.):
    """A bent tube."""
    return f'<path d="{d}" fill="none" stroke="{ink}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>'


def ring(x, y, r, ink=A, w=6.):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="none" stroke="{ink}" stroke-width="{w}"/>'


def frame(x0, y0, x1, y1, ink=B, w=5., r=14.):
    """A rounded border with a gap at the bottom, where the wires go in."""
    m = (x0 + x1) / 2
    return line(f"M{m - 7} {y1}H{x0 + r}Q{x0} {y1} {x0} {y1 - r}V{y0 + r}Q{x0} {y0} {x0 + r} {y0}H{x1 - r}Q{x1} {y0} {x1} {y0 + r}V{y1 - r}Q{x1} {y1} {x1 - r} {y1}H{m + 7}", ink, w)


def at(x, y, drawing, scale=1.):
    return f'<g transform="translate({x} {y}) scale({scale})">{drawing}</g>'


# --- Icons, each about 100 by 100 -------------------------------------------------

BOWL = (line("M8 52H92Q90 88 62 94H38Q10 88 8 52Z", A) + line("M30 94V100H70V94", A) + line("M20 52Q30 40 42 50Q52 40 62 50Q72 41 80 52", B)
        + line("M58 44L88 4", B, 5) + line("M66 46L98 10", B, 5) + line("M26 32Q20 24 26 16Q32 8 26 0", B, 4.5) + line("M44 30Q38 22 44 14Q50 6 44 -2", B, 4.5))
GLASS = (line("M10 10H90L50 54Z", A) + line("M50 54V92M28 94H72", A) + line("M26 24H74", B, 5) + ring(68, 15, 9, B, 5) + line("M62 20L46 40", B, 4))
CROSS = line("M36 6H64V36H94V64H64V94H36V64H6V36H36Z", B)
EYE = (line("M4 50Q50 2 96 50Q50 98 4 50Z", A) + ring(50, 50, 19, B) + ring(50, 50, 6, B, 7)
       + line("M50 8V-6M22 16L14 4M78 16L86 4", A, 5))
MOON = line("M64 8A44 44 0 1 0 92 66A36 36 0 1 1 64 8Z", B) + line("M78 26V42M70 34H86", A, 4.5) + line("M94 8V18M89 13H99", A, 4)
FISH = (line("M4 50Q34 14 70 44L96 24Q90 50 96 76L70 56Q34 86 4 50Z", A) + ring(24, 44, 4, B, 5) + line("M40 36Q48 50 40 64M54 38Q61 50 54 62", B, 4.5))
BUBBLES = ring(30, 60, 24, A) + ring(70, 34, 17, B) + ring(76, 78, 11, A, 5) + line("M20 52Q24 44 32 44", B, 4)
CLOCK = ring(50, 50, 42, B) + line("M50 24V50L68 60", A)
COIN = ring(50, 50, 44, B) + ring(50, 50, 35, B, 4) + line("M64 36Q50 24 38 38Q32 50 38 62Q50 76 64 64M46 18V82M56 18V82", A, 5)
MIC = line("M34 40V22Q34 6 50 6Q66 6 66 22V40Q66 56 50 56Q34 56 34 40Z", A) + line("M22 38Q22 70 50 70Q78 70 78 38M50 70V92M32 94H68", B) + line("M35 24H52M35 36H52", A, 4)
HEART = line("M50 88Q4 52 8 28Q14 6 34 10Q46 13 50 28Q54 13 66 10Q86 6 92 28Q96 52 50 88Z", A)
ARROW = line("M4 50H88M62 24L90 50L62 76", B, 7)
BRAIN = (line("M48 12Q30 2 20 18Q4 22 8 42Q-2 58 14 70Q18 90 36 86Q46 92 48 82Z", A) + line("M56 12Q74 2 84 18Q100 22 96 42Q106 58 90 70Q86 90 68 86Q58 92 56 82Z", A)
         + line("M22 38H36M14 58H30L36 70M82 38H68M90 58H74L68 70", B, 4.5))
KEY = ring(26, 50, 20, A) + line("M46 50H94M80 50V68M92 50V64", A) + ring(26, 50, 5, B, 5)


# --- Signs ------------------------------------------------------------------------

SIGNS = []           # (name, width, height, drawing, pixels per 100 units, style)


def sign(name, w, h, drawing, px=88, style=0):
    SIGNS.append((name, w, h, drawing, px, style))


def word(name, face="tube", gap=4., ink=A, px=58, words=None, outline=0., style=0):
    """One line of text, exactly as high as its capitals."""
    words = words or name
    size = 100 / FACES[face][3]
    sign(name, long(face, size, words, gap), 100, text(face, size, 0, 100, words, ink, gap, outline), px, style)


def column(name, letters, face="tube", icon=None, border=True, ink=A, step=92, px=60, size=104, up=0):
    """Letters above each other, as on the towers."""
    top = 22 + (112 if icon else 0)
    wide = 136
    tall = top + step * len(letters) + 12
    d = at(18, 24, icon) if icon else ""
    for i, c in enumerate(letters):
        d += middle(face, size, wide / 2, top + step * i + 80 + up, c, ink)
    if border:
        d += frame(5, 5, wide - 5, tall - 5)
    sign(name, wide, tall, d, px)


def tower(name, tall, icon, *lines, px=60):
    """A column whose words climb along it, below a picture."""
    sign(name, 136, tall, at(18, 24, icon) + climbing(tall, lines) + frame(5, 5, 131, tall - 5), px)


# The company. Cold and wide, and always lit.
word("VOSS", "wide", 14, px=110)
s = long("wide", 100, "VOSS NEURAL", 8)
sign("VOSS NEURAL", s, 128, text("wide", 100, 0, 73, "VOSS NEURAL", A, 8) + text("wide", 34, 2, 124, "SINCE 2147", B, 12)
     + text("wide", 34, s - long("wide", 34, "SYSTEMS", 12), 124, "SYSTEMS", B, 12), 80)
sign("VNS", 100, 330, "".join(middle("wide", 104, 50, 80 + 116 * i, c) for i, c in enumerate("VNS")), 64)
s = long("script", 170, "Remember us")
sign("REMEMBER US", s + 20, 170, text("script", 170, 6, 120, "Remember us") + line(f"M40 158Q{s * .5} 134 {s - 30} 156", B, 5), 84)
for name, small in [("VOSS REMEMBERS", "so that you do not have to"), ("SELL A MEMORY", "best prices, no questions"), ("WE KNOW YOU", "and what you did at nine"),
                    ("FORGET MORE", "the first hour is free"), ("LIVE TWICE", "other lives from 40 credits")]:
    s = long("wide", 70, name, 6)
    sign(name, s, 104, text("wide", 70, 0, 51, name, A, 6) + middle("tube", 41, s / 2, 98, small, B, 6), 64)

# The owners of the cooling stacks.
word("MIRAGE", "disco", 6, px=96)
s = long("tube", 143, "KAIROS", 8)
sign("KAIROS", s + 124, 104, at(0, 2, CLOCK) + text("tube", 143, 120, 100, "KAIROS", A, 8))

# Lethe House. Two letters on the roof have been dark for years.
x, d = 0., ""
for i, c in enumerate("LETHE HOUSE"):
    d += text("tube", 143, x, 100, c, DEAD if i in (7, 9) else A)
    x += long("tube", 143, c) + 14
sign("LETHE HOUSE", x - 14, 100, d, 80)
s = long("tube", 143, "LETHE HOUSE", 10)
sign("LETHE GATE", s, 176, text("tube", 143, 0, 100, "LETHE HOUSE", A, 10) + middle("tube", 56, s / 2, 166, "rent paid in credits or memories", B, 6), 76)
s = long("tube", 110, "TO LETHE HOUSE", 6)
sign("TO LETHE HOUSE", s + 100, 140, text("tube", 110, 0, 78, "TO LETHE HOUSE", A, 6) + at(s + 16, 0, ARROW, .8)
     + text("tube", 46, 2, 132, "tenants only after dark", B, 8), 70)
word("PAWN YOUR PAST", "tube", 5)
s = long("script", 170, "Dreams bought")
sign("DREAMS BOUGHT", s + 140, 168, text("script", 170, 6, 110, "Dreams bought") + at(s + 40, 20, MOON, .9), 72)
word("NO REFUNDS", "tube", 5)
word("THINK OF THE RENT", "tube", 5)
word("TENANT SERVICES", "tube", 6)
s = long("tube", 130, "NOODLES", 6)
sign("NOODLES", s + 130, 146, at(4, 28, BOWL, 1.1) + text("tube", 130, 130, 91, "NOODLES", A, 6) + middle("tube", 48, 130 + s / 2, 138, "hot until the rain stops", B, 1), 72)
s = long("tube", 120, "LAUNDRY", 6)
sign("LAUNDRY 24H", s + 290, 130, at(0, 14, BUBBLES) + text("tube", 120, 112, 84, "LAUNDRY", A, 6) + text("tube", 96, s + 132, 82, "24h", B, 2)
     + middle("tube", 40, 112 + s / 2, 124, "stains and evidence", B, 7), 70)

# Columns on the towers: hotels, bars, and people who buy and sell.
column("HOTEL", "HOTEL", px=56)
tower("ZERO-K", 354, GLASS, ("tube", "ZERO K", .62, A), ("tube", "cold bar", .38, B))
column("RAMEN", "BROTH", icon=BOWL, step=83.2, size=100)
tower("SYNTH", 354, BRAIN, ("wide", "SYNTH", .52, A), ("tube", "new minds", .48, B))
column("KOMA", "SING", "disco", icon=MIC, step=104, size=88)
tower("AXON", 458, EYE, ("tube", "EYES", .66, A), ("tube", "fitted while you wait", .34, B))
column("EDEN", "EDEN", icon=HEART, px=56)
column("24H", "24H", icon=CLOCK, step=138.7, size=128, up=26)
column("NOVA", "NOVA", "disco", border=False, step=100, size=116, px=66)
tower("CLINIC", 354, CROSS, ("tube", "PILLS", .60, A), ("tube", "no papers", .40, B))
tower("PAWN", 354, KEY, ("tube", "PAWN", .72, A), ("tube", "24 hours", .28, B))
tower("SAKE", 354, GLASS, ("tube", "LAST", .5, A), ("tube", "CALL", .5, A))
tower("DREAMS", 458, MOON, ("script", "Dreams", .66, A), ("tube", "bought by weight", .34, B))
column("LOANS", "LOANS", icon=COIN, px=56)

# On the stalls of the market. Every one had it painted by somebody else.
CUP = (line("M10 44H70V70Q70 92 40 92Q10 92 10 70Z", A) + line("M70 52Q92 50 90 66Q88 80 69 78", A) + line("M28 32Q22 24 28 16Q34 8 28 0", B, 4.5) + line("M50 32Q44 24 50 16Q56 8 50 0", B, 4.5))
CHIP = (line("M22 22H78V78H22Z", A) + line("M36 22V6M50 22V6M64 22V6M36 94V78M50 94V78M64 94V78M22 36H6M22 50H6M22 64H6M94 36H78M94 50H78M94 64H78", B, 4.5) + ring(38, 38, 4, B, 4))
PAGES = line("M50 24Q30 8 6 16V80Q30 72 50 88Q70 72 94 80V16Q70 8 50 24V88", A) + line("M18 32Q30 28 40 34M18 48Q30 44 40 50M82 32Q70 28 60 34M82 48Q70 44 60 50", B, 4)
SPANNER = line("M64 34A24 24 0 1 0 40 58L78 96L96 78L58 40M22 10L38 26", A) + ring(80, 80, 5, B, 5)
for name, wide, icon, *lines in [
        ("STALL NOODLES", 548, BOWL, ("slab", "NOODLES", 74, A)),
        ("STALL MEMORY", 548, BRAIN, ("tube", "MEMORIES", 48, A), ("tube", "bought and sold", 26, B)),
        ("STALL REPAIR", 336, SPANNER, ("tube", "FIXED", 48, A), ("tube", "or half price", 24, B)),
        ("STALL TEA", 234, CUP, ("wide", "TEA", 40, A), ("tube", "refills", 26, B)),
        ("STALL PARTS", 446, CHIP, ("tube", "SPARES", 72, A)),
        ("STALL FISH", 336, FISH, ("slab", "FISH", 72, A)),
        ("STALL BOOKS", 234, PAGES, ("slab", "OLD", 30, B), ("tube", "BOOKS", 40, A)),
        ("STALL LUCK", 336, EYE, ("script", "Luck", 60, A), ("tube", "read or changed", 20, B))]:
    left, room = 118, wide - 118 - 18
    d, y = at(12, 14, icon, .88), 0
    space = (82 - sum(high for *_, high, _ in lines)) / len(lines)
    for face, words, high, ink in lines:
        y += high + space
        d += fit(face, left, 17 + y - space / 2, room, high, words, ink)
    sign(name, wide, 116, d + frame(3, 3, wide - 3, 113, B), 60)
word("OPEN", "tube", 5)
sign("ARROW", 100, 100, line("M50 6V84M20 56L50 88L80 56", A, 8) + line("M20 24L50 56", B, 4), 72)
sign("EYE", 104, 112, at(2, 10, EYE), 80)
sign("GLASS", 100, 100, GLASS, 72)
sign("HEART", 100, 96, HEART, 72)

# Rooms and storeys: flat letters, lit from behind.
for name in ["L0  LOBBY", "L1  OFFICES", "L2  NEURAL LABS", "L3  ARCHIVE", "L4  GARDENS", "LIFT", "LOCKERS", "PRINT", "SUPPLIES", "COOLING", "LINEN",
             "SECURITY", "RECORDS", "HOLDING", "NETWORK", "BOARDROOM", "MEETING", "CONSENT LAB", "ARCHIVE CORE", "THEATRE", "MERIDIAN STATION",
             "MERIDIAN", "GENERATOR HALL"]:
    word(name, "wide", 10, px=34, style=1, words=name.replace("  ", " "))
for name in ["RELEASE", "STAIR A", "DANGER", "01", "B", "0", "1", "2", "3", "4", "L1", "L2", "L3"]:
    word(name, "slab", 6, px=34, style=1)
for name in ["TRANSIT CLOSED", "SECTOR SEALED", "NO CROSSING"]:
    word(name, "slab", 8, px=40, style=1)
# Numbers of the flats in Lethe House.
for level in range(4):
    for cell in range(1, 13):
        word(f"{level}-{cell:02}", "wide", 8, px=26, style=1)


# --- Picture ----------------------------------------------------------------------

MARGIN = 34          # units around every sign, for its glow
TIGHT = 12           # the same for flat letters, which hardly have any


def render(job):
    (name, w, h, drawing, px, style), env = job
    k = px / 100
    margin = TIGHT if style else MARGIN
    size = [round((v + 2 * margin) * k) for v in (w, h)]
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" width="{size[0] * FINE}" height="{size[1] * FINE}" '
           f'viewBox="{-margin} {-margin} {size[0] / k} {size[1] / k}">{drawing}</svg>')
    png = subprocess.run(["rsvg-convert"], input=svg.encode(), stdout=subprocess.PIPE, check=True, env=env).stdout
    big = np.asarray(Image.open(io.BytesIO(png)).convert("RGBA"), np.float32) / 255
    alpha = big[..., 3]
    inside = alpha > .5
    far = np.where(inside, ndimage.distance_transform_edt(inside), -ndimage.distance_transform_edt(~inside)) / FINE

    def small(a):
        return a.reshape(size[1], FINE, size[0], FINE).mean((1, 3))
    distance = np.clip(128 + small(far) * 127 / REACH, 0, 255)
    # Light of each colour. Broken tubes give none.
    first, second = small(big[..., 0]), small(big[..., 1])

    def glow(a):
        return ndimage.gaussian_filter(a, 5 * k) * .5 + ndimage.gaussian_filter(a, 13 * k) * .9
    one, two = glow(first), glow(second)
    share = two / np.maximum(one + two, 1e-5)
    near = ndimage.gaussian_filter(second, 1.) / np.maximum(ndimage.gaussian_filter(first + second, 1.), 1e-3)
    share = np.where(first + second > .02, near, share)
    # The glow must not end in an edge at the border of the quad.
    y, x = np.mgrid[0:size[1], 0:size[0]]
    rim = np.minimum(np.minimum(x, size[0] - 1 - x), np.minimum(y, size[1] - 1 - y)) / (margin * k)
    halo = (one + two) * np.clip(rim * 1.6, 0, 1) ** 1.5
    return np.stack([distance, np.clip(halo, 0, 1) * 255, share * 255, np.clip(first + second, 0, 1) * 255], -1).round().astype(np.uint8)


def main():
    with tempfile.TemporaryDirectory() as work:
        conf = Path(work) / "fonts.conf"
        conf.write_text(f'<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig><dir>{FONTS}</dir><cachedir>{work}/cache</cachedir></fontconfig>')
        env = {**os.environ, "FONTCONFIG_FILE": str(conf)}
        subprocess.run(["rsvg-convert", "--version"], check=True, env=env, stdout=subprocess.DEVNULL)
        with ThreadPoolExecutor(8) as pool:
            tiles = list(pool.map(render, [(s, env) for s in SIGNS]))
    # Highest first, in shelves from left to right.
    x = y = shelf = 0
    place = {}
    for i in sorted(range(len(tiles)), key=lambda i: -tiles[i].shape[0]):
        h, w = tiles[i].shape[:2]
        if x + w > WIDTH:
            x, y, shelf = 0, y + shelf + 1, 0
        place[i] = (x, y)
        x, shelf = x + w + 1, max(shelf, h)
    height = -(-(y + shelf) // 256) * 256
    sheet = np.zeros((height, WIDTH, 4), np.uint8)
    out = bytearray(b"NSG1" + struct.pack("<3I", WIDTH, height, len(SIGNS)))
    for i, (name, w, h, _, _, style) in enumerate(SIGNS):
        (x, y), (th, tw) = place[i], tiles[i].shape[:2]
        sheet[y:y + th, x:x + tw] = tiles[i]
        key = name.encode()
        out += struct.pack("<I", len(key)) + key + struct.pack("<I", style)
        out += struct.pack("<4f", x / WIDTH, y / height, (x + tw) / WIDTH, (y + th) / height)
        out += struct.pack("<3f", w / 100, h / 100, (TIGHT if style else MARGIN) / 100)
    out += sheet.tobytes()
    (ROOT / "packed/signs.nsg").unlink(missing_ok=True)  # It may be a link to a shared file.
    (ROOT / "packed/signs.nsg").write_bytes(out)
    print(f"{len(SIGNS)} signs, {WIDTH}x{height}, {len(out) / 1e6:.1f} MB")
    if len(sys.argv) > 1:
        # Roughly what it will look like, in pink and blue.
        a = sheet.astype(np.float32) / 255
        ink = a[..., 2:3] * np.array([.25, .85, 1.]) + (1 - a[..., 2:3]) * np.array([1., .2, .5])
        tube = np.clip((a[..., 0:1] - .5) * 12 + .5, 0, 1)
        rgb = ink * a[..., 1:2] * .7 + tube * (.12 + a[..., 3:4] * (ink * .6 + .4))
        Image.fromarray((np.clip(rgb, 0, 1) * 255).astype(np.uint8)).save(sys.argv[1])


if __name__ == "__main__":
    main()
