#!/usr/bin/env python3
"""Everything with writing on it in the lobby and the offices: screens, notices, signs, keyboards.

    nix-shell -p 'python3.withPackages(p: [p.numpy p.fonttools])' imagemagick \\
        --run 'python3 tools/shape_ground.py FOLDER_WITH_FONTS'
    tools/extras.py pack ground

No collection of furniture has these things, because they belong to this company: the board
with the floors, the prices of the cafe, a white board after a meeting, the cameras of the
security office, what people pin to the walls of their desks. All of it is our own drawing,
as SVG in this file. The typefaces are the open ones of the posters (tools/draw_posters.py).

The drawings are packed onto a few sheets, so that one model can use many of them and the
whole set costs few pictures. The first part draws, the second part bends sheets and boxes
into things, among them whole sets for desks: a set is one model, so a desk full of work
costs no more time to draw than a cup.

The photographs on the desks and the pictures of the cameras are taken in the game itself
(dev/shot) and lie in assets/source/extras/ground.
"""
import base64
import math
import os
import random
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

import shape_home
from shape_home import arm, bumps, noise, save

STORE = shape_home.ROOT / "source" / "extras"
PHOTOS = STORE / "ground"
NAME = "ground_print"
SIZE = 1024
BAR, BOLD, HAND, ROCK, TYPE, ANTON, BEBAS = ("Barlow Condensed Medium", "Barlow Condensed", "Permanent Marker", "Rock Salt",
                                             "Special Elite", "Anton", "Bebas Neue")
WORDS = ("donor client memory record transfer consent account retention archive storage signed pending copy original north wing "
         "release form section clause witness invoice balance overdue credit payment backup core index level access badge renewal "
         "please return before noon the all with from and for not has been will no longer be held liable").split()


# --- Drawing ----------------------------------------------------------------

def esc(s):
    return s.replace("&", "&amp;").replace("<", "&lt;")


def t(x, y, size, words, colour="#222", font=BAR, anchor="start", extra=""):
    bold = 'font-weight="bold" ' if font == BOLD else ""
    return (f'<text x="{x:.1f}" y="{y:.1f}" font-family="{font}" font-size="{size}" fill="{colour}" text-anchor="{anchor}" {bold}{extra}>'
            f"{esc(words)}</text>")


def r(x, y, w, h, fill, extra=""):
    return f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" fill="{fill}" {extra}/>'


def photo(name, x, y, w, h, extra=""):
    data = base64.b64encode((PHOTOS / name).read_bytes()).decode()
    return (f'<svg x="{x}" y="{y}" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><image href="data:image/jpeg;base64,{data}" '
            f'width="{w}" height="{h}" preserveAspectRatio="xMidYMid slice" {extra}/></svg>')


def prose(rng, x, y, w, lines, size=4.2, colour="#3a3a3a", gap=1.45):
    """Lines of small print that make some kind of sense."""
    out, k = "", size * 0.36
    for i in range(lines):
        room, words = w / k * (0.96 if (i + 1) % 6 else rng.uniform(0.3, 0.8)), []
        while sum(len(s) + 1 for s in words) < room - 6:
            words.append(rng.choice(WORDS))
        if words:
            words[0] = words[0].capitalize() if i % 6 == 0 else words[0]
            out += t(x, y + i * size * gap, size, " ".join(words), colour)
    return out


def paper(w, h, tone="#d9d5c8"):
    return r(0, 0, w, h, tone)


def letterhead(w, title):
    return (t(10, 17, 9, "VOSS NEURAL SYSTEMS", "#1b1b1b", BOLD) + t(w - 10, 16, 5.5, "REMEMBER US", "#6c2a3c", BAR, "end")
            + r(10, 21, w - 20, 0.8, "#444") + t(10, 36, 11, title, "#1b1b1b", BOLD))


def memo(seed, title, w=150, h=212, mark=""):
    rng = random.Random(seed)
    return paper(w, h, rng.choice(["#d9d5c8", "#d2d0c6", "#ddd6c2"])) + letterhead(w, title) + prose(rng, 10, 48, w - 20, 22) + mark


def signature(x, y, colour="#1d2f66"):
    return f'<path d="M{x},{y} c6,-14 10,-14 8,-2 c-1,8 6,-10 10,-9 c4,1 -2,10 4,8 c6,-2 8,-12 12,-8 c3,3 -2,8 6,5 l14,-5" fill="none" stroke="{colour}" stroke-width="1.1"/>'


def stamp(x, y, words, colour="#9c2430", turn=-12):
    return (f'<g transform="rotate({turn} {x} {y})" opacity="0.8">' + r(x - 32, y - 11, 64, 18, "none", f'stroke="{colour}" stroke-width="1.6"')
            + t(x, y + 3, 13, words, colour, BOLD, "middle") + "</g>")


def table(rng, x, y, w, rows, cols, h=7, ink="#333"):
    out = ""
    for i in range(rows + 1):
        out += r(x, y + i * h, w, 0.5, "#777")
    for c in range(cols + 1):
        out += r(x + c * w / cols, y, 0.5, rows * h, "#999")
    for i in range(rows):
        for c in range(cols):
            words = rng.choice(WORDS) if c == 0 else f"{rng.randint(1, 9)} {rng.randint(100, 999)}"
            out += t(x + c * w / cols + 1.5, y + (i + 0.75) * h, h * 0.7, words, ink)
    return out


