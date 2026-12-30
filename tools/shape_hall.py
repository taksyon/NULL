#!/usr/bin/env python3
"""The north wall of the great hall: machines that give people their memories back, and the names of donors.

    nix-shell -p 'python3.withPackages(p: [p.numpy p.fonttools])' imagemagick \\
        --run 'python3 tools/shape_hall.py FOLDER_WITH_FONTS'
    tools/extras.py pack ground

Painted like the doors (shape_doors.py), at least 550 pixels to a metre, because one stands in
front of these things with the nose at the wall. The names are one square of 192 small brass
plates. The three panels that hang in the hall show its rows in another order each, so nobody
finds the same hole twice.

The back of everything lies at z = 0, its foot at y = 0 on the floor.
"""
import math
import random
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

import shape_doors as doors
import shape_ground as ground
import shape_home
from shape_doors import Skin, drawn, patch, rgb, step
from shape_ground import AT, BAR, BOLD, HAND, SIZE, Thing, letters, r, t
from shape_home import arm, bumps, save

NAME = "ground_hall"

# --- The names -------------------------------------------------------------------

COLUMNS, ROWS, FIELD = 8, 24, 1.5
SURNAMES = ("OKAFOR LINDQVIST MOREAU TANAKA HALVORSEN IBARRA NOWAK PETROV CHEN DIALLO SOUSA KIM RAO BRANDT VARGA ITO HASSAN QUIROGA WEISS "
            "OYELARAN SATO DUBOIS KAYA LEHTO FERRARO KOWAL NAKANO OSEI PARK QUINN ROSSI SINGH TORRES UEDA VIDAL WONG YILMAZ ZHOU ABE BAKER "
            "CRUZ DAHL EKLUND FARAH GRECO HORVAT INOUE JANSEN KATO LARSEN MENSAH NOVAK ONISHI PEREZ REYES SILVA TRAN VOGEL WATANABE").split()


def names(w, h):
    """192 people, and how many hours of their lives each of them has given."""
    s = Skin(w, h, (FIELD, FIELD), 7, "#120f0c", 0.7, 0.5)
    rng, luck = random.Random(12), np.random.default_rng(12)
    pw, ph = w / COLUMNS, h / ROWS
    col, row = (np.minimum((s.x / FIELD * COLUMNS).astype(int), COLUMNS - 1), np.minimum(((FIELD - s.y) / FIELD * ROWS).astype(int), ROWS - 1))
    each = lambda: luck.random((ROWS, COLUMNS))[row, col]
    plates, words, holes, glue, gouge, taken = "", "", "", "", "", set()
    lost = {(rng.randrange(ROWS), rng.randrange(COLUMNS)) for _ in range(15)}
    hated = {(rng.randrange(ROWS), rng.randrange(COLUMNS)) for _ in range(6)} - lost
    for j in range(ROWS):
        for i in range(COLUMNS):
            x, y = i * pw + 2.2, j * ph + 1.9
            a, b = pw - 4.4, ph - 3.8
            if (j, i) in lost:
                # Two dabs of glue and a cleaner place are all that is left.
                for q in (0.22, 0.78):
                    glue += f'<ellipse cx="{x + a * q + rng.uniform(-3, 3):.1f}" cy="{y + b / 2 + rng.uniform(-2, 2):.1f}" rx="{rng.uniform(10, 15):.1f}" ry="{rng.uniform(8, 12):.1f}" fill="#fff"/>'
                continue
            lean = rng.gauss(0, 0.25) if rng.random() < 0.94 else rng.uniform(-3.4, 3.4)
            turn = f'transform="rotate({lean:.2f} {x + a / 2:.1f} {y + b / 2:.1f})"'
            plates += f'<rect x="{x:.1f}" y="{y:.1f}" width="{a:.1f}" height="{b:.1f}" rx="1.6" fill="#fff" {turn}/>'
            for q in (6.0, a - 6.0):
                holes += f'<circle cx="{x + q:.1f}" cy="{y + b / 2:.1f}" r="2.4" fill="#fff" {turn}/>'
            who = None
            while not who or who in taken:
                who = f"{rng.choice('ABCDEFGHIJKLMNOPRSTVY')}. {rng.choice(SURNAMES)}"
            taken.add(who)
            hours = rng.choice([rng.randint(2, 90), rng.randint(40, 900), rng.randint(900, 9000)])
            size = min(23, (a - 58) / 0.47 / len(who))
            words += f"<g {turn}>" + t(x + 14, y + b / 2 + 7.8, size, who, "#fff", BOLD) + t(x + a - 13, y + b / 2 + 7, 15, f"{hours} h", "#fff", BAR, "end") + "</g>"
            if (j, i) in hated:
                # Somebody has come back with a key and taken a name out again.
                for _ in range(26):
                    u, v = x + rng.uniform(8, a - 36), y + rng.uniform(5, b - 5)
                    gouge += f'<path d="M{u:.1f} {v:.1f}l{rng.uniform(8, 22):.1f} {rng.uniform(-5, 5):.1f}" stroke="#fff" stroke-width="{rng.uniform(0.6, 1.5):.1f}" stroke-opacity="{rng.uniform(0.5, 1):.2f}"/>'
    paint = lambda svg: drawn(svg, w, h).mean(-1)
    plate, text, screw, dab, cut = paint(plates), paint(words), paint(holes), paint(glue), paint(gouge)
    broad, fine, crumbs = s.noise(4, 4, 1, 6), s.noise(50, 50, 2, 4), s.noise(200, 200, 3, 3)
    s.colour *= (0.7 + 0.6 * fine)[..., None]
    s.blend(dab * 0.75, rgb("#6b6250") * (0.6 + 0.6 * crumbs)[..., None], 0.85, 0)
    # Brass that nobody polishes goes brown, some of it nearly black. The ones somebody comes
    # to touch stay bright.
    age, touched = each(), step(0.93, 0.97, each())
    brass = np.stack([np.interp(age, (0, 0.5, 1), c) for c in ((0.24, 0.42, 0.55), (0.185, 0.325, 0.425), (0.125, 0.215, 0.27))], -1)
    brass *= (0.72 + 0.5 * broad * 0.6 + 0.4 * fine * 0.6)[..., None]
    s.blend(plate, brass, 0.38 + 0.16 * (fine - 0.5), 0.72)
    s.rough += plate * (each() - 0.5) * 0.18
    s.blend(plate * touched * step(0.75, 0.35, fine) * 0.8, rgb("#a88a55"), 0.24, 0.8)
    # Green where the cleaning water stays, in the corners of the plates.
    rim = plate * (1 - paint(plates.replace('rx="1.6" fill="#fff"', 'rx="1.6" fill="#fff" stroke="#000" stroke-width="7"')))
    s.blend(rim * step(0.52, 0.74, s.noise(16, 16, 5, 4)) * 0.55, rgb("#2f4a3d"), 0.85, 0.2)
    s.darken(rim * 0.35)
    s.blend(text * plate * 0.92, rgb("#0b0806"), 0.7, 0.3)
    s.blend(screw * 0.8, rgb("#2a2219"), 0.45, 1.0)
    s.blend(cut * plate * 0.85, rgb("#a48a55"), 0.35, 1.0)
    line = s.scratches(240, (0.75, 0.45), (0.02, 0.25), (0, 40), (0.3, 0.9), seed=5) * plate
    s.blend(line * 0.5, rgb("#8b7345"), 0.4, 1.0)
    grease = s.smears(40, (0.75, 0.85), (0.45, 0.16), 3) * plate
    s.rough += grease * 0.5
    s.height += plate * 3.0 - text * plate * 0.9 + screw * 0.6 - cut * 0.9 + dab * 0.8
    return s


