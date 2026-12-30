#!/usr/bin/env python3
"""Everything flat in the laboratories and the archive: fronts of servers and instruments,
screens, labels, notices and floors. All of it is our own drawing.

    nix-shell -p 'python3.withPackages(p: [p.numpy p.pillow p.scipy])' \\
        --run 'python3 tools/draw_prints.py FONTS'            all pages -> assets/packed/labs.npr
        --run 'python3 tools/draw_prints.py FONTS look racks' one page  -> shots/prints-racks.png
        --run 'python3 tools/draw_prints.py FONTS look SWITCH KVM'      certain ones, enlarged

FONTS is a folder with the free typefaces DejaVuSansMono, PermanentMarker-Regular,
RockSalt-Regular and SpecialElite-Regular. Barlow Condensed comes from assets/source/fonts.

A page has 2048 x 2048 texels. Pages with machines are painted by relief.py and have a second
picture for the finish; screens, paper and marks (stains, soot, scratches) are flat and do
without. src/prints_map.rs, which
this tool writes as well, says where each picture lies. The game draws them with prints.rs.
"""
import math
import multiprocessing
import os
import struct
import sys
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

from relief import S, Sheet, chain, clouds, font, shade, smooth

ROOT = Path(__file__).resolve().parents[1]
SIDE = 2048
FONTS = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path()
SANS = ROOT / "assets/source/fonts/BarlowCondensed-Medium.ttf"
BOLD = ROOT / "assets/source/fonts/BarlowCondensed-Bold.ttf"
MONO = FONTS / "DejaVuSansMono.ttf"
HAND = FONTS / "PermanentMarker-Regular.ttf"
PEN = FONTS / "RockSalt-Regular.ttf"
TYPE = FONTS / "SpecialElite-Regular.ttf"

# Lights: working, busy, waiting, broken, asleep.
GREEN, TEAL, AMBER, RED, BLUE = "#4dff8f", "#58e6ff", "#ffb03a", "#ff4a3d", "#5a8cff"
TILES = {}       # page -> list of (name, w, h, function, how old)


def tile(page, w, h, name=None, shrink=1, **age):
    """`shrink` is for flat pictures that are drawn larger than they are kept."""
    def keep(f):
        size = (round(w * shrink), round(h * shrink))
        TILES.setdefault(page, []).append((name or f.__name__.upper(), *size, f, dict(age, drawn=(w, h))))
        return f
    return keep


def pick(t, *what):
    return what[int(t.rng.integers(len(what)))]


# --- the archive: fronts of what sits in a cabinet, 1024 texels wide, 96 for each unit of height

def ears(t, units=1, handles=True):
    """The two flanges with their screws, and the body between them."""
    h = t.h
    t.plate(0, 1, 40, h - 2, 1.5, 1, 1, col="#3a3d41", rough=.45, metal=.5)
    t.plate(t.w - 40, 1, 40, h - 2, 1.5, 1, 1, col="#3a3d41", rough=.45, metal=.5)
    for x in (13, t.w - 13):
        for y in ([h / 2] if units == 1 else [26, h - 26]):
            t.plate(x - 8, y - 6, 16, 12, -1, .6, 3, col="#101112")
            t.screw(x, y, 6)
    t.plate(38, 0, t.w - 76, h, 3, 1.2, 1)
    if handles:
        for x in (27, t.w - 27):
            t.bar(x, 12, x, h - 12, 7, 9, col="#6e7276", rough=.32, metal=.8)


def caddy(t, x, y, w, h, upright=False, light=GREEN, lever="#6b2a26", dead=False):
    """A drive in its frame: holes for the air, a lever, two lights."""
    t.plate(x, y, w, h, -3, .6, 1, col="#0a0b0c")
    if dead:
        t.plate(x + 3, y + 3, w - 6, h - 6, -9, .6, 1, col="#050506", rough=.9)
        return
    t.plate(x + 1.5, y + 1.5, w - 3, h - 3, 5, 1, 1.5, col=pick(t, "#303439", "#2c3034", "#34383d"), rough=.5, metal=.2)
    if upright:
        t.holes(x + 5, y + 26, w - 10, h - 62, 6.4, 2.1, -3)
        t.plate(x + 4, y + 6, w - 8, 15, 3, 1.5, 2, col=lever, rough=.45)
        # Half of the labels have come off, no two of the others are equally yellow.
        if t.rng.random() < .5:
            t.plate(x + 5, y + h - 30, w - 10, 14, .4, .3, .5, col=pick(t, "#6f6c62", "#827e70", "#5d5b54"), rough=.8)
            for i in range(3):
                t.plate(x + 7, y + h - 28 + i * 4, (w - 14) * (.5 + .5 * t.rng.random()), 1.2, 0, col="#2b2b28")
        t.led(x + w * .32, y + h - 9, 1.8, light, 0)
        t.led(x + w * .68, y + h - 9, 1.8, TEAL, .1 + .9 * t.rng.random(), t.rng.random() < .7)
    else:
        t.holes(x + 26, y + 5, w - 78, h - 10, 6.4, 2.1, -3)
        t.plate(x + 5, y + 5, 15, h - 10, 3, 1.5, 2, col=lever, rough=.45)
        if t.rng.random() < .5:
            t.plate(x + w - 48, y + 6, 34, h - 12, .4, .3, .5, col=pick(t, "#6f6c62", "#827e70", "#5d5b54"), rough=.8)
            for i in range(max(2, int((h - 18) / 4))):
                t.plate(x + w - 45, y + 9 + i * 4, 28 * (.4 + .6 * t.rng.random()), 1.2, 0, col="#2b2b28")
        t.led(x + w - 8, y + h * .3, 1.8, light, 0)
        t.led(x + w - 8, y + h * .7, 1.8, TEAL, .1 + .9 * t.rng.random(), t.rng.random() < .7)


def tag(t, x, y, what, w=74):
    """The sticker of the owner."""
    t.plate(x, y, w, 20, .4, .3, 1, col="#807c6f", rough=.75, metal=0.)
    t.text(x + 3, y + 6, "VOSS NEURAL SYSTEMS", 5.5, BOLD, "#5a1f1c")
    t.text(x + 3, y + 14, what, 7, MONO, "#24241f")


@tile("racks", 1024, 96, wear=.5)
def server_a(t):
    ears(t)
    for i in range(8):
        caddy(t, 48 + i * 72, 6, 69, 84, True, GREEN if i != 5 else AMBER)
    t.holes(634, 10, 180, 76, 8, 2.9, -4)
    t.plate(826, 8, 150, 80, -1, .8, 2, col="#202327")
    t.ring(850, 30, 9, 3, 1.5, col="#7b8084", rough=.3, metal=.9)
    t.led(850, 30, 3, GREEN)
    for i, c in enumerate((GREEN, TEAL, AMBER, GREEN)):
        t.led(876 + i * 11, 26, 1.9, c, [0, .37, 0, .8][i], i != 2)
        t.text(876 + i * 11, 37, "1234"[i], 6, MONO, "#8d9092", anchor="mm")
    for i in range(2):
        t.plate(842 + i * 30, 56, 24, 10, -4, .6, 1, col="#07080a")
        t.plate(845 + i * 30, 59, 18, 3, 2, .5, .5, col="#2857a8")
    t.plate(908, 48, 40, 18, -3, .6, 4, col="#0b0c0e")
    tag(t, 898, 72, "A-1104")


@tile("racks", 1024, 96, wear=.4)
def server_b(t):
    ears(t)
    for i in range(4):
        caddy(t, 46 + i * 206, 6, 202, 84, False, [GREEN, GREEN, RED, GREEN][i], "#4a5560")
    t.plate(874, 6, 104, 84, 0, .8, 2, col="#1d2023")
    t.ring(896, 26, 8, 2.5, 1.5, col="#7b8084", rough=.3, metal=.9)
    for i in range(3):
        t.led(918 + i * 12, 26, 1.9, (GREEN, AMBER, TEAL)[i], [0, 0, .5][i], i != 1)
    tag(t, 886, 44, "A-0872", 84)


@tile("racks", 1024, 128, wear=.6, dirt=.8, dust=.2)
def doorplates(t):
    """Four signs of enamel, for doors and walls."""
    for i, (big, small, col) in enumerate((("LINEN", "SOILED  -  DO NOT SORT", "#2b4a44"), ("PLEASE WAIT", "UNTIL YOUR NUMBER IS CALLED", "#2b3d4a"), ("THEATRE 1-4", "NO VISITORS  NO RECORDINGS", "#5a2420"), ("DISTRIBUTION 3B", "DANGER  400 V", "#7a6420"))):
        x = i * 256
        t.plate(x, 0, 256, 128, 0, 0, 0, col="#0a0b0b", rough=.9)
        t.plate(x + 3, 3, 250, 122, 3, 2, 10, col=col, rough=.25)
        dark = i == 3
        t.text(x + 128, 52, big, 40 if len(big) < 13 else 31, BOLD, "#17150e" if dark else "#c9c6b8", anchor="mm")
        t.text(x + 128, 92, small, 15, SANS, "#17150e" if dark else "#a9a798", anchor="mm")
        for u in (16, 240):
            for v in (16, 112):
                t.screw(x + u, v, 5)


@tile("racks", 1024, 88, wear=.6, dirt=.9, dust=.2)
def names(t):
    """What people wrote on the glass with their own memory in it."""
    for i, what in enumerate(("MILA, AGE 6", "the lake", "HIS VOICE", "sea, morning", "our kitchen", "J. MORA 2161", "first snow", "DAD'S HANDS",
                              "wedding", "UNKNOWN (F)", "last tram", "the piano", "HER NAME", "a dog", "song, 3 min", "K. ADE 2174")):
        x, y = i % 8 * 128, i // 8 * 44
        t.plate(x, y, 128, 44, 0, col=("#c4bda8", "#b9b6aa", "#c0b48e", "#b3ad9c")[(i * 7) % 4], rough=.8)
        t.text(x + 64 + t.rng.normal(0, 3), y + 22 + t.rng.normal(0, 2), what, min(23, int(196 / len(what))), HAND, ("#23262c", "#23262c", "#2c3350", "#4a2622")[(i * 5) % 4], anchor="mm", turn=t.rng.normal(0, 2.))


@tile("racks", 1024, 88, wear=.9, dirt=.9, dust=.3)
def retriever(t):
    """The front of the cabinet in which the Retriever sleeps: its name, and what the staff ought
    to know about it."""
    t.plate(0, 0, 640, 88, 0, col="#3a4234", rough=.5, metal=.3)
    t.text(320, 45, "RETRIEVER  04", 66, BOLD, "#a8a03c", anchor="mm")
    for x in range(110, 560, 46):
        t.plate(x, 0, 5, 88, 0, 0, 0, col="#3a4234", rough=.5, metal=.3)
    t.plate(640, 0, 384, 88, 0, col="#b39a2a", rough=.5)
    t.plate(648, 8, 368, 72, 0, col="#15160f", rough=.5)
    t.text(832, 26, "HANDLER ONLY", 25, BOLD, "#c9ad34", anchor="mm")
    t.text(832, 50, "It hears you. It smells you. It is not a dog.", 13, SANS, "#b9b48f", anchor="mm")
    t.text(832, 67, "Do not feed it and do not give it a name.", 13, SANS, "#b9b48f", anchor="mm")


@tile("racks", 1024, 96, wear=.55)
def server_c(t):
    ears(t)
    t.plate(44, 5, 936, 86, 4, 2, 3, col="#26292d", rough=.4, metal=.4)
    t.holes(56, 11, 912, 74, 10.4, 4, -6)
    t.plate(430, 12, 164, 72, 9, 1.5, 4, to=0, col="#2d3135", rough=.35, metal=.6)
    t.text(512, 38, "V N S", 22, BOLD, "#a9afb3", anchor="mm")
    t.text(512, 60, "RECALL NODE  4c", 11, SANS, "#8d9296", anchor="mm")
    t.plate(438, 74, 148, 3, -.5, .3, 1, col=TEAL, glow=.55, keep=1.)