def calendar(w=150, h=212):
    out = paper(w, h, "#d8d4c9") + r(0, 0, w, 30, "#6c2a3c") + t(w / 2, 22, 19, "NOVEMBER 2189", "#e6dfd2", BOLD, "middle")
    for i in range(30):
        x, y = 8 + (i % 7) * 19.4, 40 + (i // 7) * 31
        out += r(x, y, 18, 29, "none", 'stroke="#999" stroke-width="0.5"') + t(x + 2, y + 9, 8, str(i + 1), "#333", BOLD)
        if i < 17:
            out += f'<path d="M{x + 2},{y + 3} L{x + 16},{y + 26} M{x + 16},{y + 3} L{x + 2},{y + 26}" stroke="#a3242c" stroke-width="1.3" opacity="0.8"/>'
    return out + t(28, 157, 7, "dentist", "#1d2f66", ROCK) + t(86, 188, 6.5, "OUT!", "#a3242c", ROCK)


def crayon(w=212, h=150):
    """Somebody's child has drawn the tower, and the family in front of it. One of them is crossed out."""
    s = lambda d, c, k=3: f'<path d="{d}" fill="none" stroke="{c}" stroke-width="{k}" stroke-linecap="round" stroke-linejoin="round" opacity="0.85"/>'
    out = paper(w, h, "#ddd8c9") + s("M120,140 V22 L160,14 V140 M130,36 h8 M146,34 h8 M130,56 h8 M146,54 h8 M130,78 h8 M146,76 h8 M130,100 h8 M146,98 h8", "#3c4a78")
    out += s("M8,140 C60,134 150,146 204,138", "#3f7a3a", 4) + s("M180,24 l6,-10 M190,30 l12,-4 M188,40 l12,6 M176,34 a8,8 0 1 0 0.1,0", "#c79a2a")
    for x, y, c, k in ((28, 92, "#a3352c", 1.2), (56, 96, "#2c5fa3", 1.1), (84, 112, "#8a3f8f", 0.7)):
        out += s(f"M{x},{y} a{7 * k},{7 * k} 0 1 0 0.1,0 M{x},{y + 14 * k} v{18 * k} M{x},{y + 20 * k} l{-9 * k},{6 * k} M{x},{y + 20 * k} l{9 * k},{6 * k} M{x},{y + 32 * k} l{-6 * k},{12 * k} M{x},{y + 32 * k} l{6 * k},{12 * k}", c)
    return out + s("M42,84 L72,140 M72,84 L42,140", "#222", 3.4) + t(12, 24, 13, "my famly", "#a3352c", ROCK)


def floorplan(w=300, h=212, escape=True):
    """The storey as built: walls of level.rs, seen from above."""
    k, ox, oy = 6.6, 150, -26 - 34 * 6.6 + 300
    x, y = (lambda v: ox + v * k * 1.05), (lambda z: 40 - (z + 34) * k * 0.62)
    line = lambda x0, z0, x1, z1, c="#2b2b2b", s=1.6: f'<path d="M{x(x0):.1f},{y(z0):.1f} L{x(x1):.1f},{y(z1):.1f}" stroke="{c}" stroke-width="{s}"/>'
    out = paper(w, h, "#d6d3c8") + t(w / 2, 20, 15, "IN CASE OF FIRE" if escape else "LEVEL 1 AS BUILT", "#8d1b22" if escape else "#222", BOLD, "middle")
    for x0, z0, x1, z1 in ((-18, -34, -2, -34), (2, -34, 18, -34), (-18, -34, -18, -70), (18, -34, 18, -70), (-18, -70, 18, -70), (-18, -46, -9, -46),
                           (9, -46, 18, -46), (-18, -58, -9, -58), (9, -58, 18, -58), (-9, -46, -9, -58), (9, -46, 9, -58), (-18, -62, -9, -62),
                           (-7, -62, 0, -62), (2, -62, 9, -62), (-12, -62, -12, -70), (-4, -62, -4, -70), (6, -62, 6, -70), (14, -62, 14, -70)):
        out += line(x0, z0, x1, z1)
    out += f'<circle cx="{x(0):.0f}" cy="{y(-52):.0f}" r="7" fill="none" stroke="#2b2b2b" stroke-width="1.4"/>'
    if escape:
        for x0, z0, x1, z1 in ((13, -52, 4, -50), (4, -50, 0, -42), (0, -42, 0, -30), (-13, -50, -6, -46), (-6, -46, 0, -40)):
            out += line(x0, z0, x1, z1, "#1f7a3f", 2.6)
        out += f'<path d="M{x(-0.9):.0f},{y(-31):.0f} h12 l-6,-9 z" fill="#1f7a3f"/><circle cx="{x(12):.0f}" cy="{y(-51):.0f}" r="4" fill="#c22a2a"/>'
        out += t(x(12) + 7, y(-51) + 3, 8, "YOU ARE HERE", "#c22a2a", BOLD) + prose(random.Random(4), 12, 168, 130, 7, 5) + prose(random.Random(5), 160, 168, 130, 7, 5)
    else:
        out += t(x(-8), y(-52), 11, "who lives here??", "#1d2f66", ROCK) + f'<ellipse cx="{x(12):.0f}" cy="{y(-66):.0f}" rx="22" ry="13" fill="none" stroke="#a3242c" stroke-width="2"/>'
    return out


def note(words, tone, seed, ink="#22305c", w=72, h=72):
    rng = random.Random(seed)
    out = r(0, 0, w, h, tone) + r(0, 0, w, 14, "#000", 'opacity="0.05"')
    for i, line in enumerate(words):
        out += t(5, 22 + i * 15, 11, line, ink, rng.choice([ROCK, HAND]), extra=f'transform="rotate({rng.uniform(-4, 4):.1f} 30 {22 + i * 15})"')
    return out


def cover(seed, title, name, tone, w=150, h=200):
    return (r(0, 0, w, h, tone) + photo(name, 0, 44, w, h - 44, 'opacity="0.85"') + r(0, 0, w, 44, tone) + t(w / 2, 36, 36, title, "#e8e2d4", ANTON, "middle")
            + t(8, 176, 14, "WHAT DID YOU", "#f0e9da", BOLD) + t(8, 190, 14, "SELL LAST YEAR?", "#f0e9da", BOLD) + r(112, 164, 30, 26, "#d8d2c4") + "".join(r(115 + i * 1.6, 167, 0.8, 18, "#222") for i in range(15)))


def snapshot(name, w=128, h=96):
    return r(0, 0, w, h, "#d8d3c6") + photo(name, 5, 5, w - 10, h - 10, 'opacity="0.95"') + r(5, 5, w - 10, h - 10, "#c08a4a", 'opacity="0.16"')


def portrait(seed, w=96, h=124):
    """An old print of somebody's face. Water has got at it, or it was looked at too often."""
    rng = random.Random(seed)
    skin, hair, cloth_ = rng.choice(["#a98a70", "#80604a", "#b79a80", "#664836"]), rng.choice(["#17130f", "#33261b", "#6d665d", "#241c17"]), rng.choice(["#262b33", "#4a302c", "#30382f", "#77716a"])
    x, y, a, b = w / 2 + rng.uniform(-3, 3), h * 0.42, w * 0.165, h * 0.175
    long_, name = rng.random() < 0.5, f"pt{seed}"
    e = lambda cx, cy, rx, ry, c, o=1.0: f'<ellipse cx="{cx:.1f}" cy="{cy:.1f}" rx="{rx:.1f}" ry="{ry:.1f}" fill="{c}" opacity="{o}"/>'
    out = f'<defs><filter id="{name}a" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="1.3"/></filter><filter id="{name}b" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="0.75"/></filter><linearGradient id="{name}g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{rng.choice(["#8d8874", "#6c7678", "#7d7466"])}"/><stop offset="1" stop-color="#3f3b33"/></linearGradient></defs>'
    out += r(0, 0, w, h, "#cfc8b6") + f'<svg x="5" y="5" width="{w - 10}" height="{h - 10}" viewBox="5 5 {w - 10} {h - 10}">' + r(0, 0, w, h, f"url(#{name}g)") + f'<g filter="url(#{name}a)">'
    if long_:
        out += e(x, y + b * 0.35, a * 1.42, b * 1.65, hair)
    out += f'<path d="M{x - w * 0.42:.1f},{h} C{x - w * 0.40:.1f},{h * 0.74:.1f} {x - w * 0.16:.1f},{h * 0.70:.1f} {x:.1f},{h * 0.68:.1f} C{x + w * 0.16:.1f},{h * 0.70:.1f} {x + w * 0.40:.1f},{h * 0.74:.1f} {x + w * 0.42:.1f},{h} Z" fill="{cloth_}"/>'
    out += r(x - a * 0.48, y + b * 0.6, a * 0.96, h * 0.13, skin) + e(x, y + b * 1.0, a * 0.7, b * 0.3, "#1c120c", 0.35) + e(x, y, a, b, skin) + e(x + a * 0.42, y + b * 0.1, a * 0.62, b * 0.9, "#1c120c", 0.26) + e(x - a * 0.35, y - b * 0.3, a * 0.4, b * 0.4, "#efe0cc", 0.22)
    out += e(x, y - b * 0.72, a * 1.12, b * 0.52, hair) + e(x - a * 0.86, y - b * 0.32, a * 0.3, b * 0.5, hair) + e(x + a * 0.86, y - b * 0.32, a * 0.3, b * 0.5, hair) + f'</g><g filter="url(#{name}b)">'
    for s_ in (-1, 1):
        out += e(x + s_ * a * 0.42, y - b * 0.03, a * 0.17, b * 0.075, "#1a100b", 0.85) + e(x + s_ * a * 0.42, y - b * 0.2, a * 0.26, b * 0.045, hair, 0.7)
    out += e(x + a * 0.08, y + b * 0.28, a * 0.16, b * 0.06, "#2a1a12", 0.45) + e(x, y + b * 0.55, a * 0.34, b * 0.055, "#53241d", 0.7) + e(x, y + b * 0.68, a * 0.22, b * 0.04, "#1c120c", 0.3) + "</g>"
    out += r(0, 0, w, h, "#a5713a", 'opacity="0.20"')
    if rng.random() < 0.7:
        # The colours have run where it got wet.
        cx, cy = x + rng.uniform(-12, 12), y + rng.uniform(-8, 24)
        out += f'<g filter="url(#{name}a)">' + e(cx, cy, rng.uniform(9, 19), rng.uniform(9, 17), "#c9bfa6", rng.uniform(0.35, 0.8)) + "</g>" + f'<ellipse cx="{cx + 2:.1f}" cy="{cy + 3:.1f}" rx="22" ry="19" fill="none" stroke="#6b5330" stroke-width="1" opacity="0.45"/>'
    out += "</svg>" + f'<path d="M{rng.uniform(10, 40):.0f},0 l{rng.uniform(10, 40):.0f},{h}" stroke="#d8d2c2" stroke-width="0.7" opacity="0.5"/>'
    return out


def wristband(n, w=150, h=14):
    """What donors wear around the wrist until they are done."""
    rng = random.Random(n)
    return r(0, 0, w, h, "#c4c2b8") + t(6, 10.6, 10, f"DONOR 4112-0{n}", "#26282a", BOLD) + "".join(r(84 + i * 2.1, 2.4, 0.7 + rng.random(), 9.2, "#26282a") for i in range(27))


def broken(w=212, h=150):
    tape = "".join(f'<g transform="rotate({a} {x} {y})">' + r(x - 16, y - 5, 32, 10, "#b9a46a", 'opacity="0.75"') + "</g>" for x, y, a in ((14, 10, -40), (198, 12, 38), (12, 140, 42), (200, 138, -36)))
    return paper(w, h, "#d9d4c4") + t(w / 2, 66, 40, "BROKEN", "#1f1f1f", HAND, "middle") + t(w / 2, 104, 22, "yes, still.", "#1f1f1f", HAND, "middle") + t(w / 2, 130, 11, "use the other one", "#444", ROCK, "middle") + tape


def rota(w=212, h=150):
    rng = random.Random(8)
    out = paper(w, h) + t(10, 18, 13, "NIGHT DUTY, WEEK 47", "#1b1b1b", BOLD)
    for i, name in enumerate(["Okafor", "Lindqvist", "Reyes", "Haddad", "Brandt", "Sato"]):
        out += t(10, 40 + i * 17, 11, name, "#222")
        for d in range(7):
            on = rng.random() < 0.45
            out += r(62 + d * 20, 30 + i * 17, 18, 13, "#5b6b7a" if on else "#c9c5b9")
    return out + "".join(t(66 + d * 20, 27, 8, day, "#444") for d, day in enumerate(["MO", "TU", "WE", "TH", "FR", "SA", "SU"])) + f'<path d="M8,85 h48" stroke="#a3242c" stroke-width="2"/>' + t(120, 142, 9, "ask Reyes, not me", "#a3242c", ROCK)


def flyer(w=100, h=212):
    return (r(0, 0, w, h, "#7a1f1a") + t(w / 2, 34, 30, "NOODLES", "#e8c56a", ANTON, "middle") + t(w / 2, 52, 9, "OPEN UNTIL THE POWER GOES", "#e8d9b8", BAR, "middle")
            + "".join(t(8, 78 + i * 14, 11, a, "#eadfca") + t(w - 8, 78 + i * 14, 11, b, "#eadfca", BAR, "end") for i, (a, b) in enumerate([("broth", "6"), ("with egg", "9"), ("with real egg", "41"), ("eel, sort of", "14"), ("dumplings", "8"), ("rice", "4"), ("extra hot", "1")]))
            + r(0, 184, w, 28, "#e8c56a") + t(w / 2, 203, 14, "WE DELIVER", "#7a1f1a", BOLD, "middle"))


def brochure(w=100, h=212):
    return (r(0, 0, w, h, "#17343a") + photo("photo_1.jpg", 0, 0, w, 118, 'opacity="0.8"') + t(8, 142, 19, "Your past.", "#d9e8e4", BOLD) + t(8, 160, 19, "Our care.", "#d9e8e4", BOLD)
            + prose(random.Random(2), 8, 174, w - 16, 3, 5, "#a9c4c0") + t(8, 204, 8, "VOSS NEURAL SYSTEMS", "#d9e8e4", BOLD))


def newspaper(w=212, h=150):
    rng = random.Random(12)
    return (paper(w, h, "#c9c3b2") + t(w / 2, 22, 22, "THE DISTRICT", "#1c1c1c", TYPE, "middle") + r(8, 27, w - 16, 0.8, "#333") + t(8, 44, 14, "VOSS DENIES LOSS OF 4 000 MEMORIES", "#1c1c1c", BOLD)
            + photo("photo_3.jpg", 8, 50, 92, 62, 'opacity="0.7" style="filter:grayscale(1)"') + prose(rng, 106, 55, 46, 15, 4.2) + prose(rng, 158, 55, 46, 15, 4.2) + prose(rng, 8, 120, 92, 5, 4.2))


def envelope(w=212, h=106):
    return paper(w, h, "#b59f7a") + f'<path d="M0,0 L{w / 2},{h * 0.58} L{w},0" fill="none" stroke="#8d7850" stroke-width="1.4"/>' + stamp(160, 80, "RETURNED", "#9c2430", 8)


PAPER = {
    "memo_a": (150, 212, memo(1, "INTERNAL MEMO", mark=stamp(110, 186, "COPY"))),
    "memo_b": (150, 212, memo(2, "FINAL REMINDER", mark=r(10, 78, 118, 7, "#e6d64a", 'opacity="0.5"') + r(10, 96, 90, 7, "#e6d64a", 'opacity="0.5"'))),
    "contract": (150, 212, memo(3, "CONSENT TO REMOVAL", mark=signature(88, 192) + r(84, 195, 56, 0.6, "#444") + stamp(48, 188, "SIGNED", "#24407a", 6))),
    "invoice": (150, 212, paper(150, 212) + letterhead(150, "INVOICE 4112-B") + table(random.Random(7), 10, 48, 130, 15, 4) + t(140, 170, 11, "19 440.00", "#1b1b1b", BOLD, "end") + stamp(60, 186, "OVERDUE")),
    "list": (150, 212, paper(150, 212, "#cfd3c8") + t(10, 18, 12, "ARCHIVE REQUESTS", "#1b1b1b", BOLD) + table(random.Random(9), 10, 28, 130, 24, 5) + "".join(f'<path d="M12,{34 + i * 14} l3,3 l6,-7" fill="none" stroke="#1d2f66" stroke-width="1.4"/>' for i in range(8))),
    "calendar": (150, 212, calendar()),
    "cover_a": (150, 200, cover(1, "RECALL", "photo_2.jpg", "#7c2030")),
    "cover_b": (150, 200, cover(2, "TOWER", "photo_4.jpg", "#24404a")),
    "flyer": (100, 212, flyer()),
    "brochure": (100, 212, brochure()),
    "plan": (300, 212, floorplan()),
    "asbuilt": (300, 212, floorplan(escape=False)),
    "crayon": (212, 150, crayon()),
    "rota": (212, 150, rota()),
    "broken": (212, 150, broken()),
    "newspaper": (212, 150, newspaper()),
    "envelope": (212, 106, envelope()),
    **{f"face{i}": (96, 124, portrait(61 + i)) for i in range(5)},
    **{f"band{i}": (150, 14, wristband(381 + i * 47)) for i in range(2)},
    "plea_a": (150, 104, paper(150, 104, "#cdc6b2") + "".join(t(9, 24 + i * 17, 12.5, line, "#22305c", ROCK) for i, line in enumerate(("He does not know", "my name any more.", "Please give it back.", "I still have the money.")))),
    "plea_b": (150, 90, paper(150, 90, "#d3cdbd") + t(75, 36, 23, "WE REMEMBER", "#1c1c1c", HAND, "middle") + t(75, 64, 23, "YOU, IDA", "#7a1f1c", HAND, "middle") + r(18, 74, 114, 1, "#444")),
    "photo_a": (128, 96, snapshot("photo_1.jpg")),
    "photo_b": (128, 96, snapshot("photo_2.jpg")),
    "photo_c": (128, 96, snapshot("photo_3.jpg")),
    "note_a": (72, 72, note(["call", "mum", "back!!"], "#d8c34a", 1)),
    "note_b": (72, 72, note(["pw is", "NOT", "autumn7"], "#d58ea4", 2)),
    "note_c": (72, 72, note(["4112-B", "who is", "this?"], "#d8c34a", 3)),
    "note_d": (72, 72, note(["ask", "records", "Fri"], "#9fc7a0", 4)),
    "note_e": (72, 72, note(["milk", "cat", "rent"], "#8fb7c9", 5)),
    "note_f": (72, 72, note(["dont", "touch", "Anna"], "#d8c34a", 6, "#a3242c")),
}


# --- Desk things --------------------------------------------------------------

def keyboard(w=512, h=170, height=False):
    """All keys with their letters, or how high everything is."""
    face, key, edge = ("#7d7d7d", "#f0f0f0", "#b5b5b5") if height else ("#17181a", "#2b2d30", "#202224")
    out = r(0, 0, w, h, "#808080" if height else "#1b1c1e")
    u, y0 = 21.6, 12
    rows = [(0, ["Esc", None, *[f"F{i}" for i in range(1, 13)]]), (30, list("`1234567890-=") + [("Back", 2)]), (52, [("Tab", 1.5), *"QWERTYUIOP[]", ("\\", 1.5)]),
            (74, [("Caps", 1.75), *"ASDFGHJKL;'", ("Enter", 2.25)]), (96, [("Shift", 2.25), *"ZXCVBNM,./", ("Shift", 2.75)]),
            (118, [("Ctrl", 1.25), ("", 1.25), ("Alt", 1.25), (" ", 6.25), ("Alt", 1.25), ("", 1.25), ("Fn", 1.25), ("Ctrl", 1.25)])]
    rng = random.Random(3)

    def cap(x, y, wide, tall, words):
        o = r(x + 0.8, y + 0.8, wide - 1.6, tall - 1.6, edge, 'rx="2.4"') + r(x + 2.6, y + 1.8, wide - 5.2, tall - 5, key, 'rx="2"')
        if height or not words.strip():
            return o
        # The letters that are typed most are rubbed off.
        fade = 0.25 if words in "EATNSOI" else rng.uniform(0.65, 0.95)
        return o + t(x + 5.2, y + 11.5, 9 if len(words) < 2 else 6.4, words, "#c9ccd0", BAR, extra=f'opacity="{fade:.2f}"')

    for y, keys in rows:
        x = 12
        for k in keys:
            words, wide = k if isinstance(k, tuple) else (k, 1)
            if words is not None:
                step = u * wide * (0.965 if y == 0 else 1)
                out += cap(x, y0 + y, step, 21.6, words)
            x += u * wide * (0.965 if y == 0 else 1) if words is not None else u * 0.55
    for i, words in enumerate(["Ins", "Home", "PgUp", "Del", "End", "PgDn"]):
        out += cap(344 + i % 3 * u, y0 + 30 + i // 3 * 22, u, 21.6, words)
    for x, y in ((1, 96), (0, 118), (1, 118), (2, 118)):
        out += cap(344 + x * u, y0 + y, u, 21.6, "")
    for i, words in enumerate("789+456+123=0.  "):
        if words != " ":
            out += cap(418 + i % 4 * u, y0 + 30 + i // 4 * 22, u, 21.6, words)
    if not height:
        out += "".join(f'<circle cx="{430 + i * 14}" cy="20" r="1.6" fill="{c}"/>' for i, c in enumerate(["#4bd08a", "#20302a", "#20302a"]))
    return out


def phone(w=190, h=230, height=False):
    """Face of a desk telephone without its receiver: display, keys, a list of short numbers."""
    base, key = ("#808080", "#f2f2f2") if height else ("#24262a", "#4a4e54")
    out = r(0, 0, w, h, base)
    if not height:
        out += r(74, 12, 104, 42, "#50604e", 'rx="2"') + t(80, 28, 12, "NIGHT 21:47", "#141c12", BOLD) + t(80, 46, 11, "3 MISSED", "#141c12", BAR)
        out += "".join(r(78, 66 + i * 12, 62, 8, "#c9c5b6") + t(80, 73 + i * 12, 7, s, "#222") for i, s in enumerate(["front desk", "records", "Voss (NO)", "archive", "taxi"]))
    for i in range(5):
        out += r(148, 65 + i * 12, 24, 9.5, key, 'rx="2"') + ("" if height else f'<circle cx="177" cy="{70 + i * 12}" r="1.8" fill="{"#c23a2a" if i == 1 else "#3a2020"}"/>')
    for i, words in enumerate("123456789*0#"):
        x, y = 84 + i % 3 * 31, 134 + i // 3 * 22
        out += r(x, y, 25, 17, key, 'rx="3"') + ("" if height else t(x + 12.5, y + 13, 13, words, "#e0e0e0", BOLD, "middle"))
    return out + "".join(f'<circle cx="{16 + i % 5 * 10}" cy="{190 + i // 5 * 9}" r="2.2" fill="{"#404040" if height else "#0b0c0d"}"/>' for i in range(20))


def blotter(w=400, h=270):
    """The big pad below everything: weeks of numbers, doodles, rings from cups, a burn."""
    rng = random.Random(21)
    ring = lambda x, y, k, o: f'<circle cx="{x}" cy="{y}" r="{k}" fill="none" stroke="#5b3a1c" stroke-width="2.6" opacity="{o}" stroke-dasharray="{k * 4.4:.0f} {k * 0.7:.0f}"/>'
    out = r(0, 0, w, h, "#b9b5a6") + r(0, 0, w, 20, "#3a4a50") + t(8, 15, 13, "VOSS NEURAL SYSTEMS", "#c9d6d4", BOLD)
    out += "".join(r(0, 48 + i * 32, w, 0.7, "#8d8a7e") for i in range(7)) + "".join(r(57 * i, 20, 0.7, h, "#8d8a7e") for i in range(1, 7))
    out += "".join(t(4 + 57 * (i % 7), 31 + 32 * (i // 7) + 3, 9, str(i + 1), "#55534b") for i in range(30))
    for words, x, y, s in (("4112-B ?", 20, 90, 15), ("555-0147", 236, 70, 13), ("Anna  Fri", 130, 160, 14), ("HOME", 300, 210, 20), ("no.", 60, 226, 26)):
        out += t(x, y, s, words, "#26356a", ROCK, extra=f'transform="rotate({rng.uniform(-7, 7):.0f} {x} {y})" opacity="0.85"')
    spiral = " ".join(f"{190 + a * 1.1 * math.cos(a * 0.7):.1f},{225 + a * 1.1 * math.sin(a * 0.7):.1f}" for a in range(26))
    out += f'<polyline points="{spiral}" fill="none" stroke="#26356a" stroke-width="1.2"/>'
    out += "".join(f'<path d="M{330 + i * 7},{120 + i % 3 * 5} l22,-34" stroke="#26356a" stroke-width="1"/>' for i in range(8))
    return out + ring(344, 54, 23, 0.55) + ring(356, 62, 23, 0.3) + ring(92, 236, 22, 0.4) + f'<ellipse cx="250" cy="120" rx="17" ry="11" fill="#6b4a26" opacity="0.3"/>'


def pad(w=190, h=160):
    return r(0, 0, w, h, "#1d2226", 'rx="8"') + t(w / 2, 92, 30, "VOSS", "#39444b", ANTON, "middle") + f'<ellipse cx="80" cy="104" rx="46" ry="34" fill="#2c3338" opacity="0.6"/>'


def calculator(w=90, h=150, height=False):
    key = ["#f0f0f0"] * 3 if height else ["#4b4f55", "#7a7d80", "#7b3a22"]
    out = r(0, 0, w, h, "#808080" if height else "#1e2023")
    if not height:
        out += r(8, 8, w - 16, 26, "#6f7d6a") + t(w - 12, 28, 19, "19440", "#141a12", BOLD, "end")
    for i in range(20):
        out += r(8 + i % 4 * 19, 44 + i // 4 * 20, 15, 14, key[2 if i % 4 == 3 else i < 4], 'rx="2"')
        if not height:
            out += t(15.5 + i % 4 * 19, 55 + i // 4 * 20, 9, "CMR/789x456-123+0.=="[i], "#e4e4e0", BOLD, "middle")
    return out


# Flat patches for everything that has a colour but no writing: colour, roughness, metal.
PATCHES = {"black": ("#141517", 0.5, 0), "dark": ("#2a2d31", 0.62, 0), "grey": ("#6a6d6e", 0.6, 0), "beige": ("#8f8877", 0.65, 0), "white": ("#b9b6ad", 0.3, 0),
           "red": ("#6e1f1c", 0.35, 0), "blue": ("#23405c", 0.4, 0), "edge": ("#c4beae", 0.9, 0), "steel": ("#7d8285", 0.32, 1), "coffee": ("#1c100a", 0.12, 0),
           "cork": ("#7b5a3a", 0.95, 0), "wax": ("#a89a7c", 0.42, 0), "tallow": ("#8c7f68", 0.5, 0), "wine": ("#3d0f12", 0.2, 0), "petal": ("#4c1a17", 0.9, 0), "straw": ("#6d5b33", 0.95, 0),
           "kraft": ("#5f4830", 0.95, 0), "leaf": ("#2a2c1b", 0.9, 0), "bark": ("#362c24", 0.95, 0), "soil": ("#15110d", 1.0, 0), "flame": ("#ffdca4", 0.5, 0), "ember": ("#b8642a", 0.5, 0), "bronze": ("#6e5a40", 0.4, 1), "green": ("#2f5b40", 0.4, 0), "glass": ("#0a0c0e", 0.12, 0)}


def cart_tray(w=226, h=470):
    """A shelf of a steel trolley: brushed once, scraped by boxes, wiped with a dirty cloth."""
    rng, out = random.Random(23), r(0, 0, w, h, "#565a5c")
    for _ in range(420):
        x, y = rng.uniform(0, w), rng.uniform(-60, h)
        out += f'<path d="M{x:.1f} {y:.0f}v{rng.uniform(40, 260):.0f}" stroke="{rng.choice(("#6d7274", "#434749", "#64696b"))}" stroke-width="{rng.uniform(0.4, 1.2):.1f}" stroke-opacity="{rng.uniform(0.15, 0.5):.2f}"/>'
    for _ in range(54):
        x, y, a, long = rng.uniform(0, w), rng.uniform(0, h), rng.gauss(1.5, 0.5), rng.uniform(20, 130)
        out += f'<path d="M{x:.0f} {y:.0f}q{long * 0.5 * math.cos(a) + 5:.0f} {long * 0.5 * math.sin(a):.0f} {long * math.cos(a):.0f} {long * math.sin(a):.0f}" fill="none" stroke="#8f9597" stroke-width="{rng.uniform(0.4, 1.3):.1f}" stroke-opacity="{rng.uniform(0.25, 0.7):.2f}"/>'
    # Cups, and what ran along the rim and dried there.
    for x, y, gap in ((70, 120, 60), (84, 136, 84), (150, 330, 40)):
        out += f'<circle cx="{x}" cy="{y}" r="19" fill="none" stroke="#24190f" stroke-width="2.6" stroke-opacity="0.6" stroke-dasharray="{gap} 9 22 14"/>'
    out += f'<path d="M{w} 40q-26 70-10 140t-6 130q-12 60 6 {h - 350}h12z" fill="#241b12" opacity="0.5"/>'
    return out + r(0, 0, w, h, "none", 'stroke="#141516" stroke-width="10" stroke-opacity="0.55"')


def blot(rng, x, y, size, ink, strong):
    """A stain with an uneven rim that dried from the outside."""
    ring = " ".join(f"{x + math.cos(a) * size * q:.1f},{y + math.sin(a) * size * q:.1f}" for a in np.linspace(0, 2 * math.pi, 18, endpoint=False) for q in [rng.uniform(0.72, 1.12)])
    return f'<polygon points="{ring}" fill="{ink}" opacity="{strong}" stroke="{ink}" stroke-width="3" stroke-linejoin="round"/>'


def bed_sheet(w=300, h=300):
    """Cotton from the laboratories, boiled so often that no stain is new any more."""
    rng, out = random.Random(8), r(0, 0, w, h, "#7f7c72")
    out += "".join(r(i, 0, 1, h, "#6b685f", 'opacity="0.35"') + r(0, i, w, 1, "#938f84", 'opacity="0.25"') for i in range(0, w, 3))
    out += r(0, h - 25, w, 6, "#3a4f58") + r(0, h - 15, w, 2, "#3a4f58") + t(w / 2, h - 36, 15, "VOSS NEURAL   LEVEL 2", "#3a4f58", BAR, "middle")
    for x, y, size, ink, strong in ((80, 96, 40, "#5f5236", 0.35), (214, 60, 28, "#5f5236", 0.3), (166, 168, 24, "#3c1710", 0.6), (190, 192, 9, "#3c1710", 0.7), (140, 200, 6, "#3c1710", 0.7), (152, 214, 4, "#3c1710", 0.7), (60, 230, 18, "#4b4432", 0.4)):
        out += blot(rng, x, y, size, ink, strong)
    return out


def laundry_bag(w=210, h=240):
    """The front of the bag that the clothes of the guards go down in."""
    rng, out = random.Random(5), r(0, 0, w, h, "#57554a")
    out += "".join(r(i, 0, 1.4, h, "#46443b", 'opacity="0.5"') + r(0, i, w, 1.4, "#66645a", 'opacity="0.4"') for i in range(0, h, 4))
    out += t(w / 2, 96, 52, "LINEN", "#1b1c1a", BOLD, "middle", 'opacity="0.8"') + t(w / 2, 126, 20, "LEVEL 0 TO 2", "#1b1c1a", BOLD, "middle", 'opacity="0.75"') + t(w / 2, 150, 17, "BOIL IT TWICE", "#1b1c1a", BAR, "middle", 'opacity="0.7"')
    for _ in range(9):
        out += blot(rng, rng.uniform(0, w), h - rng.uniform(0, 70), rng.uniform(12, 34), "#26221a", round(rng.uniform(0.2, 0.45), 2))
    return out


def vinyl(w=200, h=240):
    """The cover of a stretcher: cracked where people lie, and mended with tape."""
    rng, out = random.Random(12), r(0, 0, w, h, "#171d1c")
    for _ in range(150):
        x, y = rng.gauss(w / 2, 46), rng.uniform(0, h)
        out += f'<path d="M{x:.0f} {y:.0f}l{rng.uniform(-9, 9):.0f} {rng.uniform(-4, 4):.0f}l{rng.uniform(-9, 9):.0f} {rng.uniform(-5, 5):.0f}" fill="none" stroke="#39423f" stroke-width="{rng.uniform(0.4, 1.1):.1f}" stroke-opacity="{rng.uniform(0.3, 0.9):.2f}"/>'
    out += '<path d="M118 168l26 11-9 17-30-9z" fill="#5d5642"/>'
    for x, y, a in ((96, 170, 14), (104, 186, 9)):
        out += r(0, 0, 66, 15, "#4d5152", f'transform="translate({x} {y}) rotate({a})"') + r(0, 0, 66, 2, "#7a7f80", f'transform="translate({x} {y}) rotate({a})" opacity="0.4"')
    return out


# Drawings on the same sheet with a surface of their own: (roughness, metal).
SURFACE = {"cart_tray": (0.38, 1), "bed_sheet": (0.95, 0), "laundry_bag": (0.95, 0), "vinyl": (0.40, 0)}
DESK = {
    "cart_tray": (226, 470, cart_tray()), "bed_sheet": (300, 300, bed_sheet()), "laundry_bag": (210, 240, laundry_bag()), "vinyl": (200, 240, vinyl()),
    "keyboard": (512, 170, keyboard(), keyboard(height=True)),
    "blotter": (400, 270, blotter()),
    "phone": (190, 230, phone(), phone(height=True)),
    "pad": (190, 160, pad()),
    "calculator": (90, 150, calculator(), calculator(height=True)),
    "mug": (200, 90, r(0, 0, 200, 90, "#a9a69c") + t(100, 40, 22, "WORLD'S MOST", "#22303a", BOLD, "middle") + t(100, 70, 26, "AVERAGE AUDITOR", "#7a2230", BOLD, "middle")),
    "stack": (200, 60, r(0, 0, 200, 60, "#b8b2a2") + "".join(r(0, i * 2.1, 200, 0.8, ["#8f897a", "#d2ccbb", "#6e6a5f"][i % 3], f'opacity="{0.3 + i * 7 % 5 * 0.12:.2f}"') for i in range(29))),
    **{f"_{k}": (56, 56, r(0, 0, 56, 56, v[0])) for k, v in PATCHES.items()},
}


# --- Screens ------------------------------------------------------------------

W, H = 480, 300
INK, DIM, ACCENT, WARN = "#b9d6d8", "#4f7378", "#4fd0c4", "#d8693a"


def window(title, body, side=""):
    return (r(0, 0, W, H, "#0a1418") + r(0, 0, W, 22, "#12262c") + t(10, 16, 14, title, INK, BOLD) + t(W - 10, 16, 12, "21:47", DIM, BAR, "end") + side + body)


def ledger():
    rng = random.Random(41)
    side = r(0, 22, 92, H, "#0e1d22") + "".join(t(10, 46 + i * 20, 13, s, ACCENT if i == 2 else DIM, BOLD) for i, s in enumerate(["OVERVIEW", "CLIENTS", "RETENTION", "DONORS", "INVOICES", "CLOSED"]))
    body = t(104, 46, 19, "ACCOUNTS THAT FORGOT TO PAY", INK, BOLD) + r(104, 54, 366, 1, "#21424a")
    for i in range(13):
        y, late = 70 + i * 17, rng.random() < 0.4
        body += r(104, y - 12, 366, 15, "#0f2329" if i % 2 else "#0b1a1f") + t(110, y, 12, f"{rng.randint(1000, 9999)}-{rng.choice('ABCD')}", INK) + t(170, y, 12, rng.choice(["Aldous M.", "Ferreira T.", "Okonkwo S.", "Lund K.", "Petrova I.", "N. N.", "Vance R."]), INK)
        body += t(262, y, 12, rng.choice(["first kiss", "childhood, 4 h", "wedding", "voice of father", "summer 2171", "all of it"]), DIM) + t(412, y, 12, f"{rng.randint(1, 48)} {rng.randint(100, 999)}", INK, BAR, "end")
        body += r(424, y - 9, 40, 11, WARN if late else "#1f5a52", 'rx="2"') + t(444, y, 10, "ERASE" if late else "KEEP", "#0a1418" if late else INK, BOLD, "middle")
    return window("BILLING", body, side)


def viewer():
    wave = "".join(r(16 + i * 3.4, 262 - (h_ := 4 + 20 * abs(math.sin(i * 0.31) * math.sin(i * 0.087 + 1))), 2, h_ * 1.6, ACCENT if i < 48 else "#2b5a5c") for i in range(132))
    return window("PLAYBACK  /  DONOR 7730  /  KITCHEN, EVENING", photo("photo_2.jpg", 16, 34, 300, 190, 'opacity="0.9"') + r(16, 34, 300, 190, "#1f6f78", 'opacity="0.18"')
                  + "".join(r(16, 34 + i * 4, 300, 1, "#04080a", 'opacity="0.35"') for i in range(48)) + r(120, 70, 74, 86, "none", f'stroke="{ACCENT}" stroke-width="1.2"') + t(122, 166, 11, "MOTHER 0.97", ACCENT, BOLD)
                  + "".join(photo(f"photo_{i + 1}.jpg", 330, 34 + i * 48, 66, 42, 'opacity="0.6"') + t(404, 48 + i * 48, 12, ["door", "steam", "song", "rain"][i], INK) + t(404, 62 + i * 48, 10, f"{0.4 + i * 0.13:.2f}", DIM) for i in range(4))
                  + wave + r(16 + 163, 228, 1.5, 56, WARN) + t(330, 246, 24, "00:41", INK, BOLD) + t(384, 246, 14, "/ 03:12", DIM))


def mail():
    rng = random.Random(77)
    body = r(0, 22, 190, H, "#0e1d22")
    for i, (who, what) in enumerate([("Records", "4112-B: file is missing"), ("Voss, A.", "Nobody leaves early"), ("Canteen", "Eel is back"), ("Security", "Who left the west door"), ("Reyes", "please swap Thursday"), ("Building", "Lift 2, again"), ("Records", "Re: Re: Re: 4112-B"), ("Union", "This message was removed")]):
        body += r(4, 28 + i * 33, 182, 30, "#17323a" if i == 0 else "#0b181c") + t(10, 41 + i * 33, 13, who, INK, BOLD) + t(10, 54 + i * 33, 11, what, DIM)
    return window("MESSAGES  (212)", body + t(204, 52, 20, "4112-B: file is missing", INK, BOLD) + t(204, 70, 12, "from Records, west wing", DIM) + prose(rng, 204, 92, 262, 13, 11, "#8fb0b3", 1.25) + r(204, 272, 60, 16, "#1f5a52", 'rx="2"') + t(234, 284, 12, "REPLY", INK, BOLD, "middle"))


def locked():
    return r(0, 0, W, H, "#0a1216") + t(W / 2, 128, 58, "VOSS", "#2c5358", ANTON, "middle") + t(W / 2, 158, 18, "SESSION LOCKED", "#5f8f92", BOLD, "middle") + t(W / 2, 180, 12, "Think of something that belongs to you, then press any key", "#3c6266", BAR, "middle") + r(150, 196, 180, 18, "none", 'stroke="#2c5358"')


def xray():
    """A bag as the machine at the gates sees it: soft things orange, hard things blue."""
    m = 'style="mix-blend-mode:multiply"'
    bag = f'<path d="M70,110 Q80,70 150,66 H330 Q404,70 412,112 V232 Q406,262 330,266 H150 Q76,262 70,232 Z" fill="#e8b36a" opacity="0.75" {m}/><path d="M190,66 Q196,30 240,30 Q286,30 292,66" fill="none" stroke="#7f9a4c" stroke-width="9" {m}/>'
    things = (r(104, 104, 150, 104, "#d98a3a", f'rx="6" opacity="0.6" {m}') + r(112, 112, 134, 60, "#4b8f5a", f'opacity="0.6" {m}') + "".join(r(116 + i * 13, 180, 9, 20, "#2f6f86", f'opacity="0.7" {m}') for i in range(10))
              + f'<path d="M280,120 l64,-14 l8,20 l-40,10 l8,50 l-24,4 l-12,-50 z" fill="#1d3f86" opacity="0.9" {m}/><circle cx="306" cy="222" r="20" fill="none" stroke="#24549a" stroke-width="7" {m}/><circle cx="306" cy="222" r="6" fill="#24549a" {m}/>'
              + f'<path d="M352,150 h36 M352,162 h36 M352,174 h36" stroke="#3f7f56" stroke-width="7" {m}/><path d="M120,232 h120" stroke="#2f6f86" stroke-width="6" {m}/>' + r(262, 100, 98, 98, "none", 'stroke="#d02020" stroke-width="3"'))
    return r(0, 0, W, H, "#dfe6e4") + bag + things + r(0, 0, W, 20, "#1b2a30") + t(8, 15, 13, "ITEM 0381", "#dfe6e4", BOLD) + t(W - 8, 15, 13, "HOLD FOR SEARCH", "#ff6a4a", BOLD, "end")


SCREEN = {"ledger": (W, H, ledger()), "viewer": (W, H, viewer()), "mail": (W, H, mail()), "locked": (W, H, locked()), "xray": (W, H, xray()),
          "_dark": (64, 64, r(0, 0, 64, 64, "#050606")), "_case": (64, 64, r(0, 0, 64, 64, "#101214")), "_back": (64, 64, r(0, 0, 64, 64, "#1b1d20"))}


# --- Signs --------------------------------------------------------------------

def directory(w=340, h=760):
    out = r(0, 0, w, h, "#15181a") + t(26, 82, 66, "VOSS", "#c9c6bd", ANTON) + t(174, 56, 21, "NEURAL", "#8d8b84", BOLD) + t(174, 80, 21, "SYSTEMS", "#8d8b84", BOLD) + r(26, 104, w - 52, 1.6, "#6e5a40")
    for i, (n, name, more) in enumerate([("5", "PENTHOUSE", "By invitation"), ("4", "GARDENS", "Boardroom, Theatre bar"), ("3", "ARCHIVE", "Your backups. Do not touch."), ("2", "NEURAL L BS", "Consent, Recovery"), ("1", "OFFICES", "Billing, Records, Print"), ("0", "LOBBY", "Donors, Clients, Cafe"), ("-1", "UNDER", "No admittance")]):
        y = 150 + i * 82
        here = n == "0"
        out += (r(18, y - 34, w - 36, 68, "#26302f") if here else "") + t(62, y + 14, 50, n, "#c9a86a" if here else "#8d8b84", BOLD, "middle") + t(98, y - 2, 30, name, "#d0cdc4", BOLD) + t(98, y + 20, 17, more, "#7d7b75")
    return out + t(26, h - 26, 15, "LIFTS  \u2192   NORTH CORRIDOR, EAST END", "#7d7b75")


def menu(w=640, h=240):
    cols = [("HOT", [("coffee", "4"), ("coffee, real", "38"), ("tea", "3"), ("broth", "6"), ("milk, warm", "5")]), ("COLD", [("water", "2"), ("water, sealed", "7"), ("slake", "4"), ("ice", "1")]), ("TO EAT", [("bun", "5"), ("bun, today's", "9"), ("cake", "11"), ("apple", "60"), ("soup", "8")])]
    out = ""
    for i, (head, rows) in enumerate(cols):
        x = i * w / 3
        out += r(x + 3, 3, w / 3 - 6, h - 6, "#2b1d10") + t(x + 16, 38, 34, head, "#ffd9a0", BEBAS)
        for k, (what, price) in enumerate(rows):
            sold = what in ("apple", "coffee, real")
            out += t(x + 16, 72 + k * 30, 25, what, "#f2dfc0", BOLD, extra='opacity="0.95"') + t(x + w / 3 - 18, 72 + k * 30, 25, price, "#ffc87a", BOLD, "end")
            if sold:
                out += f'<g transform="rotate(-3 {x + 90} {66 + k * 30})">' + r(x + 98, 52 + k * 30, 92, 22, "#d9d0ba") + t(x + 144, 69 + k * 30, 17, "SOLD OUT", "#222", HAND, "middle") + "</g>"
    return r(0, 0, w, h, "#0c0a08") + out + t(w / 3 * 2 - 18, h - 14, 14, "Staff pay with a smile.", "#a58a62", BAR, "end")


def exit_sign(w=240, h=120):
    man = '<path d="M128,34 a9,9 0 1 1 0.1,0 M116,42 l-22,10 l-10,20 l8,4 l9,-16 l10,-3 l-9,26 l-26,14 l5,8 l32,-16 l8,-14 l14,14 l-2,26 l10,0 l3,-32 l-15,-18 l6,-18 l8,12 l18,2 l1,-9 l-14,-3 l-14,-16 z" fill="#d6ffe2"/>'
    return r(0, 0, w, h, "#0c7a3c") + '<g transform="translate(6,2)">' + man + "</g>" + '<path d="M158,20 h46 v80 h-46" fill="none" stroke="#d6ffe2" stroke-width="7"/>' + '<path d="M18,60 l20,-16 v10 h22 v12 h-22 v10 z" fill="#d6ffe2"/>'


def plate(words, more="", w=300, h=90, tone="#1c1f21", ink="#c9c6bd", arrow=0):
    x = 66 if arrow else 18
    out = r(0, 0, w, h, tone) + t(x, 50 if more else 62, 44, words, ink, BOLD) + (t(x, 76, 19, more, ink, BAR, extra='opacity="0.75"') if more else "")
    if arrow:
        a = f"M{14 if arrow < 0 else 52},{h / 2} l{22 if arrow < 0 else -22},-18 v11 h{16 if arrow < 0 else -16} v14 h{-16 if arrow < 0 else 16} v11 z"
        out += f'<path d="{a}" fill="{ink}"/>'
    return out


# Which of the six dots are raised, for a to z.
DOTS = ("1 12 14 145 15 124 1245 125 24 245 13 123 134 1345 135 1234 12345 1235 234 2345 136 1236 2456 1346 13456 1356").split()


def doorplate(number, name, small, note="", w=104, h=150):
    """Enamel beside a door, at the height of the eyes: number, name, what one should
    know, and the name in dots for fingers. Some doors have changed their purpose, and nobody had a new plate made."""
    out = r(0, 0, w, h, "#241f1a") + t(11, 44, 46, number, "#cfc6b2", BOLD) + r(11, 54, w - 22, 1.4, "#7a6547")
    out += t(11, 79, min(23, (w - 22) / 0.47 / len(name)), name, "#cfc6b2", BOLD) + t(11, 102, min(17, (w - 22) / 0.40 / len(small)), small, "#a49a86")
    for i, c in enumerate(name.replace(" ", "")[:10]):
        for dot in DOTS[ord(c.lower()) - 97]:
            d = int(dot) - 1
            x, y = 13 + i * 8.2 + d // 3 * 3.1, 120 + d % 3 * 3.4
            out += f'<circle cx="{x + 0.5:.1f}" cy="{y + 0.6:.1f}" r="1.3" fill="#0c0a08"/><circle cx="{x:.1f}" cy="{y:.1f}" r="1.1" fill="#b9ae98"/>'
    if note:
        out += f'<g transform="rotate(-2.4 52 74)">' + r(7, 60, 90, 26, "#000", 'opacity="0.35"') + r(6, 58.5, 90, 26, "#b9b19a") + t(51, 78, 17, note, "#1d2440", HAND, "middle") + "</g>"
    return out


def icon(kind, x, y, tone):
    """A pictogram, 54 by 54."""
    line = lambda d, k=5: f'<path d="{d}" fill="none" stroke="{tone}" stroke-width="{k}" stroke-linejoin="round" stroke-linecap="round"/>'
    solid = lambda d: f'<path d="{d}" fill="{tone}"/>'
    art = {
        "lift": lambda: line("M6,4 H48 V50 H6 Z", 3.4) + solid("M18,24 L27,11 L36,24 Z M18,31 L27,44 L36,31 Z"),
        "stair": lambda: line("M4,48 H15 V38 H26 V28 H37 V18 H50") + solid("M8,24 L24,8 L24,14 L30,8 L22,2 L14,2 L18,6 L6,18 Z"),
        "locker": lambda: line("M27,20 C27,14 34,14 33,8 C32,3 23,3 22,9 M27,20 L49,38 H5 Z", 4.4),
        "print": lambda: solid("M12,4 H42 V16 H12 Z M4,19 H50 V40 H43 V31 H11 V40 H4 Z") + line("M14,34 H40 V50 H14 Z", 3.4),
        "files": lambda: "".join(r(6, 4 + i * 16, 42, 13, tone, 'rx="1.5"') + r(20, 9 + i * 16, 14, 3.4, "#0d0f10") for i in range(3)),
        "meet": lambda: "".join(f'<circle cx="{a}" cy="{b}" r="6" fill="{tone}"/>' for a, b in ((13, 10), (41, 10))) + solid("M3,34 C3,20 23,20 23,34 Z M31,34 C31,20 51,20 51,34 Z") + r(3, 38, 48, 5, tone),
        "store": lambda: line("M5,16 L27,4 L49,16 V42 L27,52 L5,42 Z M5,16 L27,27 L49,16 M27,27 V52", 3.6),
        "guard": lambda: solid("M27,2 L47,9 V26 C47,40 36,48 27,52 C18,48 7,40 7,26 V9 Z"),
    }[kind]()
    return f'<g transform="translate({x},{y})">{art}</g>'


def tube(name, w, alive, dead=0.0):
    """Light behind acrylic: strongest in the middle, brown at the ends. `dead` is the share on
    the right behind which the tube has gone out."""
    stops = [(0, 0.5), (0.16, 0.9), (0.55, 1.0), (0.88, 0.84), (1, 0.45)]
    if dead:
        stops = [(0, 0.5), (0.2, 0.95), (1 - dead - 0.12, 0.9), (1 - dead + 0.06, 0.2), (1, 0.1)]
    warm = lambda a: "#" + "".join(f"{int(c * a * alive):02x}" for c in (236, 220, 184))
    return f'<defs><linearGradient id="{name}" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="{w}" y2="0">' + "".join(f'<stop offset="{o:.2f}" stop-color="{warm(a)}"/>' for o, a in stops) + "</linearGradient></defs>", f"url(#{name})"


def flag(name, words, small, kind, alive=1.0, dead=0.0, w=264, h=94):
    """One side of a light box that stands out from the wall like a flag."""
    defs, ink = tube("flag_" + name, w, alive, dead)
    return defs + r(0, 0, w, h, "#0d0f10") + icon(kind, 17, 20, ink) + t(86, 53, min(44, (w - 98) / 0.47 / len(words)), words, ink, BOLD) + t(87, 78, min(19, (w - 100) / 0.40 / len(small)), small, ink, extra='opacity="0.8"')


def crossing(name, left, right, storey, w=672, h=98):
    """The sign where the hall meets the corridor. Each side: big words, small words, and the way."""
    defs, ink = tube("cross_" + name, w, 1.0, 0.22 if name == "north" else 0)
    arrow = {"left": "M4,27 H48 M4,27 L22,9 M4,27 L22,45", "right": "M6,27 H50 M50,27 L32,9 M50,27 L32,45", "up": "M27,50 V6 M27,6 L9,24 M27,6 L45,24"}
    out = defs + r(0, 0, w, h, "#0d0f10") + r(w / 2 - 34, 12, 68, h - 24, "none", f'rx="5" stroke="{ink}" stroke-width="3.6"') + t(w / 2, 72, 66, storey, ink, BOLD, "middle")
    for (way, big, beside, small), side in ((left, -1), (right, 1)):
        x = 22 if side < 0 else w - 76
        out += f'<path d="{arrow[way]}" transform="translate({x},20)" fill="none" stroke="{ink}" stroke-width="7"/>'
        x, anchor = (92, "start") if side < 0 else (w - 92, "end")
        out += t(x, 47, 38, big, ink, BOLD, anchor) + t(x, 78, 20, small, ink, BAR, anchor, 'opacity="0.85"')
        x, anchor = (100 + len(big) * 17.2, "start") if side < 0 else (w - 100 - len(big) * 17.2, "end")
        out += t(x, 46, 21, beside, ink, BAR, anchor, 'opacity="0.8"')
    return out


def queue(number="0114", w=330, h=104):
    """Whose turn it is: digits of seven bars each, dark ones showing faintly. One bar has died."""
    out = r(0, 0, w, h, "#0a0706") + t(14, 21, 15, "NOW SERVING", "#a8452a", BAR) + t(w - 14, 21, 13, "PLEASE STAY SEATED UNTIL THEN", "#a8452a", BAR, "end")
    bars = {"a": "M6,3 H34", "b": "M37,6 V30", "c": "M37,36 V60", "d": "M6,63 H34", "e": "M3,36 V60", "f": "M3,6 V30", "g": "M6,33 H34"}
    lit = {"0": "abcdef", "1": "bc", "4": "bcfg", "7": "abc", "2": "abged", "3": "abgcd", "5": "afgcd", "6": "afgedc", "8": "abcdefg", "9": "abcdfg"}
    for i, n in enumerate(number):
        for bar, d in bars.items():
            on = bar in lit[n] and (i, bar) != (0, "d")
            out += f'<path d="{d}" transform="translate({52 + i * 62},32) skewX(-5)" stroke="{"#ff7440" if on else "#24100a"}" stroke-width="7.4"/>'
    return out


# Storey and door, name, what one should know, and what somebody has written over it.
PLATES = {"0.1": ("STAIR A", "Way out is up"), "0.2": ("PLANT", "Cover your ears"), "0.3": ("LOCKERS", "Shift only"), "0.4": ("STORE", "Goods in", "FULL"), "0.5": ("SECURITY", "Knock, then wait"),
          "1.1": ("STAIR A", "In case of fire"), "1.2": ("PRINT", "Two per desk"), "1.3": ("STATIONERY", "Sign for it", "ASK MIRA"), "1.4": ("POWER", "Keep clear"), "1.5": ("RECORDS", "No copies"), "1.6": ("MEETING", "Book ahead")}
plate_name = lambda number: "door" + number.replace(".", "")

SIGN = {**{plate_name(n): (104, 150, doorplate(n, *more)) for n, more in PLATES.items()}, "queue": (330, 104, queue()),
        "over_security": (440, 98, flag("security", "SECURITY", "Staff of this room only. You have been seen.", "guard", 1.0, 0.0, 440, 98)),
        "directory": (340, 760, directory()), "menu": (640, 240, menu()), "exit": (240, 120, exit_sign()), "clients": (300, 90, plate("CLIENTS", "Please take a seat", arrow=-1)),
        "donors": (300, 90, plate("DONORS", "Please take a number", arrow=1)), "staff": (240, 70, plate("STAFF ONLY", w=240, h=70, tone="#5a1a1c", ink="#e0d8cc")),
        "weapons": (240, 120, plate("ARMOURY", "Two signatures. Always.", w=240, h=120, tone="#8a6a1c", ink="#17130a")), "vault": (300, 90, plate("CLIENT VAULTS", "Keys at reception")),
        "radiation": (120, 120, r(0, 0, 120, 120, "#b8921c") + '<g transform="translate(60,60)" fill="#15120a"><circle r="9"/>' + "".join(f'<path d="M0,0 L-24,-41 A47,47 0 0 1 24,-41 Z" transform="rotate({a})"/>' for a in (60, 180, 300)) + '<circle r="14" fill="#b8921c"/><circle r="9"/></g>'),
        "_black": (48, 48, r(0, 0, 48, 48, "#101214")), "_steel": (48, 48, r(0, 0, 48, 48, "#6f7477")), "_bronze": (48, 48, r(0, 0, 48, 48, "#6a5842"))}


# --- Boards -------------------------------------------------------------------

def whiteboard(w=1000, h=470):
    ink, red, green = "#22305c", "#a32430", "#2a6a44"
    line = lambda d, c, k=3.4, o=0.9: f'<path d="{d}" fill="none" stroke="{c}" stroke-width="{k}" stroke-linecap="round" stroke-linejoin="round" opacity="{o}"/>'
    ghost = "".join(t(x, y, s, words, "#6a7384", HAND, extra=f'opacity="0.13" transform="rotate({a} {x} {y})"') for x, y, s, words, a in ((60, 150, 40, "Q3 RETENTION", -3), (420, 260, 34, "who pays?", 5), (640, 400, 44, "TARGET 9 000", -2), (120, 400, 30, "offsite 14:00", 2)))
    wiped = "".join(line(f"M{x},{y} q60,-26 130,4 q50,20 110,-10", "#8a93a4", 22, 0.07) for x, y in ((80, 330), (430, 130), (650, 240), (300, 400)))
    out = r(0, 0, w, h, "#b7bab8") + ghost + wiped
    out += t(34, 66, 44, "TRANSFER", ink, HAND) + line("M34,78 q120,10 232,-2", red, 5) + t(34, 122, 28, "window: before sunrise", ink, HAND) + t(34, 166, 28, "4 112 backups", ink, HAND) + line("M30,140 q100,-16 206,2 q20,34 -96,36 q-120,0 -110,-38", red, 3.4)
    out += t(34, 214, 24, "buyer: offshore, confirmed", green, HAND) + line("M352,206 l10,10 l20,-26", green, 5)
    # A sketch: the core, what hangs on it, and an arrow that leaves the paper.
    out += line("M560,60 v150 M600,60 v150 M560,60 q20,-14 40,0 q-20,14 -40,0 M560,210 q20,14 40,0 M560,110 q20,12 40,0 M560,160 q20,12 40,0", ink) + t(534, 250, 24, "CORE", ink, HAND)
    for x, y in ((700, 60), (740, 130), (700, 206), (460, 110)):
        out += r(x, y, 46, 30, "none", f'stroke="{ink}" stroke-width="3"') + line(f"M{604 if x > 600 else 556},{130} L{x if x > 600 else x + 46},{y + 15}", ink, 2.4)
    out += t(770, 84, 21, "screens", ink, HAND) + t(800, 154, 21, "every street", ink, HAND) + t(762, 230, 21, "ALL of them??", red, HAND) + line("M806,176 l120,-56 m-26,-2 l28,0 l-8,26", red, 5)
    out += t(520, 330, 32, "Who signed off on that?", red, HAND) + line("M516,344 q190,12 372,-4", red, 4) + line("M520,352 q180,10 350,-2", red, 3)
    out += t(40, 292, 23, "- Reyes: list of names", ink, HAND) + t(40, 326, 23, "- records west: shred A-F", ink, HAND) + t(40, 360, 23, "- cleaners OUT by 23:00", ink, HAND) + t(40, 430, 26, "DO NOT WIPE", red, HAND) + line("M34,438 h176", red, 3)
    return out + "".join(f'<circle cx="{x}" cy="{y}" r="9" fill="{c}"/>' for x, y, c in ((690, 392, "#7a1f1c"), (820, 388, "#23405c"), (930, 60, "#1c1c1c")))


def corkboard(w=620, h=440):
    rng = random.Random(5)
    out = r(0, 0, w, h, "#7a5a3c")
    out += "".join(f'<circle cx="{rng.uniform(0, w):.0f}" cy="{rng.uniform(0, h):.0f}" r="{rng.uniform(0.6, 2):.1f}" fill="{rng.choice(["#4f3621", "#9a7a56", "#5e4229"])}"/>' for _ in range(2600))
    for name, x, y, a in (("rota", 20, 20, -2), ("plan", 250, 14, 1), ("memo_a", 566 - 100, 214, 3), ("flyer", 30, 196, -4), ("newspaper", 150, 246, 2), ("note_f", 380, 246, 7), ("photo_c", 370, 336, -5), ("note_d", 180, 188, -8), ("envelope", 566, 30, 90)):
        pw, ph, svg = PAPER[name][:3]
        out += f'<g transform="translate({x},{y}) rotate({a})">' + r(2.5, 3.5, pw, ph, "#000", 'opacity="0.4"') + f'<svg width="{pw}" height="{ph}" viewBox="0 0 {pw} {ph}">{svg}</svg><circle cx="{pw / 2}" cy="6" r="4" fill="{rng.choice(["#a3242c", "#2c5fa3", "#c79a2a"])}"/></g>'
    return out


def oldtimes(file, words, seed, w=396, h=208):
    """A photograph of better days behind glass, on card that has gone brown."""
    rng = random.Random(seed)
    out = r(0, 0, w, h, "#a59b82") + r(22, 18, w - 44, h - 56, "#1a1613") + photo(file, 24, 20, w - 48, h - 60) + t(w / 2, h - 15, 13, words, "#3a3226", "font-family:serif;font-style:italic", "middle")
    for _ in range(26):
        x, y = rng.uniform(0, w), rng.uniform(0, h)
        out += f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{rng.uniform(1, 9):.1f}" fill="#5c4422" opacity="{rng.uniform(0.05, 0.2):.2f}"/>'
    # Damp has crept in from below.
    return out + f'<path d="M0,{h} V{h - 50} C40,{h - 74} 70,{h - 22} 120,{h - 20} S200,{h - 6} 210,{h} z" fill="#4a3a20" opacity="0.4"/>' + r(0, 0, w, 3, "#000", 'opacity="0.5"')


BOARD = {"old_lobby": (396, 208, oldtimes("old_lobby.jpg", "Opening day. Everybody was here.", 5)), "old_street": (396, 208, oldtimes("old_street.jpg", "Our street, the year we bought it", 9)), "_wood": (64, 64, r(0, 0, 64, 64, "#2c1d12")), "white": (1000, 470, whiteboard()), "cork": (620, 440, corkboard()), "_alu": (64, 64, r(0, 0, 64, 64, "#83888b")), "_tray": (64, 64, r(0, 0, 64, 64, "#5b6063")), "_pen": (32, 64, r(0, 0, 32, 64, "#1c1d1f") + r(0, 0, 32, 20, "#a3242c"))}


def vaults(w=640, h=1000, height=False):
    """Small doors behind which clients keep what they do not trust the archive with."""
    rng, out = random.Random(19), r(0, 0, w, h, "#303030" if height else "#17130f")
    for i in range(50):
        x, y = 6 + i % 5 * 126, 6 + i // 5 * 99
        gone = i in (17, 33)
        if height:
            out += r(x, y, 122, 95, "#202020" if gone else "#c0c0c0", 'rx="3"') + ("" if gone else r(x + 5, y + 5, 112, 85, "#d8d8d8", 'rx="2"') + f'<circle cx="{x + 98}" cy="{y + 47}" r="10" fill="#ffffff"/><circle cx="{x + 98}" cy="{y + 47}" r="3" fill="#404040"/>' + r(x + 14, y + 14, 50, 18, "#f4f4f4"))
            continue
        shade = rng.uniform(0.8, 1.12)
        tone = "#" + "".join(f"{min(255, int(v * shade)):02x}" for v in (112, 90, 62))
        if gone:
            out += r(x, y, 122, 95, "#070606") + (r(x + 10, y + 70, 60, 18, "#3a342a") if i == 17 else "")
            continue
        out += r(x, y, 122, 95, tone, 'rx="3"') + r(x + 14, y + 14, 50, 18, "#c2b69a") + t(x + 39, y + 28, 15, f"{4080 + i}", "#241d12", BOLD, "middle")
        out += f'<circle cx="{x + 98}" cy="{y + 47}" r="10" fill="#9a8460"/><circle cx="{x + 98}" cy="{y + 47}" r="4" fill="#120d08"/>'
        if rng.random() < 0.3:
            out += "".join(f'<path d="M{x + 98 + rng.uniform(-14, 6):.0f},{y + 47 + rng.uniform(-12, 12):.0f} l{rng.uniform(8, 26):.0f},{rng.uniform(-9, 9):.0f}" stroke="#c9b48c" stroke-width="0.8"/>' for _ in range(9))
    return out


def locker(w=190, h=1000, height=False):
    """Door of a steel locker: vents, a name, dents, a sticker."""
    out = r(0, 0, w, h, "#909090" if height else "#3d4a4c")
    for i in range(6):
        out += r(45, 60 + i * 17, 100, 6, "#404040" if height else "#0f1213", 'rx="3"') + r(45, 860 + i * 17, 100, 6, "#404040" if height else "#0f1213", 'rx="3"')
    out += r(150, 470, 16, 70, "#ffffff" if height else "#7b8284", 'rx="4"')
    if not height:
        out += r(58, 190, 74, 26, "#2c3638") + "".join(f'<path d="M{40 + i * 37 % 120},{560 + i * 61 % 250} l{12 + i % 3 * 9},{-6 + i % 4 * 5}" stroke="#6f7c7e" stroke-width="1.2" opacity="0.6"/>' for i in range(14))
    return out


def tag(words, tone="#c2bda8", ink="#1c1c1c", font=HAND, w=74, h=26):
    return (w, h, r(0, 0, w, h, tone) + t(w / 2, h * 0.75, h * 0.7, words, ink, font, "middle"))


TAGS = {"okafor": tag("OKAFOR"), "reyes": tag("Reyes"), "brandt": tag("BRANDT"), "sato": tag("sato"), "no": tag("NO.", "#8a2a24", "#e6dcc8", ANTON, 74, 50), "cat": tag("^..^", "#b8921c", "#1c1c1c", BOLD, 60, 44)}
VAULT = {**TAGS, "vault": (640, 1000, vaults(), vaults(height=True)), "locker": (190, 1000, locker(), locker(height=True)), "_grey": (64, 64, r(0, 0, 64, 64, "#3a4547")), "_brass": (64, 64, r(0, 0, 64, 64, "#5c4a34"))}


def camera(i, w=336, h=250):
    """What one of the cameras sees: grey, coarse, with the time in a corner. Two are dead."""
    files = sorted(PHOTOS.glob("cam_*.jpg"))
    names = ["MAIN DOOR", "CAFE", "LIFTS", "LABS E", "GARDEN", "ATRIUM", "STATION", "LOBBY W", "RECORDS", "CORRIDOR", "PRINT", "GATES"]
    if i in (4, 9) or i >= len(files) + 2:
        return r(0, 0, w, h, "#0a0d12") + t(w / 2, h / 2, 26, "NO SIGNAL", "#3d4a52", BOLD, "middle")
    name = files[(i - (i > 4) - (i > 9)) % len(files)].name
    return (photo(name, 0, 0, w, h, 'style="filter:grayscale(0.85) brightness(1.05)"') + r(0, 0, w, h, "#3f7f78", 'opacity="0.12"') + "".join(r(0, k * 3, w, 1, "#000", 'opacity="0.28"') for k in range(h // 3))
            + t(8, 20, 17, f"CAM {i + 1:02d}  {names[i]}", "#d5e6e0", BOLD) + t(w - 8, h - 9, 15, "2189-11-18  02:1" + str(i % 10), "#d5e6e0", BAR, "end") + (f'<circle cx="{w - 16}" cy="15" r="5" fill="#d03a2a"/>' if i % 3 == 0 else ""))


CAMERAS = {f"cam{i}": (336, 250, camera(i)) for i in range(12)}


# --- Files ---------------------------------------------------------------------

def speckle(rng, w, h, tones, n, size=9):
    """The mottled paper that ring binders are covered with."""
    return "".join(f'<ellipse cx="{rng.uniform(0, w):.1f}" cy="{rng.uniform(0, h):.1f}" rx="{rng.uniform(1, size):.1f}" ry="{rng.uniform(1, size * 1.6):.1f}" fill="{rng.choice(tones)}" opacity="{rng.uniform(0.15, 0.6):.2f}" transform="rotate({rng.uniform(-40, 40):.0f} {w / 2} {h / 2})"/>' for _ in range(n))


def worn(w, h, light="#8f8672"):
    """Corners and edges where the cover has gone through to the cardboard."""
    return f'<path d="M0,0 h{w} v{h} h-{w} z" fill="none" stroke="{light}" stroke-width="2.4" stroke-dasharray="9 5 23 11 4 17" opacity="0.7"/>' + r(0, h - 5, w, 5, light, 'opacity="0.35"')


def spine(seed, w=62, h=250):
    """The back of a ring binder: mottled or plain, a label, the hole for the finger."""
    rng = random.Random(seed)
    base, tones = [("#1d1d1f", ["#4c4c4e", "#6d6c69", "#0c0c0d"]), ("#23343f", ["#2f4653", "#182630"]), ("#1d1d1f", ["#4c4c4e", "#77756f", "#0c0c0d"]), ("#4b2320", ["#5d302b", "#371815"]), ("#5a5444", ["#6b6450", "#443f33"])][seed % 5]
    words = ["CONSENT", "INVOICES", "DONORS A-F", "DONORS G-M", "RETURNS", "CLAIMS", "PAYROLL", "WITHDRAWN", "AUDIT", "LEASES", "ESTATES", "DISPUTES"][seed % 12]
    out = r(0, 0, w, h, base) + speckle(rng, w, h, tones, 130 if seed % 5 in (0, 2) else 40) + worn(w, h, "#7a7264")
    tone = rng.choice(["#cfc8b4", "#c9c4b8", "#b9ad8c"])
    out += r(7, 22, w - 14, 118, tone) + "".join(r(11, 62 + i * 13, w - 22, 0.8, "#57524a") for i in range(6))
    out += f'<g transform="translate({w / 2 + 7},{134}) rotate(-90)">' + t(0, 0, 19, words, "#1c1a18", rng.choice([HAND, BOLD, BOLD]), "start") + "</g>"
    out += t(w / 2, 40, 15, str(2171 + seed % 17), "#1c1a18", rng.choice([HAND, TYPE]), "middle")
    return out + f'<circle cx="{w / 2}" cy="192" r="13" fill="#0a0a0a"/><circle cx="{w / 2}" cy="192" r="13" fill="none" stroke="#9a9a94" stroke-width="3"/>'


def carton(seed, w=112, h=250):
    """A box for the archive: grey board, a printed form, somebody's handwriting."""
    rng = random.Random(seed + 40)
    base = ["#7d7158", "#86795f", "#6f6a5c", "#7a6a50"][seed % 4]
    out = r(0, 0, w, h, base) + speckle(rng, w, h, ["#5f553f", "#94876a", "#4d4534"], 60, 5) + worn(w, h, "#a89a7c")
    out += r(12, 18, w - 24, 96, "#c4bba2") + t(w / 2, 32, 12, "VOSS NEURAL", "#1c1a18", BOLD, "middle") + r(16, 37, w - 32, 1, "#333")
    for i, k in enumerate(("FROM", "TO", "BOX")):
        out += t(17, 56 + i * 20, 10, k, "#444", BAR) + r(40, 58 + i * 20, w - 58, 0.8, "#555")
    out += t(44, 56, 15, f"{rng.randint(2160, 2174)}", "#1d2f66", HAND) + t(44, 76, 15, f"{rng.randint(2175, 2188)}", "#1d2f66", HAND) + t(44, 97, 17, f"{rng.randint(100, 999)}", "#1c1a18", HAND)
    if seed % 3 == 0:
        out += f'<g transform="rotate(-9 56 150)">' + r(14, 134, 84, 30, "none", 'stroke="#8c2620" stroke-width="2.5"') + t(56, 157, 22, "DESTROY", "#8c2620", ANTON, "middle") + "</g>"
    return out + f'<ellipse cx="{w / 2}" cy="206" rx="15" ry="11" fill="#0d0b08"/>'


def crate(seed, w=200, h=135):
    """The front of a box with a lid: the lid, a hole for the hand, a label nobody will read again."""
    rng = random.Random(seed + 70)
    out = r(0, 0, w, h, ["#8b7c60", "#80745c", "#93846a"][seed % 3]) + speckle(rng, w, h, ["#6b5f46", "#a0906f", "#5a4f3a"], 70, 5)
    out += r(0, 36, w, 3, "#4e4430") + r(0, 39, w, 5, "#5d523b", 'opacity="0.6"') + f'<rect x="{w / 2 - 24}" y="56" width="48" height="17" rx="8.5" fill="#0d0b08"/>'
    out += r(14, 82, 92, 44, "#c4bba2") + t(20, 96, 12, "VOSS NEURAL", "#1c1a18", BOLD) + t(20, 116, 17, f"{rng.randint(2160, 2184)} / {rng.randint(10, 99)}", "#1d2f66", HAND)
    if seed % 3 != 1:
        out += '<g transform="rotate(-7 150 104)">' + r(114, 88, 74, 30, "none", 'stroke="#8c2620" stroke-width="2.5"') + t(151, 111, 22, "DESTROY", "#8c2620", ANTON, "middle") + "</g>"
    return out + worn(w, h, "#a89a7c")


def ream(seed, w=212, h=52):
    """The end of a packet of paper."""
    tone, ink = [("#a7a89f", "#20507a"), ("#b0a890", "#7a2a22")][seed % 2]
    return r(0, 0, w, h, tone) + r(0, 0, w, 11, ink) + t(8, 36, 22, "STANDARD 80 g", ink, BOLD) + t(w - 8, 36, 16, "500 A4", "#333", BAR, "end") + r(0, h - 3, w, 3, "#6f6a5c")


def shelfcard(seed, w=150, h=100):
    """The card at the end of a rolling shelf: what is in it, typed once, corrected by hand ever since."""
    first, words = [("0117 - 0240", "CONSENT"), ("0241 - 0388", "WITHDRAWN"), ("0389 - 0512", "ESTATES")][seed]
    out = r(0, 0, w, h, "#b7ad92") + worn(w, h, "#8f866e") + t(8, 24, 21, words, "#1c1a18", BOLD) + r(8, 30, w - 16, 1.2, "#3a352c") + t(8, 52, 19, first, "#1c1a18", TYPE)
    out += t(8, 74, 13, "2171 - 2174", "#3a352c", TYPE) + t(8, 90, 9, "KEEP CLOSED. ROLL SLOWLY.", "#5a5344", BAR)
    return out + ('<path d="M8,47 h84" stroke="#8c2620" stroke-width="2"/>' + t(98, 54, 17, "0602", "#8c2620", HAND) if seed == 1 else t(98, 76, 17, "FULL", "#1d2f66", HAND) if seed == 2 else "")


def cloth(w, h, tone, seam):
    """Wool from afar: hardly any pattern, a little fluff."""
    rng = random.Random(3)
    return r(0, 0, w, h, tone) + "".join(r(0, i * 3, w, 1.2, seam, 'opacity="0.16"') + r(i * 3, 0, 1.2, h, seam, 'opacity="0.12"') for i in range(max(w, h) // 3)) + speckle(rng, w, h, [seam, "#5a5a5a"], 70, 3)


def coat_front(w=250, h=560):
    """Lapels, one row of buttons, two pockets."""
    out = cloth(w, h, "#23262b", "#0f1114")
    out += '<path d="M125,0 L74,24 L88,120 L128,190 L166,120 L178,24 Z" fill="#1a1c20"/><path d="M125,6 L98,30 L104,92 L128,180 L150,92 L154,30 Z" fill="#4a4743"/>'
    out += r(127, 185, 2.4, h - 185, "#0b0c0e") + "".join(f'<circle cx="138" cy="{212 + i * 62}" r="6" fill="#0c0c0d"/><circle cx="136.6" cy="{210.6 + i * 62}" r="2" fill="#55554f"/>' for i in range(4))
    return out + "".join(f'<path d="M{x},{y} l{a},{b}" stroke="#0b0c0e" stroke-width="5"/>' for x, y, a, b in ((34, 372, 48, 8), (216, 372, -48, 8)))


FILES = {**{f"spine{i}": (62, 250, spine(i)) for i in range(12)}, **{f"carton{i}": (112, 250, carton(i)) for i in range(6)}, **{f"card{i}": (150, 100, shelfcard(i)) for i in range(3)}, **{f"crate{i}": (200, 135, crate(i)) for i in range(3)}, "ream0": (212, 52, ream(0)), "ream1": (212, 52, ream(1)),
         "coat": (250, 460, coat_front(250, 560).replace('height="560"', 'height="560"')), "wool": (120, 120, cloth(120, 120, "#23262b", "#0f1114")), **{f"linen{i}": (120, 120, cloth(120, 120, a, b)) for i, (a, b) in enumerate((("#8d897c", "#5c584d"), ("#1b222d", "#0c1016"), ("#33362a", "#1a1c14"), ("#5c2a26", "#2f1412")))},
         "tan": (120, 120, cloth(120, 120, "#4d4334", "#2c251b")),
         "_board": (56, 56, r(0, 0, 56, 56, "#776b53")), "_inner": (56, 56, r(0, 0, 56, 56, "#a39d8c")), "_ink": (56, 56, r(0, 0, 56, 56, "#1b1c1e"))}

# --- Things that stand or hang in the lobby --------------------------------------

def lane(words, more, mark, alive=1.0, size=38, w=336, h=66):
    """One field of the light box over the gates: dark acrylic, and letters that let the light
    of a tube through. The tube is brighter in its middle, and one of them has burnt out."""
    name = "".join(c for c in words if c.isalpha())
    warm = lambda a: "#" + "".join(f"{int(c * a):02x}" for c in (236, 220, 184))
    ink = f"url(#{name})"
    out = (f'<defs><linearGradient id="{name}" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="{w}" y2="0">' + "".join(f'<stop offset="{o}" stop-color="{warm(a * alive)}"/>' for o, a in ((0, 0.5), (0.18, 0.9), (0.6, 1.0), (0.9, 0.82), (1, 0.42))) + "</linearGradient></defs>")
    out += r(0, 0, w, h, "#0e0f0f" if alive > 0.5 else "#0a0b0b")
    x = 18
    if mark:
        x = 74
        tone = {"go": "#4fc487", "way": warm(alive), "no": "#cf4a35"}[mark]
        tone = tone if alive > 0.5 else "#33302a"
        out += f'<circle cx="38" cy="{h / 2}" r="21" fill="none" stroke="{tone}" stroke-width="3.4"/>'
        d = {"go": "M38,20 V44 M28,35 L38,46 L48,35", "way": "M38,46 V22 M28,31 L38,20 L48,31", "no": "M29,24 L47,42 M47,24 L29,42"}[mark]
        out += f'<path d="{d}" fill="none" stroke="{tone}" stroke-width="5"/>'
    return out + t(x, 43 if more else h / 2 + size * 0.36, size, words, ink, BOLD) + (t(w - 16, 43, 17, more, ink, BAR, "end", 'opacity="0.8"') if more else "")


def banner(w=336, h=800):
    """What the marketing people left behind. A head, and what goes out of it."""
    rng = random.Random(21)
    out = '<defs><linearGradient id="wine" x1="0" y1="0" x2="0.5" y2="1"><stop offset="0" stop-color="#4a1a28"/><stop offset="0.55" stop-color="#2a1420"/><stop offset="1" stop-color="#120d13"/></linearGradient>'
    out += '<linearGradient id="skin" x1="0" y1="0" x2="1" y2="0.7"><stop offset="0" stop-color="#d9b698"/><stop offset="0.5" stop-color="#a8705f"/><stop offset="1" stop-color="#4f2331"/></linearGradient></defs>'
    out += r(0, 0, w, h, "url(#wine)")
    face = "M262,470 C256,430 250,404 262,372 C296,326 300,250 262,204 C220,152 140,150 104,196 C88,216 86,240 88,262 L64,304 C60,313 64,319 74,320 L83,321 L80,336 L87,342 L81,350 C83,361 88,365 87,376 C88,394 100,400 130,394 C142,391 148,398 152,416 L158,470 Z"
    out += f'<path d="{face}" fill="url(#skin)"/>'
    # The back of the head has come loose, in small square pieces.
    for i in range(210):
        d = rng.random() ** 1.6
        a = rng.uniform(-1.0, 0.75)
        x, y = 214 + (24 + 170 * d) * math.cos(a), 262 + (30 + 150 * d) * math.sin(a) - 40 * d
        side = 15 * (1 - d) * rng.uniform(0.5, 1) + 2.5
        near = math.hypot(x - 190, y - 262) < 92
        out += r(x, y, side, side, "#3a1723" if near and rng.random() < 0.62 else rng.choice(["#c79a80", "#a8705f", "#8a4a4c", "#6c3040"]), f'opacity="{0.95 - 0.55 * d:.2f}" transform="rotate({rng.uniform(-20, 20):.0f} {x:.0f} {y:.0f})"')
    out += t(24, 66, 27, "VOSS", "#d8cbb8", ANTON) + t(88, 66, 13, "NEURAL SYSTEMS", "#a08f86", BOLD)
    out += t(21, 562, 111, "FORGET", "#e8dcc8", ANTON) + t(24, 606, 34.5, "the worst day of your life", "#d8b49c", BAR)
    out += r(24, 626, 288, 1.4, "#8a5a50") + t(24, 654, 21, "First removal free. We keep a copy.", "#bfae9f") + t(24, 680, 21, "Ask at the gates.", "#bfae9f")
    return out + t(24, 776, 13, "Not advised for people who live alone.", "#7d6a66") + r(0, 0, 5, h, "#000", 'opacity="0.35"') + r(w - 5, 0, 5, h, "#000", 'opacity="0.35"')


def kiosk_screen(w=300, h=214):
    """A machine that greets whoever stands in front of it."""
    face = '<g fill="none" stroke="#7fd0c6" stroke-width="3"><path d="M118,46 h-22 v22 M182,46 h22 v22 M118,132 h-22 v-22 M182,132 h22 v-22"/><path d="M150,56 c-18,0 -25,13 -25,28 c0,20 12,36 25,36 c13,0 25,-16 25,-36 c0,-15 -7,-28 -25,-28 z" stroke-width="2" opacity="0.7"/><path d="M104,92 h92" stroke="#d8693a" stroke-width="1.6"/></g>'
    return (r(0, 0, w, h, "#0b191d") + r(0, 0, w, 24, "#12292f") + t(12, 17, 14, "VOSS", "#b9d6d8", ANTON) + t(w - 12, 17, 13, "21:47", "#5f8f92", BAR, "end") + face
            + t(150, 160, 24, "WELCOME BACK", "#c6e0e0", BOLD, "middle") + t(150, 178, 13, "Look here. We remember you.", "#7ba9ab", BAR, "middle") + r(78, 188, 144, 18, "#1f5a52", 'rx="3"') + t(150, 202, 14, "THAT IS NOT ME", "#c6e0e0", BOLD, "middle"))


def kiosk_dead(w=300, h=214):
    """The same after somebody has hit it."""
    rng, out = random.Random(5), r(0, 0, w, h, "#07090a")
    cx, cy = 196, 84
    rays = [i * 27 + rng.uniform(-9, 9) for i in range(13)]
    for a in rays:
        far, d, x, y = rng.uniform(70, 260), "", cx, cy
        for i in range(6):
            a += rng.uniform(-9, 9)
            x, y = x + far / 6 * math.cos(math.radians(a)), y + far / 6 * math.sin(math.radians(a))
            d += f" L{x:.0f},{y:.0f}"
        out += f'<path d="M{cx},{cy}{d}" fill="none" stroke="#8fa0a2" stroke-width="{rng.uniform(0.5, 1.5):.1f}" opacity="0.7"/>'
    for ring in (12, 26, 47):
        out += '<path d="M' + " L".join(f"{cx + ring * rng.uniform(0.8, 1.2) * math.cos(math.radians(a)):.0f},{cy + ring * rng.uniform(0.8, 1.2) * math.sin(math.radians(a)):.0f}" for a in rays + rays[:1]) + '" fill="none" stroke="#8fa0a2" stroke-width="0.7" opacity="0.6"/>'
    return out + f'<circle cx="{cx}" cy="{cy}" r="7" fill="#9fb0b2" opacity="0.5"/>'


# Light boxes on the walls: words, small words, the picture, how bright, and how much of it is dead.
FLAGS = {"stair": ("STAIR A", "All levels, on foot", "stair"), "lift": ("LIFTS", "Levels 0 to 4", "lift"), "lockers": ("LOCKERS", "Clean shoes, please", "locker", 1.0, 0.34), "store": ("STORE", "Goods against receipt", "store", 0.16),
         "print": ("PRINT", "Collect what is yours", "print"), "records": ("RECORDS", "Nothing leaves the room", "files"), "meeting": ("MEETING", "Knock, then wait", "meet", 0.16)}

STAND = {"banner": (336, 800, banner()), "kiosk": (300, 214, kiosk_screen()), "kiosk_dead": (300, 214, kiosk_dead()), "checkin": (220, 44, r(0, 0, 220, 44, "#15181a") + t(110, 32, 28, "CHECK IN HERE", "#a9a69c", BOLD, "middle")),
         "lane0": (336, 66, lane("CLIENTS", "Welcome back", "go")), "lane1": (336, 66, lane("STAFF", "Have your badge ready", "go")), "lane2": (336, 66, lane("DONORS", "Use the arch", "no", 0.24)),
         "lane3": (336, 66, lane("STAFF", "Bags are searched", "way", 0.24)), "lane4": (336, 66, lane("WAY OUT", "", "way")), "lane5": (336, 66, lane("Thank you for your past.", "", "", 0.86, 33)),
         **{"flag_" + name: (264, 94, flag(name, *more)) for name, more in FLAGS.items()},
         "cross_south": (672, 98, crossing("south", ("left", "STAIR A", "0 to 4", "Plant, Lockers"), ("right", "LIFTS", "0 to 4", "Store, Deliveries"), "0")),
         "cross_north": (672, 98, crossing("north", ("left", "CAFE", "until 22:00", "Client vaults"), ("up", "WAY OUT", "keep right", "Reception"), "0")),
         "_case": (48, 48, r(0, 0, 48, 48, "#181a1c")), "_steel": (48, 48, r(0, 0, 48, 48, "#6f7477")), "_shell": (48, 48, r(0, 0, 48, 48, "#4b5154"))}

# --- Marks on the floor ----------------------------------------------------------
# Each has a drawing of its colours, one of what covers the floor (white covers all of it),
# and how much of it shoes have worn away.

def sole(x, y, turn_, tone):
    """The print of a shoe, 74 long, its middle at x, y."""
    return (f'<g transform="translate({x},{y}) rotate({turn_})" fill="{tone}"><path d="M-9,-37 C-17,-26 -14,-6 -9,4 L9,4 C15,-8 16,-28 8,-37 C3,-41 -4,-41 -9,-37 z"/>'
            '<path d="M-8,10 L8,10 C11,20 10,32 5,36 C2,38 -3,38 -6,36 C-11,31 -11,20 -8,10 z"/></g>')


def smaller(drawing, w, h):
    """A drawing of 300 by 300 that takes less room on the sheet."""
    out, seen, worn_ = drawing()
    fit = lambda k: f'<svg width="{w}" height="{h}" viewBox="0 0 300 300">{k}</svg>'
    return fit(out), fit(seen), worn_


def mark_wait(w=300, h=300):
    ink, m = "#b9b3a2", w / 2
    out = r(0, 0, w, h, "#1d3038") + f'<circle cx="{m}" cy="{m}" r="137" fill="none" stroke="{ink}" stroke-width="4"/>'
    out += sole(m - 24, m + 4, -7, ink) + sole(m + 24, m + 4, 7, ink)
    out += t(m, 82, 44, "WAIT HERE", ink, BOLD, "middle") + t(m, 226, 21, "until somebody", ink, BAR, "middle") + t(m, 249, 21, "remembers you", ink, BAR, "middle")
    return out, f'<circle cx="{m}" cy="{m}" r="147" fill="#fff"/>', 0.8


def crack(seed, w, h, branches=3):
    """Nearly straight from edge to edge, in many short jerks. Dirt has settled along it."""
    rng = random.Random(seed)
    lines = []

    def run(x, y, way, long, wide):
        points, lean = [(x, y)], way
        for _ in range(int(long / 9)):
            lean += rng.uniform(-0.14, 0.14) + 0.08 * (way - lean)
            a = lean + rng.choice([-0.55, -0.2, 0.1, 0.3, 0.6]) * rng.random()
            x, y = x + 9 * math.cos(a), y + 9 * math.sin(a)
            points.append((x, y))
        for i, (p, q) in enumerate(zip(points, points[1:])):
            lines.append((p, q, wide * (1 - 0.7 * i / len(points)) * rng.uniform(0.6, 1.4)))
        return points
    main = run(4, h * 0.32, 0.1, w - 10, 1.7)
    for _ in range(branches):
        i = rng.randrange(4, len(main) - 6)
        run(*main[i], rng.choice([-1, 1]) * rng.uniform(0.5, 1.2), rng.uniform(0.12, 0.3) * w, 1.1)
    paint = lambda tone, more: "".join(f'<path d="M{p[0]:.1f},{p[1]:.1f} L{q[0]:.1f},{q[1]:.1f}" stroke="{tone}" stroke-width="{b + more:.1f}" stroke-linecap="round"/>' for p, q, b in lines)
    chips = "".join(f'<circle cx="{x + rng.uniform(-3, 3):.0f}" cy="{y + rng.uniform(-3, 3):.0f}" r="{rng.uniform(1, 3.4):.1f}" fill="#fff" opacity="0.55"/>' for x, y in main if rng.random() < 0.2)
    return r(0, 0, w, h, "#0a0a0a"), paint("#1c1c1c", 9) + paint("#303030", 4) + chips + paint("#e8e8e8", 0.2), 0.0


def mark_scuffs(w=590, h=300):
    """Heels that were dragged, and the wheels of a trolley that turned here."""
    rng, out = random.Random(8), ""
    for _ in range(64):
        x, y, a, long = rng.uniform(30, w - 90), rng.uniform(20, h - 20), rng.gauss(0.12, 0.3), 10 + 60 * rng.random() ** 2
        wide, dark = rng.uniform(1.5, 8), rng.uniform(0.12, 0.6)
        # Pressed down where it begins, and lifted while it goes on.
        for k in range(8):
            u, v = long * k / 8, long * (k + 1.3) / 8
            out += (f'<path d="M{x + u * math.cos(a):.1f},{y + u * math.sin(a):.1f} L{x + v * math.cos(a):.1f},{y + v * math.sin(a):.1f}" stroke="#fff" '
                    f'stroke-width="{wide * (1 - 0.07 * k):.1f}" opacity="{dark * (1 - k / 8) ** 1.4:.2f}"/>')
    for off, seen_ in ((0, 0.2), (92, 0.26), (12, 0.09), (105, 0.08)):
        out += f'<path d="M-10,{58 + off} C180,{42 + off} 330,{66 + off} {w + 10},{188 + off * 0.9:.0f}" fill="none" stroke="#fff" stroke-width="6" opacity="{seen_}"/>'
    # Nothing ends at the edge of the picture.
    fade = '<defs><linearGradient id="fade" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#000"/><stop offset="0.16" stop-color="#000" stop-opacity="0"/><stop offset="0.8" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000"/></linearGradient></defs>'
    return r(0, 0, w, h, "#0d0d0e"), out + fade + r(0, 0, w, h, "url(#fade)"), 0.8


def mark_tape(w=430, h=330):
    """Two sides of the yellow frame around something that is no longer there."""
    band = 22
    side = lambda x, y, long: "".join(f'<path d="M{x + i * 44},{y + band} l22,{-band} h22 l-22,{band} z" fill="#0f0f10"/>' for i in range(-1, int(long / 44) + 1))
    out = r(0, 0, w, h, "#8f7430") + side(8, 8, w - 16) + f'<g transform="translate({8 + band},{8}) rotate(90)">{side(0, 0, h - 16)}</g>'
    torn = lambda x: f"L{x},8 l-9,6 l6,5 l-12,6 l5,5"
    cover = f'<path d="M8,8 H258 {torn(266)[len("L266,8 "):]} H{8 + band} V198 l-7,-6 l-5,9 l-6,-7 l-4,6 z" fill="#fff"/>'
    # Where it came off, the glue has kept the dust.
    cover += r(300, 9, 116, band - 3, "#3a3a3a") + r(9, 214, band - 3, 104, "#343434")
    return out, cover, 0.62


def mark_rings(w=340, h=330):
    """Something was spilled, walked through and left to dry: dark at the rim, hardly there inside."""
    rng, out = random.Random(12), ""
    def blob(x, y, size, ragged, rim, inner):
        k = [rng.uniform(1 - ragged, 1 + ragged) for _ in range(9)]
        spots = [(x + size * k[i % 9] * math.cos(i * math.tau / 9), y + size * 0.82 * k[i % 9] * math.sin(i * math.tau / 9)) for i in range(9)]
        mids = [((a[0] + b[0]) / 2, (a[1] + b[1]) / 2) for a, b in zip(spots, spots[1:] + spots[:1])]
        d = f"M{mids[-1][0]:.0f},{mids[-1][1]:.0f} " + " ".join(f"Q{s_[0]:.0f},{s_[1]:.0f} {m[0]:.0f},{m[1]:.0f}" for s_, m in zip(spots, mids))
        return "".join(f'<path d="{d}" fill="{"#fff" if i == 0 else "none"}" fill-opacity="{inner}" stroke="#fff" stroke-width="{wide}" stroke-opacity="{rim * part}"/>' for i, (wide, part) in enumerate(((9, 0.25), (3.2, 1))))
    out += blob(140, 160, 108, 0.16, 0.62, 0.2) + blob(168, 142, 62, 0.2, 0.3, 0.1)
    for _ in range(17):
        a, far = rng.uniform(0, math.tau), rng.uniform(116, 178)
        out += blob(150 + far * math.cos(a), 160 + far * 0.86 * math.sin(a), rng.uniform(2, 9), 0.2, 0.55, 0.3)
    return r(0, 0, w, h, "#1a140e"), out, 0.35


def mark_mend(w=240, h=230):
    """A corner of a slab broke off, and somebody filled it with cement and a spoon."""
    rng = random.Random(4)
    edge = [(4, h - 6), (4, 4), (w - 8, 4)]
    x, y = w - 8.0, 4.0
    while x > 10 and y < h - 10:
        x, y = x - rng.uniform(8, 26), y + rng.uniform(8, 26)
        edge.append((max(4, x), min(h - 6, y)))
    d = "M" + " L".join(f"{a:.0f},{b:.0f}" for a, b in edge) + " z"
    strokes = "".join(f'<path d="M{rng.uniform(0, w):.0f},{rng.uniform(0, h):.0f} q{rng.uniform(-60, 60):.0f},{rng.uniform(-40, 40):.0f} {rng.uniform(-70, 70):.0f},{rng.uniform(-50, 50):.0f}" fill="none" stroke="{rng.choice(["#7b766b", "#4d4a43"])}" stroke-width="{rng.uniform(2, 11):.0f}" opacity="0.4"/>' for _ in range(40))
    return r(0, 0, w, h, "#625e55") + strokes + f'<path d="{d}" fill="none" stroke="#191816" stroke-width="4"/>', f'<path d="{d}" fill="#fff"/>', 0.0


def mark_gone(w=300, h=230):
    """Somebody took a picture home. The wall behind it never got any smoke."""
    rng = random.Random(8)
    out = '<defs><filter id="soot" x="-0.2" y="-0.2" width="1.4" height="1.4"><feGaussianBlur stdDeviation="5"/></filter></defs>' + r(0, 0, w, h, "#15130f") + r(30, 34, w - 60, h - 64, "#a39b88")
    seen = r(22, 24, w - 44, h - 46, "#fff", 'opacity="0.55" filter="url(#soot)"') + r(30, 34, w - 60, h - 64, "#000") + r(30, 34, w - 60, h - 64, "#fff", 'opacity="0.34"')
    for x in (66, w - 70):
        # The nails are still there, and the plaster around them is not.
        out += f'<circle cx="{x}" cy="46" r="7" fill="#5e584b"/><circle cx="{x}" cy="46" r="2.6" fill="#0c0b0a"/>' + r(x - 0.8, 48, 1.6, 30, "#2a1a10")
        seen += f'<circle cx="{x}" cy="46" r="7" fill="#fff" opacity="0.8"/>' + r(x - 0.8, 48, 1.6, 30, "#fff", 'opacity="0.6"')
    for _ in range(5):
        x, y = rng.uniform(40, w - 60), rng.uniform(80, h - 50)
        out += f'<path d="M{x:.0f},{y:.0f} l{rng.uniform(-30, 30):.0f},{rng.uniform(6, 34):.0f}" stroke="#3c372d" stroke-width="1.4"/>'
        seen += f'<path d="M{x:.0f},{y:.0f} l{rng.uniform(-30, 30):.0f},{rng.uniform(6, 34):.0f}" stroke="#fff" stroke-width="1.4" opacity="0.6"/>'
    return out, seen, 0.25


def mark_paint(w=200, h=226):
    """Wall paint put on with a roller. The numbers of the storeys are cut out of it (numeral)."""
    rng = random.Random(6)
    lanes = "".join(r(i * 26 - 4, 0, 24, h, "#fff", f'opacity="{rng.uniform(0.03, 0.12):.2f}"') for i in range(9))
    return r(0, 0, w, h, "#7f7e76") + lanes, r(0, 0, w, h, "#fff", 'opacity="0.86"'), 0.62


MARKS = {n: (w, h, *f(w, h)) for n, w, h, f in (("paint", 200, 226, mark_paint), ("gone", 300, 230, mark_gone), ("wait", 240, 240, lambda w, h: smaller(mark_wait, w, h)), ("scuffs", 590, 300, mark_scuffs), ("tape", 430, 330, mark_tape), ("rings", 340, 330, mark_rings), ("mend", 240, 230, mark_mend),
                                                ("crack_a", 640, 148, lambda w, h: crack(3, w, h, 3)), ("crack_b", 370, 300, lambda w, h: crack(11, w, h, 4)))}

# --- Vending machines --------------------------------------------------------------
# SLAKE and MNEMO (vending.rs). What glows is a model of its own, because the light of a
# model goes out as a whole.

def drops(rng, w, h, n, ink):
    """Cold drops on a print of something cold."""
    out = ""
    for _ in range(n):
        x, y, d = rng.uniform(0, w), rng.uniform(0, h), rng.uniform(1.4, 6) ** 1.1
        out += f'<ellipse cx="{x:.0f}" cy="{y:.0f}" rx="{d:.1f}" ry="{d * 1.25:.1f}" fill="#000" opacity="0.28"/><ellipse cx="{x - d * 0.25:.1f}" cy="{y - d * 0.4:.1f}" rx="{d * 0.45:.1f}" ry="{d * 0.4:.1f}" fill="{ink}" opacity="0.5"/>'
    return out


def brand_slake(w=900, h=200):
    out = '<defs><radialGradient id="deepred" cx="0.42" cy="0.5" r="0.75"><stop offset="0" stop-color="#8e1d17"/><stop offset="0.6" stop-color="#54100f"/><stop offset="1" stop-color="#1b0607"/></radialGradient></defs>'
    out += r(0, 0, w, h, "url(#deepred)") + f'<path d="M0,{h} C160,{h - 66} 300,{h - 8} 480,{h - 58} C640,{h - 104} 760,{h - 40} {w},{h - 92} V{h} z" fill="#c8b9a0" opacity="0.2"/>'
    out += f'<path d="M0,{h} C200,{h - 30} 320,{h - 2} 520,{h - 30} C660,{h - 50} 780,{h - 16} {w},{h - 50} V{h} z" fill="#d9c9ac" opacity="0.32"/>'
    out += drops(random.Random(2), w, h, 74, "#f0d8c0") + t(52, 160, 156, "SLAKE", "#e6dac0", ANTON, "start", 'letter-spacing="6"')
    return out + t(w - 40, 74, 34, "You were thirsty", "#d9bfa2", BAR, "end") + t(w - 40, 110, 34, "before you were born.", "#d9bfa2", BAR, "end") + r(0, 0, w, 9, "#000", 'opacity="0.35"')


def brand_mnemo(w=900, h=200):
    out = '<defs><linearGradient id="dusk" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#0b2a33"/><stop offset="0.62" stop-color="#1f5a63"/><stop offset="0.64" stop-color="#0c2830"/><stop offset="1" stop-color="#07171c"/></linearGradient></defs>'
    out += r(0, 0, w, h, "url(#dusk)") + '<circle cx="700" cy="122" r="58" fill="#d08a4a"/><circle cx="700" cy="122" r="80" fill="#d08a4a" opacity="0.18"/>' + r(0, 126, w, 74, "#0c2830")
    out += "".join(r(700 - (74 - i * 5), 130 + i * 8, 2 * (74 - i * 5), 3, "#d08a4a", f'opacity="{0.75 - i * 0.08:.2f}"') for i in range(8))
    out += drops(random.Random(6), w, h, 60, "#cfe6e6") + t(52, 160, 156, "MNEMO", "#d5e2dc", ANTON, "start", 'letter-spacing="6"')
    return out + t(w - 40, 40, 30, "Somebody's summer, chilled.", "#a9c6c4", BAR, "end")


def can(name, sub, ground, ink, band):
    """The print of a can, twice around: one side always looks out."""
    w, h = 220, 130
    out = r(0, 0, w, h, ground) + f'<path d="M0,96 C40,70 70,112 110,92 S180,70 220,96 V130 H0 z" fill="{band}"/>'
    for x in (55, 165):
        out += t(x, 68, 41, name, ink, ANTON, "middle") + t(x, 86, 14, sub, ink, BOLD, "middle") + t(x, 122, 9, "330 ml   may contain others", ink, BAR, "middle", 'opacity="0.7"')
    return out + r(0, 0, w, 6, "#8d9092") + r(0, h - 5, w, 5, "#74777a")


CANS = [("SLAKE", "ORIGINAL", "#8c1c17", "#e4d6ba", "#5a0f0e"), ("SLAKE", "ZERO", "#17181a", "#c9bfae", "#8c1c17"), ("SLAKE", "BITTER LIME", "#59661f", "#e0ddb4", "#2c3512"), ("SLAKE", "NIGHT SHIFT", "#1b2440", "#b9c4da", "#0e1326"),
        ("MNEMO", "SUMMER", "#b0622a", "#efdcb8", "#6a3312"), ("MNEMO", "FIRST SNOW", "#7f98a3", "#17242b", "#c5d2d6"), ("MNEMO", "HOME", "#4d3624", "#dcc7a2", "#2b1c11"), ("MNEMO", "NOBODY", "#5d5f5e", "#1c1c1c", "#3c3e3d")]


def tags_(first, w=620, h=22):
    """The rail in front of each row: a number, a price, and here and there a lamp for sold out."""
    out = r(0, 0, w, h, "#6d6f6c") + r(0, 0, w, 2, "#8b8d8a")
    for i in range(6):
        x = 14 + i * 100
        out += r(x, 4, 66, 14, "#c9c4b4") + t(x + 5, 16, 14, f"{first + i}", "#1a1a1a", BOLD) + t(x + 61, 15.5, 12, "10 CR", "#1a1a1a", BAR, "end")
        out += f'<circle cx="{x + 78}" cy="11" r="3" fill="{"#8a1f15" if (i * 7 + first) % 5 == 0 else "#2b2c2b"}"/>'
    return out


def keypad(w=120, h=156):
    out = r(0, 0, w, h, "#1a1c1d")
    for i, c in enumerate(["1", "2", "3", "4", "5", "6", "7", "8", "9", "C", "0", "OK"]):
        x, y = 8 + i % 3 * 36, 8 + i // 3 * 36
        worn = {"1": 0.35, "2": 0.55}.get(c, 0.95)
        out += r(x, y, 32, 32, {"C": "#6b231c", "OK": "#23513a"}.get(c, "#74787a"), 'rx="4"') + r(x, y, 32, 4, "#fff", 'rx="2" opacity="0.18"') + t(x + 16, y + 23, 19, c, "#101112", BOLD, "middle", f'opacity="{worn}"')
    return out


def howto(w=150, h=200):
    out = r(0, 0, w, h, "#b6b0a0") + r(0, 0, w, 26, "#1c1d1e") + t(75, 19, 17, "THIS IS HOW IT WORKS", "#c9c3b2", BOLD, "middle")
    for i, (a, b) in enumerate((("CHOOSE", "Type the number."), ("PAY", "Hold your wrist here."), ("DRINK", "All of it, please."))):
        y = 58 + i * 42
        out += f'<circle cx="24" cy="{y}" r="13" fill="#1c1d1e"/>' + t(24, y + 7, 19, str(i + 1), "#c9c3b2", BOLD, "middle") + t(46, y, 19, a, "#1c1d1e", BOLD) + t(46, y + 15, 13, b, "#3a3a38")
    return out + t(10, 184, 10, "No refunds. No side effects that we know of.", "#4a4945") + t(10, 195, 10, "VOSS CATERING, storey 0", "#4a4945")


VEND = {"brand0": (900, 200, brand_slake()), "brand1": (900, 200, brand_mnemo()), **{f"can{i}": (220, 130, can(*c)) for i, c in enumerate(CANS)}, "tags0": (620, 22, tags_(11)), "tags1": (620, 22, tags_(21)), "tags2": (620, 22, tags_(31)),
        "keypad": (120, 156, keypad()), "howto": (150, 200, howto()), "pay0": (120, 60, r(0, 0, 120, 60, "#140c05") + t(60, 28, 21, "PICK ONE", "#d8893a", BOLD, "middle") + t(60, 50, 18, "10 CR", "#a8662a", BAR, "middle")),
        "pay1": (120, 60, r(0, 0, 120, 60, "#04100f") + t(60, 28, 20, "FEELING LOW?", "#58b3a6", BOLD, "middle") + t(60, 50, 18, "10 CR", "#3b7d75", BAR, "middle")),
        "push": (200, 64, r(0, 0, 200, 64, "#2b2d2f") + t(100, 45, 38, "PUSH", "#7d8082", BOLD, "middle")), "kick": (170, 72, r(0, 0, 170, 72, "#a89c70") + t(85, 32, 18, "stuck? kick it.", "#26262a", HAND, "middle") + t(85, 57, 18, "3x, LOW", "#6e1f1c", HAND, "middle")),
        "tap": (60, 60, r(0, 0, 60, 60, "#0b1a10") + '<path d="M18,38 a17,17 0 0 1 24,0 M23,43 a10,10 0 0 1 14,0 M13,33 a24,24 0 0 1 34,0" fill="none" stroke="#5fc07a" stroke-width="3"/>'),
        "glass": (150, 84, r(0, 0, 150, 84, "#7d745a") + r(52, 0, 46, 11, "#a59c80", 'opacity="0.8"') + t(75, 38, 20, "35 eats", "#1c1c22", HAND, "middle") + t(75, 62, 20, "your money", "#1c1c22", HAND, "middle")),
        "wallr": (60, 200, '<defs><linearGradient id="wallr_" x1="1" y1="0" x2="0" y2="0"><stop offset="0" stop-color="#d2ccba"/><stop offset="0.35" stop-color="#7f7b70"/><stop offset="1" stop-color="#2a2927"/></linearGradient></defs>' + r(0, 0, 60, 200, "url(#wallr_)")),
        "wall": (60, 200, '<defs><linearGradient id="wall_" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#e8e2d0"/><stop offset="0.35" stop-color="#8d897e"/><stop offset="1" stop-color="#2d2c2a"/></linearGradient></defs>' + r(0, 0, 60, 200, "url(#wall_)")),
        **{f"_{n}": (48, 48, r(0, 0, 48, 48, c)) for n, c in (("red", "#541a17"), ("petrol", "#1b3640"), ("black", "#111213"), ("steel", "#74787b"), ("shelf", "#77756e"), ("deep", "#1f1412"), ("lid", "#8d9092"), ("top", "#54575a"), ("back", "#26272a"))}}


def tin(kind, w, h, seed, kicked=0.0, height=False):
    """Painted steel that has stood in a corridor for ten years: dents where people kick it,
    scraped corners, rust from below, and what is left of stickers."""
    rng = random.Random(seed)
    base, faded, dark = (("#541a17", "#6d2a22", "#2a0d0c"), ("#1b3640", "#2c4c55", "#0c1a20"))[kind]
    dents = [(rng.uniform(0.18, 0.86) * w, rng.uniform(0.3, 0.75) * h, rng.uniform(16, 44)) for _ in range(int(kicked * 7))]
    if height:
        out = r(0, 0, w, h, "#808080") + '<defs><radialGradient id="dent"><stop offset="0" stop-color="#3a3a3a"/><stop offset="0.55" stop-color="#5c5c5c"/><stop offset="1" stop-color="#808080"/></radialGradient></defs>'
        return out + "".join(f'<ellipse cx="{x:.0f}" cy="{y:.0f}" rx="{d * 1.3:.0f}" ry="{d * 0.8:.0f}" fill="url(#dent)"/>' for x, y, d in dents)
    n = f"tin{kind}{seed}"
    out = f'<defs><linearGradient id="{n}" x1="0" y1="0" x2="0.15" y2="1"><stop offset="0" stop-color="{faded}"/><stop offset="0.4" stop-color="{base}"/><stop offset="1" stop-color="{dark}"/></linearGradient></defs>' + r(0, 0, w, h, f"url(#{n})")
    # Water ran down it, and somebody wiped it once.
    for _ in range(int(w / 14)):
        x, long = rng.uniform(0, w), rng.uniform(0.1, 0.8) * h
        out += r(x, 0, rng.uniform(1, 5), long, rng.choice(["#000", "#000", faded]), f'opacity="{rng.uniform(0.05, 0.2):.2f}"')
    # Rubber from shoes and trolleys, then scratches down to the primer.
    for _ in range(int(10 + kicked * 30)):
        x, y = rng.uniform(0, w), h * (rng.uniform(0.2, 1) if kicked else rng.uniform(0.55, 1))
        a, long = rng.gauss(0, 0.5), rng.uniform(12, 60)
        out += f'<path d="M{x:.0f},{y:.0f} q{long * 0.5 * math.cos(a):.0f},{long * 0.5 * math.sin(a) - 4:.0f} {long * math.cos(a):.0f},{long * math.sin(a):.0f}" fill="none" stroke="#070707" stroke-width="{rng.uniform(1.5, 7):.1f}" stroke-linecap="round" opacity="{rng.uniform(0.15, 0.5):.2f}"/>'
    for _ in range(int(14 + kicked * 16)):
        x, y, a, long = rng.uniform(0, w), rng.uniform(0, h), rng.gauss(0.2, 0.9), rng.uniform(6, 70)
        out += f'<path d="M{x:.0f},{y:.0f} l{long * math.cos(a):.0f},{long * math.sin(a):.0f}" stroke="{rng.choice(["#8d8478", "#a39a8c", faded])}" stroke-width="{rng.uniform(0.5, 1.5):.1f}" opacity="{rng.uniform(0.3, 0.8):.2f}"/>'
    # Paint is off at the corners and along the lower edge, and there it rusts.
    for i in range(int((w + h) / 12)):
        side, big = rng.random(), rng.uniform(2, 9) * (1.6 if rng.random() > 0.85 else 1)
        x, y = (rng.uniform(0, w), h - rng.uniform(0, 5)) if side < 0.55 else (rng.choice([1, w - 1]), h * rng.random() ** 0.6)
        ring = " ".join(f"{x + math.cos(k) * big * rng.uniform(0.5, 1.2):.1f},{y + math.sin(k) * big * rng.uniform(0.4, 0.9):.1f}" for k in np.linspace(0, 5.6, 8))
        out += f'<polygon points="{ring}" fill="{rng.choice(["#7a7468", "#5a3820", "#3c2414", "#6b4a30"])}" opacity="{rng.uniform(0.6, 0.95):.2f}"/>'
        if rng.random() > 0.6:
            out += r(x, y, rng.uniform(1, 3), rng.uniform(8, 40), "#4a2a16", 'opacity="0.35"')
    for x, y, d in dents:
        out += f'<ellipse cx="{x:.0f}" cy="{y + d * 0.5:.0f}" rx="{d:.0f}" ry="{d * 0.22:.0f}" fill="{faded}" opacity="0.35"/><ellipse cx="{x:.0f}" cy="{y - d * 0.35:.0f}" rx="{d:.0f}" ry="{d * 0.3:.0f}" fill="#000" opacity="0.35"/>'
    return out


def leftover(x, y, w, h, seed, colour="#a39a86"):
    """Somebody tore a sticker off, and most of its glue stayed."""
    rng = random.Random(seed)
    edge = [(x + w * i / 7, y + rng.uniform(0, h * 0.3)) for i in range(8)] + [(x + w - w * i / 7, y + h - rng.uniform(0, h * 0.55)) for i in range(8)]
    return f'<polygon points="{" ".join(f"{a:.1f},{b:.1f}" for a, b in edge)}" fill="{colour}" opacity="0.55"/>' + "".join(r(x + rng.uniform(0, w * 0.8), y + rng.uniform(0, h * 0.7), rng.uniform(4, w * 0.3), rng.uniform(2, h * 0.2), "#000", 'opacity="0.25"') for _ in range(7))


def case_side(kind):
    w, h = 320, 740
    out = tin(kind, w, h, 40 + kind) + leftover(70, 210, 120, 76, 3 + kind) + r(196, 610, 84, 50, "#b39a3a") + f'<polygon points="212,616 226,642 198,642" fill="#1a1a1a"/>' + t(232, 628, 12, "MAINS", "#1a1a1a", BOLD) + t(232, 642, 12, "230 V", "#1a1a1a", BOLD) + t(204, 655, 9, "Do not tilt. It falls.", "#1a1a1a")
    out += '<path d="M60,420 c30,-50 60,20 84,-18 s30,40 66,-6 M96,452 l70,-12" fill="none" stroke="#0a0a0a" stroke-width="7" stroke-linecap="round" opacity="0.8"/>' if kind else t(150, 440, 40, "who are you", "#c9c1ac", HAND, "middle", 'transform="rotate(-9 150 440)" opacity="0.75"')
    return out


CASE = {**{f"side{i}": (320, 740, case_side(i), tin(i, 320, 740, 40 + i, height=True)) for i in (0, 1)}, **{f"column{i}": (178, 766, tin(i, 178, 766, 50 + i) + leftover(28, 520, 70, 40, 8 + i), tin(i, 178, 766, 50 + i, height=True)) for i in (0, 1)},
        **{f"low{i}": (500, 206, tin(i, 500, 206, 60 + i, 1.0) + leftover(26, 30, 84, 44, 12 + i), tin(i, 500, 206, 60 + i, 1.0, height=True)) for i in (0, 1)}}

# name: (what is on it, roughness, metal, strength of the relief, how much dirt)
SHEETS = {"paper": (PAPER, 0.86, 0, 0.0, 0.5), "desk": (DESK, 0.52, 0, 5.0, 0.7), "screen": (SCREEN, 0.16, 0, 0.0, 0.12), "sign": (SIGN, 0.34, 0, 0.0, 0.45),
          "board": (BOARD, 0.3, 0, 0.0, 0.4), "vault": (VAULT, 0.42, 1, 6.0, 0.8), "cameras": (CAMERAS, 0.14, 0, 0.0, 0.1), "files": (FILES, 0.88, 0, 0.0, 0.9), "stand": (STAND, 0.36, 0, 0.0, 0.5), "marks": (MARKS, 0.62, 0, 0.0, 0.6), "vend": (VEND, 0.4, 0, 0.0, 0.6), "case": (CASE, 0.46, 0, 7.0, 0.7)}
AT = {}  # (sheet, drawing): its place on the sheet, 0 to 1


def arrange(sheet, items):
    """The tallest first, each into the smallest free corner that it fits into."""
    free = [(0, 0, SIZE, SIZE)]
    for name, (w, h, *_) in sorted(items.items(), key=lambda e: (-e[1][1], -e[1][0])):
        fits = [f for f in free if f[2] >= w and f[3] >= h]
        if not fits:
            raise ValueError(f"{sheet}: no room for {name}")
        best = min(fits, key=lambda f: f[2] * f[3])
        x, y, fw, fh = best
        AT[sheet, name] = (x, y, w, h)
        free.remove(best)
        # What is left to the right is as high as the drawing, what is left below as wide as the corner.
        free += [f for f in ((x + w + 4, y, fw - w - 4, h), (x, y + h + 4, fw, fh - h - 4)) if f[2] > 0 and f[3] > 0]


def render(svg, env, scale=2, ground="#1a1a1a"):
    """A drawing as numbers from 0 to 1."""
    with tempfile.TemporaryDirectory() as work:
        page = Path(work) / "page.svg"
        page.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE * scale}" height="{SIZE * scale}" viewBox="0 0 {SIZE} {SIZE}">{svg}</svg>')
        raw = subprocess.run(["magick", "-background", ground, f"rsvg:{page}", "-alpha", "off", "-resize", f"{SIZE}x{SIZE}!", "-depth", "8", "rgb:-"], check=True, env=env, stdout=subprocess.PIPE).stdout
    return np.frombuffer(raw, np.uint8).reshape(SIZE, SIZE, 3) / 255


def draw(sheet, env):
    items, rough, metal, strength, dirt = SHEETS[sheet]
    put = lambda k: "".join(f'<svg x="{x}" y="{y}" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{items[n][k] if len(items[n]) > k else r(0, 0, w, h, "#808080")}</svg>' for n in items for x, y, w, h in [AT[sheet, n]])
    colour = render(put(2), env)
    grime = noise(SIZE, SIZE, (9, 9), 7, 6)
    spots = noise(SIZE, SIZE, (40, 40), 8, 4)
    wear = np.clip((grime - 0.45) * 2.2, 0, 1) * dirt * 0.5 + np.clip((spots - 0.62) * 4, 0, 1) * dirt * 0.4
    colour = colour * (1 - wear[..., None] * np.array([0.72, 0.8, 0.9]))
    roughness = np.full((SIZE, SIZE), rough) + (grime - 0.5) * 0.3 * dirt + wear * 0.25
    metals = np.full((SIZE, SIZE), float(metal))
    if sheet == "desk":
        for name, (_, rr, mm) in PATCHES.items():
            x, y, w, h = AT[sheet, f"_{name}"]
            roughness[y:y + h, x:x + w], metals[y:y + h, x:x + w] = rr + (grime[y:y + h, x:x + w] - 0.5) * 0.2, mm
        for name, (rr, mm) in SURFACE.items():
            x, y, w, h = AT[sheet, name]
            roughness[y:y + h, x:x + w], metals[y:y + h, x:x + w] = rr + (grime[y:y + h, x:x + w] - 0.5) * 0.3, mm
    if sheet == "vault":
        for name in ("locker", *TAGS):
            x, y, w, h = AT[sheet, name]
            metals[y:y + h, x:x + w] = 0
    height = np.zeros((SIZE, SIZE))
    if strength:
        height = render(put(3), env).mean(-1)
        height = (height + np.roll(height, 1, 0) + np.roll(height, 1, 1) + np.roll(height, (1, 1), (0, 1))) / 4
    if sheet == "paper":
        height, strength = noise(SIZE, SIZE, (60, 60), 3, 3) * 0.25, 1.2
    # The finish is stored in steps of a thirtieth. A little grain hides them, or a soft change
    # would show as squares in the reflection of a lamp.
    roughness += np.random.default_rng(1).normal(0, 0.035, (SIZE, SIZE))
    folder = STORE / "models" / NAME / "textures"
    if sheet == "marks":
        cover = render(put(3), env, ground="#000").mean(-1)
        drift, crumbs = noise(SIZE, SIZE, (34, 34), 5, 4), noise(SIZE, SIZE, (170, 170), 9, 3)
        for name, (*_, worn_) in items.items():
            x, y, w, h = AT[sheet, name]
            here = np.s_[y:y + h, x:x + w]
            # Nothing was drawn with a compass, and shoes wear it away in crumbs.
            jy, jx = np.mgrid[y:y + h, x:x + w]
            bend = {"rings": 26, "tape": 5, "mend": 12}.get(name, 3)
            jy = np.clip(jy + (drift[here] - 0.5) * bend, y, y + h - 1).astype(int)
            jx = np.clip(jx + (drift.T[here] - 0.5) * bend, x, x + w - 1).astype(int)
            cover[here], colour[here] = cover[jy, jx], colour[jy, jx]
            cover[here] *= 1 - worn_ * np.clip((0.42 * grime[here] + 0.26 * spots[here] + 0.32 * crumbs[here] - 0.45) * 12, 0, 1)
        colour = np.concatenate([colour, cover[..., None]], -1)
    save(folder / f"{sheet}.png", colour)
    save(folder / f"{sheet}_arm.png", arm(np.ones((SIZE, SIZE)), np.clip(roughness, 0.05, 1), metals))
    save(folder / f"{sheet}_normal.png", bumps(height, strength))


# --- Bending ------------------------------------------------------------------

def turn(yaw=0, pitch=0, roll=0):
    """Rotation: first roll around z, then pitch around x, then yaw around y, in degrees."""
    (cy, sy), (cp, sp), (cr, sr) = ((math.cos(math.radians(a)), math.sin(math.radians(a))) for a in (yaw, pitch, roll))
    return np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]]) @ np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]]) @ np.array([[cr, -sr, 0], [sr, cr, 0], [0, 0, 1]])


class Thing:
    """Collects the parts of one model. Faces look towards +z unless they are turned."""

    def __init__(self):
        self.parts, self.at, self.rot = [], np.zeros(3), np.eye(3)

    def place(self, x=0, y=0, z=0, yaw=0, pitch=0, roll=0):
        self.at, self.rot = np.array([x, y, z], float), turn(yaw, pitch, roll)
        return self

    def add(self, sheet, points, normals, uv, faces):
        self.parts.append((sheet, np.asarray(points, float) @ self.rot.T + self.at, np.asarray(normals, float) @ self.rot.T, np.asarray(uv, float), np.asarray(faces)))

    def sheet(self, sheet, name, w, h, mid=(0, 0, 0), yaw=0, pitch=0, roll=0, curl=0.0, corner=0.0):
        """A drawing on a leaf. `curl` lifts its lower edge, `corner` one of its corners (metres)."""
        n, m = 7, 6
        u, v = np.meshgrid(np.linspace(0, 1, m), np.linspace(0, 1, n))
        z = curl * v ** 2.2 + corner * np.clip(u + v - 1.2, 0, 1) ** 1.6 * 1.6
        points = np.stack([(u - 0.5) * w, (0.5 - v) * h, z], -1)
        du, dv = np.gradient(points, axis=1), np.gradient(points, axis=0)
        normals = np.cross(dv, du)
        normals /= np.linalg.norm(normals, axis=-1, keepdims=True)
        a = np.arange(n * m).reshape(n, m)
        a, b, c, d = a[:-1, :-1], a[:-1, 1:], a[1:, 1:], a[1:, :-1]
        x, y, pw, ph = AT[sheet, name]
        uv = np.stack([(x + 0.7 + u * (pw - 1.4)) / SIZE, (y + 0.7 + v * (ph - 1.4)) / SIZE], -1)
        rot = turn(yaw, pitch, roll)
        self.add(sheet, points.reshape(-1, 3) @ rot.T + mid, normals.reshape(-1, 3) @ rot.T, uv.reshape(-1, 2), np.stack([a, d, c, a, c, b], -1).reshape(-1, 3))

    def box(self, sheet, patch, size, mid=(0, 0, 0), yaw=0, pitch=0, roll=0, soft=0.002, front=None, top=None):
        """A block with rounded edges in one plain colour. `front` and `top` name a drawing instead."""
        half = np.array(size, float) / 2
        soft = min(soft, half.min() * 0.95)
        rot = turn(yaw, pitch, roll)
        for axis in range(3):
            for s in (-1, 1):
                i, j = (axis + 1) % 3, (axis + 2) % 3
                g = lambda h: np.array([-h, -(h - soft), h - soft, h])
                b, a = np.meshgrid(g(half[j]), g(half[i]))
                p = np.zeros((4, 4, 3))
                p[..., axis], p[..., i], p[..., j] = s * half[axis], a, b
                inner = np.clip(p, -(half - soft), half - soft)
                n = p - inner
                n /= np.linalg.norm(n, axis=-1, keepdims=True) + 1e-12
                points = inner + n * soft
                name = front if axis == 2 and s > 0 and front else top if axis == 1 and s > 0 and top else None
                where, picture = (sheet, f"_{patch}")
                if name:
                    where, picture = name
                x, y, w, h = AT[where, picture]
                if name and axis == 2:
                    u, v = p[..., 0] / size[0] + 0.5, 0.5 - p[..., 1] / size[1]
                elif name:
                    u, v = p[..., 0] / size[0] + 0.5, p[..., 2] / size[2] + 0.5
                else:
                    u, v = 0.2 + 0.6 * (a / half[i] * 0.5 + 0.5), 0.2 + 0.6 * (b / half[j] * 0.5 + 0.5)
                uv = np.stack([(x + 0.7 + u * (w - 1.4)) / SIZE, (y + 0.7 + v * (h - 1.4)) / SIZE], -1)
                k = np.arange(16).reshape(4, 4)
                k0, k1, k2, k3 = k[:-1, :-1], k[1:, :-1], k[1:, 1:], k[:-1, 1:]
                faces = np.stack([k0, k1, k2, k0, k2, k3] if s > 0 else [k0, k2, k1, k0, k3, k2], -1).reshape(-1, 3)
                self.add(where, points.reshape(-1, 3) @ rot.T + mid, n.reshape(-1, 3) @ rot.T, uv.reshape(-1, 2), faces)

    def lathe(self, sheet, patch, profile, mid=(0, 0, 0), sides=20, picture=None, pitch=0, yaw=0, roll=0):
        """Turned around the upright axis: (radius, height) from the bottom up. A picture runs once
        around it, to the right for whoever looks at it."""
        prof = np.array(profile, float)
        slope = np.gradient(prof, axis=0)
        a = np.linspace(0, 2 * math.pi, sides + 1)
        x, y, w, h = AT[sheet, picture or f"_{patch}"]
        points, normals, uv = [], [], []
        for (rad, high), (dr, dh) in zip(prof, slope):
            size = math.hypot(dr, dh) + 1e-9
            points.append(np.stack([rad * np.cos(a), np.full_like(a, high), rad * np.sin(a)], -1))
            normals.append(np.stack([dh / size * np.cos(a), np.full_like(a, -dr / size), dh / size * np.sin(a)], -1))
            v = 1 - (high - prof[0, 1]) / (prof[-1, 1] - prof[0, 1] + 1e-9)
            uv.append(np.stack([(x + 1 + (1 - a / (2 * math.pi) if picture else 0.5 + 0 * a) * (w - 2)) / SIZE, np.full_like(a, (y + 1 + (v if picture else 0.5) * (h - 2)) / SIZE)], -1))
        k = np.arange(len(prof) * (sides + 1)).reshape(len(prof), sides + 1)
        k0, k1, k2, k3 = k[:-1, :-1], k[1:, :-1], k[1:, 1:], k[:-1, 1:]
        rot = turn(yaw, pitch, roll)
        self.add(sheet, np.concatenate(points) @ rot.T + mid, np.concatenate(normals) @ rot.T, np.concatenate(uv), np.stack([k0, k1, k2, k0, k2, k3], -1).reshape(-1, 3))

    def cable(self, sheet, patch, points, thick=0.003):
        """A lead through a list of points."""
        pts = np.array(points, float)
        fine = np.concatenate([np.linspace(a, b, 5, endpoint=False) for a, b in zip(pts[:-1], pts[1:])] + [pts[-1:]])
        for _ in range(3):
            fine[1:-1] = (fine[:-2] + fine[1:-1] * 2 + fine[2:]) / 4
        x, y, w, h = AT[sheet, f"_{patch}"]
        ring = np.linspace(0, 2 * math.pi, 6)
        along = np.gradient(fine, axis=0)
        along /= np.linalg.norm(along, axis=-1, keepdims=True) + 1e-9
        side = np.cross(along, [0.31, 0.9, 0.17])
        side /= np.linalg.norm(side, axis=-1, keepdims=True) + 1e-9
        up = np.cross(side, along)
        n = side[:, None] * np.cos(ring)[None, :, None] + up[:, None] * np.sin(ring)[None, :, None]
        p = fine[:, None] + n * thick
        k = np.arange(p.shape[0] * 6).reshape(-1, 6)
        k0, k1, k2, k3 = k[:-1, :-1], k[1:, :-1], k[1:, 1:], k[:-1, 1:]
        self.add(sheet, p.reshape(-1, 3), n.reshape(-1, 3), np.full((p.shape[0] * 6, 2), [(x + w / 2) / SIZE, (y + h / 2) / SIZE]), np.stack([k0, k2, k1, k0, k3, k2], -1).reshape(-1, 3))


# --- Things on a desk. Whoever works there sits in front, towards +z ------------

def screen(k, picture, x, z, yaw=0, wide=0.56, high=0.17, lean=-4):
    """A flat screen on its foot."""
    tall = wide * 0.625
    k.place(x, 0, z, yaw)
    k.box("screen", "case", (0.22, 0.012, 0.17), (0, 0.006, -0.02), soft=0.005)
    k.box("screen", "case", (0.045, high + 0.12, 0.022), (0, (high + 0.12) / 2, -0.05), soft=0.006)
    c, s = math.cos(math.radians(lean)), math.sin(math.radians(lean))
    k.box("screen", "back", (wide * 0.5, tall * 0.55, 0.03), (0, high + tall / 2, -0.03), pitch=lean, soft=0.012)
    k.box("screen", "case", (wide + 0.018, tall + 0.022, 0.02), (0, high + tall / 2, -0.006), pitch=lean, soft=0.005)
    k.sheet("screen", picture, wide, tall, (0, high + tall / 2 + 0.0046 * -s, -0.006 + 0.0105 * c), pitch=lean)
    k.cable("desk", "black", [(0.02, high + 0.06, -0.05), (0.03, 0.05, -0.07), (0.1, 0.004, -0.12), (0.2, 0.004, -0.17)], 0.0035)


def typing(k, x, z, yaw=0, mouse=0.33, up=False):
    k.place(x, 0, z, yaw)
    if up:  # put away, leaning against the screen
        k.box("desk", "black", (0.44, 0.146, 0.02), (0, 0.075, 0), pitch=-16, soft=0.004, front=("desk", "keyboard"))
        return
    k.box("desk", "black", (0.44, 0.018, 0.146), (0, 0.013, 0), pitch=3, soft=0.004, top=("desk", "keyboard"))
    k.cable("desk", "black", [(-0.1, 0.012, -0.07), (-0.12, 0.004, -0.13), (-0.05, 0.004, -0.24)], 0.002)
    k.box("desk", "dark", (0.23, 0.003, 0.19), (mouse, 0.0015, 0.01), yaw=-4, soft=0.001, top=("desk", "pad"))
    k.box("desk", "black", (0.058, 0.032, 0.1), (mouse + 0.02, 0.018, 0.01), yaw=8, soft=0.014)
    k.cable("desk", "black", [(mouse + 0.03, 0.02, -0.04), (mouse, 0.006, -0.12), (mouse - 0.12, 0.004, -0.2)], 0.0018)


def telephone(k, x, z, yaw=0, off=False):
    k.place(x, 0, z, yaw, 0)
    k.box("desk", "dark", (0.19, 0.05, 0.22), (0, 0.032, 0), pitch=9, soft=0.012, top=("desk", "phone"))
    if off:  # nobody has put the receiver back
        k.place(x + 0.02, 0, z + 0.2, yaw + 74)
    k.box("desk", "black", (0.045, 0.028, 0.2), (-0.066, 0.076 if not off else 0.03, 0.0), pitch=9 if not off else 0, soft=0.012)
    for e in (-1, 1):
        k.box("desk", "black", (0.056, 0.036, 0.056), (-0.066, (0.066 if not off else 0.02) - e * 0.0125 * (not off), e * 0.078), soft=0.016)
    if not off:
        k.cable("desk", "black", [(-0.066, 0.055, 0.1), (-0.11, 0.01, 0.12), (-0.13, 0.006, 0.05), (-0.11, 0.01, -0.03)], 0.0035)


def mug(k, x, z, yaw=0, picture=None, patch="white", full=True):
    k.place(x, 0, z, yaw)
    k.lathe("desk", patch, [(0.03, 0), (0.037, 0.002), (0.039, 0.01), (0.04, 0.05), (0.04, 0.094)], picture=picture)
    k.lathe("desk", patch, [(0.04, 0.094), (0.0385, 0.097), (0.037, 0.094), (0.036, 0.05), (0.034, 0.012), (0, 0.01)])
    if full:
        k.lathe("desk", "coffee", [(0.036, 0.05), (0, 0.05)])
    k.cable("desk", patch, [(0.038, 0.078, 0), (0.06, 0.076, 0), (0.068, 0.05, 0), (0.058, 0.026, 0), (0.038, 0.022, 0)], 0.0048)


def pile(k, names, x, z, yaw=0, thick=0.02, seed=1):
    """A stack of paper with the last sheets lying askew on it."""
    rng = random.Random(seed)
    k.place(x, 0, z, yaw)
    k.box("desk", "edge", (0.208, thick, 0.294), (0, thick / 2, 0), soft=0.001, front=("desk", "stack"))
    for i, name in enumerate(names):
        w, h = PAPER[name][:2]
        s = 0.297 / 212
        k.sheet("paper", name, w * s, h * s, (rng.uniform(-0.02, 0.02) * (i + 1), thick + 0.0015 + i * 0.0022, rng.uniform(-0.02, 0.02) * (i + 1)), pitch=-90, yaw=rng.uniform(-14, 14) * (i + 1) * 0.6, corner=0.006)


def leaf(k, name, x, y, z, yaw=0, scale=1.0, corner=0.004):
    w, h = PAPER[name][:2]
    s = 0.297 / 212 * scale
    k.place(x, y, z).sheet("paper", name, w * s, h * s, yaw=yaw, pitch=-90, corner=corner)


def blotting(k, x, z, yaw=0):
    k.place(x, 0, z, yaw).box("desk", "edge", (0.56, 0.006, 0.38), (0, 0.003, 0), soft=0.001, top=("desk", "blotter"))


def folders(k, x, z, yaw=0, n=5, seed=3):
    rng, y = random.Random(seed), 0
    for i in range(n):
        thick = rng.uniform(0.012, 0.035)
        k.place(x + rng.uniform(-0.02, 0.02), y, z + rng.uniform(-0.02, 0.02), yaw + rng.uniform(-9, 9))
        k.box("desk", "edge", (0.214, thick, 0.3), (0, thick / 2, 0), soft=0.001, front=("desk", "stack"))
        for h in (0, thick):
            k.box("desk", ["beige", "blue", "beige", "red", "beige"][(i + seed) % 5], (0.236, 0.0018, 0.316), (0.004, h + 0.001, 0), soft=0.0006)
        y += thick + 0.003


def frame(k, name, x, z, yaw=0):
    k.place(x, 0, z, yaw, -14)
    k.box("desk", "black", (0.15, 0.115, 0.012), (0, 0.06, 0), soft=0.003)
    k.sheet("paper", name, 0.128, 0.096, (0, 0.06, 0.0066))


def adding(k, x, z, yaw=0):
    k.place(x, 0, z, yaw).box("desk", "black", (0.09, 0.02, 0.15), (0, 0.012, 0), pitch=5, soft=0.005, top=("desk", "calculator"))


def desk_a():
    """Somebody tidy, with a family."""
    k = Thing()
    blotting(k, 0.02, 0.17, 1)
    screen(k, "ledger", 0.04, -0.17, -3)
    typing(k, 0.0, 0.15, 1)
    telephone(k, -0.62, 0.0, 14)
    mug(k, 0.5, -0.06, 30, "mug")
    pile(k, ["invoice", "memo_b"], 0.74, 0.08, -8, 0.03, 1)
    frame(k, "photo_b", -0.44, -0.27, 16)
    frame(k, "photo_c", 0.52, -0.29, -22)
    adding(k, -0.4, 0.2, 12)
    leaf(k, "note_a", -0.31, 0.007, 0.31, 9, 0.75)
    return k


def desk_b():
    """Two screens, no order."""
    k = Thing()
    screen(k, "viewer", -0.29, -0.17, 13)
    screen(k, "mail", 0.32, -0.18, -11, 0.5)
    typing(k, 0.03, 0.17, -3)
    pile(k, ["list", "contract", "memo_a"], -0.7, 0.1, 9, 0.045, 5)
    mug(k, 0.66, 0.1, 200, patch="red")
    mug(k, 0.77, -0.02, 80, patch="blue", full=False)
    telephone(k, 0.8, -0.24, -16)
    leaf(k, "crayon", 0.52, 0.002, 0.28, -14, 0.8)
    leaf(k, "note_c", -0.36, 0.002, 0.24, -9, 0.75)
    leaf(k, "envelope", -0.62, 0.052, 0.12, 26, 0.9)
    return k


def desk_c():
    """More files than table."""
    k = Thing()
    blotting(k, -0.02, 0.19, -2)
    screen(k, "locked", -0.06, -0.19, 6)
    typing(k, 0.0, 0.2, 3, 0.32)
    folders(k, 0.64, -0.22, 4, 7, 2)
    folders(k, -0.7, -0.16, -7, 4, 6)
    pile(k, ["contract", "invoice"], -0.62, 0.23, 14, 0.012, 8)
    telephone(k, 0.6, 0.08, -20, off=True)
    k.place()
    mug(k, -0.36, -0.06, 120, patch="green")
    adding(k, 0.35, -0.12, -20)
    return k


def desk_d():
    """Nobody has worked here since the summer."""
    k = Thing()
    screen(k, "_dark", 0.1, -0.12, 28)
    typing(k, 0.12, -0.02, 28, up=True)
    folders(k, -0.62, 0.02, 3, 3, 9)
    leaf(k, "memo_b", 0.5, 0.002, 0.18, 12, 1, 0.02)
    leaf(k, "newspaper", -0.18, 0.002, 0.22, -7, 1.3, 0.014)
    k.cable("desk", "black", [(0.3, 0.004, -0.3), (0.5, 0.004, -0.2), (0.7, 0.004, -0.28), (0.86, 0.004, -0.1)], 0.004)
    return k


def trays(k, x, z, yaw=0, n=3):
    """Letter trays, one above the other, each a little fuller."""
    for i in range(n):
        y = i * 0.075
        k.place(x, y, z, yaw + i * 0.8)
        k.box("desk", "dark", (0.26, 0.004, 0.33), (0, 0.004, 0), soft=0.001)
        for e in (-1, 1):
            k.box("desk", "dark", (0.004, 0.045, 0.33), (e * 0.128, 0.025, 0), soft=0.001)
            k.box("desk", "dark", (0.008, 0.075, 0.008), (e * 0.126, 0.04, -0.15), soft=0.001)
            k.box("desk", "dark", (0.008, 0.075, 0.008), (e * 0.126, 0.04, 0.12), soft=0.001)
        k.box("desk", "dark", (0.26, 0.045, 0.004), (0, 0.025, -0.163), soft=0.001)
        thick = [0.034, 0.018, 0.008][i % 3]
        k.box("desk", "edge", (0.208, thick, 0.294), (0.006, 0.007 + thick / 2, 0.012), yaw=1.5, soft=0.001, front=("desk", "stack"))
        name = ["invoice", "list", "contract"][i % 3]
        k.sheet("paper", name, 0.21, 0.297, (0.01, 0.0095 + thick, 0.02), pitch=-90, yaw=4 - i * 3, corner=0.01)


def desk_e():
    """All day long paper comes from the left and leaves to the right."""
    k = Thing()
    trays(k, -0.68, -0.13, 6)
    trays(k, 0.66, -0.15, -5, 2)
    blotting(k, 0.0, 0.14, 2)
    pile(k, ["invoice", "contract", "list"], -0.33, 0.16, 6, 0.05, 11)
    pile(k, ["memo_a"], 0.37, 0.14, -9, 0.024, 12)
    adding(k, 0.62, 0.2, -12)
    screen(k, "ledger", 0.0, -0.2, 0, 0.42, 0.15)
    mug(k, -0.62, 0.26, 200, patch="blue")
    leaf(k, "note_e", 0.2, 0.002, 0.3, 14, 0.75)
    return k


def desk_f():
    """Packed on a Friday, collected by nobody."""
    k = Thing()
    k.place(-0.28, 0, 0.0, 14)
    for e in (-1, 1):
        k.box("files", "board", (0.42, 0.26, 0.006), (0, 0.13, e * 0.15), soft=0.001)
        k.box("files", "board", (0.006, 0.26, 0.3), (e * 0.21, 0.13, 0), soft=0.001)
        k.box("files", "board", (0.42, 0.005, 0.14), (0, 0.262, e * 0.215), pitch=e * 24, soft=0.001)
    k.box("files", "board", (0.42, 0.006, 0.3), (0, 0.004, 0), soft=0.001)
    # What was hers: the picture, the mug, last year's calendar, a plant that did not wait.
    c, s = math.cos(math.radians(14)), math.sin(math.radians(14))
    for name, u, h, v, a in (("photo_b", 0.08, 0.2, 0.05, 30), ("calendar", -0.07, 0.17, -0.06, -8)):
        w, tall = PAPER[name][:2]
        z = 0.24 / tall * (1 if name == "calendar" else 0.55)
        k.place(-0.28 + u * c + v * s, h, -u * s + v * c, 14 + a, -18).box("desk", "black", (w * z + 0.02, tall * z + 0.02, 0.01), soft=0.002)
        k.sheet("paper", name, w * z, tall * z, (0, 0, 0.0056))
    k.place(-0.4, 0.16, 0.08, 40)
    k.lathe("desk", "red", [(0.03, 0), (0.039, 0.01), (0.04, 0.094), (0.037, 0.09), (0.036, 0.02), (0, 0.015)], pitch=24)
    screen(k, "_dark", 0.42, -0.1, -32, 0.5)
    leaf(k, "memo_b", 0.3, 0.002, 0.24, -20, 1, 0.012)
    k.place()
    k.cable("desk", "black", [(0.1, 0.004, -0.34), (0.2, 0.004, -0.2), (0.5, 0.004, -0.3), (0.78, 0.004, -0.12), (0.86, 0.004, 0.1)], 0.004)
    telephone(k, 0.72, 0.16, -28, off=True)
    return k


def meeting():
    """The middle of a long table after a long meeting: a telephone for eight, cups, paper."""
    k = Thing()
    for a in (90, 210, 330):
        k.place(0, 0, 0, a).box("desk", "black", (0.06, 0.03, 0.17), (0, 0.022, 0.08), pitch=6, soft=0.012)
    k.place().lathe("desk", "dark", [(0.085, 0), (0.092, 0.012), (0.08, 0.042), (0.05, 0.05), (0, 0.051)], sides=24)
    k.sheet("desk", "calculator", 0.05, 0.07, (0, 0.0518, 0), pitch=-90)
    k.cable("desk", "black", [(0, 0.012, -0.09), (0.05, 0.004, -0.2), (-0.06, 0.004, -0.34), (0.02, 0.004, -0.5)], 0.004)
    pile(k, ["plan"], 0.2, 0.42, 20, 0.004, 3)
    pile(k, ["contract", "memo_a"], -0.3, -0.42, 160, 0.012, 4)
    leaf(k, "list", 0.36, 0.002, -0.3, -70, 1, 0.012)
    leaf(k, "note_d", -0.24, 0.002, 0.32, 25, 0.75)
    for x, z, p, full in ((0.3, 0.1, "white", False), (-0.33, 0.12, "white", True), (0.26, -0.55, "blue", False)):
        mug(k, x, z, x * 900, patch=p, full=full)
    return k


SHELF = [0.14 + i * 0.42 for i in range(5)]  # the boards of a rolling shelf, as in look_offices.rs


def block(k, side, front, size, mid, lean=0):
    """A box of which only the front has a drawing. It stands in a row, so it needs no round edges."""
    w, h, d = np.array(size) / 2
    rot = turn(roll=lean)
    x, y, pw, ph = AT["files", front]
    faces = [(front, [(-w, -h, d), (w, -h, d), (w, h, d), (-w, h, d)], (0, 0, 1)), (side, [(-w, h, d), (w, h, d), (w, h, -d), (-w, h, -d)], (0, 1, 0)),
             (side, [(-w, -h, -d), (-w, -h, d), (-w, h, d), (-w, h, -d)], (-1, 0, 0)), (side, [(w, -h, d), (w, -h, -d), (w, h, -d), (w, h, d)], (1, 0, 0))]
    for name, corners, n in faces:
        x, y, pw, ph = AT["files", name]
        a, b = (0.0, 1.0) if name == front else (0.2, 0.8)
        uv = [((x + 1 + u * (pw - 2)) / SIZE, (y + 1 + v * (ph - 2)) / SIZE) for u, v in ((a, b), (b, b), (b, a), (a, a))]
        k.add("files", np.array(corners) @ rot.T + mid, np.tile(np.array(n, float) @ rot.T, (4, 1)), uv, [(0, 1, 2), (0, 2, 3)])


def files(seed):
    """What stands on the five boards of one bay: two metres of other people's lives."""
    def make():
        k, rng = Thing(), random.Random(seed)
        for i, foot in enumerate(SHELF):
            x, row = -0.99, 0
            while x < 0.9:
                kind = rng.random()
                if kind < 0.1:  # somebody has taken this one out
                    x += rng.uniform(0.07, 0.3)
                    continue
                run = rng.randint(2, 7)
                boxes = kind > 0.52
                for _ in range(run):
                    w, h, d = (rng.uniform(0.105, 0.125), 0.27, 0.29) if boxes else (rng.choice([0.08, 0.08, 0.052]), 0.318, 0.285)
                    if x + w > 0.99:
                        break
                    lean = 0
                    if rng.random() < 0.06 and not boxes:
                        lean = rng.uniform(5, 11)
                        x += 0.05
                    z = rng.uniform(-0.012, 0.004) + (0.035 if rng.random() < 0.07 else 0)
                    front = f"carton{rng.randrange(6)}" if boxes else f"spine{(row * 5 + rng.randrange(3)) % 12}"
                    block(k, "_board" if boxes else "_inner", front, (w - 0.002, h, d), (x + w / 2, foot + h / 2 + 0.001, z), lean)
                    x += w
                    row += 1
                x += rng.uniform(0, 0.012)
            # Loose files lie on top of the row.
            if rng.random() < 0.6 and i < 5:
                k.box("files", "board", (0.3, 0.02, 0.24), (rng.uniform(-0.7, 0.7), foot + 0.33, 0.01), yaw=rng.uniform(-12, 12), soft=0.002)
        return k
    return make


def coat(tone, front):
    """It hangs by its loop, so the shoulders droop and the hem is wide."""
    def make():
        k = Thing().place(0, 0.51, 0)
        t0 = np.array([0, 0.03, 0.08, 0.16, 0.3, 0.5, 0.75, 1.0])
        wide = np.interp(np.linspace(0, 1, 26), t0, [0.035, 0.075, 0.125, 0.165, 0.175, 0.18, 0.2, 0.225])
        deep = np.interp(np.linspace(0, 1, 26), t0, [0.028, 0.042, 0.055, 0.062, 0.062, 0.06, 0.066, 0.075])
        a = np.linspace(0, 2 * math.pi, 57)
        s = np.linspace(0, 1, 26)[:, None]
        fold = 1 + (0.05 + 0.2 * s ** 1.4) * np.sin(9 * a + 1.3 * np.sin(4 * s)) * 0.5 + 0.09 * s * np.sin(4 * a + 2)
        x = wide[:, None] * np.cos(a) * (1 + 0.05 * s * np.sin(7 * a))
        z = deep[:, None] * np.sin(a) * fold + 0.075
        y = -1.02 * s + 0.012 * s * np.cos(3 * a)
        p = np.stack([x, y + 0 * x, z], -1)
        du, dv = np.gradient(p, axis=1), np.gradient(p, axis=0)
        n = np.cross(du, dv)
        n /= np.linalg.norm(n, axis=-1, keepdims=True) + 1e-9
        n *= np.sign((n * np.stack([np.cos(a) + 0 * s, 0 * x, np.sin(a) + 0 * s], -1)).sum(-1, keepdims=True) + 1e-9)
        fx, fy, fw, fh = AT["files", front]
        bx, by, bw, bh = AT["files", tone]
        ahead = np.sin(a) > -0.05
        u = np.where(ahead, fx + (0.5 + 0.48 * np.cos(a)) * fw, bx + (0.5 + 0.45 * np.cos(a)) * bw) + 0 * s
        v = np.where(ahead, fy + (0.01 + 0.98 * s) * fh, by + (0.02 + 0.96 * s) * bh)
        g = np.arange(26 * 57).reshape(26, 57)
        q = np.stack([g[:-1, :-1], g[1:, :-1], g[1:, 1:], g[:-1, :-1], g[1:, 1:], g[:-1, 1:]], -1).reshape(-1, 3)
        k.add("files", p.reshape(-1, 3), n.reshape(-1, 3), np.stack([u, v], -1).reshape(-1, 2) / SIZE, q[:, ::-1])
        for e in (-1, 1):  # sleeves
            m = 15
            h = np.linspace(0, 1, m)[:, None]
            b = np.linspace(0, 2 * math.pi, 17)
            rad = 0.058 - 0.012 * h + 0.004 * np.sin(h * 21 + e) * h
            cx, cy, cz = e * (0.14 + 0.075 * np.sin(h * 1.5)), -0.1 - 0.62 * h, 0.075 + 0.03 * h ** 2 + 0.01 * np.sin(h * 5)
            p = np.stack([cx + rad * 0.8 * np.cos(b), cy + 0 * b, cz + rad * np.sin(b)], -1)
            n = np.stack([np.cos(b) + 0 * h, 0 * h * b, np.sin(b) + 0 * h], -1)
            g = np.arange(m * 17).reshape(m, 17)
            q = np.stack([g[:-1, :-1], g[1:, :-1], g[1:, 1:], g[:-1, :-1], g[1:, 1:], g[:-1, 1:]], -1).reshape(-1, 3)
            uv = np.stack([bx + (0.1 + 0.8 * (np.cos(b) * 0.5 + 0.5)) * bw + 0 * h, by + (0.05 + 0.9 * h) * bh + 0 * b], -1) / SIZE
            k.add("files", p.reshape(-1, 3), n.reshape(-1, 3), uv.reshape(-1, 2), q[:, ::-1])
        return k
    return make


def reams():
    """Paper that nobody has printed on yet."""
    k, rng, y = Thing(), random.Random(4), 0
    for i in range(6):
        k.place(rng.uniform(-0.008, 0.008) + (0.24 if i > 3 else 0), y if i != 4 else 0, rng.uniform(-0.01, 0.01), rng.uniform(-3, 3))
        y = 0 if i == 4 else y
        k.box("files", "inner", (0.214, 0.052, 0.3), (0, 0.027, 0), soft=0.004, front=("files", f"ream{i % 4 // 2}"))
        y += 0.0535
    return k


def shred():
    """Boxes with lids, stacked where the shredder will come one day."""
    k, rng = Thing(), random.Random(12)
    for layer, (rows, gone) in enumerate((((-0.225, 0.225), ()), ((-0.225, 0.225), (6,)), ((-0.2,), (0, 3)))):
        for i, (x, z) in enumerate((x, z) for z in rows for x in (-0.63, -0.21, 0.21, 0.63)):
            if i in gone:
                continue
            k.place(x + rng.uniform(-0.012, 0.012), layer * 0.277, z + rng.uniform(-0.015, 0.02), (180 if z < 0 and layer < 2 else 0) + rng.uniform(-3.5, 3.5) * (1 + layer))
            k.box("files", "board", (0.395, 0.272, 0.405), (0, 0.136, 0), soft=0.004, front=("files", f"crate{rng.randrange(3)}"))
            k.box("files", "board", (0.403, 0.072, 0.413), (0, 0.238, 0), soft=0.004)
    return k


def folded(k, patch, w, h, d, mid, yaw=0):
    """One piece of clothing in a pile: a round fold in front, open edges behind."""
    side = np.array([(-d / 2, h * 0.94), (d / 2 - h * 0.6, h), (d / 2 - h * 0.12, h * 0.82), (d / 2, h * 0.5), (d / 2 - h * 0.12, h * 0.16), (d / 2 - h * 0.6, 0.0), (-d / 2, 0.0)])
    tilt = np.array([(-0.2, 1.0), (0.12, 1.0), (0.75, 0.66), (1.0, 0.0), (0.75, -0.66), (0.2, -1.0), (-1.0, -0.2)])
    tilt /= np.linalg.norm(tilt, axis=1, keepdims=True)
    n = len(side)
    points = np.concatenate([np.stack([np.full(n, x), side[:, 1], side[:, 0]], -1) for x in (-w / 2, w / 2)])
    normals = np.concatenate([np.stack([np.zeros(n), tilt[:, 1], tilt[:, 0]], -1)] * 2)
    x, y, pw, ph = AT["files", patch]
    along = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(side, axis=0), axis=1))])
    uv = np.concatenate([np.stack([np.full(n, (x + 4 + u * (pw - 8)) / SIZE), (y + 4 + along / 0.75 * (ph - 8)) / SIZE], -1) for u in (0.05, 0.05 + min(0.9, w / 0.42))])
    i = np.arange(n - 1)
    faces = np.concatenate([np.stack([i, i + 1, n + i + 1], -1), np.stack([i, n + i + 1, n + i], -1)])
    rot = turn(yaw)
    k.add("files", points @ rot.T + mid, normals @ rot.T, uv, faces)
    for s in (0, 1):
        cap = points[s * n:(s + 1) * n]
        out = np.tile([(-1.0, 0, 0), (1.0, 0, 0)][s], (n, 1))
        fan = np.array([[0, j, j + 1] if s else [0, j + 1, j] for j in range(1, n - 1)])
        k.add("files", cap @ rot.T + mid, out @ rot.T, uv[s * n:(s + 1) * n], fan[:, ::-1])


def linen(seed):
    """Clothes for the guards on four boards of a shelf: folded once, taken out in a hurry ever since."""
    def make():
        k, rng = Thing(), random.Random(seed)
        for level, y in enumerate((0.142, 0.622, 1.102, 1.582)):
            for slot, x in enumerate((-0.38, 0.0, 0.38)):
                if level == 3 and slot == seed % 3:
                    continue  # helmets
                patch, high = f"linen{rng.choice((0, 1, 1, 2, 2, 0, 3))}", rng.uniform(0.020, 0.034)
                top, h = rng.randint(1, 9), 0.0
                for _ in range(top):
                    k.place()
                    folded(k, patch, rng.uniform(0.29, 0.33), high * 1.04, rng.uniform(0.40, 0.48), (x + rng.uniform(-0.014, 0.014), y + h, rng.uniform(-0.03, 0.03)), rng.uniform(-5, 5))
                    h += high * rng.uniform(0.92, 1.0)
                if rng.random() < 0.45:  # and one that was only thrown there
                    folded(k, f"linen{rng.randrange(3)}", 0.27, 0.045, 0.36, (x + 0.02, y + h, 0.05), rng.uniform(-40, 40))
                if slot != 1:
                    k.place(x, y - 0.036, 0.334).sheet("files", f"card{rng.randrange(3)}", 0.075, 0.034, (0, 0, 0.002))
        k.place()
        x = (-0.38, 0.0, 0.38)[seed % 3]
        for dx, dz, yaw in ((-0.02, 0.12, 14), (0.02, -0.17, -20)):
            k.lathe("desk", "dark", [(0.118, 0.0), (0.132, 0.03), (0.137, 0.10), (0.130, 0.16), (0.104, 0.215), (0.055, 0.248), (0.0, 0.255)], (x + dx, 1.582, dz), 16, yaw=yaw)
            k.lathe("desk", "glass", [(0.137, 0.075), (0.1405, 0.08), (0.1405, 0.135), (0.137, 0.14)], (x + dx, 1.582, dz + 0.004), 16)
        return k
    return make


def card(i):
    """A card in a steel frame."""
    def make():
        k = Thing()
        k.box("desk", "steel", (0.27, 0.185, 0.008), (0, 0, 0.004), soft=0.002)
        k.sheet("files", f"card{i}", 0.246, 0.164, (0, 0, 0.0086))
        return k
    return make


def pin(k, x, y, z, patch):
    k.lathe("desk", patch, [(0.0045, 0), (0.0045, 0.006), (0.0025, 0.008), (0.005, 0.014), (0, 0.015)], (x, y, z), 8, pitch=90)


def pinned(papers, seed):
    """Paper on a cloth wall: every leaf hangs from its own pin and lifts at the bottom."""
    k, rng = Thing(), random.Random(seed)
    for i, (name, x, y, s) in enumerate(papers):
        w, h = PAPER[name][:2]
        s *= 0.297 / 212
        z = 0.002 + 0.0012 * i
        k.place(x, y, z, roll=rng.uniform(-4, 4))
        k.sheet("paper", name, w * s, h * s, curl=rng.uniform(0.004, 0.02), corner=rng.uniform(0, 0.02))
        pin(k, 0, h * s / 2 - 0.012, 0.0, rng.choice(["red", "blue", "steel", "green"]))
    return k


def pinned_a():
    return pinned([("calendar", -0.62, 0.05, 1.0), ("memo_b", -0.34, 0.02, 1), ("note_a", -0.16, 0.12, 1), ("note_c", -0.05, 0.06, 1), ("photo_a", 0.13, 0.08, 1), ("crayon", 0.46, 0.04, 1.05), ("note_e", 0.72, -0.05, 1)], 3)


def pinned_b():
    return pinned([("asbuilt", -0.45, 0.04, 1.15), ("list", -0.08, 0.0, 1), ("note_b", 0.12, 0.12, 1), ("note_d", 0.2, -0.02, 1), ("photo_b", 0.4, 0.1, 1), ("photo_c", 0.45, -0.05, 1), ("flyer", 0.68, 0.0, 1)], 7)


def pinned_c():
    return pinned([("memo_a", -0.4, 0.03, 1), ("rota", -0.08, 0.05, 1.1), ("note_f", 0.2, 0.1, 1), ("contract", 0.42, 0.0, 1)], 11)


# --- Things on walls: the middle of their back is the origin ---------------------

def panel(sheet, name, w, h, deep, patch, rim=0.012, where=None):
    k = Thing()
    k.box(sheet, patch, (w + rim * 2, h + rim * 2, deep), (0, 0, deep / 2), soft=0.004)
    k.sheet(where or sheet, name, w, h, (0, 0, deep + 0.0008))
    return k


def white_board():
    k, (w, h) = panel("board", "white", 2.2, 1.034, 0.018, "tray", 0.0), (2.2, 1.034)
    for s in (-1, 1):
        k.box("board", "alu", (w + 0.05, 0.028, 0.03), (0, s * h / 2, 0.015), soft=0.006)
        k.box("board", "alu", (0.028, h, 0.03), (s * w / 2, 0, 0.015), soft=0.006)
    k.box("board", "alu", (0.7, 0.012, 0.075), (0.2, -h / 2 - 0.012, 0.05), soft=0.004)
    for i, x in enumerate((-0.02, 0.1, 0.27)):
        k.box("board", "pen", (0.018, 0.018, 0.13), (x + 0.1, -h / 2 + 0.004, 0.055), yaw=80 + i * 14, soft=0.008)
    k.box("board", "tray", (0.13, 0.035, 0.05), (0.46, -h / 2 + 0.012, 0.05), yaw=5, soft=0.008)
    return k


def cork_board():
    k, (w, h) = panel("board", "cork", 1.24, 0.88, 0.014, "tray", 0.0), (1.24, 0.88)
    for s in (-1, 1):
        k.box("board", "alu", (w + 0.04, 0.024, 0.024), (0, s * h / 2, 0.012), soft=0.005)
        k.box("board", "alu", (0.024, h, 0.024), (s * w / 2, 0, 0.012), soft=0.005)
    return k


def floor_directory():
    k = panel("sign", "directory", 0.62, 1.386, 0.03, "black", 0.008)
    for s in (-1, 1):
        k.box("sign", "bronze", (0.012, 1.42, 0.04), (s * 0.324, 0, 0.02), soft=0.003)
    return k


def menu_board():
    k = panel("sign", "menu", 2.0, 0.75, 0.09, "black", 0.02)
    for x in (-0.7, 0.7):  # hung from the wall by two arms
        k.box("sign", "steel", (0.03, 0.03, 0.02), (x, 0.39, 0.03), soft=0.003)
    return k


def exit_box():
    k = panel("sign", "exit", 0.36, 0.18, 0.07, "steel", 0.008)
    k.cable("desk", "black", [(0.12, 0.09, 0.03), (0.13, 0.2, 0.02), (0.13, 0.4, 0.01)], 0.005)
    return k


def fire_plan():
    return panel("desk", "plan", 0.42, 0.297, 0.012, "dark", 0.012, "paper")


def paper_broken():
    k = Thing()
    k.sheet("paper", "broken", 0.297, 0.21, (0, 0, 0.002), curl=0.012, corner=0.02)
    return k


def vault_wall():
    k = panel("vault", "vault", 1.44, 2.25, 0.03, "brass", 0.02)
    # Two of the doors stand open.
    for x, y, a in ((-0.16, 0.45, 118), (0.4, -0.22, 74)):
        k.place(x, y, 0.032, a).box("vault", "brass", (0.27, 0.21, 0.008), (0.135, 0, 0), soft=0.002)
    return k


def lockers():
    """Four doors, one of them ajar."""
    k = Thing()
    w, h, d = 0.38, 1.86, 0.46
    k.box("vault", "grey", (w * 4 + 0.02, h + 0.03, d - 0.03), (0, 0.06 + h / 2, -0.015 + d / 2 - d / 2), soft=0.004)
    k.box("vault", "grey", (w * 4 - 0.04, 0.06, d - 0.08), (0, 0.03, 0), soft=0.003)
    for i in range(4):
        x = (i - 1.5) * w
        if i == 2:
            k.place(x - w / 2 + 0.01, 0.06 + h / 2, d / 2 - 0.012, -38).box("vault", "grey", (w - 0.012, h - 0.02, 0.016), (w / 2, 0, 0), soft=0.003, front=("vault", "locker"))
            k.place()
        else:
            k.place().box("vault", "grey", (w - 0.012, h - 0.02, 0.016), (x, 0.06 + h / 2, d / 2 - 0.022), soft=0.003, front=("vault", "locker"))
            k.sheet("vault", ["okafor", "reyes", "sato", "brandt"][i], 0.14, 0.05, (x, 1.545, d / 2 - 0.0125), roll=[0, 1, 0, -2][i])
        if i in (1, 3):
            k.sheet("vault", ["", "no", "", "cat"][i], 0.13, 0.09, (x + 0.02 * i, 1.24 + 0.03 * i, d / 2 - 0.0125), roll=-8 + i * 5)
    return k


def camera_wall():
    """Twelve screens on rails, bought in three different years."""
    k, rng = Thing(), random.Random(6)
    for y in (-0.42, 0.0, 0.42):
        k.box("screen", "case", (2.5, 0.04, 0.03), (0, y, 0.02), soft=0.004)
    for x in (-0.95, 0.0, 0.95):
        k.box("screen", "case", (0.04, 1.3, 0.03), (x, 0, 0.012), soft=0.004)
    for i in range(12):
        x, y = (i % 4 - 1.5) * 0.625, (1 - i // 4) * 0.47
        k.place(x, y, 0.08, rng.uniform(-3, 3), rng.uniform(2, 6))
        k.box("screen", "back", (0.3, 0.2, 0.05), (0, 0, -0.03), soft=0.01)
        k.box("screen", "case", (0.6, 0.45, 0.03), soft=0.006)
        k.sheet("cameras", f"cam{i}", 0.565, 0.42, (0, 0, 0.0158))
        k.cable("desk", "black", [(rng.uniform(-0.1, 0.1), -0.16, -0.04), (rng.uniform(-0.2, 0.2), -0.32, -0.05), (rng.uniform(-0.1, 0.1), -0.55, -0.05)], 0.004)
    return k


def xray_screen():
    k = Thing()
    screen(k, "xray", 0, 0, 0, 0.42, 0.12, -10)
    return k


def magazines():
    k = Thing()
    leaf(k, "cover_a", -0.2, 0.004, 0.03, 12, 1.15, 0.012)
    leaf(k, "cover_b", -0.06, 0.009, -0.02, -8, 1.15, 0.02)
    leaf(k, "newspaper", 0.24, 0.003, 0.0, 22, 1.5, 0.01)
    leaf(k, "brochure", 0.03, 0.013, 0.05, 35, 0.9, 0.02)
    leaf(k, "brochure", 0.42, 0.007, 0.08, -12, 0.9, 0.02)
    return k


def forms():
    """Consent forms, and a stand with brochures."""
    k = Thing()
    pile(k, ["contract", "contract"], -0.2, 0.0, 6, 0.03, 4)
    for i in range(3):
        k.place(0.12 + i * 0.12, 0, 0, 0, -16).box("desk", "glass", (0.112, 0.16, 0.03), (0, 0.08, 0), soft=0.002)
        k.sheet("paper", "brochure" if i != 1 else "flyer", 0.1, 0.212, (0, 0.13, 0.0165 - 0.012), curl=0.0)
    return k


def lane_sign():
    """The light box over the gates: three fields on rods. The rod of the last one has come loose."""
    k, wide, high, deep = Thing(), 1.74, 0.34, 0.19
    for i, x in enumerate((-1.765, 0.0, 1.765)):
        k.place(x, -0.03 if i == 2 else 0, 0, 0, 0, (0.15, -0.1, -2.1)[i])
        k.box("stand", "case", (wide, high, deep), soft=0.006)
        for s in (-1, 1):
            k.box("stand", "shell", (wide + 0.006, 0.02, deep + 0.012), (0, s * (high / 2 - 0.008), 0), soft=0.004)
            k.box("stand", "shell", (0.02, high + 0.004, deep + 0.012), (s * (wide / 2 - 0.008), 0, 0), soft=0.004)
            k.box("stand", "steel", (0.05, 0.05, 0.05), (s * 0.7, high / 2 + 0.02, 0), soft=0.006)
        k.sheet("stand", f"lane{i}", wide - 0.03, high - 0.035, (0, 0, deep / 2 + 0.0015))
        k.sheet("stand", f"lane{5 - i}", wide - 0.03, high - 0.035, (0, 0, -deep / 2 - 0.0015), yaw=180)
    k.place()
    for x in (-0.88, 0.88):
        k.cable("stand", "case", [(x - 0.12, 0.17, 0.03), (x - 0.07, 0.25, 0.02), (x + 0.05, 0.2, 0.04), (x + 0.13, 0.165, 0.03)], 0.007)
    return k


def roll_up():
    """A banner that is pulled out of its foot like a blind. It has started to curl."""
    k, w, h = Thing(), 0.84, 2.0
    k.lathe("stand", "shell", [(0.0, -0.44), (0.045, -0.44), (0.045, 0.44), (0.0, 0.44)], (0, 0.05, 0), 16, roll=90)
    k.box("stand", "shell", (0.88, 0.03, 0.1), (0, 0.03, 0), soft=0.008)
    for x in (-0.32, 0.32):
        k.box("stand", "shell", (0.05, 0.012, 0.34), (x, 0.008, 0), soft=0.004)
    k.lathe("stand", "steel", [(0.009, 0.05), (0.009, h + 0.08)], (0.05, 0, -0.035), 8)
    k.box("stand", "shell", (0.86, 0.03, 0.022), (0, h + 0.085, 0), roll=-0.6, soft=0.006)
    n, m = 14, 9
    u, v = np.meshgrid(np.linspace(0, 1, m), np.linspace(0, 1, n))
    z = 0.03 * np.sin(v * math.pi) * (2 * u - 1) ** 2 + 0.014 * np.sin(v * 7 + u * 2) * np.sin(v * math.pi)
    points = np.stack([(u - 0.5) * w, 0.085 + (1 - v) * h, z], -1)
    normals = np.cross(np.gradient(points, axis=0), np.gradient(points, axis=1))
    normals /= np.linalg.norm(normals, axis=-1, keepdims=True)
    a = np.arange(n * m).reshape(n, m)
    a, b, c, d = a[:-1, :-1], a[:-1, 1:], a[1:, 1:], a[1:, :-1]
    faces = np.stack([a, d, c, a, c, b], -1).reshape(-1, 3)
    for side, where in ((1, "banner"), (-1, "_shell")):
        x, y, pw, ph = AT["stand", where]
        uv = np.stack([(x + 0.7 + u * (pw - 1.4)) / SIZE, (y + 0.7 + v * (ph - 1.4)) / SIZE], -1)
        k.add("stand", points.reshape(-1, 3) + [0, 0, side * 0.001], normals.reshape(-1, 3) * side, uv.reshape(-1, 2), faces[:, ::side])
    return k


def kiosk(broken_=False):
    """A machine to report to: a bent sheet of steel, a head with a screen, a slot for cards."""
    def make():
        k = Thing()
        k.box("stand", "steel", (0.46, 0.014, 0.4), (0, 0.007, 0), soft=0.004)
        for x in (-0.19, 0.19):
            for z in (-0.16, 0.16):
                k.lathe("stand", "steel", [(0.0, 0.014), (0.012, 0.014), (0.012, 0.023), (0.0, 0.024)], (x, 0, z), 6)
        k.box("stand", "shell", (0.32, 0.98, 0.13), (0, 0.5, -0.06), soft=0.02)
        k.box("stand", "case", (0.25, 0.62, 0.006), (0, 0.5, 0.006), soft=0.002)
        k.sheet("stand", "checkin", 0.22, 0.044, (0, 0.74, 0.0102))
        k.box("stand", "steel", (0.012, 0.03, 0.012), (0.105, 0.5, 0.012), soft=0.003)
        k.box("stand", "shell", (0.34, 0.12, 0.17), (0, 0.98, -0.03), pitch=-12, soft=0.02)
        # The head, tilted towards the face of somebody who stands.
        k.place(0, 1.11, 0.03, 0, -34)
        k.box("stand", "case", (0.46, 0.35, 0.05), soft=0.014)
        k.sheet("stand", "kiosk_dead" if broken_ else "kiosk", 0.41, 0.292, (0, -0.012, 0.0257))
        k.lathe("screen", "dark", [(0.0, 0.0), (0.007, 0.0), (0.006, 0.0008), (0.0, 0.001)], (0, 0.156, 0.0252), 12, pitch=90)
        k.box("stand", "shell", (0.13, 0.034, 0.05), (0.1, -0.19, 0.02), soft=0.006)
        k.box("screen", "dark", (0.09, 0.005, 0.002), (0.1, -0.19, 0.0452), soft=0.0005)
        k.place()
        if not broken_:  # the last ticket nobody took
            k.sheet("paper", "list", 0.058, 0.13, (-0.09, 0.885, 0.055), curl=0.035)
        k.box("stand", "case", (0.1, 0.03, 0.02), (-0.09, 0.95, 0.05), soft=0.004)
        k.cable("desk", "black", [(0.1, 0.12, -0.12), (0.13, 0.03, -0.17), (0.18, 0.006, -0.19)], 0.006)
        return k
    return make


def outlines(words, font, tall):
    """The contours of some letters, in metres, with the middle of the word at the origin."""
    from fontTools.pens.recordingPen import DecomposingRecordingPen
    from fontTools.ttLib import TTFont

    face = TTFont(font)
    glyphs, names = face.getGlyphSet(), face.getBestCmap()
    found, x = [], 0
    for c in words:
        pen = DecomposingRecordingPen(glyphs)
        glyphs[names[ord(c)]].draw(pen)
        points = []
        for what, args in pen.value:
            if what == "moveTo":
                points = [args[0]]
            elif what == "lineTo":
                points.append(args[0])
            elif what == "qCurveTo":
                # Between two control points lies one that is not written down.
                controls = list(args)
                for i in range(len(controls) - 1):
                    a, b = points[-1], controls[i]
                    e = controls[-1] if i == len(controls) - 2 else tuple((p + q) / 2 for p, q in zip(controls[i], controls[i + 1]))
                    points += [tuple((1 - u) ** 2 * a[k] + 2 * u * (1 - u) * b[k] + u * u * e[k] for k in (0, 1)) for u in (0.25, 0.5, 0.75, 1)]
            elif what in ("closePath", "endPath"):
                clean = [p for i, p in enumerate(points) if math.dist(p, points[i - 1]) > 1]
                found.append((len(found), np.array(clean) + [x, 0]))
        x += glyphs[names[ord(c)]].width
    contours = [c for _, c in found]
    low, high = np.min([c.min(0) for c in contours], 0), np.max([c.max(0) for c in contours], 0)
    k = tall / (high - low)[1]
    return [(c - (low + high) / 2) * k for c in contours]


def area(c):
    return 0.5 * np.sum(c[:, 0] * np.roll(c[:, 1], -1) - np.roll(c[:, 0], -1) * c[:, 1])


def ears(c):
    """Triangles of a polygon that runs against the clock, cut off corner by corner."""
    left, out = list(range(len(c))), []
    cross = lambda a, b, d: (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0])
    while len(left) > 3:
        for i in range(len(left)):
            a, b, d = left[i - 1], left[i], left[(i + 1) % len(left)]
            if cross(c[a], c[b], c[d]) <= 1e-12:
                continue
            inside = lambda p: all(cross(q, r_, p) > -1e-12 for q, r_ in ((c[a], c[b]), (c[b], c[d]), (c[d], c[a])))
            if any(inside(c[e]) for e in left if e not in (a, b, d) and not any(np.allclose(c[e], c[f]) for f in (a, b, d))):
                continue
            out.append((a, b, d))
            left.pop(i)
            break
        else:
            break  # a needle that is left over
    if len(left) == 3:
        out.append(tuple(left))
    return out


def letters(words, font, tall, deep=0.022, bevel=0.0025):
    """Letters cut from thick steel, standing a little off the wall."""
    k, solid = Thing(), [(c, area(c)) for c in outlines(words, font, tall)]
    sign_ = np.sign(max(solid, key=lambda e: abs(e[1]))[1])
    for c, a in solid:
        if a * sign_ < 0:
            continue
        outer = c if a > 0 else c[::-1]
        holes = [h if area(h) < 0 else h[::-1] for h, b in solid if b * sign_ < 0 and h[:, 0].min() > c[:, 0].min() and h[:, 0].max() < c[:, 0].max()]
        rings = [outer, *holes]
        slim = []
        for ring in rings:
            # Every corner moves inwards by the bevel.
            e = np.roll(ring, -1, 0) - ring
            n = np.stack([e[:, 1], -e[:, 0]], -1) / np.linalg.norm(e, axis=-1, keepdims=True)
            m = n + np.roll(n, 1, 0)
            m /= np.linalg.norm(m, axis=-1, keepdims=True) + 1e-9
            slim.append(ring - m * bevel)
            j = np.arange(len(ring))
            j2 = (j + 1) % len(ring)
            for (r0, z0), (r1, z1), tilt in (((ring, 0.012), (ring, 0.012 + deep - bevel), 0), ((ring, 0.012 + deep - bevel), (slim[-1], 0.012 + deep), 1)):
                quads = np.stack([np.stack([np.append(r0[a], z0), np.append(r0[b], z0), np.append(r1[b], z1), np.append(r1[a], z1)]) for a, b in zip(j, j2)])
                normal = np.concatenate([n, np.full((len(n), 1), tilt)], -1)
                normal /= np.linalg.norm(normal, axis=-1, keepdims=True)
                faces = (np.arange(len(ring))[:, None, None] * 4 + np.array([[0, 1, 2], [0, 2, 3]])).reshape(-1, 3)
                x, y, w, h = AT["desk", "_white"]
                uv = np.tile([[(x + w * 0.3) / SIZE, (y + h * 0.3) / SIZE], [(x + w * 0.7) / SIZE, (y + h * 0.3) / SIZE], [(x + w * 0.7) / SIZE, (y + h * 0.7) / SIZE], [(x + w * 0.3) / SIZE, (y + h * 0.7) / SIZE]], (len(ring), 1))
                k.add("desk", quads.reshape(-1, 3), np.repeat(normal, 4, 0), uv, faces)
        # The face: a hole is joined to the outside by the shortest cut.
        flat = slim[0]
        for hole in slim[1:]:
            d = np.linalg.norm(flat[:, None] - hole[None], axis=-1)
            i, j = np.unravel_index(d.argmin(), d.shape)
            flat = np.concatenate([flat[:i + 1], np.roll(hole, -j, 0), hole[j:j + 1], flat[i:]])
        x, y, w, h = AT["desk", "_white"]
        uv = (flat - flat.min(0)) / np.ptp(flat, axis=0).max()
        k.add("desk", np.concatenate([flat, np.full((len(flat), 1), 0.012 + deep)], -1), np.tile([0, 0, 1], (len(flat), 1)), (uv * [w * 0.8, h * 0.8] + [x + w * 0.1, y + h * 0.1]) / SIZE, np.array(ears(flat)))
    return k


FONTS = None  # the folder that was named when the tool was started


def steel_logo():
    return letters("VOSS", FONTS / "Michroma-Regular.ttf", 0.3)


def vendor(kind):
    """The machine itself: a cabinet with a door, a window, keys, a flap, and a note that helps."""
    def make():
        k, skin = Thing(), ("red", "petrol")[kind]
        part = lambda patch, size, mid, **more: k.box("vend", patch, size, mid, **more)
        part("black", (0.89, 0.05, 0.7), (0, 0.025, -0.02), soft=0.004)
        part(skin, (0.95, 1.81, 0.33), (0, 0.955, -0.235), soft=0.012)
        part(skin, (0.05, 1.81, 0.45), (-0.45, 0.955, 0.147), soft=0.01)
        part(skin, (0.272, 1.81, 0.45), (0.339, 0.955, 0.147), soft=0.01)
        part(skin, (0.64, 0.42, 0.45), (-0.11, 0.26, 0.147), soft=0.006)
        part(skin, (0.64, 0.25, 0.45), (-0.11, 1.735, 0.147), soft=0.006)
        # The door: a sheet of steel at the bottom, a column for the money, a frame for the print.
        part(skin, (0.93, 0.385, 0.026), (0, 0.262, 0.384), soft=0.007, front=("case", f"low{kind}"))
        part(skin, (0.262, 1.128, 0.026), (0.334, 1.03, 0.384), soft=0.007, front=("case", f"column{kind}"))
        for x in (-1, 1):
            k.sheet("case", f"side{kind}", 0.76, 1.785, (0.4762 * x, 0.955, -0.014), yaw=90 * x)
        for y in (1.612, 1.846):
            part("steel", (0.93, 0.018, 0.034), (0, y, 0.384), soft=0.004)
        for x in (-0.457, 0.457):
            part("steel", (0.018, 0.25, 0.034), (x, 1.73, 0.384), soft=0.004)
        for x, y, w, h in ((-0.431, 1.03, 0.014, 1.14), (0.198, 1.03, 0.014, 1.14), (-0.116, 0.467, 0.64, 0.014), (-0.116, 1.594, 0.64, 0.014)):
            part("steel", (w, h, 0.03), (x, y, 0.386), soft=0.003)
        # Where the can lands: a hole, and a flap that never quite closes.
        part("black", (0.43, 0.19, 0.006), (-0.1, 0.255, 0.3975), soft=0.002)
        k.sheet("vend", "push", 0.4, 0.128, (-0.1, 0.262, 0.404), pitch=7)
        part("steel", (0.44, 0.012, 0.02), (-0.1, 0.355, 0.4), soft=0.004)
        # The column, from the display down to the lock.
        part("black", (0.19, 0.1, 0.014), (0.334, 1.44, 0.4), soft=0.004)
        part("black", (0.14, 0.182, 0.008), (0.334, 1.265, 0.4), soft=0.003, front=("vend", "keypad"))
        part("black", (0.1, 0.1, 0.026), (0.334, 1.095, 0.406), soft=0.008)
        part("steel", (0.085, 0.05, 0.006), (0.334, 0.995, 0.399), soft=0.002)
        part("black", (0.004, 0.03, 0.003), (0.334, 0.995, 0.403), soft=0.001)
        k.sheet("vend", "howto", 0.142, 0.19, (0.338, 0.845, 0.3985), roll=1.2)
        k.lathe("vend", "steel", [(0.0, 0.0), (0.013, 0.0), (0.012, 0.007), (0.0, 0.008)], (0.43, 0.66, 0.397), 12, pitch=90)
        k.sheet("vend", "kick", 0.17, 0.072, (0.3, 0.38, 0.399), roll=-5, curl=0.006)
        for i in range(6):
            part("black", (0.2, 0.006, 0.004), (0.3, 0.13 + i * 0.016, 0.397), soft=0.001)
        k.cable("vend", "black", [(0.4, 0.14, -0.4), (0.47, 0.05, -0.42), (0.5, 0.008, -0.36), (0.58, 0.006, -0.38)], 0.006)
        return k
    return make


def vendor_light(kind):
    """What shines in it: the print over the window, and the cans between two walls of light."""
    def make():
        k, rng = Thing(), random.Random(31 + kind)
        k.sheet("vend", f"brand{kind}", 0.896, 0.2, (0, 1.73, 0.392))
        k.sheet("vend", f"pay{kind}", 0.165, 0.08, (0.334, 1.44, 0.4078))
        k.sheet("vend", "tap", 0.05, 0.05, (0.334, 1.095, 0.4198))
        k.box("vend", "back", (0.63, 1.14, 0.01), (-0.11, 1.03, -0.063), soft=0.001)
        # The walls are bright at the front, where the tubes are, and dark at the back.
        k.sheet("vend", "wall", 0.44, 1.12, (-0.4245, 1.03, 0.155), yaw=90)
        k.sheet("vend", "wallr", 0.44, 1.12, (0.2018, 1.03, 0.155), yaw=-90)
        k.sheet("vend", "glass", 0.15, 0.084, (0.07, 0.83, 0.391), roll=4, curl=0.003)
        for row in range(5):
            y = 0.48 + 0.222 * row
            k.box("vend", "shelf", (0.625, 0.008, 0.37), (-0.11, y - 0.004, 0.12), soft=0.001)
            k.sheet("vend", f"tags{(row + kind) % 3}", 0.62, 0.024, (-0.11, y - 0.002, 0.307), pitch=-14)
            for i in range(6):
                x, pick = -0.36 + 0.1 * i, rng.random()
                left = 0 if rng.random() > 0.9 else 1 if rng.random() > 0.8 else 2
                brand = f"can{4 * (kind if pick < 0.8 else 1 - kind) + (row * 2 + i // 2 + int(pick * 9)) % 4}"
                if left > 0:
                    z = 0.245 if left == 2 else 0.14
                    ring = [(0.0, 0.004), (0.024, 0.0), (0.033, 0.008), (0.033, 0.104), (0.027, 0.113), (0.0265, 0.116)]
                    k.lathe("vend", "lid", ring, (x, y, z), 16, picture=brand, yaw=rng.gauss(0, 14))
                    k.lathe("vend", "top", [(0.0265, 0.1162), (0.0245, 0.1125), (0.0, 0.1125)], (x, y, z), 12)
                    k.box("vend", "lid", (0.011, 0.0015, 0.02), (x, y + 0.1135, z + 0.006), yaw=rng.gauss(0, 30), soft=0.0005)
                if left == 2:
                    k.lathe("vend", "deep", [(0.033, 0.0), (0.033, 0.106), (0.026, 0.115), (0.0, 0.115)], (x, y, 0.15), 8)
                    k.lathe("vend", "deep", [(0.033, 0.0), (0.033, 0.106), (0.026, 0.115), (0.0, 0.115)], (x, y, 0.06), 6)
        return k
    return make


def mark(name, wide):
    """A mark on the floor, seen from above."""
    def make():
        k, (w, h) = Thing(), MARKS[name][:2]
        k.sheet("marks", name, wide, wide * h / w, (0, 0.002, 0), pitch=-90)
        return k
    return make


def wallmark(name, wide):
    """The same on a wall: its back lies at z = 0."""
    k, (w, h) = Thing(), MARKS[name][:2]
    k.sheet("marks", name, wide, wide * h / w, (0, 0, 0.004))
    return k


def framed(name, w=0.72):
    """A photograph in a frame of dark wood."""
    h = w * 208 / 396
    k = Thing()
    for y in (-1, 1):
        k.box("board", "wood", (w + 0.05, 0.028, 0.026), (0, y * (h / 2 + 0.008), 0.013), soft=0.005)
        k.box("board", "wood", (0.028, h + 0.02, 0.0255), (y * (w / 2 + 0.008), 0, 0.013), soft=0.005)
    k.sheet("board", name, w, h, (0, 0, 0.012))
    return k


# --- What people bring to the core --------------------------------------------------
# The origin is the middle of the core, on the floor. Its foot is a round thing of 0.65 m
# radius, and visitors come from the south, +z.

def around_core(angle, far):
    """A place `far` metres from the middle, `angle` degrees from the south towards the east."""
    return far * math.sin(math.radians(angle)), far * math.cos(math.radians(angle))


# Framed pictures lean against the foot: angle, width, height, face, frame, has fallen over.
FRAMES = ((-23, 0.27, 0.35, 0, "black", False), (5, 0.17, 0.22, 1, "bronze", False), (25, 0.21, 0.27, 2, "cork", False), (-50, 0.17, 0.22, 3, "dark", False), (52, 0.15, 0.195, 4, "bronze", True))


def candles():
    """Where each of them stands: x, z, radius, height, kind, burning. The ones that shine need
    the same places."""
    rng, out = random.Random(77), []
    kinds = {"pillar": ((0.024, 0.038), (0.05, 0.17)), "jar": ((0.030, 0.036), (0.10, 0.15)), "tea": ((0.019, 0.019), (0.013, 0.013)), "thin": ((0.0095, 0.011), (0.10, 0.27))}
    for _ in range(900):
        if len(out) == 44:
            break
        angle, far = rng.gauss(0, 27), 0.74 + abs(rng.gauss(0, 0.17))
        kind = rng.choice(("pillar", "pillar", "jar", "jar", "tea", "thin"))
        (a, b), (c, d) = kinds[kind]
        x, z = around_core(angle, far)
        rad, high = rng.uniform(a, b), rng.uniform(c, d) * (1.0 if far < 0.95 else 0.75)
        if any(math.hypot(x - p, z - q) < rad + o + 0.012 for p, q, o, *_ in out):
            continue
        # Nothing stands in front of a face or inside a frame.
        if any(abs(angle - f) < math.degrees(w / 2 + rad + 0.01) / far and (far < 0.86 or kind != "tea" and far < 1.0 and high > 0.08) for f, w, *_ in FRAMES):
            continue
        out.append((x, z, rad, high, kind, False))
    burning = [i for i, c in enumerate(out) if c[4] in ("jar", "pillar")]
    for i in rng.sample(burning, 7):
        out[i] = (*out[i][:5], True)
    return out


def puddle(k, x, z, rad, patch, seed, high=0.0035):
    """Wax that ran down and set: a flat patch with an uneven rim."""
    rng, n = random.Random(seed), 22
    wave = [rng.uniform(0, 6.28) for _ in range(3)]
    a = np.linspace(0, 2 * math.pi, n, endpoint=False)
    far = rad * (1 + 0.16 * np.sin(2 * a + wave[0]) + 0.10 * np.sin(3 * a + wave[1]) + 0.07 * np.sin(7 * a + wave[2]))
    ring = lambda f, y: np.stack([x + np.sin(a) * far * f, np.full(n, y), z + np.cos(a) * far * f], -1)
    points = np.concatenate([ring(1.0, 0.0008), ring(0.93, high), [[x, high * 1.1, z]]])
    out = np.stack([np.sin(a), np.zeros(n), np.cos(a)], -1)
    normals = np.concatenate([out * 0.8 + [0, 0.6, 0], out * 0.15 + [0, 0.99, 0], [[0, 1, 0]]])
    i, j = np.arange(n), (np.arange(n) + 1) % n
    faces = np.concatenate([np.stack([i, j, n + j], -1), np.stack([i, n + j, n + i], -1), np.stack([n + i, n + j, np.full(n, 2 * n)], -1)])
    u, v, w, h = AT["desk", f"_{patch}"]
    k.add("desk", points, normals, np.full((len(points), 2), [(u + w / 2) / SIZE, (v + h / 2) / SIZE]), faces)


def twig(k, patch, points, thick, sides=4):
    """A stem or a branch. It gets thinner, and has no more corners than somebody can see."""
    p = np.array(points, float)
    n = len(p)
    along = np.gradient(p, axis=0)
    along /= np.linalg.norm(along, axis=-1, keepdims=True) + 1e-9
    side = np.cross(along, [0.31, 0.21, 0.93])
    side /= np.linalg.norm(side, axis=-1, keepdims=True) + 1e-9
    up, a = np.cross(side, along), np.linspace(0, 2 * math.pi, sides, endpoint=False)
    normal = side[:, None] * np.cos(a)[None, :, None] + up[:, None] * np.sin(a)[None, :, None]
    points = p[:, None] + normal * (thick * np.linspace(1, 0.55, n))[:, None, None]
    i, j = np.meshgrid(np.arange(n - 1), np.arange(sides), indexing="ij")
    k0, k1, k2, k3 = (i * sides + j).ravel(), ((i + 1) * sides + j).ravel(), ((i + 1) * sides + (j + 1) % sides).ravel(), (i * sides + (j + 1) % sides).ravel()
    x, y, w, h = AT["desk", f"_{patch}"]
    k.add("desk", points.reshape(-1, 3), normal.reshape(-1, 3), np.full((n * sides, 2), [(x + w / 2) / SIZE, (y + h / 2) / SIZE]), np.stack([k0, k2, k1, k0, k3, k2], -1).reshape(-1, 3))


def scrap(k, patch, wide, deep, mid, yaw=0, pitch=0, roll=0, bend=0.25):
    """A leaf or a flake: folded once along its middle, and seen from both sides."""
    a, b = wide / 2, deep / 2
    p = np.array([[-a, 0, 0], [0, bend * b, -b], [a, 0, 0], [0, bend * b, b]]) @ turn(yaw, pitch, roll).T + mid
    x, y, w, h = AT["desk", f"_{patch}"]
    for tri, flip in (((0, 2, 1), 1), ((0, 3, 2), 1), ((0, 1, 2), -1), ((0, 2, 3), -1)):
        q = p[list(tri)]
        n = np.cross(q[1] - q[0], q[2] - q[0])
        n /= np.linalg.norm(n) + 1e-12
        k.add("desk", q + n * 0.0003, np.tile(n, (3, 1)), np.full((3, 2), [(x + w / 2) / SIZE, (y + h / 2) / SIZE]), [[0, 1, 2]])


def bouquet(k, x, z, yaw, seed, flower="petal"):
    """Roses that somebody could not afford, in paper, months later."""
    rng, n = random.Random(seed), 11
    k.place(x, 0, z, yaw)
    a = np.linspace(-0.4, 2 * math.pi - 1.1, n)
    rows_ = []
    # The paper was twisted around the stems and stands open above them, in sharp folds.
    folds = [1 + (0.24 if j % 2 else -0.18) + rng.uniform(-0.08, 0.08) for j in range(n)]
    for i, (along, wide) in enumerate(((-0.17, 0.019), (-0.11, 0.015), (-0.05, 0.034), (0.02, 0.060), (0.07, 0.074))):
        w = wide * np.array([1 + (f - 1) * i / 4 for f in folds])
        rows_.append(np.stack([np.full(n, along) + (np.array([rng.uniform(-0.035, 0.035) for _ in range(n)]) if i == 4 else 0), np.maximum(w * 0.62 * np.sin(a) + wide * 0.55, 0.002), w * np.cos(a)], -1))
    p = np.stack(rows_)
    du, dv = np.gradient(p, axis=1), np.gradient(p, axis=0)
    normal = np.cross(du, dv)
    normal /= np.linalg.norm(normal, axis=-1, keepdims=True) + 1e-9
    q = np.arange(5 * n).reshape(5, n)
    q0, q1, q2, q3 = q[:-1, :-1], q[1:, :-1], q[1:, 1:], q[:-1, 1:]
    face = np.stack([q0, q3, q2, q0, q2, q1], -1).reshape(-1, 3)
    u, v, w, h = AT["desk", "_kraft"]
    uv = np.full((5 * n, 2), [(u + w / 2) / SIZE, (v + h / 2) / SIZE])
    k.add("desk", p.reshape(-1, 3), normal.reshape(-1, 3), uv, face)
    k.add("desk", p.reshape(-1, 3) - normal.reshape(-1, 3) * 0.0012, -normal.reshape(-1, 3), uv, face[:, ::-1])
    for i in range(12):
        b, far = rng.uniform(0, 6.28), rng.uniform(0.01, 0.085)
        end = (0.17 + rng.uniform(-0.05, 0.08), max(0.018, 0.050 + far * 0.55 * math.sin(b)), far * math.cos(b))
        twig(k, "leaf", [(-0.24 + rng.uniform(0, 0.05), 0.012, rng.uniform(-0.012, 0.012)), (0, 0.03, end[2] * 0.4), end], 0.0022, 3)
        head = 0.021 * rng.uniform(0.7, 1.15)
        k.lathe("desk", flower if i % 4 else "straw", [(0.0, -head * 0.7), (head * 0.8, -head * 0.4), (head, head * 0.2), (head * 0.72, head * 0.95), (head * 0.5, head * 0.7), (0.0, head * 0.5)], end, 7, pitch=rng.uniform(30, 120), yaw=rng.uniform(60, 120))
        for _ in range(2):
            c = rng.uniform(0.3, 0.85)
            mid = tuple(np.array([0, 0.03, end[2] * 0.4]) * (1 - c) + np.array(end) * c + [0, 0.008, rng.uniform(-0.02, 0.02)])
            scrap(k, "leaf", 0.036, 0.018, mid, rng.uniform(0, 360), rng.uniform(-50, 50), rng.uniform(-30, 30))
    k.place()


def shrine():
    """Candles, faces, letters. The company throws it away on the first of every month."""
    k, rng = Thing(), random.Random(9)
    for angle, w, h, face, patch, fallen_ in FRAMES:
        x, z = around_core(angle, 0.725 if not fallen_ else 0.93)
        if fallen_:
            k.place(x, 0.012, z, angle + 24, -90)
        else:
            k.place(x, h / 2 * math.cos(math.radians(13)) + 0.006, z, angle, -13)
        rim = 0.02 if w > 0.2 else 0.013
        for s in (-1, 1):
            k.box("desk", patch, (w + rim * 2, rim, 0.018), (0, s * (h + rim) / 2, 0), soft=0.004)
            k.box("desk", patch, (rim, h + 0.002, 0.0175), (s * (w + rim) / 2, 0, 0), soft=0.004)
        k.box("desk", "dark", (w, h, 0.006), (0, 0, -0.004), soft=0.001)
        k.sheet("paper", f"face{face}", w, h, (0, 0, 0.0006))
        if face == 0:  # a ribbon across the corner
            k.box("desk", "black", (0.17, 0.022, 0.0015), (w * 0.36, h * 0.38, 0.0105), roll=-45, soft=0.0005)
    k.place()
    for i, (x, z, rad, high, kind, _) in enumerate(candles()):
        patch = rng.choice(("wax", "wax", "tallow", "white", "wine"))
        if kind == "tea":
            k.lathe("desk", "steel", [(rad, 0.0), (rad, high), (rad * 0.92, high), (rad * 0.9, high * 0.5), (0.0, high * 0.45)], (x, 0, z), 12)
        elif kind == "jar":
            glass = rng.choice(("wine", "wine", "glass", "green"))
            k.lathe("desk", glass, [(rad * 0.92, 0.0), (rad, 0.006), (rad, high * 0.86), (rad * 0.9, high), (rad * 0.84, high), (rad * 0.9, high * 0.84), (rad * 0.9, high * 0.42)], (x, 0, z), 14)
            k.lathe("desk", "wax", [(rad * 0.9, high * 0.42), (rad * 0.5, high * 0.40), (0.0, high * 0.41)], (x, 0, z), 10)
            if rng.random() < 0.3:  # its lid lies beside it
                k.lathe("desk", "bronze", [(rad, 0.0), (rad, 0.008), (rad * 0.8, 0.012), (0.0, 0.013)], (x + rad * 2.3, 0.0, z + rad), 12)
        else:
            sink = min(high * 0.3, rng.uniform(0.004, 0.03)) if kind == "pillar" else 0.001
            k.lathe("desk", patch, [(rad * 1.05, 0.0), (rad, 0.012), (rad, high - 0.012), (rad * 1.03, high - 0.004), (rad * 0.88, high), (rad * 0.66, high - sink), (0.0, high - sink * 1.1)], (x, 0.001, z), 14 if kind == "pillar" else 8)
            k.box("desk", "black", (0.0016, 0.012, 0.0016), (x, high - sink + 0.006, z), roll=rng.uniform(-30, 30), soft=0.0003)
            for _ in range(rng.randint(2, 5)):
                b, top = rng.uniform(0, 6.28), high - rng.uniform(0, 0.01)
                low = top - rng.uniform(0.2, 0.9) * high
                q = 0.0022 + rad * 0.07
                k.lathe("desk", patch, [(q * 0.3, low - q), (q, low), (q * 0.7, top)], (x + math.cos(b) * rad * 0.98, 0, z + math.sin(b) * rad * 0.98), 5)
            if rng.random() < 0.6:
                puddle(k, x, z, rad * rng.uniform(1.6, 2.7), patch, i)
    for i, (angle, far, rad) in enumerate(((-6, 0.98, 0.16), (14, 0.86, 0.12), (-34, 0.95, 0.10), (33, 1.02, 0.09), (-14, 1.16, 0.08), (3, 1.27, 0.05))):
        x, z = around_core(angle, far)
        puddle(k, x, z, rad, ("tallow", "wax", "tallow", "wine", "wax", "tallow")[i], 50 + i, 0.0026)
    for angle, far, yaw, seed, flower in ((-40, 1.10, 128, 1, "petal"), (18, 1.24, 66, 2, "straw"), (43, 1.08, 34, 3, "petal"), (-8, 1.44, 171, 4, "petal")):
        bouquet(k, *around_core(angle, far), yaw, seed, flower)
    # Letters. Stones keep them there when the doors stand open.
    for i, (name, angle, far, yaw, scale) in enumerate((("plea_a", -17, 1.29, 12, 1.0), ("crayon", 30, 1.30, -21, 1.0), ("plea_b", 7, 1.12, -8, 1.0), ("envelope", -31, 1.27, 38, 0.8), ("photo_a", 48, 1.26, 25, 0.9),
                                                        ("contract", -56, 1.02, -30, 1.0), ("face3", 11, 1.43, 14, 0.75), ("note_a", -48, 0.88, 5, 1.0), ("photo_c", -26, 1.42, -14, 0.9))):
        x, z = around_core(angle, far)
        leaf(k, name, x, 0.0030 + i * 0.0004, z, yaw, scale, corner=rng.uniform(0.004, 0.03))
        if i % 3 != 2:
            size = rng.uniform(0.014, 0.024)
            k.lathe("desk", rng.choice(("grey", "dark", "tallow")), [(size * 0.6, 0.0), (size, size * 0.35), (size * 0.8, size * 0.75), (size * 0.3, size * 0.95), (0.0, size)], (0.02, 0.004, -0.03), 9)
    k.place()
    for i, (angle, far) in enumerate(((-3, 1.36), (22, 1.05), (-29, 1.12), (38, 1.20), (-44, 1.24))):
        x, z = around_core(angle, far)
        rad = 0.028 + i % 3 * 0.003
        a, b = [(rad, 0.0015), (rad, 0.0165)], [(rad - 0.0008, 0.0165), (rad - 0.0008, 0.0015)]
        k.lathe("paper", None, a, (x, 0.003, z), 18, picture=f"band{i % 2}", yaw=i * 70)
        k.lathe("desk", "white", b, (x, 0.003, z), 18)
    return k


def shrine_lit():
    """The flames, and the wax that glows below them."""
    k = Thing()
    for x, z, rad, high, kind, burning in candles():
        if burning:
            y = high * 0.42 if kind == "jar" else high - 0.012
            k.lathe("desk", "ember", [(rad * 0.86, 0.0), (rad * 0.5, 0.0012), (0.0, 0.0014)], (x, y, z), 12)
            k.lathe("desk", "flame", [(0.0, 0.004), (0.0034, 0.008), (0.0046, 0.014), (0.0032, 0.024), (0.0010, 0.034), (0.0, 0.037)], (x, y, z), 8)
    return k


def dead_tree():
    """It was watered as long as somebody was paid for it. The foot stands in earth at y = 0."""
    k, rng = Thing(), random.Random(21)

    def branch(p, d, long_, thick, depth):
        pts, n = [np.array(p, float)], (6, 5, 3, 2)[depth]
        d = np.array(d, float)
        for _ in range(n):
            d = d + np.array([rng.gauss(0, 0.13), rng.gauss(0.03, 0.08), rng.gauss(0, 0.13)])
            d /= np.linalg.norm(d)
            pts.append(pts[-1] + d * long_ / n)
        twig(k, "bark", pts, thick, (8, 6, 4, 3)[depth])
        if depth == 3:
            # A few leaves have never let go.
            if rng.random() < 0.55:
                scrap(k, "straw", 0.05, 0.024, pts[-1] - [0, 0.012, 0], rng.uniform(0, 360), rng.uniform(40, 95), rng.uniform(-25, 25), 0.5)
            return
        for _ in range((6, 5, 3)[depth]):
            at = rng.uniform(0.35, 1.0) * n
            i = min(int(at), n - 1)
            q = pts[i] + (pts[i + 1] - pts[i]) * (at - i)
            b = rng.uniform(0, 6.28)
            out = np.array([math.cos(b), rng.uniform(0.25, 0.9), math.sin(b)])
            branch(q, d * 0.45 + out, long_ * rng.uniform(0.42, 0.62), thick * 0.5, depth + 1)

    branch((0, -0.02, 0), (0.05, 1, 0.02), 1.35, 0.021, 0)
    k.lathe("desk", "soil", [(0.24, -0.02), (0.235, 0.0), (0.15, 0.012), (0.04, 0.03), (0.0, 0.03)], sides=18)
    for _ in range(26):
        b, far = rng.uniform(0, 6.28), 0.23 * rng.random() ** 0.5
        scrap(k, rng.choice(("straw", "kraft")), 0.045, 0.022, (far * math.cos(b), 0.016 + 0.018 * (1 - far / 0.24), far * math.sin(b)), rng.uniform(0, 360), rng.uniform(-20, 20), rng.uniform(-20, 20), 0.5)
    for _ in range(9):  # an ashtray, whatever the sign says
        b, far = rng.uniform(0, 6.28), rng.uniform(0.12, 0.22)
        k.box("desk", "edge", (0.026, 0.0066, 0.0066), (far * math.cos(b), 0.021, far * math.sin(b)), yaw=rng.uniform(0, 360), pitch=0, soft=0.003)
    return k


def flag_box(name, wide=0.52, high=0.185, deep=0.05):
    """A light box on two brackets, square to the wall. Both of its sides can be read."""
    k = Thing()
    k.box("stand", "steel", (0.09, 0.16, 0.008), (0, 0, 0.004), soft=0.002)
    for y in (-0.055, 0.055):
        k.box("stand", "steel", (0.022, 0.022, 0.07), (0, y, 0.035), soft=0.003)
        k.lathe("stand", "case", [(0.0, 0.0), (0.006, 0.0), (0.005, 0.003), (0.0, 0.004)], (0.034, y, 0.008), 6, pitch=90)
    z = 0.065 + wide / 2
    k.box("stand", "case", (deep, high + 0.004, wide), (0, 0, z), soft=0.004)
    for y in (-1, 1):
        k.box("stand", "shell", (deep + 0.01, 0.016, wide + 0.02), (0, y * (high / 2 + 0.002), z), soft=0.003)
    for s in (-1, 1):
        k.box("stand", "shell", (deep + 0.01, high + 0.018, 0.012), (0, 0, z + s * (wide / 2 + 0.004)), soft=0.003)
        k.sheet("stand", name, wide - 0.006, high - 0.008, (s * (deep / 2 + 0.0012), 0, z), yaw=90 * s)
    k.cable("stand", "case", [(0.02, 0.07, 0.012), (0.03, 0.12, 0.03), (0.02, 0.17, 0.008), (0.022, 0.23, 0.007)], 0.005)
    return k


def over_security():
    """The same flat on the wall, over a door."""
    k = panel("sign", "over_security", 0.88, 0.196, 0.07, "black", 0.004)
    for y in (-1, 1):
        k.box("sign", "steel", (0.91, 0.014, 0.08), (0, y * 0.104, 0.04), soft=0.003)
        k.box("sign", "steel", (0.012, 0.22, 0.08), (y * 0.449, 0, 0.04), soft=0.003)
    k.cable("sign", "black", [(0.3, 0.1, 0.03), (0.31, 0.16, 0.012), (0.31, 0.38, 0.008)], 0.006)
    return k


def cross_sign(wide=1.72, high=0.25, deep=0.09, up=1.62):
    """The sign over the crossing. It hangs from the ceiling on two tubes, and a cable has been
    wound around one of them."""
    k = Thing()
    k.box("stand", "case", (wide, high, deep), soft=0.005)
    for s in (-1, 1):
        k.box("stand", "shell", (wide + 0.008, 0.018, deep + 0.012), (0, s * (high / 2 - 0.004), 0), soft=0.004)
        k.box("stand", "shell", (0.018, high + 0.006, deep + 0.012), (s * (wide / 2 - 0.004), 0, 0), soft=0.004)
        k.lathe("stand", "steel", [(0.0, high / 2), (0.022, high / 2), (0.022, high / 2 + 0.02), (0.0105, high / 2 + 0.024), (0.0105, up - 0.012), (0.05, up - 0.012), (0.05, up), (0.0, up)], (s * 0.62, 0, 0), 10)
    k.sheet("stand", "cross_south", wide - 0.02, high - 0.022, (0, 0, deep / 2 + 0.0014))
    k.sheet("stand", "cross_north", wide - 0.02, high - 0.022, (0, 0, -deep / 2 - 0.0014), yaw=180)
    wound = [(0.62 + 0.016 * math.cos(i * 1.3), high / 2 + 0.03 + i * 0.05, 0.016 * math.sin(i * 1.3)) for i in range(30)]
    k.cable("stand", "case", [(0.5, high / 2 - 0.002, 0.0), (0.55, high / 2 + 0.05, 0.02), *wound], 0.0045)
    return k


def queue_board():
    k = panel("sign", "queue", 1.04, 0.328, 0.09, "black", 0.018)
    k.box("sign", "steel", (0.3, 0.05, 0.06), (0, 0.2, 0.03), soft=0.004)
    k.cable("sign", "black", [(0.46, 0.18, 0.04), (0.48, 0.23, 0.016), (0.48, 0.29, 0.012), (0.47, 0.35, 0.012)], 0.006)
    return k


def numeral(digit, tall=1.9):
    """The number of a storey, as high as a man, painted on the wall."""
    k = Thing()
    outer, *holes = sorted(outlines(digit, FONTS / "BarlowCondensed-Bold.ttf", tall), key=lambda c: -abs(area(c)))
    flat = outer if area(outer) > 0 else outer[::-1]
    for hole in holes:
        hole = hole if area(hole) < 0 else hole[::-1]
        d = np.linalg.norm(flat[:, None] - hole[None], axis=-1)
        i, j = np.unravel_index(d.argmin(), d.shape)
        flat = np.concatenate([flat[:i + 1], np.roll(hole, -j, 0), hole[j:j + 1], flat[i:]])
    x, y, w, h = AT["marks", "paint"]
    low, size = flat.min(0), np.ptp(flat, axis=0)
    u, v = ((flat - low) / size).T
    uv = np.stack([x + 2 + u * (w - 4), y + 2 + (1 - v) * (h - 4)], -1) / SIZE
    k.add("marks", np.concatenate([flat, np.full((len(flat), 1), 0.004)], -1), np.tile([0, 0, 1], (len(flat), 1)), uv, np.array(ears(flat)))
    return k


# --- On wheels ----------------------------------------------------------------------

def bent(points, bend):
    """The corners of a steel tube are rounded."""
    p = [np.array(q, float) for q in points]
    out = [p[0]]
    for a, m, c in zip(p[:-2], p[1:-1], p[2:]):
        end = [m + (q - m) / np.linalg.norm(q - m) * min(bend, np.linalg.norm(q - m) / 2) for q in (a, c)]
        out += [end[0] * (1 - q) ** 2 + m * 2 * q * (1 - q) + end[1] * q ** 2 for q in (0, 0.33, 0.67, 1)]
    return np.array(out + [p[-1]])


def pipe(k, patch, points, thick, sides=8, bend=0.04):
    """A tube of steel through some points. Unlike a cable it is straight between its corners."""
    p = bent(points, bend)
    way = np.diff(p, axis=0)
    way /= np.linalg.norm(way, axis=-1, keepdims=True) + 1e-9
    along = np.concatenate([way[:1], way[:-1] + way[1:], way[-1:]])
    along /= np.linalg.norm(along, axis=-1, keepdims=True) + 1e-9
    side, rings, a = np.eye(3)[np.argmin(np.abs(along[0]))], [], np.linspace(0, 2 * math.pi, sides, endpoint=False)
    for t_ in along:
        # Carried along from ring to ring, or the tube would look wrung out.
        side = side - t_ * (side @ t_)
        side /= np.linalg.norm(side)
        rings.append(np.cos(a)[:, None] * side + np.sin(a)[:, None] * np.cross(t_, side))
    n = np.array(rings)
    m = len(p)
    i, j = np.meshgrid(np.arange(m - 1), np.arange(sides), indexing="ij")
    k0, k1, k2, k3 = (i * sides + j).ravel(), ((i + 1) * sides + j).ravel(), ((i + 1) * sides + (j + 1) % sides).ravel(), (i * sides + (j + 1) % sides).ravel()
    x, y, w, h = AT["desk", f"_{patch}"]
    k.add("desk", (p[:, None] + n * thick).reshape(-1, 3), n.reshape(-1, 3), np.full((m * sides, 2), [(x + w / 2) / SIZE, (y + h / 2) / SIZE]), np.stack([k0, k3, k2, k0, k2, k1], -1).reshape(-1, 3))


def castor(k, x, z, yaw, rad=0.05, brake=False):
    """A wheel in its fork, dragged behind its pin. Returns how high the pin reaches."""
    back, high = rad * 0.45, rad * 2.1
    k.place(x, 0, z, yaw)
    k.lathe("desk", "black", [(0, -0.013), (rad * 0.88, -0.013), (rad, -0.008), (rad, 0.008), (rad * 0.88, 0.013), (0, 0.013)], (0, rad, back), 14, roll=90)
    k.lathe("desk", "steel", [(0, -0.0145), (rad * 0.36, -0.0145), (rad * 0.36, 0.0145), (0, 0.0145)], (0, rad, back), 8, roll=90)
    for s in (-1, 1):
        k.box("desk", "steel", (0.003, rad * 1.2, rad * 0.55), (s * 0.019, rad * 1.5, back * 0.6), pitch=-14, soft=0.001)
    k.box("desk", "steel", (0.042, 0.004, 0.05), (0, high, 0), soft=0.001)
    k.lathe("desk", "steel", [(0.0, high), (0.017, high), (0.017, high + 0.016), (0.0, high + 0.016)], (0, 0, 0), 8)
    if brake:
        k.box("desk", "red", (0.034, 0.005, 0.05), (0, rad * 1.95, back + rad * 0.85), pitch=24, soft=0.001)
    k.place()
    return high + 0.014


def trolley(load):
    """A cart of steel tube with three shelves. Its wheels point to wherever it was pushed last."""
    def make():
        k, rng = Thing(), random.Random(31 + load)
        wide, long_, tall = 0.46, 0.88, 0.858
        for x in (-1, 1):
            for z in (-1, 1):
                px, pz = x * (wide / 2 - 0.004), z * (long_ / 2 - 0.004)
                foot = castor(k, px * 0.94, pz * 0.97, rng.uniform(0, 360), brake=z > 0)
                pipe(k, "steel", [(px, foot, pz), (px, tall + 0.012, pz)], 0.0125)
                k.lathe("desk", "black", [(0.0135, 0.0), (0.0135, 0.012), (0.008, 0.017), (0.0, 0.017)], (px, tall + 0.005, pz), 8)
                k.lathe("desk", "black", [(0.012, 0.0), (0.026, 0.004), (0.026, 0.026), (0.012, 0.03)], (px, 0.166, pz), 10)
        for y in (0.185, 0.52, tall):
            k.box("desk", "steel", (wide - 0.012, 0.004, long_ - 0.012), (0, y, 0), soft=0.001, top=("desk", "cart_tray"))
            for s in (-1, 1):
                k.box("desk", "steel", (0.003, 0.036, long_ - 0.03), (s * (wide / 2 - 0.007), y - 0.004, 0), soft=0.001)
                k.box("desk", "steel", (wide - 0.03, 0.036, 0.003), (0, y - 0.004, s * (long_ / 2 - 0.007)), soft=0.001)
        a, z = wide / 2 - 0.004, long_ / 2
        pipe(k, "steel", [(-a, 0.79, z - 0.01), (-a, 0.79, z + 0.085), (a, 0.79, z + 0.085), (a, 0.79, z - 0.01)], 0.0115)
        pipe(k, "black", [(-a + 0.06, 0.79, z + 0.085), (a - 0.06, 0.79, z + 0.085)], 0.0155, 10)
        if load == 0:
            # Paper that has been on its way for a year.
            k.box("files", "board", (0.395, 0.272, 0.30), (0.01, 0.325, -0.21), yaw=4, soft=0.004, front=("files", "crate1"))
            k.box("files", "board", (0.403, 0.05, 0.308), (0.01, 0.445, -0.21), yaw=4, soft=0.004)
            k.box("desk", "edge", (0.208, 0.06, 0.294), (-0.05, 0.553, 0.16), yaw=-11, soft=0.001, front=("desk", "stack"))
            k.box("desk", "edge", (0.208, 0.025, 0.294), (-0.03, 0.596, 0.17), yaw=7, soft=0.001, front=("desk", "stack"))
            k.sheet("paper", "list", 0.21, 0.297, (-0.03, 0.611, 0.17), pitch=-90, yaw=2, corner=0.02)
        else:
            # The dishes of a morning nobody remembers.
            for y, mid, size in ((0.2, 0.0, (0.40, 0.006, 0.56)),):
                k.box("desk", "grey", size, (0, y, mid), soft=0.002)
                for s in (-1, 1):
                    k.box("desk", "grey", (0.006, 0.15, size[2]), (s * size[0] / 2, y + 0.075, mid), roll=-s * 4, soft=0.002)
                    k.box("desk", "grey", (size[0], 0.15, 0.006), (0, y + 0.075, mid + s * size[2] / 2), pitch=s * 4, soft=0.002)
            for x, z_, n in ((-0.07, -0.13, 5), (0.08, 0.12, 3)):
                for i in range(n):
                    k.place(x + rng.uniform(-0.006, 0.006), 0.207 + i * 0.021, z_ + rng.uniform(-0.006, 0.006), 0, rng.uniform(-3, 3), rng.uniform(-3, 3))
                    k.lathe("desk", "white", [(0.0, 0.004), (0.055, 0.002), (0.062, 0.003), (0.098, 0.017), (0.1, 0.019), (0.096, 0.0195), (0.06, 0.007), (0.0, 0.007)], sides=13)
            for i in range(5):
                k.place(0.012 * (i % 2), 0.524 + i * 0.011, -0.12 + 0.006 * i, rng.uniform(-6, 6))
                k.box("desk", ("wine", "dark")[i % 3 == 1], (0.33, 0.009, 0.45), (0, 0.006, 0), soft=0.003)
            for x, y, z_, roll in ((0.09, 0.525, 0.26, 0), (-0.08, 0.566, 0.29, 90), (-0.1, 0.863, 0.2, 0), (0.05, 0.863, 0.28, 0)):
                k.place(x, y, z_, rng.uniform(0, 360), 0, roll)
                k.lathe("desk", "white", [(0.0, 0.0), (0.028, 0.0), (0.036, 0.012), (0.04, 0.05), (0.041, 0.088), (0.038, 0.088), (0.036, 0.05), (0.03, 0.014), (0.0, 0.01)], sides=12)
            k.place()
            crumple(k, "linen3", 0.30, 0.24, (0.02, 0.862, -0.2), 30, 3, 0.03)
        k.place()
        return k
    return make


def crumple(k, patch, wide, deep, mid, yaw, seed, high=0.10):
    """A piece of cloth that was thrown there."""
    rng, n = random.Random(seed), 12
    u, v = np.meshgrid(np.linspace(-1, 1, n), np.linspace(-1, 1, n), indexing="ij")
    rim = np.clip(1 - np.maximum(np.abs(u), np.abs(v)) ** 2.4, 0, 1)
    y = high * rim ** 0.6
    for _ in range(5):
        a, f, q = rng.uniform(0, math.pi), rng.uniform(2.5, 6), rng.uniform(0, 6.3)
        y = y + rng.uniform(0.10, 0.24) * high * np.abs(np.sin((u * math.cos(a) + v * math.sin(a)) * f + q)) * (0.25 + rim)
    points = np.stack([u * wide / 2 * (1 + 0.12 * np.sin(v * 3 + seed)), y - 0.012 * (1 - rim), v * deep / 2 * (1 + 0.12 * np.sin(u * 2.6 + seed * 2))], -1)
    normals = np.cross(np.gradient(points, axis=1), np.gradient(points, axis=0))
    normals /= np.linalg.norm(normals, axis=-1, keepdims=True) + 1e-12
    a = np.arange(n * n).reshape(n, n)
    a, b, c, d = a[:-1, :-1], a[:-1, 1:], a[1:, 1:], a[1:, :-1]
    x, y0, w, h = AT["files", patch]
    uv = np.stack([(x + 4 + (u * 0.5 + 0.5) * (w - 8)) / SIZE, (y0 + 4 + (v * 0.5 + 0.5) * (h - 8)) / SIZE], -1)
    rot = turn(yaw)
    k.add("files", points.reshape(-1, 3) @ rot.T + mid, normals.reshape(-1, 3) @ rot.T, uv.reshape(-1, 2), np.stack([a, b, c, a, c, d], -1).reshape(-1, 3))


def drape(k, picture, top, half, ends, hang, side, seed):
    """A sheet over a bed, most of it pulled down on one side: flat on top, a soft bend at the
    edge, and folds that open towards the floor."""
    rng = random.Random(seed)
    q = [rng.uniform(0, 6.3) for _ in range(4)]
    s, z = np.meshgrid(np.concatenate([np.linspace(-half * 0.5, half - 0.05, 9), np.linspace(half - 0.035, half + 0.04, 7), np.linspace(half + 0.07, half + hang, 8)]), np.linspace(*ends, 26), indexing="ij")
    fold = 0.5 * np.sin(z * 21 + q[0] + s * 3) + 0.3 * np.sin(z * 37 + q[1] - s * 6) + 0.3 * np.sin(z * 9 + s * 11 + q[2])
    bend = 0.035
    over = np.clip(s - (half - bend), 0, None)
    a = np.clip(over / bend, 0, math.pi / 2)
    fall = np.clip(over - bend * math.pi / 2, 0, None)
    down = np.clip(fall / 0.25, 0, 1)
    x = np.minimum(s, half - bend) + bend * np.sin(a) + down * (0.016 + 0.024 * fold)
    y = top - bend * (1 - np.cos(a)) - fall * (1 + 0.12 * np.sin(z * 4 + q[3])) + (1 - down) * (0.006 + 0.010 * np.clip(fold, -0.4, 1))
    # The edge in the middle of the bed is not straight either.
    x = x + np.clip(1 - (s + half * 0.5) / 0.2, 0, 1) * 0.05 * np.sin(z * 6 + q[1])
    points = np.stack([side * x, y, z + 0.02 * np.sin(s * 7)], -1)
    normals = np.cross(np.gradient(points, axis=1), np.gradient(points, axis=0)) * side
    normals /= np.linalg.norm(normals, axis=-1, keepdims=True) + 1e-12
    n, m = s.shape
    g = np.arange(n * m).reshape(n, m)
    a, b, c, d = g[:-1, :-1], g[:-1, 1:], g[1:, 1:], g[1:, :-1]
    faces = np.stack([a, b, c, a, c, d] if side > 0 else [a, c, b, a, d, c], -1).reshape(-1, 3)
    x0, y0, w, h = AT["desk", picture]
    u, v = (z - ends[0]) / (ends[1] - ends[0]), (s - s.min()) / (s.max() - s.min())
    uv = np.stack([(x0 + 1 + u * (w - 2)) / SIZE, (y0 + 1 + v * (h - 2)) / SIZE], -1).reshape(-1, 2)
    points, normals = points.reshape(-1, 3), normals.reshape(-1, 3)
    k.add("desk", points, normals, uv, faces)
    k.add("desk", points - normals * 0.0015, -normals, uv, faces[:, ::-1])


def ribbon(k, patch, points, wide):
    """A strap: a band as wide as `wide` along z, seen from both sides."""
    p = bent(points, 0.02)
    way = np.gradient(p, axis=0)
    n = np.stack([-way[:, 1], way[:, 0], np.zeros(len(p))], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True) + 1e-9
    m, i = len(p), np.arange(len(p) - 1)
    x, y, w, h = AT["desk", f"_{patch}"]
    uv = np.full((2 * m, 2), [(x + w / 2) / SIZE, (y + h / 2) / SIZE])
    faces = np.concatenate([np.stack([i, i + m, i + m + 1], -1), np.stack([i, i + m + 1, i + 1], -1)])
    for side in (1, -1):
        rim = np.concatenate([p + n * 0.0012 * side + [0, 0, e * wide / 2] for e in (-1, 1)])
        k.add("desk", rim, np.concatenate([n * side] * 2), uv, faces if side > 0 else faces[:, ::-1])


def gurney():
    """What takes donors up to the laboratories, and down again. The sheet is still on it, and one
    of the straps was opened in a hurry. The head is at -z, the wall that it stands at is at +x."""
    k = Thing()
    half, end, deck, lean = 0.29, 0.93, 0.62, 27
    for x in (-1, 1):
        for z in (-1, 1):
            foot = castor(k, x * 0.235, z * 0.70, {(-1, -1): 200, (-1, 1): 160, (1, -1): 190, (1, 1): 30}[x, z], 0.075, brake=z > 0)
            pipe(k, "steel", [(x * 0.235, foot, z * 0.70), (x * 0.235, 0.25, z * 0.70)], 0.015)
        pipe(k, "grey", [(x * 0.235, 0.255, -0.76), (x * 0.235, 0.255, 0.76)], 0.017)
        pipe(k, "steel", [(x * 0.212, 0.262, -0.62), (x * 0.212, deck - 0.012, 0.44)], 0.013)
        pipe(k, "steel", [(x * 0.186, 0.262, 0.62), (x * 0.186, deck - 0.012, -0.44)], 0.013)
        pipe(k, "grey", [(x * half, deck, -end), (x * half, deck, end)], 0.016)
        k.lathe("desk", "steel", [(0.0, -0.014), (0.02, -0.014), (0.02, 0.014), (0.0, 0.014)], (x * 0.2, 0.443, -0.09), 10, roll=90)
    for z in (-0.72, 0.0, 0.72):
        pipe(k, "grey", [(-0.235, 0.255, z), (0.235, 0.255, z)], 0.013)
    for z in (-end, -0.42, 0.42, end):
        pipe(k, "grey", [(-half, deck, z), (half, deck, z)], 0.013)
    for s in (-1, 1):
        pipe(k, "steel", [(-half + 0.03, deck, s * end), (-half + 0.03, deck + 0.03, s * (end + 0.09)), (half - 0.03, deck + 0.03, s * (end + 0.09)), (half - 0.03, deck, s * end)], 0.012)
        pipe(k, "black", [(-0.13, deck + 0.03, s * (end + 0.09)), (0.13, deck + 0.03, s * (end + 0.09))], 0.017, 10)
    # A tray below, for whatever they had with them.
    k.box("desk", "dark", (0.44, 0.008, 1.0), (0, 0.276, 0.12), soft=0.002)
    for s in (-1, 1):
        k.box("desk", "dark", (0.006, 0.05, 1.0), (s * 0.22, 0.3, 0.12), soft=0.002)
        k.box("desk", "dark", (0.44, 0.05, 0.006), (0, 0.3, 0.12 + s * 0.5), soft=0.002)
    crumple(k, "linen1", 0.32, 0.42, (0.02, 0.282, 0.3), 12, 6, 0.09)
    # The mattress in two parts, the head raised on a strut.
    thick, top = 0.075, deck + 0.02 + 0.075
    k.box("desk", "dark", (0.56, 0.012, 1.25), (0, deck + 0.014, 0.30), soft=0.003)
    k.box("desk", "black", (0.6, thick, 1.26), (0, top - thick / 2, 0.31), soft=0.026, top=("desk", "vinyl"))
    c, s_ = math.cos(math.radians(lean)), math.sin(math.radians(lean))
    back = lambda along, up: (0, deck + 0.02 + along * s_ + up * c, -0.325 - along * c + up * s_ * 0.9)
    k.box("desk", "dark", (0.56, 0.012, 0.66), back(0.33, -0.005), pitch=lean, soft=0.003)
    k.box("desk", "black", (0.6, thick, 0.67), back(0.335, thick / 2), pitch=lean, soft=0.026, top=("desk", "vinyl"))
    for x in (-0.2, 0.2):
        pipe(k, "steel", [(x, deck, -0.42), (x, deck + 0.27, -0.84)], 0.011)
    k.box("desk", "wax", (0.42, 0.085, 0.27), back(0.50, thick + 0.034), pitch=lean, soft=0.04)
    # One rail is up, on the side of the wall. The other hangs down.
    for x, low, high in ((half + 0.03, deck + 0.02, deck + 0.34), (-half - 0.03, deck - 0.30, deck - 0.02)):
        pipe(k, "steel", [(x, low, -0.34), (x, high, -0.34), (x, high, 0.52), (x, low, 0.52), (x, low, -0.34)], 0.0105, 8, 0.05)
        for z in (-0.12, 0.09, 0.30):
            pipe(k, "steel", [(x, low, z), (x, high, z)], 0.007, 6)
        for z in (-0.28, 0.46):
            k.box("desk", "black", (0.05, 0.04, 0.05), (x * 0.95, deck, z), soft=0.004)
    # Straps: one is shut, one hangs down to the wheels.
    y, a = top + 0.004, 0.3
    ribbon(k, "kraft", [(-a - 0.012, deck - 0.02, 0.0), (-a - 0.008, y, 0.0), (a + 0.008, y, 0.0), (a + 0.012, deck - 0.02, 0.0)][::-1], 0.05)
    k.box("desk", "steel", (0.055, 0.008, 0.066), (-0.12, y + 0.004, 0.0), soft=0.002)
    ribbon(k, "kraft", [(-0.02, y + 0.012, 0.62), (-a - 0.012, y + 0.008, 0.62), (-a - 0.035, 0.42, 0.62), (-a - 0.03, 0.17, 0.62), (-a - 0.09, 0.10, 0.62)][::-1], 0.05)
    k.box("desk", "steel", (0.01, 0.06, 0.06), (-a - 0.095, 0.095, 0.62), roll=40, soft=0.002)
    drape(k, "bed_sheet", top + 0.004, 0.302, (0.10, 0.90), 0.36, -1, 4)
    # Whose turn it was hangs at the foot.
    k.box("desk", "cork", (0.23, 0.31, 0.005), (0.02, deck - 0.12, end + 0.026), soft=0.001)
    k.sheet("paper", "list", 0.21, 0.28, (0.02, deck - 0.125, end + 0.0295), curl=0.02)
    k.box("desk", "steel", (0.09, 0.025, 0.012), (0.02, deck + 0.026, end + 0.033), soft=0.002)
    return k


def drip_stand():
    """A stand with an empty bag. Its tube leads to nobody."""
    k = Thing()
    for i in range(5):
        a = math.radians(72 * i + 20)
        x, z = 0.25 * math.sin(a), 0.25 * math.cos(a)
        pipe(k, "steel", [(0, 0.098, 0), (x * 0.4, 0.092, z * 0.4), (x, 0.066, z)], 0.011, 8)
        k.place(x, 0, z, 72 * i + 90 + 25 * (i % 2))
        k.lathe("desk", "black", [(0, -0.011), (0.022, -0.011), (0.0255, -0.007), (0.0255, 0.007), (0.022, 0.011), (0, 0.011)], (0, 0.0255, 0.012), 10, roll=90)
        k.box("desk", "black", (0.03, 0.022, 0.03), (0, 0.052, 0.004), soft=0.004)
        k.place()
    k.lathe("desk", "black", [(0.0, 0.075), (0.03, 0.078), (0.032, 0.11), (0.018, 0.125), (0.0, 0.125)], sides=12)
    pipe(k, "steel", [(0, 0.1, 0), (0, 1.12, 0)], 0.0125, 10)
    pipe(k, "steel", [(0, 1.1, 0), (0, 1.86, 0)], 0.0085, 8)
    k.lathe("desk", "black", [(0.013, 1.09), (0.02, 1.095), (0.02, 1.13), (0.0088, 1.137)], sides=10)
    for a in (0, 90):
        rot = turn(a)
        pipe(k, "steel", [rot @ np.array(q) for q in ((-0.105, 1.835, 0), (-0.115, 1.80, 0), (-0.085, 1.80, 0), (0, 1.845, 0), (0.085, 1.80, 0), (0.115, 1.80, 0), (0.105, 1.835, 0))], 0.0045, 6, 0.02)
    # The bag has fallen flat, with a last rim of something brown in it.
    k.box("desk", "straw", (0.095, 0.17, 0.010), (0.1, 1.70, 0), yaw=8, soft=0.005)
    k.box("desk", "soil", (0.085, 0.020, 0.0125), (0.1, 1.629, 0), yaw=8, soft=0.005)
    k.sheet("paper", "invoice", 0.06, 0.08, (0.099, 1.71, 0.0056), yaw=8)
    k.cable("desk", "straw", [(0.1, 1.615, 0), (0.1, 1.50, 0.005), (0.09, 1.20, 0.03), (0.05, 0.92, 0.05), (0.02, 0.86, 0.02), (0.03, 1.0, -0.02), (0.06, 0.96, 0.02), (0.05, 0.62, 0.05), (0.07, 0.40, 0.07)], 0.0024)
    k.lathe("desk", "straw", [(0.0, -0.028), (0.008, -0.026), (0.009, 0.012), (0.004, 0.02), (0.0, 0.02)], (0.1, 1.55, 0.002), 8)
    return k


def laundry():
    """A sack in a frame, with more in it than it holds."""
    k, rng = Thing(), random.Random(9)
    a, b, high = 0.30, 0.44, 0.90
    for x in (-1, 1):
        for z in (-1, 1):
            foot = castor(k, x * (a - 0.02), z * (b - 0.02), rng.uniform(0, 360))
            pipe(k, "grey", [(x * a, foot, z * b), (x * a, high, z * b)], 0.014)
    for y, r_ in ((0.17, 0.014), (high, 0.0165)):
        pipe(k, "grey", [(0, y, -b), (a, y, -b), (a, y, b), (-a, y, b), (-a, y, -b), (0, y, -b)], r_, 8, 0.05)
    # Four sides that bulge, wrapped over the upper rail.
    n, m = 9, 8
    for i, (nx, nz, wide) in enumerate(((0, 1, 2 * a), (1, 0, 2 * b), (0, -1, 2 * a), (-1, 0, 2 * b))):
        u, v = np.meshgrid(np.linspace(-1, 1, n), np.linspace(0, 1, m), indexing="ij")
        full = (1 - u ** 2) * np.sin(math.pi * np.clip(v * 1.15, 0, 1) ** 0.8)
        out = 0.018 + 0.05 * full + 0.008 * np.sin(u * 7 + i * 2 + v * 5) * (0.3 + v) - 0.06 * v ** 3
        far = (b if nz else a) + out
        side = u * (wide / 2 + 0.012 - 0.05 * v ** 3)
        points = np.stack([nx * far + nz * side, high + 0.017 - v * (high - 0.24), nz * far - nx * side], -1)
        normals = np.cross(np.gradient(points, axis=1), np.gradient(points, axis=0))
        normals /= np.linalg.norm(normals, axis=-1, keepdims=True) + 1e-12
        g = np.arange(n * m).reshape(n, m)
        p0, p1, p2, p3 = g[:-1, :-1], g[:-1, 1:], g[1:, 1:], g[1:, :-1]
        x0, y0, w, h = AT["desk", "laundry_bag"]
        if i:
            y0, h = y0 + h * 0.70, h * 0.28  # no words on the other sides
        uv = np.stack([(x0 + 1 + (u * 0.5 + 0.5) * (w - 2)) / SIZE, (y0 + 1 + v * (h - 2)) / SIZE], -1)
        k.add("desk", points.reshape(-1, 3), normals.reshape(-1, 3), uv.reshape(-1, 2), np.stack([p0, p1, p2, p0, p2, p3], -1).reshape(-1, 3))
    k.box("desk", "dark", (2 * a - 0.02, 0.01, 2 * b - 0.02), (0, 0.25, 0), soft=0.002)
    for i, (x, z, w, d, yaw, patch) in enumerate(((0.0, 0.0, 0.60, 0.86, 0, "linen1"), (-0.09, 0.16, 0.42, 0.40, 35, "linen0"), (0.10, -0.14, 0.40, 0.46, -20, "linen2"), (0.02, 0.26, 0.36, 0.30, 70, "linen3"), (-0.06, -0.22, 0.34, 0.32, 10, "linen1"))):
        crumple(k, patch, w, d, (x, high - 0.05 + (0.055 if i else 0), z), yaw, 20 + i, (0.09, 0.085, 0.10, 0.07, 0.09)[i])
    # A sleeve over the rail.
    ribbon(k, "blue", [(0.12, high + 0.05, 0.10), (a + 0.012, high + 0.022, 0.10), (a + 0.045, high - 0.10, 0.10), (a + 0.062, high - 0.36, 0.10)][::-1], 0.12)
    return k


def sign(name, w, patch="steel"):
    a, b = SIGN[name][:2]
    return lambda: panel("sign", name, w, w * b / a, 0.012, patch, 0.004)


THINGS = {f.__name__: f for f in (desk_a, desk_b, desk_c, desk_d, pinned_a, pinned_b, pinned_c, white_board, cork_board, floor_directory, menu_board, exit_box, fire_plan,
                                  paper_broken, vault_wall, lockers, camera_wall, xray_screen, magazines, forms, steel_logo, desk_e, desk_f, meeting, reams)}
THINGS |= {"files_a": files(1), "files_b": files(2), "files_c": files(3), "shred": shred, "card_a": card(0), "card_b": card(1), "card_c": card(2), "coat_dark": coat("wool", "coat"), "coat_tan": coat("tan", "tan")}
THINGS |= {plate_name(n).replace("door", "plate_"): sign(plate_name(n), 0.16, "bronze") for n in PLATES}
THINGS |= {"flag_" + n: (lambda n: lambda: flag_box("flag_" + n))(n) for n in FLAGS}
THINGS |= {"over_security": over_security, "cross_sign": cross_sign, "queue_board": queue_board, "shrine": shrine, "shrine_lit": shrine_lit, "dead_tree": dead_tree, "storey_0": lambda: numeral("0"), "storey_1": lambda: numeral("1")}
THINGS |= {"linen_a": linen(4), "linen_b": linen(9), "linen_c": linen(14)}
THINGS |= {"trolley_a": trolley(0), "trolley_b": trolley(1), "gurney": gurney, "drip_stand": drip_stand, "laundry": laundry}
THINGS |= {"lane_sign": lane_sign, "roll_up": roll_up, "kiosk": kiosk(), "kiosk_dead": kiosk(True)}
THINGS |= {"mark_" + n: mark(n, w) for n, w in (("wait", 0.46), ("scuffs", 1.5), ("tape", 1.0), ("rings", 0.8), ("mend", 0.46), ("crack_a", 1.5), ("crack_b", 0.95))}
THINGS |= {"mark_gone": lambda: wallmark("gone", 0.86), "old_lobby": lambda: framed("old_lobby"), "old_street": lambda: framed("old_street")}
THINGS |= {"vendor_slake": vendor(0), "vendor_mnemo": vendor(1), "vendor_slake_lit": vendor_light(0), "vendor_mnemo_lit": vendor_light(1)}
THINGS |= {"sign_clients": sign("clients", 0.6), "sign_donors": sign("donors", 0.6), "sign_staff": sign("staff", 0.34), "sign_armoury": sign("weapons", 0.36), "sign_vaults": sign("vault", 0.6), "sign_xray": sign("radiation", 0.14)}


def main():
    global FONTS
    FONTS = fonts = Path(sys.argv[1]).resolve()
    shape_home.OUT = STORE / "models"
    for sheet, (items, *_) in SHEETS.items():
        arrange(sheet, items)
    with tempfile.TemporaryDirectory() as work:
        conf = Path(work) / "fonts.conf"
        conf.write_text(f'<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig><dir>{fonts}</dir><cachedir>{work}/cache</cachedir></fontconfig>')
        env = {**os.environ, "FONTCONFIG_FILE": str(conf)}
        with ThreadPoolExecutor(4) as pool:
            list(pool.map(lambda s: draw(s, env), SHEETS))
    nodes = {}
    for name, make in THINGS.items():
        merged = {}
        for sheet, *rest in make().parts:
            merged.setdefault(sheet, []).append(rest)
        nodes[name] = []
        for sheet, parts in merged.items():
            before = np.cumsum([0] + [len(p[0]) for p in parts])
            nodes[name].append((sheet, *(np.concatenate([p[i] for p in parts]) for i in range(3)), np.concatenate([p[3] + b for p, b in zip(parts, before)])))
    shape_home.write(NAME, {s: (f"{s}.png", f"{s}_arm.png", f"{s}_normal.png", s == "marks") for s in SHEETS}, nodes)


if __name__ == "__main__":
    main()