# --- The machines -------------------------------------------------------------------

FRONT, LOWER, CONSOLE = (0.60, 1.46), (0.60, 0.62), (0.58, 0.222)
CREAM = "#bdb6a2"


def print_(s, svg, x, y, wide, box, worn=0.12, rough=0.55):
    """Printed on, and rubbed off in places. `x` and `y` are its upper left corner."""
    s.stick(svg, x, y, wide, 0, box, 0, rough=rough, worn=worn)


def housing(s, parts, hand):
    """Powder coat that has been leaned on for twenty years."""
    broad, fine, crumbs = s.noise(4, 3, 1, 6), s.noise(46, 34, 2, 4), s.noise(190, 130, 3, 3)
    s.colour *= (0.80 + 0.40 * broad)[..., None]
    s.rough += (broad - 0.5) * 0.18 + (fine - 0.5) * 0.12
    s.height += s.noise(240, 170, 4, 2) * 0.22
    drip = step(0.52, 0.76, s.noise(2, 44, 5, 4) * 0.8 + s.noise(9, 30, 6, 3) * 0.2)
    ledge = np.maximum(0, 1 - (s.size[1] - s.y) / 0.6)
    for x0, x1, y0, _ in parts:
        inside = step(x0 - 0.02, x0 + 0.01, s.x) * step(x1 + 0.02, x1 - 0.01, s.x)
        ledge = np.maximum(ledge, inside * np.where(s.y < y0, np.clip(1 - (y0 - s.y) / 0.34, 0, 1), 0) * 1.3)
    s.darken(drip * ledge * 0.6)
    s.darken(s.around(parts, 0.016, 0.010) * 0.8)
    touched = np.exp(-((s.x - hand[0]) / hand[2]) ** 2 - ((s.y - hand[1]) / hand[3]) ** 2)
    s.darken(touched * (0.25 + 0.4 * fine))
    s.rough -= touched * 0.14
    grease = s.smears(14, hand[:2], (hand[2] * 0.7, hand[3] * 0.7), 3)
    s.darken(grease * 0.4)
    s.rough -= grease * 0.08
    line = s.scratches(60, (hand[1], 0.22), (0.01, 0.16), (0, 24), (0.4, 1.1), seed=5)
    s.blend(line * 0.55, rgb("#80827c"), 0.6)
    s.height -= line * 0.3
    wear = fine * 0.42 + crumbs * 0.58 + np.exp(-s.edge() / 0.006) * 0.24 + touched * 0.07
    for x0, x1, y0, y1 in parts:
        far = np.maximum(np.maximum(x0 - s.x, s.x - x1), np.maximum(y0 - s.y, s.y - y1))
        wear += np.where(far > 0, np.exp(-far / 0.005), 0) * 0.20
    chip, rim_ = step(0.815, 0.83, wear), step(0.785, 0.80, wear)
    s.blend(rim_, rgb("#5f5b52") * (0.7 + 0.5 * crumbs)[..., None], 0.75)
    s.blend(chip, rgb("#7c7f80") * (0.55 + 0.6 * crumbs)[..., None], 0.45, 0.85)
    s.height -= rim_ * 0.5 + chip * 0.4