@tile("racks", 1024, 96, wear=.3)
def switch(t):
    ears(t, handles=False)
    t.text(48, 16, "CORE-SW 3", 9, SANS, "#a9adaf")
    t.plate(48, 34, 34, 28, -4, .6, 1, col="#08090a")
    for i in range(4):
        t.led(52 + i * 10, 78, 1.8, (GREEN, GREEN, AMBER, GREEN)[i], [0, .3, 0, .6][i])
    boots = ["#4b5a6b", "#7a6a2f", "#5b2b2b", "#2f3338", "#355a46", "#8b8d8a"]
    for g in range(4):
        for i in range(6):
            x = 96 + g * 206 + i * 33
            for row in range(2):
                y = 14 + row * 38
                t.plate(x, y, 28, 27, -5, .6, 1, col="#060708", rough=.8)
                t.plate(x + 5, y + (0 if row else 21), 18, 6, 1.5, .4, .5, col="#8a7440", metal=.7)
                t.led(x + 6, y + (32 if row else -5), 1.5, GREEN, 0, t.rng.random() < .75, False)
                t.led(x + 22, y + (32 if row else -5), 1.5, AMBER if t.rng.random() < .15 else GREEN, .1 + .9 * t.rng.random(), t.rng.random() < .7, False)
                if t.rng.random() < .6:
                    c = pick(t, *boots)
                    t.plate(x + 2, y + 1, 24, 25, 9, 2, 3, col=c, rough=.55)
                    t.plate(x + 8, y + 6, 12, 14, 5, 3, 4, col=np.clip(shade(c) * 1.1, 0, 1), rough=.55)
    for i in range(4):
        t.plate(928 + (i % 2) * 26, 14 + (i // 2) * 38, 22, 27, -4, .6, 1, col="#0a0b0c")
        t.plate(930 + (i % 2) * 26, 16 + (i // 2) * 38, 18, 23, 3, .8, 1, col="#7d8183", rough=.3, metal=.9)


@tile("racks", 1024, 96, wear=.3)
def switch_light(t):
    ears(t, handles=False)
    for i in range(18):
        for row in range(2):
            x, y = 60 + i * 49, 10 + row * 41
            t.plate(x, y, 43, 27, -4, .8, 1, col="#0a0b0c")
            t.plate(x + 1, y + 1, 41, 25, 3, .8, 1, col="#777b7d", rough=.32, metal=.9)
            t.plate(x + 6, y + 6, 31, 15, -6, .6, 1, col="#070809")
            if t.rng.random() < .62:
                t.plate(x + 8, y + 7, 27, 13, 9, 1.5, 1.5, col="#222528")
                t.plate(x + 17, y + 11, 9, 5, 5, 2, 2, col=pick(t, "#2f6f9b", "#b8a452", "#b8a452"), rough=.4)
            t.led(x + 5, y + 32, 1.5, TEAL, .1 + .9 * t.rng.random(), t.rng.random() < .75, False)
            t.text(x + 24, y + 32, str(i * 2 + row + 1), 6, SANS, "#80868a", anchor="mm")


@tile("racks", 1024, 96, wear=.6)
def patch(t):
    ears(t, handles=False)
    hands = ["C-07", "C-08", "?", "EEG 2", "cam", "Voss", "D-11", "rec.", "NULL", "do not", "D-12", "gate"]
    for g in range(4):
        x0 = 54 + g * 232
        t.plate(x0, 10, 220, 17, .5, .3, 1, col="#b9b4a4", rough=.7, metal=0.)
        for i in range(6):
            x = x0 + 4 + i * 36
            t.text(x + 16, 19, hands[int(t.rng.integers(len(hands)))], 8, PEN if i % 2 else HAND, "#26242a", anchor="mm", alpha=.9)
            t.plate(x, 34, 32, 34, 1, .6, 1, col="#17191b")
            t.plate(x + 3, 38, 26, 25, -5, .6, 1, col="#050607")
            t.plate(x + 8, 57, 16, 5, 1.5, .4, .5, col="#8a7440", metal=.7)
            t.text(x + 16, 78, str(g * 6 + i + 1), 8, SANS, "#9ea2a4", anchor="mm")
            if t.rng.random() < .45:
                c = pick(t, "#54606b", "#87762f", "#2a2d31", "#6d2d2b", "#8b8d8a")
                t.plate(x + 4, 39, 24, 23, 9, 2, 3, col=c, rough=.55)
                t.plate(x + 9, 43, 14, 15, 5, 3, 4, col=c, rough=.55)


@tile("racks", 1024, 96, wear=.7)
def blank(t):
    t.plate(0, 0, t.w, t.h, 2, 1.2, 1, col="#2b2e32", rough=.5, metal=.4)
    t.holes(60, 18, 904, 60, 12, 3.2, -4, slot=34, row=15)
    for x in (14, t.w - 14):
        t.screw(x, 26, 6)
        t.screw(x, 70, 6)


@tile("racks", 1024, 96, wear=.8, dirt=.8)
def blank_plain(t):
    t.plate(0, 0, t.w, t.h, 2, 1.2, 1, col="#33363a", rough=.5, metal=.4)
    for x in (14, t.w - 14):
        t.screw(x, 48, 6)
    t.plate(642, 26, 190, 38, .5, .3, 1, col="#c7c1ad", rough=.8, metal=0.)
    t.text(737, 45, "EMPTY since 06.88", 15, HAND, "#26242a", anchor="mm")


@tile("racks", 1024, 96, wear=.5)
def brush(t):
    t.plate(0, 0, t.w, t.h, 2, 1.2, 1, col="#2b2e32", rough=.5, metal=.4)
    t.plate(70, 22, 884, 52, -6, .8, 3, col="#070708", rough=.95)
    for x in np.arange(72, 952, 2.3):
        lean = t.rng.normal(0, 1.4)
        t.bar(x, 23, x + lean, 47, 1.6, 3, col=pick(t, "#18191b", "#1f2022", "#141516"), rough=.8)
        t.bar(x + 1, 73, x + 1 + lean, 49, 1.6, 3, col=pick(t, "#18191b", "#1f2022", "#141516"), rough=.8)
    for x in (14, t.w - 14):
        t.screw(x, 48, 6)


@tile("racks", 1024, 96, wear=.7)
def drawer(t):
    """A keyboard and a screen, folded up."""
    ears(t, handles=False)
    t.plate(46, 8, 932, 80, 4, 2, 3, col="#34383c", rough=.42, metal=.5)
    t.plate(380, 34, 264, 28, -6, 2, 6, col="#0d0e0f")
    t.bar(396, 58, 628, 58, 9, 8, col="#7b7f82", rough=.3, metal=.9)
    t.led(80, 48, 2.2, GREEN)
    t.led(94, 48, 2.2, AMBER, 0, False)
    t.text(120, 48, "CONSOLE", 12, SANS, "#a6abad")
    tag(t, 850, 38, "K-0031")


@tile("racks", 1024, 192, wear=.5)
def store_12(t):
    ears(t, 2)
    for i in range(4):
        for j in range(3):
            n = i * 3 + j
            caddy(t, 46 + i * 234, 5 + j * 62, 230, 59, False, RED if n == 7 else GREEN, "#54606b", dead=n == 4)


@tile("racks", 1024, 192, wear=.4)
def store_24(t):
    ears(t, 2)
    for i in range(24):
        caddy(t, 47 + i * 38.7, 8, 36.5, 176, True, AMBER if i == 17 else GREEN, "#2f4a56", dead=i in (9, 10))


@tile("racks", 1024, 192, wear=.5)
def server_hot(t):
    ears(t, 2)
    t.holes(48, 10, 210, 172, 9, 3.4, -5)
    for i in range(2):
        cx = 372 + i * 178
        t.disc(cx, 96, 82, -8, 1, col="#060708")
        for k in range(9):
            a = k * 2 * math.pi / 9 + i
            t.bar(cx + math.cos(a) * 20, 96 + math.sin(a) * 20, cx + math.cos(a + .5) * 76, 96 + math.sin(a + .5) * 76, 17, 4, col="#17191b", rough=.6)
        t.disc(cx, 96, 24, 6, 2, col="#1f2225")
        for r in (30, 44, 58, 72):
            t.ring(cx, 96, r, 2.6, 10, col="#74787b", rough=.35, metal=.9)
        for k in range(4):
            a = k * math.pi / 2 + .785
            t.bar(cx + math.cos(a) * 20, 96 + math.sin(a) * 20, cx + math.cos(a) * 88, 96 + math.sin(a) * 88, 3, 10, col="#74787b", rough=.35, metal=.9)
            t.screw(cx + math.cos(a) * 88, 96 + math.sin(a) * 88, 5)
    t.plate(668, 12, 300, 168, 1, 1, 3, col="#23262a")
    t.text(684, 34, "SYNAPSE ENGINE", 20, BOLD, "#a8adb0")
    t.text(684, 54, "do not hot-swap while a subject is linked", 9, SANS, "#898e90")
    for i in range(16):
        t.led(690 + i % 8 * 16, 82 + i // 8 * 16, 2.4, [TEAL, TEAL, GREEN, AMBER][i % 4], .06 + .9 * t.rng.random(), t.rng.random() < .8)
    t.ring(912, 88, 15, 4, 2, col="#7b8084", rough=.3, metal=.9)
    t.led(912, 88, 5, GREEN)
    t.holes(684, 124, 180, 44, 7.5, 2.5, -4)
    tag(t, 880, 142, "S-0009", 80)


@tile("racks", 1024, 192, wear=.6)
def ups(t):
    ears(t, 2)
    t.holes(54, 16, 300, 160, 12, 3.4, -5, slot=40, row=16)
    t.plate(380, 22, 300, 148, -2, 1, 5, col="#0c0d0e", rough=.25)
    t.plate(394, 34, 272, 92, -1, .5, 2, col="#1c1204", rough=.15, glow=.10, keep=1.)
    t.text(404, 52, "BATTERY   71 %", 20, MONO, "#ffae45", glow=.8)
    t.text(404, 76, "LOAD      88 %", 20, MONO, "#ffae45", glow=.8)
    t.text(404, 104, "REPLACE BY 03.87 !", 15, MONO, "#ffae45", glow=.8)
    for i in range(4):
        t.plate(398 + i * 68, 136, 56, 22, 3, 1.5, 4, col="#34383c", rough=.5)
        t.text(426 + i * 68, 147, ("ESC", "UP", "DOWN", "ON")[i], 9, SANS, "#b5babc", anchor="mm")
    for i, c in enumerate((GREEN, AMBER, RED)):
        t.led(716, 40 + i * 22, 3, c, .4 if i == 1 else 0, i != 2)
        t.text(728, 40 + i * 22, ("LINE", "ON BATTERY", "FAULT")[i], 10, SANS, "#a6abad")
    t.plate(712, 112, 244, 56, .5, .3, 1, col="#cfc9b4", rough=.8, metal=0.)
    t.text(834, 128, "IF THIS BEEPS", 17, HAND, "#1f1d22", anchor="mm")
    t.text(834, 150, "CALL ANSELM, NOT ME", 15, HAND, "#1f1d22", anchor="mm")


@tile("racks", 1024, 384, wear=.45)
def store_24_big(t):
    ears(t, 4)
    for j in range(6):
        for i in range(4):
            n = j * 4 + i
            caddy(t, 46 + i * 234, 6 + j * 62.5, 230, 59, False, [GREEN, GREEN, AMBER, GREEN][(n * 7) % 4], "#3e4a54", dead=n in (13, 22))


def memories(t, missing, seed):
    """Memories as they are kept: slides of glass in metal frames, with a name on each."""
    names = ["A. MORROW", "I. MORROW", "SUMMER 71", "FATHER", "J. OKORO", "WEDDING", "unclaimed", "THE LAKE", "E. SANDE", "voice 3", "SCHOOL",
             "D. ILES", "FIRST SNOW", "R. ADEYE", "no name", "HOSPITAL", "HER ROOM", "09-4471", "the dog", "M. HALE", "PIER 4", "PROOF"]
    ears(t, 3)
    t.plate(44, 8, 936, t.h - 16, -9, 1, 3, col="#090a0b", rough=.8)
    n, wide = 17, 54.
    rng = np.random.default_rng(seed)
    order = rng.permutation(len(names))
    for i in range(n):
        x = 50 + i * wide
        if i in missing:
            t.plate(x + 4, 16, wide - 8, t.h - 32, -6, 1, 1, col="#040405", rough=.9)
            continue
        out = 6 + rng.random() * 3 + (9 if rng.random() < .12 else 0)
        t.plate(x + 1.5, 13, wide - 3, t.h - 26, out, 1.4, 2, col="#5a5e61", rough=.36, metal=.8)
        t.plate(x + 8, 46, wide - 16, t.h - 138, -3, .8, 1, col="#0d0e10", rough=.12, metal=0., keep=1.)
        # What is left of an afternoon, seen from the side.
        y0, tall = 48, t.h - 142
        at = (slice(int(y0 * S), int((y0 + tall) * S)), slice(int((x + 10) * S), int((x + wide - 10) * S)))
        hh, ww = at[0].stop - at[0].start, at[1].stop - at[1].start
        yy, xx = np.mgrid[0:hh, 0:ww].astype("f4")
        bend = clouds(hh, ww, 90, rng, 3) * 26
        veil = np.zeros((hh, ww), "f4")
        for _ in range(9):
            mid, amp, turn = rng.random() * ww, rng.random() * 9, rng.random() * 6
            veil += np.exp(-np.abs(xx - mid - amp * np.sin(yy / hh * 5 + turn) - (bend - 13) * .5) / (1.2 + rng.random() * 2.4)) * (.25 + .75 * rng.random())
        veil *= .35 + .65 * clouds(hh, ww, 110, rng, 3)
        hue = shade(["#ffb27a", "#ff9fb0", "#9fd9ff", "#ffd9a0", "#c9b2ff"][int(rng.integers(5))])
        faint = [.55, .3, .12, .04][int(rng.integers(4))]
        layer = np.clip(veil * .95, 0, 1)[..., None]
        t.c[at] = t.c[at] * .5 + hue * layer * .6
        t.g[at] = layer[..., 0] * faint
        t.keep[at] = 1
        t.plate(x + 6, t.h - 84, wide - 12, 48, .5, .3, 1, col=["#cbc5b2", "#c2bda9", "#d4cfbf"][i % 3], rough=.8, metal=0.)
        name = names[order[i % len(names)]]
        first, _, rest = name.partition(" ")
        parts, face = [first, rest] if rest else [first], PEN if i % 3 == 1 else HAND
        size = 13.
        while max(font(face, size).getlength(p) for p in parts) > (wide - 16) * S:
            size *= .93
        for k, part in enumerate(parts):
            t.text(x + wide / 2, t.h - (71 if rest else 63) + k * 14, part, size, face, "#24222a", anchor="mm", alpha=.92)
        t.text(x + wide / 2, t.h - 42, f"{rng.integers(1, 9)} of {rng.integers(9, 14)}", 7.5, TYPE, "#4a4540", anchor="mm")
        t.ring(x + wide / 2, 30, 8, 2.6, 5, col="#a0a4a6", rough=.3, metal=.9)
        t.led(x + wide / 2, t.h - 24, 2, [GREEN, GREEN, AMBER, RED][int(rng.integers(4))] if rng.random() < .8 else GREEN, 0, rng.random() < .8)


@tile("racks", 1024, 288, wear=.4)
def memories_a(t):
    memories(t, {5, 11}, 4)


@tile("racks", 1024, 288, wear=.4)
def memories_b(t):
    memories(t, {2, 3, 9, 14}, 9)


@tile("racks", 1024, 288, wear=.5)
def fans(t):
    ears(t, 3)
    for i in range(3):
        cx, cy = 196 + i * 316, 144
        t.disc(cx, cy, 128, -10, 1, col="#050607")
        for k in range(7):
            a = k * 2 * math.pi / 7 + i * .7
            t.bar(cx + math.cos(a) * 34, cy + math.sin(a) * 34, cx + math.cos(a + .55) * 116, cy + math.sin(a + .55) * 116, 34, 4, col="#15171a", rough=.6)
        t.disc(cx, cy, 40, 8, 3, col="#1f2225")
        t.plate(cx - 22, cy - 14, 44, 28, .4, .3, 1, col="#b9b4a4", rough=.8)
        t.text(cx, cy, "48 V", 13, BOLD, "#24241f", anchor="mm")
        for r in (50, 68, 86, 104, 122):
            t.ring(cx, cy, r, 3.4, 12, col="#7a7e81", rough=.35, metal=.9)
        for k in range(4):
            a = k * math.pi / 2 + .785
            t.bar(cx + math.cos(a) * 44, cy + math.sin(a) * 44, cx + math.cos(a) * 138, cy + math.sin(a) * 138, 4.4, 12, col="#7a7e81", rough=.35, metal=.9)
            t.screw(cx + math.cos(a) * 138, cy + math.sin(a) * 138, 7)


@tile("racks", 1024, 96, wear=.5)
def sockets(t):
    ears(t, handles=False)
    for i in range(10):
        x = 60 + i * 70
        t.plate(x, 24, 56, 48, -4, 1, 5, col="#0a0b0c")
        for dx in (14, 28, 42):
            t.plate(x + dx - 2, 38 if dx != 28 else 46, 4, 14, -4, .4, .5, col="#000000")
        if t.rng.random() < .7:
            t.plate(x + 3, 27, 50, 42, 13, 3, 6, col="#1b1c1e", rough=.6)
            t.disc(x + 28, 48, 13, 6, 4, col="#141517", rough=.6)
    for i in range(4):
        t.plate(776 + i * 30, 28, 24, 40, -2, .8, 2, col="#141517")
        t.plate(779 + i * 30, 30 if i != 2 else 48, 18, 18, 5, 2, 2, col="#7a1d18" if i == 0 else "#2c3034")
    t.plate(904, 28, 66, 38, -2, .8, 2, col="#140605", rough=.2, keep=1.)
    t.text(937, 47, "13.8", 25, MONO, "#ff5a40", anchor="mm", glow=.9)


@tile("racks", 1024, 192, wear=.45)
def decoder(t):
    ears(t, 2)
    t.text(52, 22, "CORTICAL DECODER  8 CH", 15, BOLD, "#b3b8ba")
    for i in range(8):
        x = 70 + i * 58
        t.disc(x, 62, 15, 1, .8, col="#5c6063", rough=.35, metal=.9)
        t.disc(x, 62, 10, 7, 1, col="#8d9193", rough=.25, metal=.95)
        t.disc(x, 62, 6, -6, .8, col="#0a0a0a")
        t.disc(x, 62, 2, 4, 1, col="#a58b45", metal=.9)
        t.knob(x, 118, 14, t.rng.normal(0, 1.4))
        t.text(x, 152, ("GAIN", "OFFSET")[i % 2], 8, SANS, "#a0a5a8", anchor="mm")
        t.led(x, 172, 2.4, GREEN if i not in (3, 6) else AMBER, .3 * (i % 3), i != 6)
        if i in (0, 1, 4):
            c = ("#23262a", "#5a2624", "#23262a")[i % 3]
            t.disc(x, 62, 13, 12, 3, col="#7f8386", rough=.3, metal=.9)
            t.cable([(x, 62), (x + 6, 100), (x - 14, 150), (x - 6, 196)], 8, c)
    t.plate(548, 24, 260, 144, -4, 1.5, 6, col="#050708", rough=.12, metal=0., keep=1.)
    rng = np.random.default_rng(3)
    for row in range(5):
        y = 42 + row * 27
        last = None
        for k in range(120):
            v = y + rng.normal(0, 3) + (14 * math.sin(k * .9) if 40 + row * 6 < k < 52 + row * 6 else 0)
            if last is not None:
                t.bar(556 + k * 2.05 - 2.05, last, 556 + k * 2.05, v, 1.1, 0, False, col="#7dffb0", glow=.8)
            last = v
    for i, name in enumerate(("GRIEF", "SCENT", "FACES")):
        t.knob(850 + i * 48, 62, 17, [-.8, 2.1, .4][i])
        t.text(850 + i * 48, 96, name, 9, SANS, "#a0a5a8", anchor="mm")
    t.plate(836, 116, 46, 40, 4, 2, 4, col="#6e1f1a", rough=.45)
    t.text(859, 136, "CUT", 13, BOLD, "#e6d9cf", anchor="mm")
    tag(t, 896, 128, "D-0417", 78)


@tile("racks", 1024, 480, wear=.55)
def library(t):
    """A robot behind a window that fetches one memory after the other."""
    ears(t, 4)
    t.plate(50, 14, 700, 452, 3, 2, 5, col="#2f3337", rough=.42, metal=.5)
    t.plate(82, 46, 636, 388, -12, 2, 8, col="#07080a", rough=.1, metal=0., keep=1.)
    rng = np.random.default_rng(12)
    for j in range(4):
        for i in range(15):
            x, y = 96 + i * 41, 62 + j * 92
            if rng.random() < .16:
                continue
            c = shade(["#34383b", "#3a3f43", "#2e3235"][int(rng.integers(3))])
            t.plate(x, y, 34, 78, 3, 1, 1, col=c, rough=.5, metal=.3, keep=0.)
            t.plate(x + 5, y + 8, 24, 38, -1, .5, 1, col=shade(["#a97a52", "#8f5f68", "#5f7f92"][int(rng.integers(3))]) * .6, glow=.10 + .12 * rng.random(), keep=1.)
            t.plate(x + 5, y + 54, 24, 14, .4, .3, .5, col="#a9a493", rough=.8)
    t.plate(396, 46, 30, 388, 8, 2, 2, col="#6b6f72", rough=.3, metal=.8)
    t.plate(372, 214, 78, 58, 8, 3, 4, col="#8a6a1d", rough=.5)
    t.led(388, 230, 3, RED, .5)
    t.plate(430, 226, 60, 12, 5, 2, 2, col="#777b7e", metal=.8, rough=.3)
    t.plate(430, 250, 60, 12, 5, 2, 2, col="#777b7e", metal=.8, rough=.3)
    t.bar(738, 190, 738, 290, 9, 10, col="#85898c", rough=.3, metal=.9)
    t.plate(774, 24, 198, 118, -2, 1, 5, col="#0b0c0e", rough=.2)
    t.plate(784, 34, 178, 74, -1, .5, 2, col="#031318", rough=.12, glow=.10, keep=1.)
    t.text(792, 50, "FETCHING", 16, MONO, "#7fe9ff", glow=.75)
    t.text(792, 72, "09-4471/7", 16, MONO, "#7fe9ff", glow=.75)
    t.text(792, 94, "queue 212", 12, MONO, "#7fe9ff", glow=.6)
    for i in range(4):
        t.plate(784 + i * 46, 116, 38, 18, 3, 1.5, 3, col="#34383c")
    t.holes(780, 170, 184, 230, 12, 3.2, -5, slot=30, row=15)
    tag(t, 890, 430, "L-0002", 78)
    t.plate(780, 420, 92, 40, .5, .3, 1, col="#d2b63a", rough=.7, metal=0.)
    t.text(826, 432, "KEEP HANDS OUT", 9.5, BOLD, "#1b1a14", anchor="mm")
    t.text(826, 448, "arm moves without warning", 6.6, SANS, "#1b1a14", anchor="mm")


# --- behind and around the cabinets, and the floor they stand on

@tile("backs", 1024, 96, wear=.4, dirt=.8)
def rear_a(t):
    ears(t, handles=False)
    for i in range(2):
        x = 52 + i * 176
        t.plate(x, 6, 168, 84, 2, 1, 2, col="#55595c", rough=.4, metal=.8)
        t.holes(x + 8, 14, 74, 68, 7, 2.6, -5)
        t.plate(x + 96, 22, 46, 40, -4, 1, 4, col="#08090a")
        t.plate(x + 99, 25, 40, 34, 14, 3, 5, col="#161719", rough=.6)
        t.disc(x + 119, 42, 11, 8, 4, col="#111214", rough=.6)
        t.led(x + 154, 22, 2.4, GREEN)
        t.plate(x + 146, 38, 14, 40, 6, 2, 3, col="#7a2a22")
    for i in range(3):
        t.plate(420 + i * 92, 14, 84, 68, 0, .8, 2, col="#3b3f42", metal=.6)
        t.holes(426 + i * 92, 20, 72, 56, 7, 2.6, -5)
        t.screw(414 + i * 92, 20, 5)
    for i in range(4):
        t.plate(716 + i * 36, 22, 30, 28, -5, .6, 1, col="#060708")
        t.led(720 + i * 36, 58, 1.6, GREEN, .2 + i * .2, i < 3, False)
        if i in (0, 2, 3):
            t.plate(719 + i * 36, 24, 24, 24, 10, 2, 3, col=("#54606b", "#54606b", "#87762f", "#2a2d31")[i], rough=.55)
    t.plate(872, 30, 60, 26, -2, .8, 6, col="#2c4a86")
    t.plate(944, 24, 26, 40, -4, .8, 1, col="#07080a")


@tile("backs", 1024, 192, wear=.4, dirt=.8)
def rear_b(t):
    ears(t, 2, handles=False)
    for i in range(3):
        cx = 140 + i * 150
        t.plate(cx - 68, 14, 136, 136, 1, 1, 3, col="#4c5053", rough=.4, metal=.7)
        t.disc(cx, 82, 60, -9, 1, col="#050607")
        for k in range(7):
            a = k * 2 * math.pi / 7 + i
            t.bar(cx + math.cos(a) * 16, 82 + math.sin(a) * 16, cx + math.cos(a + .5) * 54, 82 + math.sin(a + .5) * 54, 17, 3, col="#1a1c1e")
        t.disc(cx, 82, 20, 5, 2, col="#232629")
        for r in (28, 42, 56):
            t.ring(cx, 82, r, 2.6, 9, col="#85898c", rough=.35, metal=.9)
        t.led(cx + 54, 162, 2.2, GREEN if i else AMBER)
    for i in range(6):
        t.plate(540 + i * 62, 12, 56, 168, 1, 1, 2, col="#45494c", rough=.45, metal=.7)
        t.screw(568 + i * 62, 22, 5)
        if i % 3 == 2:
            t.holes(546 + i * 62, 40, 44, 130, 7, 2.6, -5)
        else:
            for j in range(2 + i % 2):
                t.plate(552 + i * 62, 40 + j * 44, 32, 30, -5, .6, 1, col="#060708")
                if t.rng.random() < .75:
                    t.plate(555 + i * 62, 42 + j * 44, 26, 26, 10, 2, 3, col=pick(t, "#54606b", "#2a2d31", "#b8a452"), rough=.55)
                t.led(590 + i * 62, 44 + j * 44, 1.7, GREEN, t.rng.random(), True, False)


@tile("backs", 48, 672, wear=.6)
def rail(t):
    """The upright of a cabinet: square holes and the numbers of the units."""
    t.plate(0, 0, 48, 672, 1, .5, 0, col="#55595c", rough=.45, metal=.8)
    for u in range(7):
        for y in (18, 48, 78):
            t.plate(8, u * 96 + y - 9, 18, 18, -6, .8, 1.5, col="#08090a")
            if t.rng.random() < .25:
                t.plate(9, u * 96 + y - 8, 16, 16, 3, 1, 1, col="#9a9d9f", rough=.35, metal=.9)
                t.disc(17, u * 96 + y, 5, -4, .8, col="#0a0a0a")
        t.text(37, u * 96 + 48, str(28 - u), 10, SANS, "#c7cac8", anchor="mm")


@tile("backs", 112, 1024, wear=.5)
def strip(t):
    """Power along the back of a cabinet."""
    t.plate(0, 0, 112, 1024, 4, 2, 4, col="#1c1e20", rough=.5, metal=.3)
    t.plate(24, 12, 64, 60, -2, 1, 3, col="#150504", rough=.2, keep=1.)
    t.text(56, 44, "16.2", 24, MONO, "#ff5a40", anchor="mm", glow=.9)
    for i in range(12):
        y = 92 + i * 77
        t.plate(24, y, 64, 54, -4, 1, 6, col="#08090a")
        for dx in (16, 32, 48):
            t.plate(24 + dx - 2, y + (18 if dx != 32 else 28), 4, 14, -4, .4, .5, col="#000000")
        if t.rng.random() < .72:
            t.plate(28, y + 3, 56, 48, 14, 3, 7, col="#1b1c1e", rough=.6)
            t.disc(56, y + 27, 14, 7, 4, col="#131416", rough=.6)
            t.cable([(56, y + 27), (30, y + 50), (8, y + 40), (-6, y + 70)], 12, "#141517")
        t.led(98, y + 27, 2.6, GREEN if i != 7 else RED)


@tile("backs", 512, 1024, wear=0, dirt=1.)
def bundle(t):
    """Hundreds of cables, tied together by somebody who still cared."""
    t.plate(0, 0, 512, 1024, 0, col="#060607", rough=.9)
    cols = ["#2a2d31", "#1d1f22", "#3a4650", "#23262a", "#4e4527", "#33211f", "#1b1c1e", "#5d5f5c", "#27343c"]
    for layer in range(3):
        for i in range(26):
            x = i * 20 + t.rng.normal(0, 7)
            wob = t.rng.normal(0, 9, 6)
            t.cable([(x + wob[k] * (1.6 if layer == 2 else 1), k * 204.8) for k in range(6)], pick(t, 9, 11, 13, 15), pick(t, *cols), rough=.5)
    for i in range(5):
        x, y = t.rng.random() * 400, t.rng.random() * 800
        t.cable([(x, y), (x + 90, y + 60), (x + 40, y + 190), (x + 160, y + 260)], 10, pick(t, "#7d6b2c", "#6b2a26", "#6f7478"))
    for y in (120, 392, 640, 900):
        for x0 in (0, 172, 344):
            t.bar(x0 + 6, y + t.rng.normal(0, 6), x0 + 164, y + t.rng.normal(0, 6), 11, 7, col="#141517", rough=.5)


def floor_tile(t, seed, col="#4b4f50"):
    """A square of the raised floor: laminate on steel, trodden for thirty years."""
    t.plate(0, 0, t.w, t.h, 0, col="#0b0b0b", rough=.9)
    t.plate(1.5, 1.5, t.w - 3, t.h - 3, 5, 1.2, 2, col=col, rough=.42)
    rng = np.random.default_rng(seed)
    n = (t.h * S, t.w * S)
    grit = clouds(*n, 5, rng, 2)
    t.c *= (1 + (grit - .5) * .34)[..., None]
    t.c[grit > .82] *= .72
    t.c[grit < .18] *= 1.22
    for x, y in ((14, 14), (t.w - 14, 14), (14, t.h - 14), (t.w - 14, t.h - 14)):
        t.disc(x, y, 6.5, -2, .8, col="#1a1b1c")
        t.screw(x, y, 5, "#777a7c")
    walk = clouds(*n, 330, rng, 4)
    t.r += (walk - .45) * .42
    t.c *= (1 - .30 * smooth(.45, .8, walk))[..., None]
    for _ in range(26):     # heels and trolleys
        x, y, a, l = rng.random() * t.w, rng.random() * t.h, rng.random() * 6.3, 18 + rng.exponential(60)
        t.bar(x, y, x + math.cos(a) * l, y + math.sin(a) * l, .8 + rng.random() * 1.6, 0, False, col="#17181a" if rng.random() < .7 else "#8b8d8a", alpha=.10 + .25 * rng.random())


@tile("backs", 504, 504, wear=.1, dirt=.5, dust=.1)
def tile_a(t):
    floor_tile(t, 1)


@tile("backs", 504, 504, wear=.1, dirt=.7, dust=.1)
def tile_b(t):
    floor_tile(t, 2, "#474b4d")


@tile("backs", 504, 504, wear=.1, dirt=.6, dust=.1)
def tile_c(t):
    floor_tile(t, 3, "#505352")


@tile("backs", 504, 504, wear=.35, dirt=.6, dust=.1)
def tile_vent(t):
    """The cold air for the cabinets comes up through these."""
    t.plate(0, 0, t.w, t.h, 0, col="#0b0b0b", rough=.9)
    t.plate(1.5, 1.5, t.w - 3, t.h - 3, 5, 1.2, 2, col="#4e5254", rough=.4, metal=.7)
    t.holes(30, 30, t.w - 60, t.h - 60, 14, 4.6, -9, slot=22, row=17)
    for x, y in ((14, 14), (t.w - 14, 14), (14, t.h - 14), (t.w - 14, t.h - 14)):
        t.screw(x, y, 6)


@tile("backs", 1024, 1024, wear=.5, dirt=.9, dust=.7)
def cooler(t):
    """The front of a cooling unit: louvres that breathe in, a filter behind them."""
    t.plate(0, 0, 1024, 1024, 2, 2, 4, col="#4a4e50", rough=.45, metal=.3)
    t.plate(40, 40, 944, 944, -14, 3, 6, col="#0c0d0e", rough=.95)
    t.c[int(50 * S):int(974 * S), int(50 * S):int(974 * S)] *= (.6 + .9 * clouds(924 * S, 924 * S, 260, t.rng, 4))[..., None]
    for i in range(23):
        y = 58 + i * 40
        bent = t.rng.normal(0, 1.2)
        t.plate(48, y, 928, 25, 13, 9, 2, col="#565a5c", rough=.42, metal=.4)
        t.plate(48, y + 17 + bent, 928, 9, -7, 6, 1, col="#3a3d3f")
    for x in (344, 680):
        t.plate(x - 9, 44, 18, 936, 17, 2, 2, col="#505457", rough=.42, metal=.4)
    for x in (22, 1002):
        for y in (22, 512, 1002):
            t.screw(x, y, 9)


# --- the laboratories: instruments. About 2600 texels for a metre

@tile("tools", 640, 176, wear=.3)
def centrifuge(t):
    t.plate(0, 0, t.w, t.h, 2, 2, 6, col="#a9a89e", rough=.42)
    t.plate(24, 26, 270, 104, -2, 1.5, 6, col="#0d1011", rough=.15, keep=1.)
    t.plate(34, 36, 250, 84, 0, col="#0b2a26", rough=.12, glow=.16, keep=1.)
    t.text(48, 64, "4200", 46, MONO, "#8dffd8", glow=.9)
    t.text(172, 74, "rpm", 16, MONO, "#8dffd8", glow=.9)
    t.text(48, 102, "06:41 LEFT", 17, MONO, "#8dffd8", glow=.8)
    t.led(262, 52, 4, RED, .5)
    t.knob(356, 78, 30, .9, col="#2a2c2e")
    t.text(356, 136, "SPEED", 14, SANS, "#2a2c2e", anchor="mm")
    t.knob(448, 78, 30, -1.4, col="#2a2c2e")
    t.text(448, 136, "TIME", 14, SANS, "#2a2c2e", anchor="mm")
    t.plate(512, 44, 100, 40, 5, 3, 8, col="#8d2d25", rough=.4)
    t.text(562, 64, "STOP", 20, BOLD, "#efe4da", anchor="mm")
    t.plate(512, 96, 100, 40, 5, 3, 8, col="#3f6b52", rough=.4)
    t.text(562, 116, "START", 20, BOLD, "#e6efe6", anchor="mm")
    t.text(24, 150, "LID STAYS LOCKED UNTIL ROTOR STANDS", 11, SANS, "#4a4a44")


@tile("tools", 352, 448, wear=.35)
def pump(t):
    """A syringe that empties itself into somebody."""
    t.plate(0, 0, t.w, t.h, 3, 4, 14, col="#b3b0a2", rough=.45)
    t.plate(22, 22, 308, 120, -2, 2, 8, col="#101314", rough=.14, keep=1.)
    t.plate(30, 30, 292, 104, 0, col="#07211f", rough=.12, glow=.12, keep=1.)
    t.text(42, 58, "2.5", 52, MONO, "#9dffdf", glow=.9)
    t.text(148, 66, "ml/h", 19, MONO, "#9dffdf", glow=.8)
    t.text(42, 112, "AMNESTEN", 19, MONO, "#9dffdf", glow=.8)
    t.led(300, 48, 5, AMBER, .3)
    for i in range(12):
        x, y = 36 + i % 3 * 58, 166 + i // 3 * 50
        t.plate(x, y, 48, 40, 5, 3, 7, col="#d0cdbf", rough=.5)
        t.text(x + 24, y + 20, "123456789*0#"[i], 21, BOLD, "#33342f", anchor="mm")
    for i, (c, s) in enumerate((("#3f6b52", "RUN"), ("#8d2d25", "HALT"), ("#8b8d84", "BOLUS"))):
        t.plate(226, 168 + i * 62, 96, 50, 6, 3, 9, col=c, rough=.42)
        t.text(274, 193 + i * 62, s, 20, BOLD, "#eee8dc", anchor="mm")
    t.plate(24, 384, 304, 44, .5, .4, 2, col="#c9b13d", rough=.65)
    t.text(176, 406, "CHECK NAME ON WRIST TWICE", 17, BOLD, "#201d10", anchor="mm")


@tile("tools", 640, 128, wear=.3)
def monitor_keys(t):
    """The strip below the screen that watches a heart."""
    t.plate(0, 0, t.w, t.h, 3, 3, 8, col="#a7a598", rough=.45)
    for i in range(6):
        t.plate(24 + i * 66, 34, 54, 40, 4, 2.5, 6, col="#c9c6b7", rough=.5)
        t.text(51 + i * 66, 54, ("LEADS", "ALARM", "FREEZE", "TREND", "PRINT", "MENU")[i], 12, BOLD, "#33342f", anchor="mm")
    t.text(24, 98, "VNS  VIGIL 3", 20, BOLD, "#6d2722")
    t.knob(476, 60, 30, .3, col="#2f3133")
    t.led(560, 36, 5, GREEN)
    t.led(560, 60, 5, AMBER, 0, False)
    t.led(560, 84, 5, RED, .5, False)
    for i in range(3):
        t.text(576, 36 + i * 24, ("LINE", "BATT", "SILENT")[i], 12, SANS, "#3b3c36")


@tile("tools", 640, 192, wear=.5)
def gases(t):
    """Outlets in the wall: oxygen, laughing gas, air, vacuum."""
    t.plate(0, 0, t.w, t.h, 3, 2, 4, col="#8e908b", rough=.38, metal=.6)
    for i, (n, c) in enumerate((("O2", "#d9d9d2"), ("N2O", "#2b4a8c"), ("AIR", "#1c1d1f"), ("VAC", "#b79a27"))):
        x = 84 + i * 157
        t.disc(x, 92, 58, 2, 2, col=c, rough=.45, metal=0.)
        t.disc(x, 92, 42, 4, 2, col="#77797a", rough=.3, metal=.9)
        t.disc(x, 92, 22, -9, 1.5, col="#0a0b0c")
        t.disc(x, 92, 10, 5, 2, col="#9a9c9c", rough=.3, metal=.9)
        t.text(x, 170, n, 24, BOLD, "#24252a", anchor="mm")
        for s in (-1, 1):
            t.screw(x + s * 66, 22, 7)


@tile("tools", 352, 176, wear=.3, dirt=.8)
def outlet(t):
    t.plate(0, 0, t.w, t.h, 4, 4, 8, col="#a9a698", rough=.5)
    for i in range(2):
        x = 92 + i * 168
        t.disc(x, 88, 60, -7, 4, col="#97948a", rough=.55)
        for dx in (-24, 24):
            t.disc(x + dx, 88, 7, -8, 1, col="#030303")
        for dy in (-54, 54):
            t.plate(x - 7, 82 + dy, 14, 12, 3, 1, 2, col="#a58b45", metal=.8, rough=.4)
    t.screw(176, 88, 6)


@tile("tools", 176, 176, wear=.3, dirt=.8)
def lightswitch(t):
    t.plate(0, 0, t.w, t.h, 4, 4, 8, col="#a9a698", rough=.5)
    t.plate(34, 30, 52, 116, 4, 10, 4, col="#b9b6a8", rough=.45)
    t.plate(92, 30, 52, 116, 4, 10, 4, col="#b9b6a8", rough=.45)
    t.led(116, 134, 3, AMBER)


def gauge(t, unit, top, value, red=.78, name=""):
    """A round dial with a needle."""
    c, r = t.w / 2, t.w / 2 - 4
    t.plate(0, 0, t.w, t.h, 0, col="#202224")
    t.disc(c, c, r, 7, 3, col="#7d7f7e", rough=.32, metal=.9)
    t.disc(c, c, r * .86, -5, 2, col="#cfcabb", rough=.35, metal=0., keep=.6)
    low, span = -2.36, 4.72
    for i in range(51):
        a = low + span * i / 50
        big = i % 10 == 0
        s, k = math.sin(a), -math.cos(a)
        t.bar(c + s * r * .78, c + k * r * .78, c + s * r * (.62 if big else .70), c + k * r * (.62 if big else .70), 2.6 if big else 1.3, 0, False, col="#a32b22" if i / 50 >= red else "#1d1e1f")
        if big:
            t.text(c + s * r * .48, c + k * r * .48, f"{top * i / 50:g}", r * .15, BOLD, "#1d1e1f", anchor="mm")
    t.text(c, c + r * .34, unit, r * .15, SANS, "#1d1e1f", anchor="mm")
    t.text(c, c + r * .56, name, r * .11, SANS, "#5a2a24", anchor="mm")
    a = low + span * value
    s, k = math.sin(a), -math.cos(a)
    t.bar(c - s * r * .18, c - k * r * .18, c + s * r * .72, c + k * r * .72, 3.4, 2, False, col="#141415")
    t.disc(c, c, r * .09, 3, 1, col="#141415", rough=.3)


@tile("tools", 224, 224, wear=.2)
def gauge_bar(t):
    gauge(t, "bar", 10, .56, .8, "HELIUM")


@tile("tools", 224, 224, wear=.2, dirt=.9)
def gauge_kelvin(t):
    gauge(t, "K", 25, .81, .7, "COLD HEAD")


@tile("tools", 224, 224, wear=.2)
def gauge_vacuum(t):
    gauge(t, "mbar", 100, .13, .5, "VACUUM")


@tile("tools", 176, 256, wear=.5)
def keypad(t):
    t.plate(0, 0, t.w, t.h, 4, 4, 10, col="#2a2d30", rough=.42, metal=.4)
    t.plate(20, 18, 136, 40, -2, 1.5, 4, col="#160606", rough=.15, keep=1.)
    t.text(88, 39, "LOCKED", 21, MONO, "#ff5a48", anchor="mm", glow=.85)
    for i in range(12):
        x, y = 22 + i % 3 * 46, 74 + i // 3 * 42
        t.plate(x, y, 40, 35, 4, 2.5, 5, col="#54585b", rough=.4, metal=.5)
        t.text(x + 20, y + 18, "123456789C0E"[i], 17, BOLD, "#d5d8d6" if i not in (1, 4, 7) else "#8d8f8d", anchor="mm")


@tile("tools", 448, 640, wear=.3)
def scanner(t):
    """The panel on the ring: moves the bed, starts, stops."""
    t.plate(0, 0, t.w, t.h, 3, 4, 26, col="#b6b4a8", rough=.42)
    t.plate(34, 34, 380, 210, -2, 2, 12, col="#0a0c0d", rough=.12, keep=1.)
    t.text(54, 70, "BED", 22, MONO, "#9ddcff", glow=.7)
    t.text(54, 118, "+0412", 58, MONO, "#9ddcff", glow=.9)
    t.text(286, 126, "mm", 24, MONO, "#9ddcff", glow=.7)
    t.text(54, 176, "FIELD 3.0 T   ON", 24, MONO, "#ffb03a", glow=.8)
    t.text(54, 214, "HEAD FIRST, FACE UP", 18, MONO, "#9ddcff", glow=.6)
    for i, a in enumerate((0, 90, 180, 270)):
        x, y = 144 + 74 * math.sin(math.radians(a)), 374 - 74 * math.cos(math.radians(a))
        t.disc(x, y, 33, 5, 4, col="#d0cdc0", rough=.5)
        s, c = math.sin(math.radians(a)), -math.cos(math.radians(a))
        for k in (-1, 1):
            t.bar(x + s * 14, y + c * 14, x - s * 6 + k * c * 13, y - c * 6 + k * s * 13, 4, 0, False, col="#33342f")
    t.led(144, 374, 8, TEAL)
    t.disc(334, 346, 50, 3, 3, col="#c0a225", rough=.45)
    t.disc(334, 346, 36, 13, 6, col="#a02a20", rough=.35)
    t.text(334, 420, "STOP", 24, BOLD, "#7a2018", anchor="mm")
    for i in range(3):
        t.plate(52 + i * 122, 496, 104, 56, 6, 3, 10, col=("#3f6b52", "#c9c6b7", "#c9c6b7")[i], rough=.45)
        t.text(104 + i * 122, 524, ("SCAN", "LIGHT", "TALK")[i], 22, BOLD, ("#e6efe6", "#33342f", "#33342f")[i], anchor="mm")
    t.text(224, 592, "NO METAL PAST THIS POINT", 21, BOLD, "#7a2018", anchor="mm")


@tile("tools", 768, 128, wear=.3)
def hood(t):
    """Air of the fume hood, and somebody who never trusted it."""
    t.plate(0, 0, t.w, t.h, 3, 2, 6, col="#8d8f8a", rough=.42)
    t.plate(20, 20, 190, 74, -2, 1.5, 5, col="#0b0f0c", rough=.14, keep=1.)
    t.text(32, 58, "0.31", 44, MONO, "#ff6a48", glow=.9)
    t.text(156, 68, "m/s", 17, MONO, "#ff6a48", glow=.7)
    t.led(246, 40, 6, RED, .5)
    t.text(262, 40, "AIRFLOW LOW", 17, SANS, "#2a2b28")
    t.led(246, 74, 6, GREEN, 0, False)
    t.text(262, 74, "SAFE", 17, SANS, "#2a2b28")
    for i in range(3):
        t.plate(400 + i * 72, 34, 58, 58, 5, 3, 7, col="#c4c1b3", rough=.5)
        t.text(429 + i * 72, 63, ("FAN", "LAMP", "MUTE")[i], 17, BOLD, "#33342f", anchor="mm")
    t.plate(628, 24, 124, 82, .5, .3, 1, col="#d8cf86", rough=.85)
    t.text(690, 46, "it lies.", 19, HAND, "#1f1d22", anchor="mm")
    t.text(690, 74, "hold your", 15, HAND, "#1f1d22", anchor="mm")
    t.text(690, 92, "breath", 15, HAND, "#1f1d22", anchor="mm")


@tile("tools", 512, 96, wear=.2)
def fridge(t):
    t.plate(0, 0, t.w, t.h, 2, 2, 4, col="#3a3d40", rough=.4, metal=.3)
    t.plate(150, 14, 212, 66, -2, 1.5, 5, col="#08090b", rough=.12, keep=1.)
    t.text(256, 48, "-81.4", 46, MONO, "#8fd6ff", anchor="mm", glow=.95)
    t.text(376, 60, "C", 18, BOLD, "#b7bcbe")
    t.led(420, 48, 4, GREEN)
    t.led(440, 48, 4, AMBER, .4)
    t.text(24, 40, "TISSUE", 19, BOLD, "#b7bcbe")
    t.text(24, 64, "bank 4", 15, SANS, "#b7bcbe")


@tile("tools", 768, 416, wear=.35)
def scope(t):
    """An oscilloscope that somebody has rebuilt to listen to nerves."""
    t.plate(0, 0, t.w, t.h, 3, 3, 8, col="#6f7470", rough=.45, metal=.2)
    t.plate(26, 34, 414, 336, -5, 5, 22, col="#07130e", rough=.12, keep=1.)
    for i in range(9):
        t.bar(48 + i * 46.5, 52, 48 + i * 46.5, 352, .9, 0, False, col="#1d5a41", glow=.22)
    for i in range(7):
        t.bar(48, 52 + i * 50, 420, 52 + i * 50, .9, 0, False, col="#1d5a41", glow=.22)
    last = None
    for k in range(180):
        u = k / 179
        beat = math.exp(-((u * 4 % 1 - .5) / .035) ** 2) * 100 - math.exp(-((u * 4 % 1 - .57) / .03) ** 2) * 44
        v = 214 - beat + 7 * math.sin(k * .5) + t.rng.normal(0, 1.6)
        if last is not None:
            t.bar(48 + (k - 1) * 2.08, last, 48 + k * 2.08, v, 2.4, 0, False, col="#8dffb8", glow=.95)
        last = v
    t.text(462, 40, "VNS  AXON 2", 22, BOLD, "#1e2220")
    for i in range(8):
        t.knob(496 + i % 4 * 70, 104 + i // 4 * 96, 21 if i < 4 else 15, t.rng.normal(0, 1.5), col="#1f2223")
        t.text(496 + i % 4 * 70, 146 + i // 4 * 86, ("VOLT", "TIME", "POS", "TRIG", "FOCUS", "BEAM", "HOLD", "X")[i], 13, SANS, "#1e2220", anchor="mm")
    for i in range(4):
        x = 496 + i * 70
        t.disc(x, 322, 23, 2, 1, col="#4a4e4d", rough=.35, metal=.9)
        t.disc(x, 322, 15, 9, 1.5, col="#9a9d9d", rough=.25, metal=.95)
        t.disc(x, 322, 9, -8, 1, col="#0a0a0a")
        if i in (0, 2):
            t.disc(x, 322, 20, 14, 4, col="#83878a", rough=.3, metal=.9)
            t.cable([(x, 322), (x + 10, 360), (x - 16, 400), (x - 8, 430)], 12, "#1b1c1e")
    t.led(462, 392, 4, GREEN)


@tile("tools", 512, 352, wear=.4)
def supply(t):
    t.plate(0, 0, t.w, t.h, 3, 3, 6, col="#53585a", rough=.45, metal=.3)
    for i in range(2):
        x = 26 + i * 240
        t.plate(x, 26, 214, 88, -3, 2, 5, col="#0c0605", rough=.14, keep=1.)
        t.text(x + 107, 72, ("24.00", "03.71")[i], 56, MONO, "#ff6a48", anchor="mm", glow=.95)
        t.text(x + 192, 104, "VA"[i], 16, BOLD, "#c9cdca")
        t.knob(x + 60, 176, 28, (-1, 1.7)[i])
        t.knob(x + 150, 176, 28, (.4, -.6)[i])
        t.text(x + 60, 228, "COARSE", 13, SANS, "#c9cdca", anchor="mm")
        t.text(x + 150, 228, "FINE", 13, SANS, "#c9cdca", anchor="mm")
        for k, c in enumerate(("#1a1b1c", "#355a46", "#8c2b22")):
            t.disc(x + 40 + k * 66, 286, 17, 10, 3, col=c, rough=.4)
            t.disc(x + 40 + k * 66, 286, 7, -9, 1, col="#0a0a0a")
    t.cable([(66, 286), (90, 320), (60, 360)], 12, "#161718")
    t.cable([(198, 286), (170, 326), (190, 360)], 12, "#6d231d")


@tile("tools", 896, 512, wear=.3)
def analyser(t):
    """The front of a machine that counts what is left in a sample."""
    t.plate(0, 0, t.w, t.h, 3, 5, 16, col="#a8a79b", rough=.44)
    t.plate(28, 30, 520, 330, -3, 3, 14, col="#141719", rough=.12, keep=1.)
    for j in range(5):
        for i in range(11):
            x, y = 74 + i * 43, 76 + j * 56
            t.disc(x, y, 17, 5, 2, col="#4a4e50", rough=.35, metal=.7, keep=.5)
            t.disc(x, y, 12, -3, 1, col=pick(t, "#5a1712", "#6e2016", "#7a6a42", "#2a2c2e", "#5a1712"), rough=.2, keep=.5)
    t.bar(300, 34, 300, 356, 16, 14, col="#85888a", rough=.3, metal=.9)
    t.plate(268, 160, 64, 52, 14, 4, 6, col="#c9c6b7", rough=.45)
    t.bar(560, 120, 560, 270, 14, 12, col="#7b7e80", rough=.3, metal=.8)
    t.plate(592, 34, 276, 176, -2, 2, 8, col="#0a0c0d", rough=.12, keep=1.)
    for i, s in enumerate(("RUN 0417", "RECALL  12 %", "GRIEF    3 %", "NAME     0 %", "> RESIDUE")):
        t.text(608, 58 + i * 31, s, 21, MONO, AMBER if i == 4 else "#a8f0ff", glow=.85)
    for i in range(8):
        t.plate(596 + i % 4 * 68, 234 + i // 4 * 56, 58, 44, 5, 3, 7, col="#c9c6b7", rough=.5)
    t.holes(596, 370, 262, 110, 13, 3.6, -5, slot=30, row=16)
    t.text(34, 402, "MNEMOGRAPH", 34, BOLD, "#33342f")
    t.text(34, 436, "for clinical use on consenting adults only", 16, SANS, "#4a4a44")
    t.plate(32, 458, 190, 30, .5, .3, 1, col="#c3beae", rough=.8)
    t.text(40, 474, "SERVICED 11.84   K.", 14, TYPE, "#2a2824")
    t.led(520, 420, 6, GREEN)
    t.led(520, 446, 6, AMBER, .4)


@tile("tools", 1024, 448, wear=.6, dirt=.8)
def console(t):
    """The desk in front of the core: rows of switches, and one that nobody touches."""
    t.plate(0, 0, t.w, t.h, 3, 3, 6, col="#454a4c", rough=.48, metal=.4)
    for g, name in enumerate(("PUMPS", "COOLING", "VALVES", "FIELD")):
        x0 = 26 + g * 176
        t.plate(x0, 26, 164, 188, -1, 1, 4, col="#3b4042")
        t.text(x0 + 82, 44, name, 17, BOLD, "#c9cdca", anchor="mm")
        for i in range(6):
            x, y = x0 + 32 + i % 3 * 50, 96 + i // 3 * 74
            t.disc(x, y, 13, 2, 1, col="#808486", rough=.3, metal=.9)
            t.bar(x, y, x + t.rng.normal(0, 1), y + (13 if t.rng.random() < .3 else -13), 9, 13, col="#b1b4b4", rough=.25, metal=.95)
            on = t.rng.random() < .75
            t.led(x, y - 32, 4, [GREEN, GREEN, AMBER, RED][int(t.rng.integers(4))], 0 if t.rng.random() < .7 else .4, on)
    t.plate(26, 234, 516, 186, -2, 2, 4, col="#2b2f31")
    for i in range(30):
        x, y = 40 + i % 10 * 50, 248 + i // 10 * 56
        c = pick(t, "#a9a698", "#a9a698", "#8f8c80", "#6a2a22", "#3f5a4a")
        lit = t.rng.random() < .3
        t.plate(x, y, 42, 46, 6, 3, 4, col=c if not lit else "#ffd79a", rough=.45, glow=.45 if lit else 0.)
        t.text(x + 21, y + 24, ("A1 A2 B1 B2 C1 C2 D1 D2 E1 E2 F1 F2 G1 G2 H1 H2 J1 J2 K1 K2 L1 L2 M1 M2 N1 N2 P1 P2 R1 R2").split()[i], 13, BOLD, "#2a2b28", anchor="mm")
    t.plate(566, 234, 200, 186, 2, 2, 6, col="#b99a24", rough=.5)
    for i in range(8):
        t.bar(566 + i * 34, 420, 600 + i * 34, 386, 12, 0, False, col="#1a1914")
    t.disc(666, 312, 50, 3, 3, col="#7d8082", rough=.35, metal=.9)
    t.disc(666, 312, 40, 15, 7, col="#9c271d", rough=.35)
    t.text(666, 256, "QUENCH", 26, BOLD, "#1a1914", anchor="mm")
    t.plate(742, 26, 256, 188, -1, 1, 4, col="#3b4042")
    for i in range(6):
        x = 768 + i * 38
        t.plate(x, 62, 20, 124, -5, 1.5, 4, col="#101213")
        y = 74 + t.rng.random() * 78
        t.plate(x - 5, y, 30, 22, 14, 4, 3, col="#c4c1b3", rough=.45)
    t.text(870, 44, "CURRENT", 17, BOLD, "#c9cdca", anchor="mm")
    t.disc(842, 326, 34, 3, 2, col="#808486", rough=.3, metal=.9)
    t.disc(842, 326, 22, 6, 2, col="#a5a8a9", rough=.25, metal=.95)
    t.plate(838, 312, 8, 28, -8, 1, 2, col="#050505")
    t.text(842, 380, "KEY", 16, BOLD, "#c9cdca", anchor="mm")
    t.plate(896, 254, 104, 142, .5, .3, 1, col="#d8d3c2", rough=.85, metal=0.)
    for i, s in enumerate(("night", "shift:", "leave", "it ON", "- K.")):
        t.text(948, 274 + i * 25, s, 17, HAND, "#1f1d22", anchor="mm")


@tile("tools", 288, 288, wear=.6, dirt=1., dust=0.)
def drain(t):
    t.plate(0, 0, t.w, t.h, 0, col="#6a6d6a", rough=.35, metal=.7)
    t.disc(144, 144, 138, 3, 3, col="#7d807f", rough=.32, metal=.9)
    t.disc(144, 144, 116, -3, 1, col="#6d706f", rough=.32, metal=.9)
    for r in (30, 54, 78, 102):
        n = int(r / 6)
        for k in range(n):
            a = k * 2 * math.pi / n
            t.bar(144 + r * math.cos(a), 144 + r * math.sin(a), 144 + r * math.cos(a + 3.6 / n), 144 + r * math.sin(a + 3.6 / n), 9, -9, False, col="#030303", rough=.9)
    t.screw(144, 144, 9)


@tile("tools", 320, 224, wear=.6, dirt=.7)
def index_a(t):
    index_drawer(t, "MOR - MUR", 3)


@tile("tools", 320, 224, wear=.6, dirt=.7)
def index_b(t):
    index_drawer(t, "UNCLAIMED", 5)


@tile("tools", 320, 224, wear=.6, dirt=.7)
def index_c(t):
    index_drawer(t, "2171 / 07", 8)


def index_drawer(t, what, seed):
    """One small drawer out of hundreds."""
    t.plate(0, 0, t.w, t.h, 0, col="#0a0b0b", rough=.9)
    t.plate(4, 4, t.w - 8, t.h - 8, 6, 2, 3, col="#48504c", rough=.46, metal=.45)
    t.plate(58, 40, 204, 62, 3, 1.5, 2, col="#7f8280", rough=.35, metal=.9)
    t.plate(66, 47, 188, 48, -2, 1, 1, col="#cfc8b2", rough=.8, metal=0.)
    t.text(160, 72, what, 26, TYPE if seed != 5 else HAND, "#26241f", anchor="mm")
    t.plate(110, 130, 100, 40, -5, 4, 18, col="#141616")
    t.plate(110, 126, 100, 20, 9, 5, 10, col="#7f8280", rough=.33, metal=.9)


@tile("tools", 512, 288, wear=.4, dirt=1., dust=.8)
def grille(t):
    """Where the used air goes."""
    t.plate(0, 0, t.w, t.h, 3, 2, 3, col="#8b8d86", rough=.5)
    t.plate(28, 28, t.w - 56, t.h - 56, -8, 2, 2, col="#0a0a0a", rough=.95)
    for i in range(13):
        t.plate(30, 34 + i * 17.4, t.w - 60, 10, 8, 5, 1, col="#85877f", rough=.5)
    for x in (14, t.w - 14):
        for y in (14, t.h - 14):
            t.screw(x, y, 6)


@tile("tools", 320, 208, wear=.35, dirt=.7)
def tank(t):
    """What a vessel full of liquid nitrogen has to say."""
    t.plate(0, 0, t.w, t.h, 3, 3, 8, col="#8c8f8b", rough=.45)
    t.plate(16, 16, 200, 104, -4, 3, 6, col="#0a1210", rough=.12, keep=1.)
    t.text(24, 32, "LEVEL", 14, SANS, "#7fb89c", glow=.45)
    t.text(204, 32, "LN2", 14, SANS, "#7fb89c", anchor="rm", glow=.45)
    t.text(116, 72, "41.2", 50, MONO, "#9dffcb", anchor="mm", glow=.9)
    for i in range(12):
        t.plate(26 + i * 15, 104, 11, 8, 0, .4, 1, col="#9dffcb" if i < 5 else "#1b3a2c", glow=.7 if i < 5 else .1, keep=1.)
    for i, (what, col, on) in enumerate((("FILL", GREEN, .1), ("LOW", AMBER, .9), ("LID", RED, .1))):
        t.led(238, 30 + i * 32, 4.5, col, on)
        t.text(252, 30 + i * 32, what, 14, BOLD, "#24272a")
    for i in range(4):
        t.plate(20 + i * 50, 136, 40, 30, 5, 3, 5, col=["#26292b", "#26292b", "#26292b", "#6b2a26"][i], rough=.6)
        t.text(40 + i * 50, 182, ("MUTE", "SET", "FILL", "STOP")[i], 12, SANS, "#24272a", anchor="mm")
    t.disc(268, 156, 26, 4, 3, col="#3a3d3e", rough=.4, metal=.7)
    t.bar(268, 156, 280, 138, 6, 6, col="#1a1b1c")
    for x in (9, t.w - 9):
        for y in (9, t.h - 9):
            t.screw(x, y, 4)


@tile("tools", 208, 208, wear=.6, dirt=.8, dust=.3)
def tank_label(t):
    """Cold enough to break a finger."""
    t.plate(0, 0, t.w, t.h, 0, col="#c2c3bb", rough=.5)
    t.plate(0, 0, t.w, 44, 0, col="#23486a", rough=.5)
    t.text(104, 23, "LIQUID NITROGEN", 20, BOLD, "#cfd6d8", anchor="mm")
    t.plate(12, 54, 70, 70, 0, col="#c29a1e", rough=.5)
    for k in range(3):
        a = math.radians(90 + k * 60)
        t.bar(47 - 26 * math.cos(a), 89 - 26 * math.sin(a), 47 + 26 * math.cos(a), 89 + 26 * math.sin(a), 6, 0, False, col="#16150f")
    t.text(94, 66, "-196 C", 27, BOLD, "#1c1f20")
    t.text(94, 90, "burns like fire", 13, SANS, "#1c1f20")
    t.text(94, 108, "steals the air", 13, SANS, "#1c1f20")
    for i, line in enumerate(("Gloves. Goggles. Door open.", "Never alone, never at night.", "Lid shut or they thaw.")):
        t.text(12, 144 + i * 19, line, 13, SANS, "#1c1f20")


@tile("tools", 640, 104, wear=.8, dirt=.8, dust=.2)
def unclaimed(t):
    """Nobody has asked for these."""
    t.plate(0, 0, t.w, t.h, 0, col="#0a0b0b", rough=.9)
    t.plate(3, 3, t.w - 6, t.h - 6, 3, 2, 8, col="#30383c", rough=.28)
    t.text(t.w / 2, 46, "UNCLAIMED", 62, BOLD, "#b9b3a0", anchor="mm")
    t.text(t.w / 2, 86, "KEPT FOR 30 YEARS  -  THEN THEY ARE OURS", 14, SANS, "#8f8b7d", anchor="mm")
    for x in (16, t.w - 16):
        t.screw(x, t.h / 2, 5)


def directory(t, col, band, number, name, ways, gone=()):
    """The board opposite the lift: which floor this is, and what lies in which direction."""
    ink_ = "#c9c6b6"
    t.plate(0, 0, t.w, t.h, 0, col="#0a0b0b", rough=.9)
    t.plate(3, 3, t.w - 6, t.h - 6, 3, 2, 10, col=col, rough=.24)
    t.plate(3, 3, 157, t.h - 6, 0, 0, 10, col=band, rough=.24, to=3)
    t.text(82, t.h * .5 + 3, number, 240, BOLD, ink_, anchor="mm")
    t.text(182, 42, name, 38, BOLD, ink_)
    t.plate(182, 66, t.w - 210, 2.5, 0, 0, 0, col="#8f8d80", rough=.3, to=3)
    step = (t.h - 90) / len(ways)
    for i, way in enumerate(ways):
        y = 78 + step * (i + .5)
        for a, b in (((184, y), (210, y)), ((200, y - 9), (210, y)), ((200, y + 9), (210, y))):
            t.bar(*a, *b, 4, 0, False, col=ink_, rough=.3, to=3)
        t.text(226, y + 1, way, 27, SANS, "#c1beae")
        if i in gone:       # painted over, in a hurry
            for k in range(5):
                a, b = t.rng.normal(0, 4, 2)
                t.bar(218 + a, y - 11 + k * 5.5 + b * .4, 416 + b * 3, y - 10 + k * 5.5 + a * .4, 8, 0, False, col="#0e0f0f", rough=.6, to=3.4)
    for x in (14, t.w - 14):
        for y in (14, t.h - 14):
            t.screw(x, y, 5)


@tile("tools", 512, 320, wear=.75, dirt=.8, dust=.2)
def way_labs(t):
    directory(t, "#21352f", "#4f1f1a", "2", "LABORATORIES", ("THEATRE  1-4", "CONSENT", "CELLS  01-03", "SUPPLIES", "PROJECT  0"), (4,))


@tile("tools", 512, 320, wear=.7, dirt=.9, dust=.3)
def way_archive(t):
    directory(t, "#1d2c3a", "#5d5118", "3", "ARCHIVE", ("STACKS  A-H", "NETWORK", "CORE", "COOLING", "UNCLAIMED"))


@tile("tools", 832, 208, wear=.5, dirt=.5, dust=.2)
def packets(t):
    """Sixteen packets of medicine, eight in a row. None of them helps against remembering."""
    names = ("LETHEOL", "OMNEXIN", "NOCTURAL", "SALIN 0.9", "NOXATEM", "GAUZE", "MNESTIN", "PLACEBO",
             "HALCYDORM", "AMOBARB", "TAPE", "SOMNARIL", "CATGUT 2-0", "NEPENTH", "GLOVES M", "ATROPIN")
    cols = ("#b9bab4", "#aab4b6", "#b8b2a2", "#9fb0b4", "#b4a9a4", "#b9bab4", "#a9b0a6", "#b5b5ae")
    bands = ("#24527a", "#7a2d26", "#3e6b4c", "#23618a", "#54407a", "#2f6f6a", "#8a5f1f", "#55585a")
    for i, name in enumerate(names):
        x, y = i % 8 * 104, i // 8 * 104
        t.plate(x, y, 104, 104, 0, col="#0c0d0d", rough=.9)
        t.plate(x + 2, y + 2, 100, 100, 2, 1.5, 2, col=cols[(i * 5 + i // 8) % 8], rough=.55)
        band = bands[(i * 3 + i // 8) % 8]
        if i % 3 == 0:
            t.plate(x + 2, y + 2, 100, 26, 0, 0, 0, to=2, col=band, rough=.5)
        elif i % 3 == 1:
            t.plate(x + 2, y + 2, 22, 100, 0, 0, 0, to=2, col=band, rough=.5)
        else:
            t.plate(x + 2, y + 70, 100, 32, 0, 0, 0, to=2, col=band, rough=.5)
        left = x + (30 if i % 3 == 1 else 9)
        t.text(left, y + 42, name, 15 if len(name) < 9 else 13, BOLD, "#1c2226")
        t.text(left, y + 58, ("20 x 2 ml", "50 tabs", "100 pcs", "500 ml")[i % 4], 11, SANS, "#3a4247")


# --- screens: light and nothing else, 1024 x 640

INK = (8, 12, 16)


def canvas(w, h, col=INK):
    im = Image.new("RGB", (w * S, h * S), col)
    return im, ImageDraw.Draw(im)


def words(d, x, y, what, size, col, face=None, anchor="la"):
    d.text((x * S, y * S), what, fill=col, font=font(face or MONO, size), anchor=anchor)


def wire(d, points, col, wide=1.5):
    d.line([(x * S, y * S) for x, y in points], fill=col, width=max(1, round(wide * S)), joint="curve")


def block(d, x, y, w, h, col=None, line=None, wide=1):
    d.rectangle([x * S, y * S, (x + w) * S, (y + h) * S], fill=col, outline=line, width=round(wide * S))


def shown(im, soft=.35):
    """A picture on glass: a little bloom around everything bright."""
    a = np.asarray(im, "f4") / 255
    b = np.asarray(im.filter(ImageFilter.GaussianBlur(7 * S)), "f4") / 255
    return np.clip(a + b * soft, 0, 1)


@tile("screens", 1024, 640)
def screen_waves(w, h, rng):
    im, d = canvas(w, h)
    block(d, 0, 0, w, 34, (18, 34, 42))
    words(d, 14, 8, "SUBJECT 09-4471   MORROW, INES   F 34", 17, (180, 224, 232))
    words(d, w - 14, 8, "REC  02:41:07", 17, (255, 120, 96), anchor="ra")
    names = ["Fp1-F7", "F7-T3", "T3-T5", "T5-O1", "Fp1-F3", "F3-C3", "C3-P3", "P3-O1", "Fz-Cz", "Cz-Pz", "Fp2-F4", "F4-C4", "C4-P4", "P4-O2", "T4-T6", "T6-O2"]
    for i in range(9):
        wire(d, [(96 + i * 80, 44), (96 + i * 80, 560)], (17, 38, 42), 1)
    for i, n in enumerate(names):
        y = 62 + i * 31.5
        words(d, 14, y - 7, n, 12, (120, 170, 176))
        x = np.arange(0, 660, 1.5)
        noise = np.convolve(rng.normal(0, 1, len(x) + 40), np.hanning(9 + i % 4 * 5), "same")[:len(x)]
        wave = noise * 2.1 + 3.4 * np.sin(x * (.16 + .02 * (i % 5)) + i) * (0.4 + .6 * np.sin(x * .013 + i))
        burst = np.exp(-((x - 430) / 46) ** 2) * np.sin(x * .42) * (19 if 4 <= i <= 12 else 7)
        wire(d, list(zip(96 + x, np.clip(y + wave + burst, y - 26, y + 26))), (118, 240, 190) if i % 5 else (240, 214, 120), 1.3)
    block(d, 474, 44, 104, 520, None, (255, 96, 80), 1.6)
    words(d, 480, 548, "CUT 7", 13, (255, 120, 96))
    # How much of everything is left.
    words(d, 786, 52, "RETENTION", 15, (150, 200, 206))
    for i, (n, v) in enumerate((("FACES", .71), ("VOICES", .55), ("PLACES", .83), ("THE LAKE", .12), ("NAME", .94), ("FATHER", .04))):
        words(d, 786, 82 + i * 42, n, 14, (150, 200, 206))
        block(d, 786, 102 + i * 42, 220, 11, (20, 36, 40))
        block(d, 786, 102 + i * 42, 220 * v, 11, (250, 110, 84) if v < .2 else (96, 208, 190))
    words(d, 786, 348, "PULSE", 14, (150, 200, 206))
    words(d, 786, 364, "118", 58, (255, 176, 74))
    words(d, 906, 402, "bpm", 15, (255, 176, 74))
    words(d, 786, 446, "SEDATION", 14, (150, 200, 206))
    words(d, 786, 462, "LOW", 46, (255, 96, 80))
    block(d, 0, 590, w, 50, (12, 26, 32))
    words(d, 14, 606, "02:39 subject speaks. 02:40 subject asks for Ines. 02:41 cutting.", 15, (170, 200, 200))
    return shown(im)


def brain(size, level, rng):
    """A slice through a head, as a scanner sees it: bright folds, dark water."""
    n = size * S
    y, x = np.mgrid[0:n, 0:n].astype("f4") / n * 2 - 1
    grow = [.62, .80, .92, .98, .96, .86][level]
    a, b = x / (.74 * grow), (y + .02) / (.92 * grow)
    r = np.hypot(a, b)
    warp = clouds(n, n, n * .22, rng, 4)
    warp = (warp + warp[:, ::-1]) / 2 * .7 + clouds(n, n, n * .16, rng, 3) * .3      # nearly the same on both sides
    folds = np.abs(np.sin((r * 9 + warp * 17) + 3 * np.sin(np.arctan2(b, np.abs(a)) * 5 + warp * 6)))
    grey = smooth(.52, .80, r + .10 * (warp - .5))
    tissue = .62 - .20 * grey + .10 * (warp - .5)
    tissue *= 1 - .78 * smooth(.80, .985, folds) * smooth(.30, .72, r)
    tissue *= 1 - .75 * np.exp(-(x / .012) ** 2) * smooth(.1, .5, np.abs(y))       # between the halves
    if level in (2, 3, 4):       # the chambers in the middle
        for s in (-1, 1):
            u, v = (x * s - .10 - .05 * np.abs(y) * 3), y + .02
            tissue *= 1 - .92 * (1 - smooth(.7, 1.1, np.hypot(u / .055, v / (.30 if level == 3 else .2))))
    image = np.where(r < .93, tissue, 0)
    skull = np.exp(-((r - 1.075) / .030) ** 2) * .82 + np.exp(-((r - .985) / .016) ** 2) * .10
    image = image * (1 - smooth(.90, .95, r)) + skull
    if level < 2:
        for s in (-1, 1):        # the eyes
            image += .5 * (1 - smooth(.9, 1.1, np.hypot((x * s - .27) / .13, (y + .66) / .12)))
    return np.clip(image + rng.normal(0, .03, image.shape), 0, 1)


@tile("screens", 1024, 640)
def screen_slices(w, h, rng):
    im, d = canvas(w, h, (4, 5, 7))
    side = 232
    for i in range(6):
        b = brain(side, i, rng)
        rgb = np.dstack([b * .90, b * .97, b]) * 235
        if i in (2, 3):         # what they are looking for
            yy, xx = np.mgrid[0:side * S, 0:side * S] / (side * S)
            hot = np.exp(-(((xx - .66) / .07) ** 2 + ((yy - .52) / .09) ** 2)) * .95
            rgb = rgb * (1 - hot[..., None]) + np.array([255, 116, 40]) * hot[..., None]
        im.paste(Image.fromarray(rgb.astype("u1")), (int((16 + i % 3 * 244) * S), int((44 + i // 3 * 262) * S)))
        words(d, 20 + i % 3 * 244, 48 + i // 3 * 262, f"AX {18 + i * 7}", 12, (150, 176, 190))
    wire(d, [(16 + 244 + 153, 60), (16 + 244 + 153, 276)], (255, 150, 60), 1)
    words(d, 16, 12, "09-4471  T2  3.0 T  slice 5.0 mm", 16, (170, 196, 208))
    block(d, 760, 44, 248, 494, (12, 17, 22), (36, 50, 60), 1)
    for i, s in enumerate(("REGION", "hippocampus R", "", "CONTENT", "summer 2171", "lake, pier, father", "", "RISK", "speech      low", "name        low", "self      -high-", "", "APPROVED", "E. Voss")):
        words(d, 776, 58 + i * 31, s, 16, (255, 170, 80) if s.isupper() else (190, 212, 220))
    block(d, 776, 496, 216, 32, (120, 30, 24))
    words(d, 884, 502, "MARK FOR REMOVAL", 16, (255, 226, 214), anchor="ma")
    words(d, 16, 588, "W 1200  L 480      ZOOM 1.4      STACK 3/24", 14, (120, 146, 158))
    return shown(im, .2)


def afternoon(kind, w, h, rng):
    """One frame of somebody's life, blurred by thirty years."""
    n, m = h * S, w * S
    y, x = np.mgrid[0:n, 0:m].astype("f4")
    x, y = x / m, y / n
    a = np.zeros((n, m, 3), "f4")
    if kind == "lake":
        sky = np.stack([.95 - .5 * y, .62 - .2 * y, .42 + .1 * y], -1)
        a[:] = np.where((y < .55)[..., None], sky, np.stack([.30 + .3 * y, .28 + .1 * y, .32 - .0 * y], -1))
        a += (np.exp(-(((x - .68) / .06) ** 2 + ((y - .42) / .08) ** 2)) * .8)[..., None]
        a[(np.abs(x - .34) < .02 + (y - .6) * .12) & (y > .58)] = (.12, .09, .08)      # the pier
        a[(np.hypot((x - .345) / .02, (y - .50) / .035) < 1) | ((np.abs(x - .345) < .018) & (y > .52) & (y < .64))] = (.08, .06, .07)
    elif kind == "window":
        a[:] = (.16, .12, .10)
        a[(np.abs(x - .5) < .26) & (np.abs(y - .42) < .30)] = (1., .86, .58)
        a[(np.abs(x - .5) < .012) | (np.abs(y - .42) < .014) & (np.abs(x - .5) < .26)] = (.14, .1, .08)
        a[np.hypot((x - .30) / .09, (y - .62) / .20) < 1] = (.07, .05, .05)
    elif kind == "face":
        a[:] = (.34, .26, .22)
        a[np.hypot((x - .5) / .19, (y - .46) / .32) < 1] = (.78, .56, .44)
        a[np.hypot((x - .5) / .22, (y - .28) / .20) < 1] = (.20, .12, .08)
        for s in (-1, 1):
            a[np.hypot((x - .5 - s * .07) / .025, (y - .45) / .02) < 1] = (.1, .07, .06)
        a[np.hypot((x - .5) / .05, (y - .62) / .015) < 1] = (.45, .2, .18)
    elif kind == "cake":
        a[:] = (.09, .05, .05)
        for i in range(6):
            a += (np.exp(-(((x - .28 - i * .09) / .022) ** 2 + ((y - .48) / .06) ** 2)))[..., None] * np.array([1.4, .9, .4])
        a[(np.abs(x - .5) < .30) & (y > .62) & (y < .84)] = (.75, .55, .50)
        a += np.exp(-(((x - .5) / .4) ** 2 + ((y - .5) / .4) ** 2))[..., None] * np.array([.25, .12, .05])
    else:
        a[:] = (.05, .06, .09)
        for i in range(26):
            cx, cy = rng.random(), rng.random() * .7
            a += np.exp(-(((x - cx) / .02) ** 2 + ((y - cy) / .035) ** 2))[..., None] * shade(["#ff5c7a", "#5ce0ff", "#ffb84d"][i % 3]) * .9
        a[(np.abs(x - .5) < .05) & (y > .45)] = (.02, .02, .03)
    im = Image.fromarray((np.clip(a + rng.normal(0, .05, a.shape), 0, 1) * 255).astype("u1")).filter(ImageFilter.GaussianBlur(2.6 * S))
    return im


@tile("screens", 1024, 640)
def screen_cut(w, h, rng):
    """The workplace of a cutter: a life as a strip of film."""
    im, d = canvas(w, h, (12, 12, 15))
    block(d, 0, 0, w, 30, (28, 29, 34))
    words(d, 12, 6, "SESSION 0417    morrow_i / 2171 / summer", 16, (196, 198, 204))
    big = afternoon("lake", 512, 288, rng)
    im.paste(big, (24 * S, 50 * S))
    block(d, 24, 50, 512, 288, None, (90, 92, 100), 1)
    wire(d, [(140, 90), (260, 90), (260, 250), (140, 250), (140, 90)], (255, 92, 72), 2)
    words(d, 142, 254, "FATHER   0.98", 13, (255, 120, 96))
    im.paste(afternoon("face", 256, 144, rng), (560 * S, 50 * S))
    im.paste(afternoon("cake", 256, 144, rng), (560 * S, 204 * S))
    for i, s in enumerate(("EMOTION", "warm       .81", "fear       .06", "loss       .00", "", "KEEP       no", "COPY       yes", "CLIENT", "  on file")):
        words(d, 836, 54 + i * 30, s, 15, (150, 214, 224) if s.isupper() else (190, 192, 198))
    kinds = ["night", "window", "lake", "lake", "face", "lake", "cake", "window", "night", "face"]
    for row in range(2):
        y = 372 + row * 112
        for i in range(10):
            f = afternoon(kinds[(i + row * 3) % 10], 96, 76, rng)
            im.paste(f, (int((14 + i * 100) * S), int(y * S)))
        block(d, 14, y - 9, 996, 5, (52, 54, 60))
        block(d, 14, y + 80, 996, 14, (30, 31, 36))
        x = np.arange(0, 996, 2.)
        v = np.abs(np.convolve(rng.normal(0, 1, len(x) + 20), np.hanning(7), "same")[:len(x)]) * 2.4
        for a, b in zip(x, v):
            wire(d, [(14 + a, y + 87 - min(b, 7)), (14 + a, y + 87 + min(b, 7))], (96, 170, 180), 1)
    over = Image.new("RGB", im.size, (190, 30, 22))
    mask = Image.new("L", im.size, 0)
    ImageDraw.Draw(mask).rectangle([214 * S, 363 * S, 610 * S, 468 * S], fill=96)
    im.paste(over, (0, 0), mask)
    block(d, 214, 363, 396, 105, None, (255, 92, 72), 2)
    wire(d, [(412, 356), (412, 588)], (255, 236, 200), 2)
    words(d, 14, 602, "[Z] undo is not available for this subject", 15, (255, 150, 96))
    return shown(im, .2)


@tile("screens", 1024, 640)
def screen_list(w, h, rng):
    im, d = canvas(w, h, (6, 14, 14))
    words(d, 16, 12, "NIGHT SHIFT  /  THEATRE 2", 24, (150, 240, 214), BOLD)
    words(d, w - 16, 16, "03:12", 22, (150, 240, 214), anchor="ra")
    rows = [("BED", "SUBJECT", "SIGNED", "REMOVE", "STATE"), ("1", "ILES, D.", "yes", "the accident", "asleep"), ("2", "SANDE, E.", "yes", "her daughter", "asleep"), ("3", "OKORO, J.", "family", "11 years", "restless"),
            ("4", "HALE, M.", "no", "what she saw", "restrained"), ("5", "-", "", "", "clean bed"), ("6", "MORROW, A.", "no", "everything", "LOST"), ("7", "ADEYE, R.", "yes", "the war", "waking"),
            ("8", "unknown", "no", "-", "do not wake"), ("9", "LINDQVIST", "yes", "a song", "done 02:50"), ("10", "PRAN, S.", "debt", "childhood", "done 02:10")]
    for i, r in enumerate(rows):
        y = 62 + i * 46
        block(d, 12, y, w - 24, 42, (13, 34, 33) if i and i % 2 else (9, 22, 22) if i else (24, 66, 62))
        if r[4] in ("LOST", "restrained"):
            block(d, 12, y, w - 24, 42, (86, 22, 16))
        for x, s in zip((26, 100, 350, 480, 760), r):
            words(d, x, y + 10, s, 19 if i else 15, (255, 176, 150) if r[4] in ("LOST", "restrained") else (190, 232, 222))
    words(d, 16, 588, "6 staff on duty. 4 more needed. Nobody goes home before the list is done.", 17, (255, 184, 92))
    return shown(im)


@tile("screens", 1024, 640)
def screen_racks(w, h, rng):
    """The archive from above, one square for every cabinet."""
    im, d = canvas(w, h, (5, 9, 14))
    words(d, 16, 12, "ARCHIVE   HALL 3   15 m", 20, (160, 206, 236), BOLD)
    for row in range(6):
        for i in range(22):
            x, y = 20 + i * 31, 60 + row * 66 + (row // 2) * 22
            v = rng.random()
            c = (34, 74, 96) if v < .62 else (52, 128, 140) if v < .84 else (190, 116, 40) if v < .95 else (200, 48, 36)
            block(d, x, y, 26, 48, c)
            words(d, x + 13, y + 30, f"{18 + int(v * 14)}", 11, (200, 224, 232), anchor="ma")
        words(d, 712, 74 + row * 66 + (row // 2) * 22, "ABCDEF"[row], 20, (160, 206, 236), BOLD)
    x = np.arange(0, 640, 4.)
    for k, c in enumerate(((90, 190, 220), (250, 160, 70))):
        v = np.cumsum(rng.normal(0, 1, len(x))) * 1.6
        v -= v.mean()
        wire(d, list(zip(20 + x, 578 - k * 14 - np.clip(v, -34, 34) - x * .03 * k)), c, 2)
    block(d, 20, 524, 664, 96, None, (36, 60, 78), 1)
    for i, s in enumerate(("STORED", "41 208 911 h", "", "UNCLAIMED", "9 114 060 h", "", "LOST TODAY", "212 h", "", "COLD AISLE", "19.4 C", "", "CORE", "4.31 K  RISING")):
        words(d, 764, 62 + i * 38 * .98, s, 17 if s.isupper() and "K" not in s else 24, (120, 160, 186) if s.isupper() and "RISING" not in s else (255, 130, 80) if "RISING" in s else (206, 230, 240))
    return shown(im)


@tile("screens", 1024, 640)
def screen_log(w, h, rng):
    im, d = canvas(w, h, (3, 8, 5))
    said = ["mount /cold/09/4471 ...................... ok", "verify 212 blocks ........................ 3 bad", "retry ..................................... 3 bad", "copy summer_2171 -> client 0031 ........... ok",
            "unlink father ............................ ok", "unlink lake .............................. ok", "unlink ines .............................. refused", "unlink ines --force ...................... refused",
            "ps", "  PID  OWNER    WHAT", "    1  core     dream", "  417  evoss    cut --deep", "  418  evoss    listen", " 4471  ?        remember", "kill 4471", "kill: no such process", "ps | grep 4471", " 4471  ?        remember", "who",
            "evoss    penthouse   02:58", "null     ?           now", "$ _"]
    for i, s in enumerate(said):
        c = (255, 120, 90) if "refused" in s or "4471  ?" in s or s.startswith("null") else (128, 236, 150)
        words(d, 20, 16 + i * 27.6, s, 19, c)
    return shown(im, .5)


@tile("paper", 512, 288)
def screen_heart(w, h, rng):
    """What hangs over every bed."""
    im, d = canvas(w, h, (4, 7, 9))
    beat = lambda u: -44 * np.exp(-((u - .30) / .016) ** 2) + 14 * np.exp(-((u - .335) / .016) ** 2) - 9 * np.exp(-((u - .16) / .03) ** 2) - 13 * np.exp(-((u - .56) / .05) ** 2)
    x = np.arange(0, 350, 1.)
    wire(d, list(zip(12 + x, 70 + beat(x / 88 % 1))), (110, 255, 150), 2.4)
    wire(d, list(zip(12 + x, 150 - 24 * np.abs(np.sin(x / 88 * np.pi)) ** 3 + 5 * np.sin(x / 88 * np.pi * 2))), (90, 210, 255), 2.4)
    wire(d, list(zip(12 + x, 232 - 16 * np.sin(x / 120 * np.pi))), (255, 220, 110), 2.4)
    for y, n, v, c in ((22, "HR", "64", (110, 255, 150)), (110, "SpO2", "97", (90, 210, 255)), (198, "RESP", "12", (255, 220, 110))):
        words(d, 388, y, n, 16, c)
        words(d, 386, y + 14, v, 54, c)
    return shown(im, .4)


@tile("paper", 512, 288)
def screen_lost(w, h, rng):
    """The same one, over the bed that is not supposed to be empty."""
    im, d = canvas(w, h, (4, 7, 9))
    for y, c in ((70, (110, 255, 150)), (150, (90, 210, 255)), (232, (255, 220, 110))):
        wire(d, [(12, y), (362, y)], c, 2.4)
    for y, n, c in ((22, "HR", (110, 255, 150)), (110, "SpO2", (90, 210, 255)), (198, "RESP", (255, 220, 110))):
        words(d, 388, y, n, 16, c)
        words(d, 386, y + 14, "--", 54, c)
    block(d, 90, 96, 220, 54, (150, 26, 20))
    words(d, 200, 108, "LEADS OFF", 28, (255, 226, 214), anchor="ma")
    return shown(im, .4)


def watched(w, h, rng, eye, look, room, boxes, balls, lamp, name, clock, wide=1.05):
    """What a bad camera in a corner sees: a few boxes and round things in a room, by the light of
    one lamp. `room` and each of `boxes` are (low corner, high corner, how light), y is up."""
    n, m = h * S, w * S
    v, u = np.mgrid[0:n, 0:m].astype("f4")
    u, v = (u + .5) / m * 2 - 1, (1 - (v + .5) / n * 2) * h / w
    bend = 1 + .16 * (u * u + v * v)        # a cheap wide lens
    ahead = np.subtract(look, eye).astype("f4")
    ahead /= np.linalg.norm(ahead)
    right = np.cross(ahead, (0, 1, 0))
    right /= np.linalg.norm(right)
    up = np.cross(right, ahead)
    d = ahead + (u * bend * wide)[..., None] * right + (v * bend * wide)[..., None] * up
    d /= np.linalg.norm(d, axis=-1, keepdims=True)
    d = np.where(np.abs(d) < 1e-5, 1e-5, d)
    eye = np.asarray(eye, "f4")

    def cross(low, high, start, way):
        a, b = (np.asarray(low, "f4") - start) / way, (np.asarray(high, "f4") - start) / way
        return np.minimum(a, b).max(-1), np.maximum(a, b).min(-1), a, b

    _, best, a, b = cross(*room[:2], eye, d)
    axis = np.maximum(a, b).argmin(-1)
    normal = -np.eye(3, dtype="f4")[axis] * np.sign(d)
    normal *= np.eye(3)[axis]
    tone = np.full(best.shape, room[2], "f4")
    for low, high, light in boxes:
        t0, t1, a, b = cross(low, high, eye, d)
        hit = (t0 < t1) & (t0 > .05) & (t0 < best)
        axis = np.minimum(a, b).argmax(-1)
        out = -np.eye(3, dtype="f4")[axis] * np.sign(d)
        best, tone = np.where(hit, t0, best), np.where(hit, light, tone)
        normal = np.where(hit[..., None], out, normal)
    for mid, size, light in balls:
        k = 1 / np.asarray(size, "f4")
        o, q = (eye - np.asarray(mid, "f4")) * k, d * k
        A, B, C = (q * q).sum(-1), (o * q).sum(-1), (o * o).sum() - 1
        root = B * B - A * C
        t = (-B - np.sqrt(np.maximum(root, 0))) / A
        hit = (root > 0) & (t > .05) & (t < best)
        out = (o + q * t[..., None]) * k
        out /= np.linalg.norm(out, axis=-1, keepdims=True) + 1e-6
        best, tone = np.where(hit, t, best), np.where(hit, light, tone)
        normal = np.where(hit[..., None], out, normal)
    p = eye + d * best[..., None]
    to = np.asarray(lamp, "f4") - p
    far = np.linalg.norm(to, axis=-1)
    way = to / far[..., None]
    lit = np.maximum((normal * way).sum(-1), 0) / (.5 + .30 * far ** 2)
    # Whatever stands in the light throws a shadow.
    for low, high, _ in boxes:
        t0, t1, *_ = cross(low, high, p + normal * .02, np.where(np.abs(way) < 1e-5, 1e-5, way))
        lit = np.where((t0 < t1) & (t1 > 0) & (t0 > 0) & (t0 < far), lit * .12, lit)
    for mid, size, _ in balls:
        k = 1 / np.asarray(size, "f4")
        o, q = (p + normal * .03 - np.asarray(mid, "f4")) * k, way * k
        A, B, C = (q * q).sum(-1), (o * q).sum(-1), (o * o).sum(-1) - 1
        lit = np.where((B * B > A * C) & (B < 0) & (C > 0), lit * .15, lit)
    view = tone * (.035 + 1.9 * lit) * (.86 + .28 * clouds(n, m, 60 * S, rng, 5))
    glare = np.linalg.norm(np.cross(d, np.asarray(lamp, "f4") - eye), axis=-1)
    view += np.where((d * (np.asarray(lamp, "f4") - eye)).sum(-1) > 0, .5 * np.exp(-(glare / .22) ** 2), 0)
    view *= 1 - .45 * smooth(.6, 1.5, np.hypot(u, v * w / h))
    view = view / (1 + .7 * view)
    grain = np.kron(rng.normal(0, .020, (h // 2 + 1, w // 2 + 1)), np.ones((2 * S, 2 * S)))[:n, :m]
    view = np.clip((view + grain) * (.93 + .07 * np.sin(np.arange(n) * math.pi / S))[:, None], 0, 1)
    im = Image.fromarray((np.dstack([view * .84, view, view * .93]) * 255).astype("u1"))
    im = im.filter(ImageFilter.GaussianBlur(1.1 * S))
    q = ImageDraw.Draw(im)
    words(q, 12, 8, name, 18, (206, 220, 214))
    words(q, 12, h - 28, clock, 18, (206, 220, 214))
    words(q, w - 12, 8, "REC", 18, (230, 84, 70), anchor="ra")
    return shown(im, .22)


@tile("paper", 512, 288)
def screen_door(w, h, rng):
    """The corridor in front of the cells."""
    doors = [((1.42, 0, z - .8), (1.6, 2.3, z + .8), .16) for z in (3, 7, 11)] + [((1.40, 2.3, z - .9), (1.6, 2.42, z + .9), .5) for z in (3, 7, 11)]
    things = [((-1.5, 0, 8.6), (-1.0, .8, 10.2), .3), ((-1.5, 2.45, 0), (-.9, 2.8, 12), .22), ((.25, 0, 12.1), (.95, .06, 12.7), .1)]
    guard = [((-.35, 1.68, 6.4), (.12, .14, .12), .3), ((-.35, 1.22, 6.4), (.26, .34, .17), .14), ((-.47, .5, 6.4), (.10, .52, .11), .1), ((-.23, .5, 6.52), (.10, .52, .11), .1)]
    return watched(w, h, rng, (-1.25, 2.72, .25), (.2, 1.0, 7.2), ((-1.5, 0, 0), (1.5, 3, 14), .62), doors + things, guard, (.1, 2.85, 5.2), "CAM 14  CELLS", "03:12:44")


@tile("paper", 512, 288)
def screen_chair(w, h, rng):
    """The room with the mirror, and somebody who has been waiting for hours."""
    table = [((-.75, .70, -.38), (.75, .75, .38), .75), ((-.09, 0, -.09), (.09, .7, .09), .3)]
    chairs = [((-.24, .42, .66), (.24, .47, 1.12), .25), ((-.24, .47, 1.08), (.24, .92, 1.13), .25), ((.05, .42, -1.2), (.53, .47, -.74), .25), ((.05, .47, -1.2), (.53, .92, -1.15), .25)]
    paper_ = [((-.30, .751, -.05), (-.08, .754, .26), 1.3), ((.38, .75, -.05), (.46, .86, .03), .9)]
    who = [((0, 1.20, .72), (.105, .13, .12), .5), ((0, .88, .86), (.22, .30, .15), .8), ((-.20, .80, .60), (.06, .06, .24), .8), ((.20, .80, .60), (.06, .06, .24), .8), ((-.10, .50, .66), (.09, .09, .28), .55), ((.10, .50, .66), (.09, .09, .28), .55)]
    return watched(w, h, rng, (2.6, 2.7, -1.5), (.05, .7, .28), ((-3, 0, -1.7), (3, 3, 1.7), .6), table + chairs + paper_, who, (.1, 2.35, .05), "CAM 21  CONSENT", "03:12:44", .95)


@tile("paper", 512, 288)
def screen_field(w, h, rng):
    im, d = canvas(w, h, (8, 6, 4))
    words(d, 14, 10, "MAIN COIL", 17, (255, 190, 100))
    words(d, 14, 34, "4.31 K", 50, (255, 120, 72))
    words(d, 14, 100, "LIMIT 4.60 K", 15, (255, 190, 100))
    x = np.arange(0, 480, 3.)
    v = 236 - x * .11 - np.convolve(rng.normal(0, 1, len(x) + 10), np.hanning(7), "same")[:len(x)] * 2
    wire(d, list(zip(16 + x, v)), (255, 140, 80), 2.4)
    wire(d, [(16, 160), (496, 160)], (200, 40, 30), 1.4)
    block(d, 14, 132, 484, 142, None, (90, 60, 34), 1)
    words(d, 300, 40, "HELIUM", 15, (255, 190, 100))
    words(d, 300, 58, "31 %", 34, (255, 190, 100))
    return shown(im, .4)


# --- paper: labels, notices, things somebody wrote down

def sheet_of(w, h, rng, col="#cfcabb", stains=.5):
    """Paper that has been here for a while."""
    n, m = h * S, w * S
    a = np.empty((n, m, 3), "f4")
    a[:] = shade(col)
    a *= (.93 + .10 * clouds(n, m, 90 * S, rng, 5))[..., None]
    a += rng.normal(0, .012, a.shape)
    old = smooth(.60, .92, clouds(n, m, 160 * S, rng, 4)) * stains
    a = a * (1 - old[..., None] * np.array([.18, .28, .42], "f4"))
    y, x = np.mgrid[0:n, 0:m]
    edge = np.minimum(np.minimum(x, m - 1 - x), np.minimum(y, n - 1 - y)) / S
    a *= (1 - .16 * np.exp(-edge / 5))[..., None]
    im = Image.fromarray((np.clip(a, 0, 1) * 255).astype("u1"))
    return im, ImageDraw.Draw(im)


def paper(im):
    return np.asarray(im, "f4") / 255


def scrawl(im, x, y, what, size, col, rng, face=None, turn=0.):
    """Handwriting that does not keep to the line."""
    f = font(face or PEN, size)
    box = f.getbbox(what)
    m = Image.new("L", (int(box[2] + 8), int(box[3] + 8)))
    ImageDraw.Draw(m).text((4, 4), what, fill=230, font=f)
    m = m.rotate(turn or rng.normal(0, 1.2), expand=True, resample=Image.BICUBIC)
    im.paste(Image.new("RGB", m.size, col), (int(x * S), int(y * S)), m)


def fold(im, rng):
    d = ImageDraw.Draw(im, "RGBA")
    w, h = im.size
    d.line([(0, h * .5), (w, h * .5 + rng.normal(0, 3))], fill=(70, 60, 50, 46), width=2)
    d.line([(0, h * .5 + 3), (w, h * .5 + 3)], fill=(255, 255, 250, 40), width=2)


@tile("paper", 320, 448)
def notice_consent(w, h, rng):
    im, d = sheet_of(w, h, rng)
    words(d, w / 2, 20, "BEFORE YOU BEGIN", 32, "#1d1c1a", BOLD, "ma")
    block(d, 24, 62, w - 48, 3, "#7a2320")
    lines = ["1  Ask for the name.", "2  Ask again.", "3  Compare with the wrist.", "4  Read the form aloud,", "    all of it.", "5  Let them sign.", "6  Sedate.", "7  Never talk about what", "    you see.", "8  Never tell them", "    afterwards."]
    for i, s in enumerate(lines):
        words(d, 28, 80 + i * 26, s, 20, "#26241f", SANS)
    scrawl(im, 170, 214, "who has time", 15, "#2b3f7a", rng, turn=6)
    words(d, 28, h - 36, "VNS  form 11-B  valid from 2184", 12, "#6a655a", SANS)
    fold(im, rng)
    return paper(im)


@tile("paper", 320, 448)
def notice_wake(w, h, rng):
    im, d = sheet_of(w, h, rng, "#d3ccb2")
    block(d, 0, 0, w, 74, "#a5761c")
    words(d, w / 2, 16, "IF ONE WAKES UP", 34, "#17150f", BOLD, "ma")
    for i, s in enumerate(["Do not use a name.", "Do not run.", "Say: you are safe,", "you had an operation.", "Press the red button.", "Keep the straps closed", "until somebody comes."]):
        words(d, w / 2, 96 + i * 38, s, 25, "#201e19", SANS, "ma")
    scrawl(im, 40, 372, "nobody comes", 25, "#8c1f1a", rng, HAND, 4)
    return paper(im)


@tile("paper", 448, 320)
def rota(w, h, rng):
    """Who works when. Too few names for too many nights."""
    im, d = sheet_of(w, h, rng, "#d2d0c6", .3)
    words(d, 14, 8, "ROTA  /  NIGHTS  /  THEATRE 2", 19, "#1d1c1a", BOLD)
    for i in range(8):
        wire(d, [(14 + i * 60, 38), (14 + i * 60, 300)], "#77736a", 1)
    for j in range(8):
        wire(d, [(14, 38 + j * 37.4), (434, 38 + j * 37.4)], "#77736a", 1)
    for i, s in enumerate(("", "MON", "TUE", "WED", "THU", "FRI", "SAT")):
        words(d, 44 + i * 60, 46, s, 15, "#1d1c1a", BOLD, "ma")
    crew = ("Sande", "Iles", "Okoro", "Pran", "Hale", "Kim")
    for j, s in enumerate(crew):
        words(d, 20, 84 + j * 37.4, s, 15, "#1d1c1a", SANS)
        for i in range(6):
            v = rng.random()
            if j == 4 and i > 1:
                continue
            if v < .72:
                scrawl(im, 84 + i * 60, 78 + j * 37.4, "X" if v < .6 else "XX", 14, "#1f2a4a", rng, HAND)
    wire(d, [(12, 252), (436, 262)], "#8c1f1a", 3)
    scrawl(im, 214, 236, "does not remember us", 13, "#8c1f1a", rng, turn=2)
    return paper(im)


@tile("paper", 320, 448)
def chart(w, h, rng):
    """A form on a clipboard."""
    im, d = sheet_of(w, h, rng, "#d6d2c5", .3)
    words(d, 18, 14, "SUBJECT CHART", 26, "#1d1c1a", BOLD)
    words(d, w - 18, 18, "VNS 7-C", 14, "#6a655a", SANS, "ra")
    for i, (a, b) in enumerate((("NAME", "Ines M."), ("NUMBER", "09-4471"), ("AGE", "34 ?"), ("SIGNED", ""), ("REMOVE", "all of it"))):
        words(d, 18, 58 + i * 34, a, 13, "#5a564c", SANS)
        wire(d, [(86, 78 + i * 34), (w - 18, 78 + i * 34)], "#8a867a", 1)
        if b:
            scrawl(im, 96, 50 + i * 34, b, 17, "#232a52", rng, turn=1)
    for i in range(9):
        y = 242 + i * 19
        block(d, 18, y, 11, 11, None, "#4a463e", 1)
        words(d, 38, y - 2, ("jewellery removed", "teeth", "allergies", "metal in the body", "last meal", "next of kin", "relatives informed", "copy made", "original destroyed")[i], 14, "#33302a", SANS)
        if i not in (2, 6):
            scrawl(im, 17, y - 9, "x", 15, "#232a52", rng, HAND)
    wire(d, [(180, 424), (w - 18, 424)], "#5a564c", 1)
    scrawl(im, 196, 396, "E. Voss", 17, "#232a52", rng, turn=5)
    return paper(im)


@tile("paper", 320, 448)
def heads(w, h, rng):
    """The wall chart every such place has."""
    im, d = sheet_of(w, h, rng, "#c6c0a8", .8)
    words(d, w / 2, 14, "WHERE IT IS KEPT", 26, "#2a2620", BOLD, "ma")
    b = brain(250, 3, np.random.default_rng(5))
    a = np.asarray(im, "f4") / 255
    at = (slice(58 * S, (58 + 250) * S), slice(35 * S, (35 + 250) * S))
    ink = np.clip(b * 1.1, 0, 1)[..., None]
    a[at] = a[at] * (1 - ink * .62) + np.array([.42, .18, .15]) * ink * .62
    im = Image.fromarray((np.clip(a, 0, 1) * 255).astype("u1"))
    d = ImageDraw.Draw(im)
    for i, (s, x, y) in enumerate((("names", 90, 120), ("fear", 214, 172), ("faces", 226, 250), ("home", 120, 262), ("music", 208, 104))):
        tx = 12 if x < 160 else w - 12
        ty = 322 + i * 21
        d.line([(x * S, y * S), (tx * S + (60 * S if x < 160 else -60 * S), (ty + 9) * S)], fill="#3a2f28", width=2)
        words(d, tx, ty, f"{i + 1} {s}", 17, "#2a2620", SANS, "la" if x < 160 else "ra")
    words(d, w / 2, h - 24, "VNS teaching material", 12, "#6a655a", SANS, "ma")
    return paper(im)


@tile("paper", 256, 256)
def sign_magnet(w, h, rng):
    im, d = sheet_of(w, h, rng, "#c9a122", .6)
    d.polygon([(128 * S, 16 * S), (240 * S, 206 * S), (16 * S, 206 * S)], outline="#16140e", width=11 * S)
    d.arc([92 * S, 92 * S, 164 * S, 176 * S], 0, 180, fill="#16140e", width=17 * S)
    block(d, 92, 100, 17, 34, "#16140e")
    block(d, 147, 100, 17, 34, "#16140e")
    words(d, 128, 216, "STRONG MAGNET", 26, "#16140e", BOLD, "ma")
    return paper(im)


@tile("paper", 256, 256)
def sign_bio(w, h, rng):
    im, d = sheet_of(w, h, rng, "#b9651d", .6)
    for i in range(3):
        a = math.radians(i * 120 - 90)
        cx, cy = 128 + 38 * math.cos(a), 100 + 38 * math.sin(a)
        d.arc([(cx - 36) * S, (cy - 36) * S, (cx + 36) * S, (cy + 36) * S], math.degrees(a) + 38, math.degrees(a) + 322, fill="#16140e", width=13 * S)
    d.ellipse([(128 - 34) * S, (100 - 34) * S, (128 + 34) * S, (100 + 34) * S], outline="#16140e", width=8 * S)
    d.ellipse([(128 - 9) * S, (100 - 9) * S, (128 + 9) * S, (100 + 9) * S], fill="#b9651d")
    words(d, 128, 190, "TISSUE", 30, "#16140e", BOLD, "ma")
    words(d, 128, 224, "gloves  mask  no food", 17, "#16140e", SANS, "ma")
    return paper(im)


@tile("paper", 256, 256)
def sign_cold(w, h, rng):
    im, d = sheet_of(w, h, rng, "#22507c", .6)
    for i in range(6):
        a = math.radians(i * 60)
        c, s = math.cos(a), math.sin(a)
        wire(d, [(128, 100), (128 + 72 * c, 100 + 72 * s)], "#d6dde0", 8)
        for k in (-1, 1):
            b = a + k * .75
            wire(d, [(128 + 44 * c, 100 + 44 * s), (128 + 44 * c + 24 * math.cos(b), 100 + 44 * s + 24 * math.sin(b))], "#d6dde0", 7)
    words(d, 128, 192, "4 KELVIN", 32, "#d6dde0", BOLD, "ma")
    words(d, 128, 228, "touch nothing", 18, "#d6dde0", SANS, "ma")
    return paper(im)


@tile("paper", 256, 256)
def sign_volt(w, h, rng):
    im, d = sheet_of(w, h, rng, "#c9a122", .6)
    d.polygon([(128 * S, 16 * S), (240 * S, 206 * S), (16 * S, 206 * S)], outline="#16140e", width=11 * S)
    d.polygon([(x * S, y * S) for x, y in ((142, 66), (100, 140), (126, 140), (110, 192), (160, 116), (132, 116))], fill="#16140e")
    words(d, 128, 216, "10 000 VOLT", 26, "#16140e", BOLD, "ma")
    return paper(im)


@tile("paper", 256, 160)
def bin_sharps(w, h, rng):
    im, d = sheet_of(w, h, rng, "#c4a11f", .7)
    words(d, 128, 16, "SHARPS", 58, "#17150f", BOLD, "ma")
    words(d, 128, 88, "needles  blades  glass", 21, "#17150f", SANS, "ma")
    words(d, 128, 120, "do not reach in", 21, "#7a1d16", BOLD, "ma")
    return paper(im)


@tile("paper", 256, 160)
def bin_tissue(w, h, rng):
    im, d = sheet_of(w, h, rng, "#8c2a20", .7)
    words(d, 128, 14, "TISSUE", 58, "#e3d8c6", BOLD, "ma")
    words(d, 128, 86, "to the furnace, level -1", 21, "#e3d8c6", SANS, "ma")
    words(d, 128, 118, "never to the drain", 21, "#e3d8c6", SANS, "ma")
    return paper(im)


BOTTLES = [("ETHANOL", "70 %", "#cfcabb", "#2a4a80"), ("SALINE", "0.9 %", "#d6d3c8", "#2f6a58"), ("AMNESTEN", "5 mg/ml", "#d2c9ae", "#7a2320"), ("FORMALIN", "10 %", "#cbb768", "#1d1c1a"),
           ("RINGER", "500 ml", "#d6d3c8", "#1d1c1a"), ("ACETONE", "", "#c9a122", "#16140e"), ("LETHE  B", "keep dark", "#33302c", "#d6cfbd"), ("STAIN 4", "blue", "#a9b4bd", "#1c2a4c")]


@tile("paper", 768, 160)
def bottles(w, h, rng):
    """Eight labels side by side."""
    im, _ = sheet_of(w, h, rng)
    for i, (a, b, c, ink) in enumerate(BOTTLES):
        one, d = sheet_of(96, 160, rng, c, .8)
        block(d, 0, 0, 96, 26, ink)
        words(d, 48, 5, "VNS", 15, c, BOLD, "ma")
        words(d, 48, 42, a, 21 if len(a) < 8 else 18, ink, BOLD, "ma")
        words(d, 48, 68, b, 17, ink, SANS, "ma")
        for k in range(18):
            block(d, 14 + k * 3.8, 104, 1 + rng.random() * 1.8, 24, "#1d1c1a" if c != "#33302c" else "#d6cfbd")
        words(d, 48, 134, f"{rng.integers(1000, 9999)}-{rng.integers(10, 99)}", 12, ink, MONO, "ma")
        im.paste(one, (i * 96 * S, 0))
    return paper(im)


@tile("paper", 512, 192)
def tapes(w, h, rng):
    """Strips of tape with something written on them, eight of them: 256 x 48 each."""
    im, _ = sheet_of(w, h, rng)
    what = ["DO NOT UNPLUG", "broken", "HALE'S - ask first", "leave open", "ROW C ONLY", "leaks", "keep off", "NOT for people"]
    for i, s in enumerate(what):
        one, d = sheet_of(256, 48, rng, ["#c9c2a8", "#bdb594", "#d2ccb8", "#a9552f"][i % 4 if i != 7 else 3], .6)
        scrawl(one, 14, 6, s, 23, "#211f26", rng, HAND)
        im.paste(one, (i % 2 * 256 * S, i // 2 * 48 * S))
    return paper(im)


@tile("paper", 512, 256)
def drawers(w, h, rng):
    """Sixteen small labels for cupboards: 128 x 64 each."""
    im, _ = sheet_of(w, h, rng)
    what = ["GLOVES  S", "GLOVES  M", "SYRINGES", "TUBES", "SLIDES", "SWABS", "CLAMPS", "BLADES 11", "STRAPS", "GAUZE", "ELECTRODES", "SPARE", "MASKS", "LINES", "MOUTH GUARDS", "KEYS ?"]
    for i, s in enumerate(what):
        one, d = sheet_of(128, 64, rng, "#d2cdbc", .7)
        if i in (11, 15, 8):
            scrawl(one, 12, 14, s, 22, "#211f26", rng, HAND)
        else:
            words(d, 64, 18, s, 26 if len(s) < 9 else 20, "#1d1c1a", BOLD, "ma")
        im.paste(one, (i % 4 * 128 * S, i // 4 * 64 * S))
    return paper(im)


@tile("paper", 512, 128)
def aisles(w, h, rng):
    """The letters at the ends of the rows: 128 x 128 each."""
    im, _ = sheet_of(w, h, rng)
    for i in range(4):
        one, d = sheet_of(128, 128, rng, "#c2c1b8", .8)
        block(d, 0, 0, 128, 22, "#7a4a1a")
        words(d, 64, 20, "CDEF"[i], 96, "#1d1c1a", BOLD, "ma")
        im.paste(one, (i * 128 * S, 0))
    return paper(im)


@tile("paper", 1024, 512, shrink=.75)
def board(w, h, rng):
    """A white board nobody has wiped properly for a year."""
    im, d = sheet_of(w, h, rng, "#a9aca9", .4)
    ghost = Image.new("RGB", im.size, "#a9aca9")
    for _ in range(16):
        scrawl(ghost, rng.random() * w * .8, rng.random() * h * .85, ["bed 3 again", "ask Voss", "0.31 K", "why?", "lake", "no more", "2 of 9", "call her"][int(rng.integers(8))], 18 + rng.random() * 20, "#5a6a80", rng, HAND)
    im = Image.blend(im, ghost, .16)
    d = ImageDraw.Draw(im)
    for i, s in enumerate(("6   MORROW, A.", "     day 1   asks for wife", "     day 3   asks who his wife is", "     day 4   asks who he is", "     day 5   does not ask", "     day 9   DREAMS ANYWAY")):
        scrawl(im, 26, 26 + i * 50, s, 25, "#1c2a55" if i < 5 else "#8c1f1a", rng, PEN)
    d.ellipse([610 * S, 70 * S, 880 * S, 330 * S], outline="#1f2024", width=4 * S)
    d.arc([660 * S, 110 * S, 820 * S, 250 * S], 20, 320, fill="#1f2024", width=4 * S)
    d.arc([690 * S, 150 * S, 850 * S, 300 * S], 90, 400, fill="#1f2024", width=4 * S)
    wire(d, [(930, 60), (800, 190)], "#8c1f1a", 5)
    wire(d, [(830, 182), (800, 190), (812, 162)], "#8c1f1a", 5)
    scrawl(im, 850, 26, "here?", 30, "#8c1f1a", rng, HAND)
    scrawl(im, 560, 360, "something stays when", 24, "#1c2a55", rng, PEN)
    scrawl(im, 560, 404, "everything is taken out", 24, "#1c2a55", rng, PEN)
    scrawl(im, 700, 450, "what is it?", 26, "#1c2a55", rng, PEN)
    a = paper(im)
    wipe = clouds(h * S, w * S, 220 * S, rng, 4)
    return a * (.90 + .16 * wipe)[..., None]


@tile("paper", 512, 512, shrink=.75)
def plan(w, h, rng):
    """The way out, for those who are allowed to leave."""
    im, d = sheet_of(w, h, rng, "#c9cbc2", .6)
    block(d, 0, 0, w, 44, "#2c5a44")
    words(d, 14, 8, "ESCAPE ROUTE   LEVEL 2", 26, "#e3e6dc", BOLD)
    walls = [(40, 90, 432, 6), (40, 90, 6, 330), (466, 90, 6, 330), (40, 414, 432, 6), (40, 210, 150, 5), (320, 210, 150, 5), (190, 210, 5, 60), (320, 210, 5, 60), (190, 330, 5, 90), (320, 330, 5, 90), (40, 330, 90, 5), (380, 330, 90, 5), (196, 262, 124, 5), (196, 330, 124, 5)]
    for x, y, a, b in walls:
        block(d, x, y, a, b, "#33352f")
    wire(d, [(250, 150), (250, 236), (150, 296), (74, 296), (74, 376)], "#2f7a55", 7)
    wire(d, [(60, 360), (74, 380), (88, 360)], "#2f7a55", 7)
    d.ellipse([240 * S, 140 * S, 262 * S, 162 * S], fill="#8c1f1a")
    words(d, 274, 138, "YOU ARE HERE", 19, "#8c1f1a", BOLD)
    words(d, 14, 440, "In case of fire subjects stay in their beds.", 21, "#26241f", SANS)
    words(d, 14, 468, "Doors of the cells do not open by themselves.", 21, "#26241f", SANS)
    return paper(im)


@tile("paper", 256, 128)
def gloves(w, h, rng):
    """A box of gloves."""
    im, d = sheet_of(w, h, rng, "#7f97a3", .5)
    block(d, 0, 0, 256, 30, "#33566b")
    words(d, 12, 4, "NITRILE  M", 24, "#dfe3dd", BOLD)
    d.ellipse([62 * S, 46 * S, 194 * S, 104 * S], fill="#10181c")
    d.pieslice([84 * S, 40 * S, 170 * S, 100 * S], 20, 170, fill="#3f5f86")
    return paper(im)


@tile("paper", 192, 384)
def cylinder_tag(w, h, rng):
    im, d = sheet_of(w, h, rng, "#b9b7a9", .8)
    words(d, 96, 14, "LIQUID", 42, "#1d1c1a", BOLD, "ma")
    words(d, 96, 56, "HELIUM", 42, "#1d1c1a", BOLD, "ma")
    d.polygon([(96 * S, 112 * S), (164 * S, 180 * S), (96 * S, 248 * S), (28 * S, 180 * S)], fill="#3c6a4b", outline="#1d1c1a", width=3 * S)
    words(d, 96, 160, "2", 40, "#e3e6dc", BOLD, "ma")
    for i, s in enumerate(("full        07.12", "half        19.12", "refill      ?")):
        scrawl(im, 14, 262 + i * 36, s, 14, "#232a52", rng)
    return paper(im)


@tile("paper", 256, 256)
def memo(w, h, rng):
    """Yellow notes at the edge of a screen: four of them, 128 x 128 each."""
    im, _ = sheet_of(w, h, rng)
    for i, lines in enumerate((("call", "Ada!"), ("PIN is", "her", "birthday"), ("who is", "Ines?"), ("eat", "some-", "thing"))):
        one, _ = sheet_of(128, 128, rng, ["#c9b64a", "#c2ae48", "#a9b26a", "#c98a5a"][i], .3)
        for k, s in enumerate(lines):
            scrawl(one, 14, 12 + k * 33, s, 21, "#23222c", rng, HAND)
        im.paste(one, (i % 2 * 128 * S, i // 2 * 128 * S))
    return paper(im)


# --- floors

@tile("floor", 2048, 2048, wear=0, dirt=0, dust=0, wrap=True)
def vinyl(t):
    """Sheet vinyl of a hospital, 3 x 3 metres: speckled, welded, scuffed, polished again."""
    n = (t.h * S // 2, t.w * S // 2)       # as fine as the picture itself, the noise repeats
    rng = np.random.default_rng(77)
    base = np.empty(n + (3,), "f4")
    base[:] = shade("#6f756f")
    # Chips of four colours, pressed flat and a little longer one way.
    for col, cell, share, seed in (("#8b8f86", (7, 11), .20, 1), ("#525a57", (6, 10), .20, 2), ("#a3a190", (4, 6), .10, 3), ("#3c4544", (4, 7), .10, 4), ("#7a6f5f", (5, 8), .06, 5)):
        r = np.random.default_rng(seed)
        big = _chips(n, cell, r)
        mask = smooth(1 - share * 1.35, 1 - share * .85, big)
        base += (shade(col) - base) * mask[..., None] * .75
    broad = clouds(*n, 700, rng, 5, wrap=True)
    walk = clouds(*n, 420, rng, 5, wrap=True)
    base *= (.88 + .24 * broad)[..., None]
    rough = .30 + .30 * smooth(.35, .8, walk) + (clouds(*n, 26, rng, 3, wrap=True) - .5) * .10
    base *= (1 - .22 * smooth(.5, .85, walk))[..., None]
    height = (clouds(*n, 9, rng, 2, wrap=True) - .5) * .5 + (clouds(*n, 260, rng, 3, wrap=True) - .5) * 5
    sheet = Sheet(t.w, t.h)
    # Two sheets of 1.5 m, joined by a melted cord of the wrong colour.
    x = np.arange(t.w)
    for seam in (300, 1324):
        d = np.abs(x - seam - 1.2 * np.sin(np.arange(t.w)[:, None] / 2048 * 6.283 * 3))
        cord = np.clip(4.2 - d, 0, 1)
        base += (shade("#4b504c") - base) * (cord * .85)[..., None]
        base *= (1 - .35 * np.exp(-((d - 6) / 3) ** 2))[..., None]
        height += np.exp(-(d / 4.) ** 2) * 1.2
        rough += np.exp(-(d / 7.) ** 2) * .12
    marks = Image.new("L", (t.w, t.h), 0)
    dull = Image.new("L", (t.w, t.h), 0)
    dm, dd = ImageDraw.Draw(marks), ImageDraw.Draw(dull)
    for _ in range(230):     # heels, wheels, feet of chairs
        cx, cy, a, l = rng.random() * t.w, rng.random() * t.h, rng.random() * 6.3, 14 + rng.exponential(50)
        bow = rng.normal(0, .5)
        pts = [(cx + math.cos(a + bow * u) * l * u, cy + math.sin(a + bow * u) * l * u) for u in np.linspace(0, 1, 9)]
        for ox in (-t.w, 0, t.w):
            for oy in (-t.h, 0, t.h):
                dm.line([(p + ox, q + oy) for p, q in pts], fill=int(30 + 120 * rng.random() ** 2), width=int(1 + rng.random() * 4))
    for _ in range(900):     # hair-fine scratches in the polish
        cx, cy, a, l = rng.random() * t.w, rng.random() * t.h, rng.random() * 6.3, 20 + rng.exponential(90)
        dd.line([(cx, cy), (cx + math.cos(a) * l, cy + math.sin(a) * l)], fill=int(60 + 160 * rng.random()), width=1)
    m = np.asarray(marks.filter(ImageFilter.GaussianBlur(1.1)), "f4") / 255
    s = np.asarray(dull.filter(ImageFilter.GaussianBlur(.6)), "f4") / 255
    base += (shade("#1b1d1c") - base) * m[..., None]
    rough = np.clip(rough + s * .25 + m * .15, .1, .95)
    gy, gx = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) / 2, (np.roll(height, -1, 1) - np.roll(height, 1, 1)) / 2
    f = 1 / np.sqrt(1 + gx * gx * .25 + gy * gy * .25)
    colour = np.dstack([np.clip(base, 0, 1), np.zeros(n, "f4")])
    finish = np.dstack([rough, -gy * .5 * f * .5 + .5, np.zeros(n, "f4"), -gx * .5 * f * .5 + .5])
    return tuple((np.clip(a, 0, 1) * 255 + .5).astype("u1") for a in (colour, finish))


def _chips(n, cell, rng):
    """Random values that are the same within each chip. Repeats at the border."""
    gy, gx = n[0] // cell[0], n[1] // cell[1]
    g = rng.random((gy, gx), "f4")
    jy, jx = rng.random((gy, gx), "f4"), rng.random((gy, gx), "f4")
    y, x = np.arange(n[0])[:, None] / n[0] * gy, np.arange(n[1])[None, :] / n[1] * gx
    iy, ix = np.floor(y).astype(int), np.floor(x).astype(int)
    best, value = np.full(n, 9., "f4"), np.zeros(n, "f4")
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            a, b = (iy + dy) % gy, (ix + dx) % gx
            a, b = np.broadcast_arrays(a, b)
            d = np.hypot(y - iy - dy - jy[a, b], x - ix - dx - jx[a, b])
            near = d < best
            best = np.where(near, d, best)
            value = np.where(near, g[a, b], value)
    return value * (1 - smooth(.55, .95, best) * .4)


# --- putting it together

# Pages without room for a border between the pictures.
@tile("paper", 512, 128)
def cells(w, h, rng):
    """Numbers above the doors, sprayed through a stencil. Nobody is called by a name here."""
    im, d = canvas(w, h, "#8d8a7c")
    for i, s in enumerate(("01", "02", "03", "00")):
        words(d, 64 + i * 128, 62, s, 92, "#1b1c1b", BOLD, "mm")
        block(d, 61 + i * 128, 0, 6, h, "#8d8a7c")
    a = paper(im)
    a *= (.72 + .5 * clouds(h * S, w * S, 60 * S, rng, 5))[..., None]
    worn = smooth(.60, .72, clouds(h * S, w * S, 22 * S, rng, 4))[..., None]
    return a * (1 - worn * .75) + np.array([.16, .13, .10], "f4") * worn * .75


@tile("paper", 320, 224)
def notice_taped(w, h, rng):
    im, d = sheet_of(w, h, rng, "#c9c6b8", .8)
    block(d, 0, 0, w, 50, "#1f2a33")
    words(d, w / 2, 9, "THIS ROOM LISTENS", 30, "#d9d5c6", BOLD, "ma")
    for i, s in enumerate(["What you say here is kept", "for as long as you are.", "By sitting down you agree."]):
        words(d, w / 2, 68 + i * 32, s, 24, "#23221e", SANS, "ma")
    scrawl(im, 34, 172, "and if I stand?", 21, "#2b3f7a", rng, turn=-3)
    return paper(im)


@tile("paper", 320, 448)
def notice_cells(w, h, rng):
    im, d = sheet_of(w, h, rng, "#cbc8ba", .7)
    words(d, 24, 18, "CELLS 01-03", 34, "#1d1c1a", BOLD)
    block(d, 24, 60, w - 48, 3, "#1d1c1a")
    for i, s in enumerate(["Meals through the hatch,", "7 and 19 h. Count the spoons.", "No names. Use the number.", "They forget the way out.", "Do not explain it to them.", "Light stays on.", "Nobody goes in alone", "after the second session."]):
        words(d, 24, 78 + i * 34, s, 23, "#26241f", SANS)
    scrawl(im, 26, 372, "02 asks for her", 22, "#8c1f1a", rng, HAND, 2)
    scrawl(im, 26, 402, "daughter again", 22, "#8c1f1a", rng, HAND, -1)
    fold(im, rng)
    return paper(im)


@tile("paper", 320, 448)
def deed(w, h, rng):
    """What people sign on the table in front of the mirror."""
    im, d = sheet_of(w, h, rng, "#d8d4c8", .35)
    words(d, 22, 18, "DEED OF MEMORY", 31, "#1d1c1a", BOLD)
    words(d, 22, 52, "to be read aloud by the donor", 14, "#5a564c", SANS)
    block(d, 22, 74, w - 44, 2, "#1d1c1a")
    y = 88
    for lines in (4, 6, 3, 5):
        for k in range(lines):
            long = (w - 50) * (rng.uniform(.86, 1.) if k < lines - 1 else rng.uniform(.3, .7))
            x = 24.
            while x < 24 + long:
                step = rng.uniform(8, 26)
                block(d, x, y + rng.uniform(-.3, .3), min(step, 24 + long - x), 3.4, "#6d695e")
                x += step + 5
            y += 9.5
        y += 9
    for x, y_, s in ((24, 330, "I GIVE:"), (24, 362, "I KEEP:")):
        words(d, x, y_, s, 18, "#1d1c1a", BOLD)
        block(d, 92, y_ + 18, 200, 1.4, "#55524a")
    scrawl(im, 96, 322, "the summer of 81", 19, "#26315e", rng, turn=1)
    block(d, 24, 424, 150, 1.4, "#55524a")
    words(d, 24, 427, "signature", 11, "#6a655a", SANS)
    scrawl(im, 34, 392, "I. Morrow", 24, "#26315e", rng, turn=4)
    return paper(im)


@tile("backs", 352, 224, wear=.9, dirt=.9)
def hatch(t):
    """Two hands wide. Meals go in, questions do not come out."""
    t.plate(0, 0, t.w, t.h, 3, 3, 8, col="#4a5052", rough=.5, metal=.5)
    t.plate(22, 22, t.w - 44, t.h - 44, -5, 2, 5, col="#0c0d0e", rough=.9)
    t.plate(28, 28, t.w - 56, t.h - 56, 5, 2.5, 4, col="#5a6163", rough=.45, metal=.5)
    for x in (70, t.w - 70):
        t.plate(x - 26, 14, 52, 20, 9, 5, 3, col="#3a4042", rough=.4, metal=.7)
        t.screw(x - 15, 24, 4.5)
        t.screw(x + 15, 24, 4.5)
    t.bar(110, 168, 242, 168, 20, 12, col="#7a8184", rough=.3, metal=.8)
    t.plate(228, 152, 40, 32, 12, 3, 3, col="#33383a", rough=.4, metal=.7)
    for x, y in ((13, 13), (t.w - 13, 13), (13, t.h - 13), (t.w - 13, t.h - 13)):
        t.screw(x, y, 6)
    t.text(t.w / 2, 86, "HATCH", 40, BOLD, "#a3672a", anchor="mm")
    t.text(t.w / 2, 116, "KEEP SHUT", 17, BOLD, "#a3672a", anchor="mm")


@tile("backs", 320, 448, wear=.4, dirt=.7, dust=.6)
def breakers(t):
    """The inside of a fuse box after thirty years of additions."""
    t.plate(0, 0, t.w, t.h, 0, col="#3a4042", rough=.6, metal=.4)
    t.plate(8, 8, t.w - 16, t.h - 16, -3, 2, 3, col="#23282a", rough=.7)
    for row in range(4):
        y = 22 + row * 84
        t.plate(18, y, 284, 60, 4, 1.5, 3, col="#6d706a", rough=.55)
        for i in range(11):
            x = 27 + i * 24.5
            if t.rng.random() < .09:
                t.plate(x, y + 8, 21, 40, -5, .6, 1, col="#060708")
                t.cable([(x + 6, y + 30), (x + 10, y + 60), (x + 2, y + 84)], 4, pick(t, "#7a2a22", "#24507e", "#1a1c1e"))
                continue
            t.plate(x, y + 8, 21.5, 40, 6, 1.2, 1.5, col=pick(t, "#141617", "#1b1e20", "#1b1e20", "#8a8c85"), rough=.5)
            on = t.rng.random() < .88
            t.plate(x + 6, y + (13 if on else 28), 9, 14, 9, 1.5, 1.5, col="#2c3032" if on else "#8d2d25", rough=.45)
            t.plate(x + 2, y + 40, 17, 5, 7, .2, .4, col="#7f7d70")
        t.plate(18, y + 63, 284, 12, 1, .4, 1, col="#77756a", rough=.8)
        t.text(24, y + 69, ["CHILLER 1  2  -  LIGHT  GALLERY W", "RACKS A-D   DO NOT TOUCH   RACKS E-H", "DOORS  EYES  LIFT  ?", "SPARE  SPARE  see note"][row], 11, PEN, "#1c2434")
    t.plate(20, 364, 120, 66, 5, 2, 3, col="#55595a", rough=.5)
    t.disc(80, 397, 25, 6, 3, col="#a08a24", rough=.5)
    t.plate(73, 372, 14, 50, 16, 4, 4, col="#8d2d25", rough=.4)
    t.text(80, 426, "MAIN", 9, BOLD, "#14161a", anchor="mm")
    for i in range(7):
        t.cable([(170 + i * 17, 362), (168 + i * 18, 392), (190 + i * 14, 418), (186 + i * 16, 450)], 6, pick(t, "#17191a", "#17191a", "#24507e", "#6d5a20", "#5a241e"))


@tile("backs", 320, 136, wear=.5, dirt=.8)
def pipe_tags(t):
    """What runs in a pipe, and which way."""
    for i, (what, col, ink_) in enumerate((("LIQUID HELIUM", "#7b5a2a", "#15120c"), ("NITROGEN", "#4d5a5e", "#101416"), ("COOLING WATER", "#2c5148", "#b9bdb2"), ("MEDICAL AIR", "#85857a", "#15171a"))):
        y = i * 34
        t.plate(0, y, t.w, 33, .3, .2, 0, col=col, rough=.55)
        t.text(96, y + 17, what, 22, BOLD, ink_)
        for x in (18, 44):
            t.bar(x, y + 7, x + 16, y + 16.5, 5, 0, False, col=ink_)
            t.bar(x, y + 26, x + 16, y + 16.5, 5, 0, False, col=ink_)


@tile("backs", 320, 200, wear=.35, dirt=.7, dust=.6)
def screen_back(t):
    """What everybody but the person at the desk sees of a screen."""
    t.plate(0, 0, t.w, t.h, 1, 1, 4, col="#1d2022", rough=.6)
    t.plate(34, 30, t.w - 68, t.h - 56, 7, 5, 9, col="#222527", rough=.65)
    t.holes(52, 40, t.w - 104, 26, 7, 2.2, -5, slot=5)
    t.plate(112, 82, 96, 70, 3, 2, 3, col="#2b2f31", rough=.55)
    for x, y in ((122, 92), (198, 92), (122, 142), (198, 142)):
        t.screw(x, y, 5)
    t.plate(52, 84, 48, 32, .4, .3, 1, col="#85847b", rough=.7)
    for i in range(6):
        t.plate(55, 88 + i * 4, 40 * (.4 + .6 * t.rng.random()), 1.4, 0, col="#26272a")
    t.plate(222, 86, 44, 18, .4, .3, 1, col="#8a6a24", rough=.7)
    t.text(244, 95, "VNS 0417", 8, BOLD, "#1b1810", anchor="mm")
    t.plate(56, 150, t.w - 112, 18, -5, 1.5, 3, col="#0b0c0d")
    for x in (76, 214, 240):
        t.plate(x, 152, 20, 14, 8, 2, 2, col="#2f3437", rough=.5)
    t.cable([(86, 160), (90, 178), (120, 188), (160, 200)], 8, "#101112")
    t.cable([(224, 160), (214, 180), (180, 190), (166, 202)], 6, "#15171a")
    for x, y in ((12, 12), (t.w - 12, 12), (12, t.h - 12), (t.w - 12, t.h - 12)):
        t.screw(x, y, 4)


@tile("backs", 320, 208, wear=.55, dirt=.8, dust=.7)
def rear_lab(t):
    """The back of an instrument: a fan, a plug, sockets, and the date of a test long past."""
    t.plate(0, 0, t.w, t.h, 2, 1.5, 3, col="#565b58", rough=.5, metal=.5)
    cx, cy = 246, 72
    t.disc(cx, cy, 50, -9, 1, col="#060708")
    for k in range(5):
        a = k * 2 * math.pi / 5
        t.bar(cx + math.cos(a) * 14, cy + math.sin(a) * 14, cx + math.cos(a + .7) * 44, cy + math.sin(a + .7) * 44, 20, 3, col="#17191a")
    t.disc(cx, cy, 17, 5, 2, col="#202325")
    for r in (22, 34, 46):
        t.ring(cx, cy, r, 2.4, 9, col="#85898c", rough=.35, metal=.9)
    for a in range(4):
        q = math.pi / 4 + a * math.pi / 2
        t.bar(cx, cy, cx + math.cos(q) * 56, cy + math.sin(q) * 56, 2.6, 10, col="#85898c", rough=.35, metal=.9)
    t.plate(18, 18, 60, 50, -4, 1, 4, col="#08090a")
    t.plate(24, 23, 48, 40, 15, 3, 6, col="#141517", rough=.6)
    t.cable([(48, 44), (40, 80), (22, 110), (26, 150), (14, 208)], 13, "#121314")
    t.plate(92, 20, 26, 46, 7, 2, 3, col="#7a2a22", rough=.5)
    for i in range(6):
        x, y = 34 + i * 30, 140
        t.disc(x, y, 9, 3, 2, col="#9a9d9b", rough=.3, metal=.9)
        t.disc(x, y, 4, -4, 1, col="#0a0a0a")
        t.plate(x - 11, y - 24, 22, 8, .3, .2, 1, col="#77766c")
        if i in (1, 2, 4):
            t.disc(x, y, 8, 12, 3, col="#8d8f8e", rough=.3, metal=.9)
            t.cable([(x, y), (x + 4, y + 30), (x + 18 - i * 8, y + 66)], 6, pick(t, "#17191a", "#2a3a4c", "#5b4a20"))
    t.holes(222, 142, 76, 44, 7, 2.4, -5)
    t.plate(132, 24, 52, 34, .5, .3, 1, col="#7f7d72", rough=.7)
    for i in range(5):
        t.plate(136, 29 + i * 5, 40 * (.4 + .6 * t.rng.random()), 1.6, 0, col="#26272a")
    t.disc(150, 84, 15, .5, .3, col="#7a6a2c", rough=.7)
    t.text(150, 81, "TESTED", 6.6, BOLD, "#17150e", anchor="mm")
    t.text(150, 90, "03/71", 7.6, BOLD, "#17150e", anchor="mm")
    for x, y in ((9, 9), (t.w - 9, 9), (9, t.h - 9), (t.w - 9, t.h - 9), (t.w / 2, 9)):
        t.screw(x, y, 5)


@tile("backs", 640, 448, wear=.45, dirt=.5)
def recorder(t):
    """The upper half of a tape machine: two wells for the reels, meters and keys below them."""
    t.plate(0, 0, t.w, t.h, 3, 3, 8, col="#6f7470", rough=.4, metal=.55)
    for x in (166, 474):
        t.ring(x, 150, 138, 5, 2, col="#4c514f", rough=.4, metal=.6)
        t.disc(x, 150, 24, 4, 2, col="#23272a", rough=.35)
    t.plate(270, 236, 100, 50, 7, 3, 5, col="#33383a", rough=.35, metal=.5)
    for x in (300, 340):
        t.disc(x, 262, 9, 5, 2, col="#9aa0a2", rough=.2, metal=.9)
    for i, x in enumerate((30, 158)):
        t.plate(x, 318, 116, 74, -3, 2, 4, col="#0f1112", rough=.2, keep=1.)
        t.plate(x + 6, 324, 104, 62, 0, col="#d6b873", rough=.3, glow=.10, keep=1.)
        for k in range(11):
            a = -1. + k * .2
            cx, cy = x + 58, 400
            t.bar(cx + math.sin(a) * 58, cy - math.cos(a) * 58, cx + math.sin(a) * 66, cy - math.cos(a) * 66, 1.6, 0, col="#2a2115" if k < 8 else "#a02a1c")
        a = -.35 + .5 * i
        t.bar(x + 58, 384, x + 58 + math.sin(a) * 56, 400 - math.cos(a) * 62, 1.4, .5, col="#15110b")
        t.text(x + 58, 374, "VU", 13, BOLD, "#2a2115", anchor="mm")
    for i, (s, c) in enumerate((("REC", "#8d2d25"), ("PLAY", "#33383a"), ("STOP", "#33383a"), ("WIND", "#33383a"))):
        x = 300 + i * 60
        t.plate(x, 330, 50, 34, 8, 3, 4, col=c, rough=.4)
        t.text(x + 25, 380, s, 13, BOLD, "#1c1e1d", anchor="mm")
    t.knob(586, 352, 28, .6, col="#1b1d1f")
    t.led(310, 312, 5, RED, .0)
    t.text(30, 418, "VNS  /  VOICE OF THE DONOR  /  KEEP 30 YEARS", 15, SANS, "#1c1e1d")
    for x, y in ((14, 14), (t.w - 14, 14), (14, t.h - 14), (t.w - 14, t.h - 14)):
        t.screw(x, y, 7)


# --- marks: what is left behind on walls and floors. White, the game gives them their colour

def ink(cover, tone=None):
    """A mark: how much it covers, and how light it is."""
    tone = np.ones(cover.shape, "f4") if tone is None else tone
    return np.clip(np.dstack([tone, tone, tone, cover]), 0, 1)


def strokes(w, h, lines, soft=.6):
    """Coverage of many thin lines: (points, width, strength)."""
    out = np.zeros((h * S, w * S), "f4")
    for power in sorted({round(p, 1) for _, _, p in lines}):
        im = Image.new("L", (w * S, h * S))
        d = ImageDraw.Draw(im)
        for points, wide, p in lines:
            if round(p, 1) == power:
                d.line([(x * S, y * S) for x, y in points], fill=255, width=max(1, round(wide * S)), joint="curve")
        out = np.maximum(out, np.asarray(im.filter(ImageFilter.GaussianBlur(soft * S)), "f4") / 255 * power)
    return out


@tile("marks", 512, 512)
def mark_spill(w, h, rng):
    """Something ran out, stood for days and dried from the middle outwards."""
    n = h * S
    y, x = np.mgrid[-1:1:n * 1j, -1:1:n * 1j].astype("f4")
    f = 1 - np.hypot(x, y) / .80 + (clouds(n, n, n / 3, rng, 5) - .5) * 1.1
    rim = np.exp(-((f - .05) / .030) ** 2) + .5 * np.exp(-((f - .20) / .024) ** 2)
    body = smooth(.0, .05, f) * (.30 + .30 * clouds(n, n, 60 * S, rng, 5))
    return ink(np.clip(body + rim * .55, 0, .9) * smooth(1., .92, np.maximum(np.abs(x), np.abs(y))), .8 + .4 * clouds(n, n, 80 * S, rng, 4))


def painted_line(w, h, rng, words=""):
    """Floor paint, yellow once, after thousands of soles."""
    n, m = h * S, w * S
    im = Image.new("L", (m, n), 0)
    d = ImageDraw.Draw(im)
    font = lambda size: ImageFont.truetype(str(BOLD), int(size * S))
    d.text((m / 2, n / 2), words, font=font(44), fill=255, anchor="mm")
    word = np.asarray(im.filter(ImageFilter.GaussianBlur(.5 * S)), "f4") / 255
    y = np.abs(np.linspace(-1, 1, n, dtype="f4"))[:, None]
    ragged = y + .05 * (clouds(n, m, 40 * S, rng, 4) - .5)
    band = smooth(.99, .95, ragged)
    worn = clouds(n, m, 190 * S, rng, 5)
    grain = clouds(n, m, 5 * S, rng, 3)
    gone = smooth(.50, .72, worn + .34 * (grain - .5))
    cover = band * (1 - .93 * gone) * (.80 + .2 * grain)
    paint_ = np.array([.62, .46, .10], "f4") * (.75 + .5 * clouds(n, m, 60 * S, rng, 4))[..., None]
    ink_ = np.array([.045, .042, .036], "f4")
    colour = paint_ * (1 - word[..., None]) + ink_ * word[..., None]
    return np.clip(np.dstack([colour, cover]), 0, 1)


@tile("marks", 1024, 72)
def mark_line(w, h, rng):
    """The line around the scanner. Beyond it, metal flies."""
    return painted_line(w, h, rng, "NO IMPLANTS PAST THIS LINE")


@tile("marks", 1024, 72)
def mark_stripe(w, h, rng):
    """The same without words."""
    return painted_line(w, h, rng)


@tile("marks", 512, 40)
def mark_guide(w, h, rng):
    """A line on the floor that leads somewhere. White, so that every way can have its colour."""
    n, m = h * S, w * S
    y = np.abs(np.linspace(-1, 1, n, dtype="f4"))[:, None]
    band = smooth(.80, .68, y + .10 * (clouds(n, m, 24 * S, rng, 4) - .5))
    gone = smooth(.44, .70, clouds(n, m, 120 * S, rng, 5) + .40 * (clouds(n, m, 4 * S, rng, 3) - .5))
    return ink(band * (1 - .95 * gone) * .92, .75 + .5 * clouds(n, m, 50 * S, rng, 4))


@tile("marks", 768, 512)
def mark_levels(w, h, rng):
    """The number of the storey, a metre and a half high, through a stencil. 2 and 3."""
    n, m = h * S, w * S
    im = Image.new("L", (m, n), 0)
    d = ImageDraw.Draw(im)
    for i, c in enumerate("23"):
        d.text(((192 + 384 * i) * S, n / 2), c, font=ImageFont.truetype(str(BOLD), int(610 * S)), fill=255, anchor="mm")
        d.rectangle([(192 + 384 * i - 7) * S, 0, (192 + 384 * i + 7) * S, n], fill=0)
    sharp = np.asarray(im.filter(ImageFilter.GaussianBlur(.8 * S)), "f4") / 255
    mist = np.asarray(im.filter(ImageFilter.GaussianBlur(7 * S)), "f4") / 255     # it got below the stencil
    wear = clouds(n, m, 110 * S, rng, 6) + .34 * (clouds(n, m, 5 * S, rng, 3) - .5)
    gone = smooth(np.quantile(wear, .74), np.quantile(wear, .95), wear)
    cover = np.maximum(sharp * (1 - .85 * gone) * .88, mist * .16 * clouds(n, m, 9 * S, rng, 3))
    # Where there was too much of it, it ran.
    for _ in range(26):
        x, y, long = rng.uniform(.06, .94), rng.uniform(.55, .82), rng.uniform(.04, .16)
        px, py = int(x * m), int(y * n)
        if sharp[py, px] < .5:
            continue
        end = min(n, py + int(long * n))
        wide = int(rng.uniform(1.2, 2.4) * S)
        cover[py:end, px - wide:px + wide] = np.maximum(cover[py:end, px - wide:px + wide], .6)
    return ink(cover, .80 + .35 * clouds(n, m, 60 * S, rng, 4))


@tile("marks", 384, 512)
def mark_runs(w, h, rng):
    """Water that comes through a ceiling and down a wall."""
    n, m = h * S, w * S
    y = np.linspace(0, 1, n, dtype="f4")[:, None]
    x = np.linspace(0, 1, m, dtype="f4")[None]
    out = np.zeros((n, m), "f4")
    for _ in range(46):
        at, wide, long = rng.uniform(.06, .94), rng.uniform(.004, .022), rng.uniform(.25, 1.) ** 1.3
        way = at + .010 * np.sin(y * rng.uniform(4, 12) + rng.uniform(0, 6))
        out = np.maximum(out, rng.uniform(.25, .8) * np.exp(-((x - way) / wide) ** 2) * smooth(long, long * .55, y))
    out *= (.6 + .6 * clouds(n, m, 40 * S, rng, 5)) * smooth(0, .03, y)
    out = np.maximum(out, .55 * smooth(.10, .0, y) * clouds(n, m, 60 * S, rng, 4))
    return ink(out * smooth(0, .05, x) * smooth(1, .95, x))


@tile("marks", 768, 192)
def mark_scuff(w, h, rng):
    """Heels and wheels."""
    lines = []
    for _ in range(110):
        x, y, a, long = rng.uniform(30, w - 30), rng.uniform(14, h - 14), rng.normal(0, .22), rng.uniform(14, 120)
        bend = rng.normal(0, .10)
        pts = [(x + math.cos(a + bend * k) * long * k / 5, y + math.sin(a + bend * k) * long * k / 5) for k in range(6)]
        lines.append((pts, rng.uniform(.8, 4.5), rng.uniform(.15, .75)))
    out = strokes(w, h, lines, 1.) * (.35 + .9 * clouds(h * S, w * S, 24 * S, rng, 5))
    y = np.linspace(0, 1, h * S, dtype="f4")[:, None]
    x = np.linspace(0, 1, w * S, dtype="f4")[None]
    return ink(out * smooth(0, .08, y) * smooth(1, .92, y) * smooth(0, .03, x) * smooth(1, .97, x))


@tile("marks", 1024, 512)
def mark_tally(w, h, rng):
    """One line for each day, scratched with a spoon. Then somebody lost count."""
    lines = []
    y = 36
    for row in range(6):
        x = 30 + rng.uniform(0, 26)
        while x < w - 70 - (row == 5) * 560:
            tall = rng.uniform(44, 58)
            for k in range(4):
                xx = x + k * 13 + rng.normal(0, 1.5)
                lines.append(([(xx + rng.normal(0, 2), y), (xx + rng.normal(0, 1), y + tall * .5), (xx + rng.normal(0, 3), y + tall)], rng.uniform(1.4, 3.), rng.uniform(.6, 1.)))
            lines.append(([(x - 8, y + tall * .8), (x + 50, y + tall * .2 + rng.normal(0, 4))], rng.uniform(1.4, 3.), rng.uniform(.6, 1.)))
            x += rng.uniform(70, 86)
        y += 78 + rng.normal(0, 3)
    out = strokes(w, h, lines, .7) * (.55 + .7 * clouds(h * S, w * S, 14 * S, rng, 4))
    return ink(np.clip(out * 1.2, 0, 1))


@tile("marks", 1024, 384)
def mark_words(w, h, rng):
    im = Image.new("L", (w * S, h * S))
    for x, y, s, size, a in ((30, 20, "MY NAME IS INES", 78, 2), (470, 118, "INES", 66, -3), (60, 150, "ASK ME AGAIN", 58, -2), (740, 186, "INES", 60, 3), (60, 262, "I HAD A DAUGHTER", 62, 1), (760, 296, "HAD I", 54, -4)):
        t = Image.new("L", (900 * S, 120 * S))
        ImageDraw.Draw(t).text((8 * S, 8 * S), s, fill=255, font=font(HAND, size))
        t = t.rotate(a, resample=Image.BICUBIC)
        im.paste(255, (int(x * S), int(y * S)), t)
    a = np.asarray(im, "f4") / 255
    # Scratched, not written: only parts of each stroke went through the paint.
    grain = np.asarray(Image.fromarray((rng.random((h, w)) * 255).astype("u1")).resize((w * S, h * S), Image.BICUBIC).filter(ImageFilter.GaussianBlur(.8 * S)), "f4") / 255
    return ink(np.clip(a * smooth(.40, .62, grain * .7 + .4 * clouds(h * S, w * S, 30 * S, rng, 5)), 0, .95))


@tile("marks", 384, 384)
def mark_drops(w, h, rng):
    im = Image.new("L", (w * S, h * S))
    d = ImageDraw.Draw(im)
    for _ in range(90):
        r = rng.uniform(.6, 9) * rng.uniform(.2, 1)
        a, far = rng.uniform(0, 6.3), abs(rng.normal(0, .23)) * w
        x, y = w / 2 + math.cos(a) * far, h / 2 + math.sin(a) * far
        long = 1 + far / w * rng.uniform(0, 3)
        dx, dy = math.cos(a), math.sin(a)
        for k in range(9):
            q = k / 8
            rr = r * (1 - q * .75)
            cx, cy = x + dx * r * long * q, y + dy * r * long * q
            d.ellipse([(cx - rr) * S, (cy - rr) * S, (cx + rr) * S, (cy + rr) * S], fill=235)
    a = np.asarray(im.filter(ImageFilter.GaussianBlur(.5 * S)), "f4") / 255
    b = np.asarray(im.filter(ImageFilter.GaussianBlur(2.4 * S)), "f4") / 255
    return ink(a * (.95 - .35 * smooth(.6, 1., b)))


@tile("marks", 1024, 768)
def mark_burn(w, h, rng):
    """Soot above a fire: black where it burned, brown where only the heat went, clean lines
    where something stood in front of the wall."""
    n, m = h * S, w * S
    y, x = np.mgrid[0:1:n * 1j, -1:1:m * 1j].astype("f4")
    up = 1 - y
    c = clouds(n, m, 300 * S, rng, 6)
    wide = .30 + .62 * up ** .8
    f = 1.10 - np.abs(x + .10 * np.sin(up * 5)) / wide - .42 * up ** 2.2 + (c - .5) * 1.25
    flame = clouds(n // 6 + 1, m, 40 * S, rng, 5).repeat(6, 0)[:n]
    cover = smooth(-.05, .80, f + (flame - .5) * .34) * .97
    edge = smooth(0, .08, y) * smooth(0, .05, 1 - np.abs(x))
    # In the hottest place the soot itself has burned away.
    hot = smooth(.55, .80, f - .55 * up + .5 * (clouds(n, m, 90 * S, rng, 5) - .5)) * smooth(.42, .1, up)
    return ink(cover * edge * (1 - .45 * hot), .42 + .45 * hot + .22 * c)


@tile("marks", 256, 320)
def mark_hand(w, h, rng):
    """A hand that held on for a moment and slid down. The hollow of a palm touches nothing, and
    neither do the joints of the fingers."""
    im = Image.new("L", (w * S, h * S))
    def blob(x, y, rx, ry, turn=0., press=255):
        t = Image.new("L", (w * S, h * S))
        ImageDraw.Draw(t).ellipse([(x - rx) * S, (y - ry) * S, (x + rx) * S, (y + ry) * S], fill=press)
        im.paste(ImageChops.lighter(im, t.rotate(turn, center=(x * S, y * S), resample=Image.BICUBIC)))
    # The ball of the thumb, the outer edge, and the row below the fingers.
    for pad in ((98, 236, 24, 42, 14), (166, 238, 22, 44, -8), (132, 270, 34, 17, 0, 200), (110, 192, 26, 17, -8), (146, 192, 28, 17, 8), (172, 206, 15, 20, -10)):
        blob(*pad)
    for x, y, long, thick, a in ((97, 176, 80, 11, 8), (124, 170, 92, 11.5, 1), (151, 173, 84, 11, -6), (178, 188, 64, 9, -15), (76, 226, 62, 12, 46)):
        up = (-math.sin(math.radians(a)), -math.cos(math.radians(a)))
        for along, share, press in ((.17, .17, 225), (.52, .15, 205), (.86, .17, 255)):
            blob(x + up[0] * long * along, y + up[1] * long * along, thick * (1.04 if along > .8 else 1.), long * share, a, press)
    a = np.asarray(im.filter(ImageFilter.GaussianBlur(1.8 * S)), "f4") / 255
    slid = a.copy()
    for k in range(1, 44):
        slid = np.maximum(slid, np.roll(a, -int(k * 1.7 * S), 0) * (.6 * (1 - k / 44)))
    skin = .35 + .85 * clouds(h * S, w * S, 12 * S, rng, 4)
    lines = np.asarray(Image.fromarray((rng.random((8, w // 2)) * 255).astype("u1")).resize((w * S, h * S), Image.BICUBIC), "f4") / 255
    return ink(np.clip(np.maximum(a * skin, slid * lines * .6), 0, .9))


@tile("marks", 1024, 160)
def mark_track(w, h, rng):
    """Two wheels of a stretcher that went through something."""
    x = np.linspace(0, 1, w * S, dtype="f4")[None]
    y = np.linspace(0, h, h * S, dtype="f4")[:, None]
    out = np.zeros((h * S, w * S), "f4")
    for at, wide in ((26, 7), (134, 8)):
        way = at + 5 * np.sin(x * 6 + at)
        out += np.exp(-((y - way) / wide) ** 4) * (.75 - .5 * x)
    out *= smooth(.30, .62, clouds(h * S, w * S, 34 * S, rng, 5)) * smooth(0, .03, x) * smooth(1, .85, x)
    return ink(np.clip(out, 0, .85))


@tile("marks", 512, 512)
def mark_ash(w, h, rng):
    """What the fire dropped: flakes and dust, thicker in the middle."""
    n = h * S
    y, x = np.mgrid[-1:1:n * 1j, -1:1:n * 1j].astype("f4")
    near = smooth(1., .1, np.hypot(x, y) + .5 * (clouds(n, n, n / 4, rng, 4) - .5))
    flakes = smooth(.60, .66, clouds(n, n, 11 * S, rng, 3)) * smooth(.40, .7, clouds(n, n, 50 * S, rng, 3))
    dust = .55 * near * clouds(n, n, 90 * S, rng, 6)
    tone = .55 + 1.5 * smooth(.62, .72, clouds(n, n, 7 * S, rng, 2)) * flakes
    return ink(np.clip(dust + .9 * flakes * near, 0, .95) * smooth(1., .8, np.hypot(x, y)), tone)


TIGHT = ("racks", "floor", "screens")


def one(job):
    page, i = job
    name, w, h, f, age = TILES[page][i]
    age = dict(age)
    seed = sum(map(ord, name)) * 7 + 3
    drawn = age.pop("drawn")
    if page in ("screens", "paper"):
        m, n = drawn
        a = f(m, n, np.random.default_rng(seed))
        a = a[:n * S, :m * S].reshape(n, S, m, S, 3).mean((1, 3))
        if drawn != (w, h):
            a = np.asarray(Image.fromarray((np.clip(a, 0, 1) * 255 + .5).astype("u1")).resize((w, h), Image.LANCZOS), "f4") / 255
        light = np.full((h, w, 1), 1. if name.startswith("SCREEN") else 0., "f4")
        return name, (np.clip(np.dstack([a, light]), 0, 1) * 255 + .5).astype("u1"), None
    if page == "marks":         # a mark brings its own alpha: how much it covers
        a = f(w, h, np.random.default_rng(seed))
        a = a[:h * S, :w * S].reshape(h, S, w, S, 4).mean((1, 3))
        return name, (np.clip(a, 0, 1) * 255 + .5).astype("u1"), None
    t = Sheet(w, h, seed=seed)
    done = f(t)
    if done is None:
        done = t.finish(**{k: v for k, v in age.items() if k != "wrap"})
    return name, *done


def nest(sizes, side):
    """Places for rectangles on a square: each goes into the free corner that it fills best. The
    order decides whether all of them fit, so many orders are tried, always the same ones."""
    luck = np.random.default_rng(7)
    keys = (lambda q: q[0] * q[1], lambda q: max(q) ** 2, lambda q: q[1] ** 2, lambda q: (q[0] + q[1]) ** 2 / 4)
    for attempt in range(600):
        key, stir = keys[attempt % 4], .025 * (attempt // 4) ** .5
        rank = [key(q) * np.exp(luck.normal(0, stir)) for q in sizes]
        free, spots = [(0, 0, side, side)], {}
        for i in sorted(range(len(sizes)), key=lambda i: -rank[i]):
            w, h = sizes[i]
            best = min(((min(c - w, d - h), max(c - w, d - h), b, a) for a, b, c, d in free if c >= w and d >= h), default=None)
            if best is None:
                break
            y, x = best[2:]
            spots[i] = (x, y)
            parts = []
            for a, b, c, d in free:
                if x >= a + c or x + w <= a or y >= b + d or y + h <= b:
                    parts.append((a, b, c, d))
                    continue
                parts += [q for q in ((a, b, x - a, d), (x + w, b, a + c - x - w, d), (a, b, c, y - b), (a, y + h, c, b + d - y - h)) if q[2] > 0 and q[3] > 0]
            free = [q for k, q in enumerate(parts) if not any(
                k != j and o[0] <= q[0] and o[1] <= q[1] and o[0] + o[2] >= q[0] + q[2] and o[1] + o[3] >= q[1] + q[3] and (o != q or j < k)
                for j, o in enumerate(parts))]
        else:
            return spots
    return None


def arrange(page):
    """Places for all pictures of a page, tallest first, row by row."""
    gap = 0 if page in TIGHT else 8
    if page in ("tools", "paper", "marks"):       # as many as possible, in any order
        spots = nest([(w + gap, h + gap) for _, w, h, *_ in TILES[page]], SIDE + gap)
        if spots is None:
            raise ValueError(f"{page} is full")
        return spots
    todo = sorted(range(len(TILES[page])), key=lambda i: (-TILES[page][i][2], -TILES[page][i][1]))
    if page == "racks":       # two columns
        spots, down = {}, [0, 0]
        for i in todo:
            k = 0 if down[0] <= down[1] else 1
            spots[i] = (k * 1024, down[k])
            down[k] += TILES[page][i][2]
        if max(down) > SIDE:
            raise ValueError(f"racks: {down} is more than a page")
        return spots
    spots, shelves = {}, []      # shelves: [y, height, used]
    for i in todo:
        _, w, h, *_ = TILES[page][i]
        for s in shelves:
            # A shelf may hold several low things on top of each other.
            for stack in s[3]:
                if stack[1] >= w and s[1] - stack[2] >= h:
                    spots[i] = (stack[0], s[0] + stack[2])
                    stack[2] += h + gap
                    break
            else:
                if SIDE - s[2] >= w:
                    spots[i] = (s[2], s[0])
                    s[3].append([s[2], w, h + gap])
                    s[2] += w + gap
                else:
                    continue
            break
        else:
            y = shelves[-1][0] + shelves[-1][1] + gap if shelves else 0
            if y + h > SIDE:
                raise ValueError(f"{page} is full at {TILES[page][i][0]}")
            shelves.append([y, h, w + gap, [[0, w, h + gap]]])
            spots[i] = (0, y)
    return spots


def paint(page, pool):
    spots = arrange(page)
    colour = np.zeros((SIDE, SIDE, 4), "u1")
    colour[..., :3] = 40
    finish = np.zeros((SIDE, SIDE, 4), "u1")
    finish[:] = (128, 128, 0, 128)
    gap = 0 if page in TIGHT else 4
    for i, (name, a, b) in zip(range(len(TILES[page])), pool.imap(one, [(page, i) for i in range(len(TILES[page]))])):
        x, y = spots[i]
        for whole, part in ((colour, a), (finish, b)):
            if part is None:
                continue
            # The border is repeated outwards, so that smaller copies do not mix neighbours.
            y0, x0 = max(0, y - gap), max(0, x - gap)
            y1, x1 = min(SIDE, y + part.shape[0] + gap), min(SIDE, x + part.shape[1] + gap)
            pad = np.pad(part, ((y - y0, y1 - y - part.shape[0]), (x - x0, x1 - x - part.shape[1]), (0, 0)), "edge")
            whole[y0:y1, x0:x1] = pad
        print("  ", name, flush=True)
    flat = page in ("screens", "paper", "marks")
    return colour, None if flat else finish, spots


ORDER = ["floor", "racks", "backs", "tools", "screens", "paper", "marks"]


def main():
    global FONTS
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    looks = sys.argv[3:] if len(sys.argv) > 2 and sys.argv[2] == "look" else None
    shots = ROOT / "shots"
    shots.mkdir(exist_ok=True)
    with multiprocessing.Pool(min(10, os.cpu_count() or 4)) as pool:
        if looks:
            for page in ORDER:
                if page in looks:
                    colour, finish, _ = paint(page, pool)
                    if page == "marks":      # on grey, or nothing would be seen
                        cover = colour[..., 3:] / 255.
                        colour = (colour[..., :3] * cover + 70 * (1 - cover)).astype("u1")
                    Image.fromarray(colour[..., :3]).save(shots / f"prints-{page}.png")
                    if finish is not None:
                        Image.fromarray(finish[..., [3, 1, 0]]).save(shots / f"prints-{page}-finish.png")
            jobs = [(p, i) for p in ORDER for i, q in enumerate(TILES[p]) if q[0] in looks]
            if jobs:
                parts = [a[..., :3] for _, a, _ in pool.map(one, jobs)]
                wide = max(a.shape[1] for a in parts)
                Image.fromarray(np.vstack([np.pad(a, ((0, 6), (0, wide - a.shape[1]), (0, 0))) for a in parts])).save(shots / "prints.png")
            return
        out, table, layer = [], [], 0
        with tempfile.TemporaryDirectory() as work:
            for page in ORDER:
                colour, finish, spots = paint(page, pool)
                layers = [chain(colour, work, page)] + ([chain(finish, work, page + "2")] if finish is not None else [])
                for i, (name, w, h, *_) in enumerate(TILES[page]):
                    x, y = spots[i]
                    table.append((name, layer, int(finish is not None), x, y, w, h))
                out += layers
                layer += len(layers)
    path = ROOT / "assets" / "packed" / "labs.npr"
    if path.exists() or path.is_symlink():
        path.unlink()          # may be a link to the files of another copy
    path.write_bytes(b"NPR1" + struct.pack("<II", SIDE, len(out)) + b"".join(out))
    print(path.name, round(path.stat().st_size / 1e6, 1), "MB,", len(out), "layers")
    text = ["//! Where each picture of tools/draw_prints.py lies on its page. Written by that tool: change it", "//! there, not here.", "#![allow(dead_code)]", "use super::prints::Print;", "",
            "/// How many layers `labs.npr` has to have.", f"pub(super) const LAYERS: usize = {len(out)};"]
    for name, layer, rich, x, y, w, h in table:
        text.append(f"pub(super) const {name}: Print = Print::new({layer}, {'true' if rich else 'false'}, [{x}, {y}, {w}, {h}]);")
    (ROOT / "src" / "prints_map.rs").write_text("\n".join(text) + "\n")


if __name__ == "__main__":
    main()