# Openings in the front: left, right, bottom, top, from its lower left corner.
RECESS = (0.095, 0.505, 0.62, 0.965)
FLAP = (0.13, 0.47, 0.095, 0.205)


def front(which):
    def make(w, h):
        s = Skin(w, h, FRONT, 21 + which, ["#33383b", "#2f3437"][which], 0.44)
        card, slip = (0.42, 0.53, 0.52, 0.545), (0.08, 0.20, 0.52, 0.54)
        housing(s, [RECESS, FLAP, card, slip], (0.32, 0.40, 0.20, 0.22))
        k = s.k
        # What it does, for people who do not come here often.
        print_(s, t(0, 30, 34, "WITHDRAW", CREAM, BOLD) + t(0, 62, 34, "DEPOSIT", CREAM, BOLD) + t(150, 28, 19, "what you were", CREAM) + t(150, 60, 19, "what still hurts", CREAM)
               + r(0, 76, 262, 2, "#8a7a58") + t(0, 98, 16, "Your own memories only. Bring proof.", CREAM), 0.095, 1.175, 0.41, (262, 104), 0.14)
        # Slots: bright steel lips, black inside.
        for (x0, x1, y0, y1), words in ((card, "CARD"), (slip, "RECEIPT")):
            lip = step(x0 - 0.012, x0 - 0.010, s.x) * step(x1 + 0.012, x1 + 0.010, s.x) * step(y0 - 0.012, y0 - 0.010, s.y) * step(y1 + 0.012, y1 + 0.010, s.y)
            hole = step(x0, x0 + 0.002, s.x) * step(x1, x1 - 0.002, s.x) * step(y0 + 0.006, y0 + 0.008, s.y) * step(y1 - 0.006, y1 - 0.008, s.y)
            s.blend(lip, rgb("#6c7071") * (0.8 + 0.4 * s.noise(80, 6, 9, 2))[..., None], 0.35, 1.0)
            s.blend(hole, rgb("#050505"), 0.9, 0)
            s.height += lip * 2 - hole * 4
            print_(s, t(0, 14, 17, words, CREAM, BOLD), x0, y0 - 0.018, 0.09, (56, 18), 0.2)
        print_(s, t(0, 14, 17, "CASSETTE", CREAM, BOLD) + t(66, 13, 14, "mind fingers", CREAM), 0.13, 0.245, 0.22, (138, 18), 0.18)
        # The flap where the cassette comes out.
        x0, x1, y0, y1 = FLAP
        flap = step(x0, x0 + 0.003, s.x) * step(x1, x1 - 0.003, s.x) * step(y0, y0 + 0.003, s.y) * step(y1, y1 - 0.003, s.y)
        s.blend(flap, rgb("#5b5f61") * (0.75 + 0.5 * s.noise(90, 4, 8, 2))[..., None], 0.38, 1.0)
        s.blend(s.scratches(60, (0.15, 0.03), (0.01, 0.12), (0, 30), x=(0.3, 0.08), seed=8) * flap * 0.7, rgb("#a2a6a6"), 0.4)
        s.darken(np.exp(-np.abs(np.maximum(np.maximum(x0 - s.x, s.x - x1), np.maximum(y0 - s.y, s.y - y1))) / 0.003) * 0.85)
        s.height += flap * 1.6
        # Screws in the corners, one of them gone.
        for i, (x, y) in enumerate(((0.025, 0.03), (0.575, 0.03), (0.025, 1.43), (0.575, 1.43), (0.025, 0.73), (0.575, 0.73))):
            q = np.hypot(s.x - x, s.y - y)
            head = step(0.0085, 0.0075, q)
            s.blend(head, rgb("#0a0a0a") if i == 1 + which * 2 else rgb("#666a6b"), 0.4, 0 if i == 1 + which * 2 else 1)
            s.height += head * (-2 if i == 1 + which * 2 else 1.2)
        # Stickers that others have brought.
        if which == 0:
            s.stick(r(0, 0, 90, 90, "#79261d", 'rx="45"') + t(45, 40, 21, "ASK FOR", "#cfc8b8", BOLD, "middle") + t(45, 62, 21, "A COPY", "#cfc8b8", BOLD, "middle"), 0.50, 0.44, 0.075, 0, (90, 90), -8, worn=0.40)
            s.stick(r(0, 0, 150, 60, "#a89a3c") + t(75, 26, 21, "COVER YOUR HAND", "#1b1a14", BOLD, "middle") + t(75, 48, 15, "somebody is behind you", "#1b1a14", BAR, "middle"), 0.19, 0.475, 0.16, 0, (150, 60), 1, worn=0.30)
        else:
            s.stick(r(0, 0, 130, 64, "#b7b2a2") + t(65, 28, 20, "SERVICED", "#2b2b28", BOLD, "middle") + t(65, 52, 20, "14 Mar 2181", "#24407a", HAND, "middle"), 0.44, 0.45, 0.10, 0, (130, 64), 3, worn=0.28)
            cut = s.strokes(f'<g transform="translate({0.13 * k:.0f} {(FRONT[1] - 0.335) * k:.0f}) rotate(-5) scale(.5)">' + t(0, 0, 40, "WHO AM I", "#fff", "Rock Salt") + "</g>")
            s.blend(cut * 0.75, rgb("#8f928e"), 0.5, 0.5)
            s.height -= cut * 0.6
        return s
    return make


def lower(w, h):
    """Below the console: a door for whoever empties the machine, and the marks of all the shoes."""
    s = Skin(w, h, LOWER, 25, "#2c3033", 0.5)
    door = (0.045, 0.555, 0.04, 0.565)
    housing(s, [door], (0.3, 0.5, 0.2, 0.1))
    x0, x1, y0, y1 = door
    gap = np.abs(np.maximum(np.maximum(x0 - s.x, s.x - x1), np.maximum(y0 - s.y, s.y - y1)))
    s.darken(np.exp(-(gap / 0.0022) ** 2) * 0.95)
    s.height -= np.exp(-(gap / 0.0022) ** 2) * 2.5
    for i in range(9):
        q = np.abs(s.y - 0.13 - i * 0.018)
        slot = np.exp(-(q / 0.0035) ** 2) * step(0.16, 0.166, s.x) * step(0.44, 0.434, s.x)
        s.blend(slot * 0.95, rgb("#050506"), 0.9)
        s.height -= slot * 2.2
    q = np.hypot(s.x - 0.50, s.y - 0.36)
    s.blend(step(0.015, 0.0135, q), rgb("#75797a"), 0.35, 1.0)
    s.blend(step(0.0045, 0.004, np.abs(s.x - 0.50) + np.abs(s.y - 0.36) * 0.35), rgb("#060606"), 0.8, 0)
    s.height += step(0.015, 0.0135, q) * 1.5
    s.blend(s.scratches(60, (0.22, 0.10), (0.03, 0.22), (4, 20), (1.2, 4.4), seed=1) * 0.8, rgb("#0b0c0d"), 0.75)
    s.darken(np.clip(1 - s.y / 0.2, 0, 1) ** 1.3 * (0.4 + 0.5 * s.noise(30, 20, 11, 4)))
    s.stick(r(0, 0, 200, 60, "#a89a3c", 'rx="4"') + t(100, 26, 19, "NO MEMORIES ARE KEPT", "#1b1a14", BOLD, "middle") + t(100, 49, 19, "IN THIS MACHINE OVERNIGHT", "#1b1a14", BOLD, "middle"), 0.17, 0.53, 0.26, 0, (200, 60), 0.6, worn=0.26)
    return s


def console(w, h):
    """The slope under the screen: keys, a place for the palm, and a hollow for coins nobody uses."""
    s = Skin(w, h, CONSOLE, 27, "#4b5052", 0.38, 0.9)
    s.colour *= (0.82 + 0.36 * s.noise(5, 9, 1, 6))[..., None]
    s.rough += (s.noise(60, 90, 2, 3) - 0.5) * 0.16
    s.blend(s.scratches(140, (0.11, 0.07), (0.01, 0.2), (0, 30), (0.4, 1.3), seed=5) * 0.5, rgb("#9a9e9e"), 0.45)
    keys, marks, colours = "", "", ("#7a2a22", "#8a7426", "#2c5a3c")
    k = s.k
    for i, c in enumerate("123X456C789E*0#="):
        x, y = 0.305 + i % 4 * 0.046, 0.026 + i // 4 * 0.045
        keys += r(x * k, y * k, 0.036 * k, 0.034 * k, "#fff", 'rx="3"')
        marks += r(x * k, y * k, 0.036 * k, 0.034 * k, colours[i // 4] if i % 4 == 3 and i < 12 else "#8d8f8c", 'rx="3"') + t((x + 0.018) * k, (y + 0.026) * k, 0.03 * k, c, "#0c0d0d", BOLD, "middle")
    key = drawn(keys, w, h).mean(-1)
    s.darken(np.clip(ndblur(key, 5) - key, 0, 1) * 1.2)
    s.blend(key, drawn(marks, w, h) * 0.55, 0.42, 0.7)
    s.height += key * 3
    # The keys of a year of birth are blank by now.
    for x, y in ((0.323, 0.18), (0.369, 0.18), (0.415, 0.18), (0.323, 0.045)):
        s.blend(np.exp(-(np.hypot(s.x - x, s.y - y) / 0.017) ** 2) * 0.75, rgb("#6e7272"), 0.25, 1.0)
    q = np.hypot((s.x - 0.155) / 0.085, (s.y - 0.11) / 0.078)
    pad = step(1.0, 0.985, q)
    s.blend(pad, rgb("#0a0c0d"), 0.10, 0)
    s.darken(np.exp(-((q - 1) / 0.05) ** 2) * 0.8)
    palm = drawn(f'<filter id="p" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="1.4"/></filter><g filter="url(#p)" transform="translate({0.155 * k:.1f} {0.12 * k:.1f}) scale({k * 0.00105:.3f})" fill="#fff">'
                 '<ellipse cx="0" cy="22" rx="28" ry="26"/><rect x="-27" y="-52" width="11" height="60" rx="5"/><rect x="-13" y="-62" width="11" height="70" rx="5"/><rect x="1" y="-60" width="11" height="70" rx="5"/><rect x="15" y="-48" width="10" height="60" rx="5"/></g>', w, h).mean(-1)
    s.blend(palm * pad * 0.22, rgb("#8f8c84"), 0.6)
    s.darken(np.exp(-s.edge() / 0.007) * 0.55 + step(0.45, 0.75, s.noise(30, 60, 7, 4)) * 0.3)
    return s


def ndblur(a, n):
    for _ in range(n):
        a = (a + np.roll(a, 1, 0) + np.roll(a, -1, 0) + np.roll(a, 1, 1) + np.roll(a, -1, 1)) / 5
    return a


def flat_(svg, rough, seed=3, dirt=0.4, size=None):
    """A drawing as it is, with a little dirt."""
    def make(w, h):
        s = Skin(w, h, size or (w / 560, h / 560), seed, "#000000", rough)
        s.colour = drawn(svg(w, h), w, h).copy()
        s.darken(step(0.42, 0.8, s.noise(9, 7, 1, 5)) * dirt)
        s.rough += (s.noise(20, 20, 2, 4) - 0.5) * 0.2
        return s
    return make


def strip(alive):
    """The light over a machine."""
    def art(w, h):
        defs, ink = ground.tube("teller", w, alive)
        return defs + r(0, 0, w, h, "#0d0f10") + t(18, 44, 35, "YOUR MEMORIES", ink, BOLD) + t(w - 14, 43, 19, "day and night", ink, BAR, "end", 'opacity="0.85"')
    return art


def picture(kind):
    """What the screens show. The colour of old terminals: amber on brown black."""
    def art(w, h):
        a, dim = "#ffb45c", "#8a5a2a"
        out = r(0, 0, w, h, "#120a04") + r(0, 0, w, 24, "#3a2310") + t(10, 18, 16, "VOSS  SELF SERVICE", a, BOLD) + t(w - 10, 18, 14, "02:41", a, BAR, "end")
        if kind == "insert":
            out += t(w / 2, 74, 34, "INSERT CARD", a, BOLD, "middle") + t(w / 2, 100, 18, "and try not to think of it", a, BAR, "middle")
            for i, words in enumerate(("Withdraw", "Deposit", "Balance", "Erase")):
                x, y = (12, 128 + i // 2 * 24) if i % 2 == 0 else (w - 12, 128 + i // 2 * 24)
                out += t(x, y, 17, ("< " if i % 2 == 0 else "") + words + (" >" if i % 2 else ""), dim, BAR, "start" if i % 2 == 0 else "end")
        else:
            # Somebody walked away without ending the session.
            out += t(12, 52, 19, "R. HALVORSEN", dim, BAR) + t(12, 88, 34, "BALANCE  0 h", a, BOLD) + r(12, 98, w - 24, 1.5, dim)
            out += t(12, 122, 18, "Nothing left to withdraw.", a, BAR) + t(12, 146, 18, "Do you want to deposit?", a, BAR) + t(12, h - 10, 17, "< Yes", a, BOLD) + t(w - 12, h - 10, 17, "Yes >", a, BOLD, "end")
        return out + "".join(r(0, y, w, 0.8, "#000", 'opacity="0.35"') for y in range(0, h, 3))
    return art


def out_of_order(w, h):
    return r(0, 0, w, h, "#b4ad9a") + t(w / 2, 31, 15.5, "OUT OF ORDER", "#1c2036", HAND, "middle") + t(w / 2, 52, 12, "it gives you", "#1c2036", HAND, "middle") + t(w / 2, 69, 12, "somebody else's", "#a3242c", HAND, "middle") + r(w / 2 - 22, -4, 44, 13, "#8f8a78", 'opacity="0.9"')


def receipt(w, h):
    rng = random.Random(4)
    return r(0, 0, w, h, "#b9b7ac") + t(w / 2, 10, 7.5, "VOSS", "#444", BOLD, "middle") + "".join(r(4, 15 + i * 5, rng.uniform(12, w - 8), 1.7, "#6f6d66") for i in range(11)) + t(4, h - 6, 8, "0 h left", "#333", BOLD)


PATCH = {"_steel": ("#73787a", 0.38, 1.0), "_dull": ("#3f4345", 0.55, 0.9), "_black": ("#0b0c0d", 0.14), "_bronze": ("#4d4030", 0.42, 0.9), "_shell": ("#30353a", 0.46), "_letter": ("#9a8357", 0.36, 0.45), "_rubber": ("#0c0d0d", 0.85)}
SHEETS = {
    "names": {"plates": (SIZE, SIZE, names)},
    "teller": {"front0": (336, 818, front(0)), "front1": (336, 818, front(1)), "lower": (336, 347, lower), "console": (324, 124, console),
               "insert": (236, 180, flat_(picture("insert"), 0.10, dirt=0.15)), "balance": (236, 180, flat_(picture("balance"), 0.10, dirt=0.15)),
               "strip": (340, 64, flat_(strip(1.0), 0.3)), "strip_dead": (340, 64, flat_(strip(0.14), 0.3)), "note": (124, 84, flat_(out_of_order, 0.85)), "receipt": (38, 84, flat_(receipt, 0.85)),
               **{name: (40, 40, patch(*look)) for name, look in PATCH.items()}},
}


def paint(sheet):
    colour, rough, metal, height = np.full((SIZE, SIZE, 3), 0.05), np.full((SIZE, SIZE), 0.6), np.zeros((SIZE, SIZE)), np.zeros((SIZE, SIZE))
    for name, (w, h, make) in SHEETS[sheet].items():
        s, (x, y, *_) = make(w, h), AT[sheet, name]
        here = np.s_[y:y + h, x:x + w]
        colour[here], rough[here], metal[here], height[here] = s.colour, s.rough, s.metal, s.height
    rough = np.clip(rough + np.random.default_rng(1).normal(0, 0.02, rough.shape), 0.05, 1)
    folder = shape_home.OUT / NAME / "textures"
    save(folder / f"{sheet}.png", np.clip(colour, 0, 1))
    save(folder / f"{sheet}_arm.png", arm(np.ones_like(rough), rough, np.clip(metal, 0, 1)))
    save(folder / f"{sheet}_normal.png", bumps(height, 0.5))


# --- Shapes ------------------------------------------------------------------------

def cut_out(sheet, name, new, part, whole):
    """Names a piece of a drawing: left, right, bottom, top in the metres of the `whole`."""
    x, y, w, h = AT[sheet, name]
    x0, x1, y0, y1 = part
    AT[sheet, new] = (x + x0 / whole[0] * w, y + (1 - y1 / whole[1]) * h, (x1 - x0) / whole[0] * w, (y1 - y0) / whole[1] * h)


def panel(seed):
    """A square of names in a frame of bronze. The rows hang in another order in each panel."""
    def make():
        k, rng = Thing(), random.Random(seed)
        k.box("teller", "bronze", (FIELD + 0.05, FIELD + 0.05, 0.022), (0, 0, 0.011), soft=0.004)
        for s in (-1, 1):
            k.box("teller", "bronze", (FIELD + 0.07, 0.03, 0.036), (0, s * (FIELD / 2 + 0.018), 0.018), soft=0.006)
            k.box("teller", "bronze", (0.03, FIELD + 0.066, 0.0355), (s * (FIELD / 2 + 0.018), 0, 0.018), soft=0.006)
        halves = [(j, i) for j in range(ROWS) for i in (0, 1)]
        if seed:
            rng.shuffle(halves)
        high, wide = FIELD / ROWS, FIELD / 2
        points, uv = [], []
        for n, (j, i) in enumerate(halves):
            x0, y1 = -FIELD / 2 + n % 2 * wide, FIELD / 2 - n // 2 * high
            u0, v0 = i / 2, j / ROWS
            points += [(x0, y1, 0.0228), (x0, y1 - high, 0.0228), (x0 + wide, y1 - high, 0.0228), (x0 + wide, y1, 0.0228)]
            uv += [(u0, v0), (u0, v0 + 1 / ROWS), (u0 + 0.5, v0 + 1 / ROWS), (u0 + 0.5, v0)]
        a = np.arange(len(halves)) * 4
        k.add("names", points, np.tile([0, 0, 1.0], (len(points), 1)), np.clip(uv, 0.0005, 0.9995), np.concatenate([np.stack([a, a + 1, a + 2], -1), np.stack([a, a + 2, a + 3], -1)]))
        # Plates that hang from one screw.
        for _ in range((2, 4, 1)[seed % 3]):
            one_plate(k, rng, rng.randrange(-3, 4) * FIELD / COLUMNS, rng.uniform(-0.6, 0.5), 0.026, roll=rng.choice([-1, 1]) * rng.uniform(24, 88))
        return k
    return make


def one_plate(k, rng, x, y, z, roll=0.0, pitch=0.0, yaw=0.0):
    i, j = rng.randrange(COLUMNS), rng.randrange(ROWS)
    AT["names", "one"] = (i * SIZE / COLUMNS + 2.8, j * SIZE / ROWS + 2.4, SIZE / COLUMNS - 5.6, SIZE / ROWS - 4.8)
    wide, high = FIELD / COLUMNS - 0.008, FIELD / ROWS - 0.007
    k.place(x, y, z, yaw, pitch, roll)
    k.box("teller", "bronze", (wide, high, 0.0016), (wide / 2 - 0.006, 0, 0), soft=0.0006, front=("names", "one"))
    k.place()


def fallen():
    """What has come off the wall and was swept against it."""
    k, rng = Thing(), random.Random(3)
    for x, z, yaw in ((-0.22, 0.05, 20), (0.03, 0.09, -64), (0.16, 0.045, 171), (0.31, 0.16, 48)):
        one_plate(k, rng, x, 0.003 + 0.001 * (x > 0), z, 0, -90 + rng.uniform(-2, 0), yaw)
    return k


def slogan():
    """Letters over the names. One hangs from its last pin, and one has been gone for years."""
    AT["desk", "_white"] = AT["teller", "_letter"]  # letters() paints with a patch of another sheet
    k = letters("EVERY  NAME  IS  KEPT", ground.FONTS / "Michroma-Regular.ttf", 0.17, 0.024, 0.0025)
    x, y, w, h = AT["teller", "_letter"]
    spans = []
    for _, points, *_ in k.parts:
        a, b = points[:, 0].min(), points[:, 0].max()
        for s in spans:
            if a < s[1] and b > s[0]:
                s[0], s[1] = min(a, s[0]), max(b, s[1])
                break
        else:
            spans.append([a, b])
    spans.sort()
    out = Thing()
    for _, points, normals, uv, faces in k.parts:
        i = next(i for i, (a, b) in enumerate(spans) if points[:, 0].mean() > a - 1e-6 and points[:, 0].mean() < b + 1e-6)
        if i == 7:
            continue
        if i == 12:
            pin = np.array([spans[i][0] + 0.03, 0.066, 0])
            rot = ground.turn(roll=-23)
            points, normals = (points - pin) @ rot.T + pin, normals @ rot.T
        spot = np.stack([x + w * (0.2 + 0.6 * (points[:, 0] * 3 % 1)), y + h * (0.2 + 0.6 * (points[:, 1] * 3 % 1))], -1) / SIZE
        out.add("teller", points, normals, spot, faces)
    # The pins of the one that is missing.
    a, b = spans[7]
    for px, py in ((a + 0.03, 0.06), (b - 0.03, 0.06), ((a + b) / 2, -0.06)):
        out.lathe("teller", "steel", [(0.0, 0.0), (0.003, 0.0), (0.003, 0.014), (0.0, 0.0145)], (px, py, 0.0), 6, pitch=90)
    return out


def picture_light(wide=1.9):
    """A long brass shade over the names, on two arms."""
    k = Thing()
    for x in (-wide * 0.32, wide * 0.32):
        k.lathe("teller", "bronze", [(0.0, 0.0), (0.04, 0.0), (0.038, 0.012), (0.012, 0.016), (0.0, 0.016)], (x, 0, 0), 12, pitch=90)
        k.cable("teller", "bronze", [(x, 0, 0.01), (x, 0.03, 0.12), (x, 0.03, 0.24), (x, 0.0, 0.29)], 0.009)
    # Half a tube, open towards the wall and down.
    a = np.radians(np.linspace(-20, 200, 12))
    ring = np.stack([np.sin(a) * 0.045 + 0.02, -np.cos(a) * 0.045], -1)
    for r_, side in ((0.0, 1), (-0.0025, -1)):
        p = np.stack([np.stack([np.full(len(a), x), 0.012 + np.cos(a) * (0.045 + r_), 0.29 + np.sin(a - 0.6) * (0.045 + r_)], -1) for x in (-wide / 2, wide / 2)])
        n = np.stack([np.stack([np.zeros(len(a)), np.cos(a), np.sin(a - 0.6)], -1)] * 2) * side
        i = np.arange(len(a) - 1)
        m = len(a)
        f = np.concatenate([np.stack([i, i + 1, i + m + 1], -1), np.stack([i, i + m + 1, i + m], -1)])
        x, y, w, h = AT["teller", "_bronze"]
        k.add("teller", p.reshape(-1, 3), n.reshape(-1, 3), np.full((2 * m, 2), [(x + w / 2) / SIZE, (y + h / 2) / SIZE]), f if side < 0 else f[:, ::-1])
    for s in (-1, 1):
        k.box("teller", "bronze", (0.006, 0.09, 0.09), (s * wide / 2, 0.012, 0.29), soft=0.003)
    return k


def teller(which, dead=False, wing=(True, True)):
    """One machine: a front with a screen set back into it, a slope with keys, walls against
    curious neighbours, and a light on top."""
    def make():
        k, face = Thing(), f"front{which}"
        foot, deep = 0.72, 0.12
        k.box("teller", "rubber", (0.58, 0.09, 0.09), (0, 0.045, 0.045), soft=0.004)
        k.box("teller", "shell", (0.60, 0.63, 0.11), (0, 0.405, 0.055), soft=0.006, front=("teller", "lower"))
        # The front, in four pieces around the hollow with the screen.
        x0, x1, y0, y1 = RECESS
        for n, part in enumerate(((0, FRONT[0], 0, y0), (0, FRONT[0], y1, FRONT[1]), (0, x0, y0, y1), (x1, FRONT[0], y0, y1))):
            cut_out("teller", face, f"part{n}", part, FRONT)
            a, b, c, d = part
            k.box("teller", "shell", (b - a, d - c, deep), ((a + b) / 2 - FRONT[0] / 2, foot + (c + d) / 2, deep / 2), soft=0.003, front=("teller", f"part{n}"))
        mid = foot + (y0 + y1) / 2
        k.box("teller", "rubber", (x1 - x0, y1 - y0, 0.02), (0, mid, 0.012), soft=0.001)
        k.box("teller", "dull", (0.40, 0.31, 0.02), (0, mid, 0.045), pitch=-7, soft=0.004)
        k.box("teller", "black", (0.375, 0.287, 0.006), (0, mid - 0.0015, 0.0575), pitch=-7, soft=0.002)
        # The slope with the keys rests on two cheeks.
        k.box("teller", "steel", (0.58, 0.02, 0.222), (0, foot + 0.335, 0.218), pitch=20, soft=0.004, top=("teller", "console"))
        k.box("teller", "steel", (0.588, 0.034, 0.012), (0, foot + 0.292, 0.322), pitch=20, soft=0.004)
        for s in (-1, 1):
            k.box("teller", "shell", (0.012, 0.07, 0.19), (s * 0.27, foot + 0.297, 0.205), pitch=20, soft=0.003)
        # Walls of dark acrylic, screwed on.
        for s, there in zip((-1, 1), wing):
            for y in (1.24, 1.86):
                k.box("teller", "steel", (0.016, 0.05, 0.05), (s * 0.311, y, 0.10), soft=0.003)
            if there:
                k.box("teller", "black", (0.010, 0.90, 0.30), (s * 0.324, 1.55, 0.19), soft=0.004)
                k.box("teller", "dull", (0.014, 0.91, 0.012), (s * 0.324, 1.55, 0.343), soft=0.004)
        k.box("teller", "shell", (0.70, 0.135, 0.33), (0, 2.09, 0.165), soft=0.008)
        k.sheet("teller", "strip_dead" if dead else "strip", 0.68, 0.118, (0, 2.09, 0.3312))
        for s in (-1, 1):
            k.box("teller", "dull", (0.71, 0.012, 0.012), (0, 2.09 + s * 0.064, 0.331), soft=0.003)
        k.box("teller", "dull", (0.56, 0.006, 0.16), (0, 2.021, 0.21), soft=0.002)
        # An eye that remembers who took what.
        k.lathe("teller", "black", [(0.0, -0.024), (0.014, -0.021), (0.023, -0.011), (0.026, 0.0)], (0.25, 2.022, 0.27), 14)
        k.cable("teller", "rubber", [(-0.28, 0.12, 0.05), (-0.36, 0.05, 0.03), (-0.38, 0.012, 0.012), (-0.52, 0.01, 0.010)], 0.007)
        if dead:
            k.sheet("teller", "note", 0.23, 0.156, (0.02, mid + 0.02, 0.0635), pitch=-7, roll=-4, curl=0.02, corner=0.012)
            # Somebody was looking for the money.
            k.cable("teller", "rubber", [(0.17, foot + 0.53, 0.11), (0.18, foot + 0.50, 0.17), (0.20, foot + 0.42, 0.15), (0.17, foot + 0.375, 0.17)], 0.0032)
            k.cable("teller", "bronze", [(0.19, foot + 0.53, 0.11), (0.21, foot + 0.51, 0.16), (0.225, foot + 0.45, 0.16)], 0.0026)
        return k
    return make


def teller_light(screen):
    """What shines in a machine, a model of its own."""
    def make():
        k = Thing()
        k.sheet("teller", screen, 0.36, 0.274, (0, 0.72 + (RECESS[2] + RECESS[3]) / 2, 0.0622), pitch=-7)
        k.sheet("teller", "strip", 0.68, 0.118, (0, 2.09, 0.3322))
        return k
    return make


def receipts():
    """Nobody keeps the proof of what is left."""
    k, rng = Thing(), random.Random(8)
    for i in range(11):
        x, z = rng.gauss(0, 0.5), abs(rng.gauss(0.22, 0.2))
        k.place(x, 0.002 + 0.0006 * i, z, rng.uniform(0, 360))
        k.sheet("teller", "receipt", 0.058, 0.128, pitch=-90, curl=rng.uniform(0.004, 0.045), corner=rng.uniform(0, 0.02))
    return k


THINGS = {"names_a": panel(0), "names_b": panel(1), "names_c": panel(2), "names_fallen": fallen, "names_slogan": slogan, "names_light": picture_light,
          "teller_a": teller(0), "teller_b": teller(1, True, (True, False)), "teller_c": teller(1), "teller_a_lit": teller_light("insert"), "teller_c_lit": teller_light("balance"), "receipts": receipts}


def main():
    ground.FONTS = fonts = Path(sys.argv[1]).resolve()
    shape_home.OUT = ground.STORE / "models"
    for sheet, items in SHEETS.items():
        ground.arrange(sheet, items)
    with tempfile.TemporaryDirectory() as work:
        conf = Path(work) / "fonts.conf"
        conf.write_text(f'<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig><dir>{fonts}</dir><cachedir>{work}/cache</cachedir></fontconfig>')
        doors.ENV |= {**doors.os.environ, "FONTCONFIG_FILE": str(conf)}
        with ThreadPoolExecutor(2) as pool:
            list(pool.map(paint, SHEETS))
    nodes = {}
    for name, make in THINGS.items():
        merged = {}
        for sheet, *rest in make().parts:
            merged.setdefault(sheet, []).append(rest)
        nodes[name] = []
        for sheet, parts in merged.items():
            before = np.cumsum([0] + [len(p[0]) for p in parts])
            nodes[name].append((sheet, *(np.concatenate([p[i] for p in parts]) for i in range(3)), np.concatenate([p[3] + b for p, b in zip(parts, before)])))
    shape_home.write(NAME, {s: (f"{s}.png", f"{s}_arm.png", f"{s}_normal.png", False) for s in SHEETS}, nodes)


if __name__ == "__main__":
    main()
