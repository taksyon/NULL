#!/usr/bin/env python3
"""The doors of the two lower storeys: painted steel, veneer, black glass, and those of the lift.

    nix-shell -p 'python3.withPackages(p: [p.numpy p.fonttools])' imagemagick \\
        --run 'python3 tools/shape_doors.py FOLDER_WITH_FONTS'
    tools/extras.py pack ground

A door is what everybody looks at before a room, from as close as an arm is long. So these are
painted pixel by pixel and not drawn: where hands reach for the edge the paint is gone, shoes
and trolleys leave black marks in their own height, water has run down below the window, and
where paint is missing one sees first the primer and then the rust. src/rooms/doorways.rs knows
which door gets which leaf, moves them, and builds the frames around them.

All measures of a leaf are metres from its opening edge and from the floor. The same numbers
place the parts of the shape and the dirt around them.
"""
import math
import os
import random
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np

import shape_ground as ground
import shape_home
from shape_ground import BAR, BOLD, HAND, SIZE, Thing, r, render, t
from shape_home import arm, bumps, noise, save

NAME = "ground_doors"
KANJI = "Noto Sans CJK JP"
# Metres on a leaf: width and height.
PLANT, OFFICE, FRONT, LIFT = (1.58, 2.46), (1.58, 2.46), (0.95, 2.85), (0.80, 2.46)
TALL = 777  # pixels of a leaf from top to bottom
ENV = {}


# --- Paint --------------------------------------------------------------------

def step(a, b, x):
    q = np.clip((x - a) / (b - a), 0, 1)
    return q * q * (3 - 2 * q)


def rgb(code):
    return np.array([int(code[i:i + 2], 16) for i in (1, 3, 5)]) / 255


def mix(a, b, k):
    return a + (b - a) * (k[..., None] if np.ndim(a) == 3 or np.ndim(b) == 3 or np.ndim(b) == 1 and np.ndim(k) == 2 else k)


def grow(mask, n):
    """The same patches, `n` pixels wider."""
    for _ in range(n):
        mask = np.maximum.reduce([mask, np.roll(mask, 1, 0), np.roll(mask, -1, 0), np.roll(mask, 1, 1), np.roll(mask, -1, 1)])
    return mask


def drawn(svg, w, h, ground_="#000"):
    """A drawing of `w` by `h` pixels as numbers from 0 to 1."""
    page = f'<svg x="0" y="0" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{svg}</svg>'
    return render(page, ENV, ground=ground_)[:h, :w]


def sticker(svg, w, h):
    """Colour and cover of a drawing with holes: drawn on black and on white."""
    a, b = drawn(svg, w, h, "#000"), drawn(svg, w, h, "#fff")
    cover = 1 - np.clip((b - a).mean(-1), 0, 1)
    return a / np.maximum(cover, 1e-3)[..., None], cover


class Skin:
    """A piece of surface that is being painted: colour, roughness, metal, and height in pixels."""

    def __init__(self, w, h, size, seed, paint, rough, metal=0.0):
        self.w, self.h, self.size, self.seed = w, h, size, seed
        self.k = h / size[1]  # pixels per metre
        y, x = np.mgrid[0:h, 0:w] + 0.5
        self.x, self.y = x / w * size[0], (h - y) / h * size[1]
        self.colour = np.empty((h, w, 3))
        self.colour[:] = rgb(paint)
        self.rough, self.metal, self.height = np.full((h, w), float(rough)), np.full((h, w), float(metal)), np.zeros((h, w))
        self.rng = random.Random(seed)

    def noise(self, a, b, i, octaves=5):
        return noise(self.h, self.w, (max(1, a), max(1, b)), self.seed * 100 + i, octaves)

    def blend(self, k, colour, rough=None, metal=None):
        k = np.clip(k, 0, 1)
        self.colour += (np.asarray(colour) - self.colour) * k[..., None]
        if rough is not None:
            self.rough += (rough - self.rough) * k
        if metal is not None:
            self.metal += (metal - self.metal) * k

    def darken(self, k, tone=(0.72, 0.80, 0.92)):
        """Dirt: takes away more blue than red."""
        self.colour *= 1 - np.clip(k, 0, 1)[..., None] * np.array(tone)

    def edge(self):
        return np.minimum.reduce([self.x, self.size[0] - self.x, self.y, self.size[1] - self.y])

    def strokes(self, svg):
        return drawn(svg, self.w, self.h).mean(-1)

    def px(self, x, y):
        return x / self.size[0] * self.w, self.h - y / self.size[1] * self.h

    def around(self, boxes, wide=0.02, soft=0.012):
        """Dirt that a cloth never gets out: a dark seam around everything that is screwed on."""
        out = ""
        for x0, x1, y0, y1 in boxes:
            (a, b), (c, d) = self.px(x0, y1), self.px(x1, y0)
            out += f'<rect x="{a:.1f}" y="{b:.1f}" width="{c - a:.1f}" height="{d - b:.1f}" fill="none" stroke="#fff" stroke-width="{wide * self.k:.1f}" filter="url(#f)"/>'
        return self.strokes(f'<filter id="f" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="{soft * self.k:.2f}"/></filter>{out}')

    def scratches(self, n, y, long, lean, wide=(0.4, 1.2), x=None, seed=0):
        """Thin lines at the height `y` (middle, spread), `lean` degrees out of the horizontal."""
        rng, out = random.Random(self.seed * 31 + seed), ""
        for _ in range(n):
            a = math.radians(rng.gauss(lean[0], lean[1]))
            l = rng.uniform(*long) * rng.uniform(0.4, 1)
            cx = rng.uniform(0, self.size[0]) if x is None else rng.gauss(*x)
            cy = rng.gauss(*y)
            (x0, y0), (x1, y1) = self.px(cx - l / 2 * math.cos(a), cy - l / 2 * math.sin(a)), self.px(cx + l / 2 * math.cos(a), cy + l / 2 * math.sin(a))
            bend = rng.gauss(0, 0.05) * l * self.k
            out += (f'<path d="M{x0:.1f} {y0:.1f}Q{(x0 + x1) / 2 + bend:.1f} {(y0 + y1) / 2 + bend:.1f} {x1:.1f} {y1:.1f}" fill="none" stroke="#fff" '
                    f'stroke-opacity="{rng.uniform(0.15, 1) ** 1.5:.2f}" stroke-width="{rng.uniform(*wide):.2f}" stroke-linecap="round"/>')
        return self.strokes(out)

    def smears(self, n, at, spread, seed=0):
        """What hands leave: palms and dragged fingers, soft at the rim."""
        rng, out = random.Random(self.seed * 57 + seed), ""
        for _ in range(n):
            x, y = self.px(rng.gauss(at[0], spread[0]), rng.gauss(at[1], spread[1]))
            turn, k = rng.gauss(0, 24), self.k
            hand = f'<ellipse cx="0" cy="{0.035 * k:.1f}" rx="{0.036 * k:.1f}" ry="{0.042 * k:.1f}"/>'
            for i in range(4):
                f = (i - 1.5) * 0.021 * k
                hand += f'<rect x="{f - 0.0075 * k:.1f}" y="{(-0.085 + abs(i - 1.3) * 0.010) * k:.1f}" width="{0.015 * k:.1f}" height="{0.075 * k:.1f}" rx="{0.0075 * k:.1f}"/>'
            drag = rng.choice([0, 0, rng.uniform(0.02, 0.12)]) * k
            for j in range(4 if drag else 1):
                out += f'<g transform="translate({x:.1f} {y + drag * j / 4:.1f}) rotate({turn:.0f})" fill="#fff" opacity="{rng.uniform(0.10, 0.34):.2f}">{hand}</g>'
        return self.strokes(f'<filter id="s" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="1.6"/></filter><g filter="url(#s)">{out}</g>')

    def stick(self, svg, x, y, wide, tall, box, lean=0.0, rough=0.6, worn=0.0):
        """A printed sticker, `box` = its own measures. `worn` tears away that much of it."""
        a, b = self.px(x, y)
        k = wide * self.k / box[0]
        colour, cover = sticker(f'<g transform="translate({a:.1f} {b:.1f}) rotate({lean}) scale({k:.4f})">{svg}</g>', self.w, self.h)
        if worn:
            rag = self.noise(40, 26, 70 + int(x * 100), 4) * 0.6 + self.noise(150, 100, 71, 2) * 0.4
            cover = cover * step(worn, worn + 0.06, rag)
        shade = np.roll(cover, (1, 1), (0, 1)) * (1 - cover)
        self.darken(shade * 0.5)
        self.blend(cover, colour, rough, 0)
        self.height += cover * 0.35


def painted(w, h, size, seed, paint, parts, gone=0.0):
    """Sheet steel with two coats of paint, twenty years later."""
    s = Skin(w, h, size, seed, paint, 0.46)
    broad, fine, crumbs = s.noise(4, 3, 1, 6), s.noise(46, 30, 2, 4), s.noise(190, 120, 3, 3)
    s.colour *= (0.84 + 0.32 * broad)[..., None]
    s.rough += (broad - 0.5) * 0.16 + (fine - 0.5) * 0.14
    s.height += s.noise(260, 170, 4, 2) * 0.18
    # Water runs down in tongues, from the top and from below everything that sticks out.
    drip = step(0.50, 0.74, s.noise(2, 74, 5, 4) * 0.8 + s.noise(9, 40, 6, 3) * 0.2)
    ledge = np.maximum(0, 1 - (size[1] - s.y) / 0.9)
    for x0, x1, y0, _ in parts:
        inside = step(x0 - 0.02, x0 + 0.02, s.x) * step(x1 + 0.02, x1 - 0.02, s.x)
        ledge = np.maximum(ledge, inside * np.where(s.y < y0, np.clip(1 - (y0 - s.y) / 0.55, 0, 1), 0) * 1.2)
    s.darken(drip * ledge * 0.55)
    s.rough += drip * ledge * 0.18
    # The lower half meter gets the mop, and what the mop leaves behind.
    foot = np.clip(1 - s.y / 0.62, 0, 1)
    s.darken(foot ** 1.4 * (0.35 + 0.6 * fine))
    s.darken(s.around(parts) * 0.75)
    s.darken(np.clip(1 - s.edge() / 0.03, 0, 1) * 0.35 * fine)
    # Shoes that keep a door from closing, trolleys, chair backs.
    scuff = s.scratches(26, (0.42, 0.06), (0.05, 0.34), (6, 16), (1.2, 4.2), seed=1) + s.scratches(16, (1.06, 0.03), (0.1, 0.7), (0, 2.5), (1.0, 3.0), seed=2)
    s.blend(scuff * step(0.30, 0.62, crumbs) * 0.8, rgb("#0c0d0e"), 0.72)
    # Hands: paint gets dark and shiny long before it is gone.
    hand = np.exp(-((s.x - 0.05) / 0.10) ** 2 - ((s.y - 1.16) / 0.30) ** 2)
    s.darken(hand * (0.35 + 0.4 * fine))
    s.rough -= hand * 0.14
    grease = s.smears(16, (0.16, 1.28), (0.13, 0.17), 3) + s.smears(5, (0.9, 1.35), (0.3, 0.2), 4)
    s.darken(grease * 0.55)
    s.rough -= grease * 0.10
    # Scratches down to the primer.
    line = s.scratches(70, (0.9, 0.36), (0.02, 0.30), (0, 22), seed=5) + s.scratches(30, (1.12, 0.10), (0.02, 0.12), (75, 25), x=(0.10, 0.06), seed=6)
    s.blend(line * 0.55, rgb("#7d8078"), 0.6)
    s.height -= line * 0.3
    # Chips: most at the edge that shuts, some at the foot, a few where something hit it.
    hits = step(0.60, 0.76, s.noise(9, 7, 10, 3)) * step(1.5, 0.9, s.y)
    near = np.exp(-s.edge() / 0.010) * 0.20 + np.exp(-s.x / 0.012) * 0.12 * step(0.2, 0.7, s.y) + hand * 0.10 + np.clip(1 - s.y / 0.4, 0, 1) * 0.05 + hits * 0.09
    tear = fine * 0.42 + crumbs * 0.58 + near - 0.055 + gone
    chip, rim = step(0.735, 0.75, tear), step(0.705, 0.72, tear)
    s.blend(rim, rgb("#6f6a5e") * (0.75 + 0.4 * crumbs)[..., None], 0.75)
    rust = step(0.42, 0.62, s.noise(20, 14, 8, 4))
    s.blend(chip, mix(rgb("#5b5e60") * np.ones((h, w, 1)), rgb("#3e2215") * (0.7 + 0.7 * crumbs)[..., None], rust), 0.55 + 0.35 * rust, 0.85 * (1 - rust))
    s.height -= rim * 0.5 + chip * 0.5
    # And what the rust has done to the paint below it.
    weep = np.zeros((h, w))
    source = chip * rust * step(0.55, 0.75, s.noise(14, 30, 9, 3))
    for i in range(1, 70):
        weep = np.maximum(weep, np.roll(source, i, 0) * (1 - i / 70))
    s.blend(weep * 0.34, rgb("#4a2a17"), 0.8)
    return s


def label(kind):
    """Small print on doors: (drawing, width, height)."""
    if kind == "shut":
        return (r(0, 0, 200, 92, "#a89a3c", 'rx="6"') + r(6, 6, 188, 80, "none", 'rx="4" stroke="#1b1a14" stroke-width="3"') + t(100, 40, 30, "KEEP SHUT", "#1b1a14", BOLD, "middle") + t(100, 72, 25, "常時閉鎖", "#1b1a14", KANJI, "middle", 'font-weight="700"'), 200, 92)
    if kind == "quiet":
        return (r(0, 0, 190, 86, "#b9b5a6", 'rx="4"') + t(95, 36, 25, "PLEASE CLOSE", "#33312c", BOLD, "middle") + t(95, 64, 19, "somebody is working", "#4b4840", BAR, "middle"), 190, 86)
    if kind == "code":
        return (r(0, 0, 120, 60, "#9c9a90", 'rx="3"') + "".join(r(10 + i * 4.6, 8, 1.2 + (i * 7 % 5) * 0.6, 32, "#1d1d1d") for i in range(21)) + t(60, 54, 12, "VNS 0417-88", "#1d1d1d", BAR, "middle"), 120, 60)
    if kind == "tape":
        return (t(0, 34, 40, "NOT AN EXIT", "#1c1c1c", HAND), 240, 48)
    raise KeyError(kind)


# The parts of each leaf: left, right, bottom, top.
PLANT_PARTS = {"kick": (0.03, 1.55, 0.02, 0.34), "rail": (0.36, 1.555, 0.86, 0.975), "eye": (0.235, 0.455, 1.16, 2.04), "cup": (0.065, 0.165, 0.95, 1.29)}
OFFICE_PARTS = {"kick": (0.02, 1.56, 0.01, 0.21), "eye": (0.23, 0.40, 0.62, 2.12), "cup": (0.06, 0.15, 0.94, 1.24)}


def plant(which):
    def make(w, h):
        s = painted(w, h, PLANT, 11 + which, ["#454d4a", "#434a4e"][which], list(PLANT_PARTS.values()), [0.0, 0.012][which])
        # The two sheets that the leaf is folded from meet beside the middle.
        seam = np.abs(s.x - 1.02)
        s.darken(np.exp(-(seam / 0.004) ** 2) * 0.75 * step(1.0, 1.06, s.y))
        s.height -= np.exp(-(seam / 0.003) ** 2) * 1.2
        # Where a notice hung: glue, and cleaner paint below it.
        x0, y0 = [(0.86, 1.72), (1.12, 1.62)][which]
        rest = step(x0, x0 + 0.004, s.x) * step(x0 + 0.215, x0 + 0.211, s.x) * step(y0 - 0.30, y0 - 0.296, s.y) * step(y0, y0 - 0.004, s.y)
        s.blend(rest * step(0.44, 0.52, s.noise(30, 24, 20, 4)) * 0.55, rgb("#8c8672"), 0.8)
        s.darken(-rest * 0.12)
        for kind, x, y, wide, lean, worn in ([("shut", 0.60, 1.60, 0.17, -1.2, 0.36), ("code", 1.40, 2.30, 0.09, 0, 0.0)], [("shut", 0.62, 1.52, 0.17, 2.0, 0.44), ("code", 0.92, 0.70, 0.09, 1, 0.3)])[which]:
            svg, a, b = label(kind)
            s.stick(svg, x, y, wide, 0, (a, b), lean, worn=worn)
        return s
    return make


def rows(u, per_metre, seed):
    """Soft stripes of random darkness, laid out along `u`."""
    dark = np.random.default_rng(seed).random(4096)
    q = u * per_metre + 700
    i, f = np.floor(q).astype(int), q % 1
    f = f * f * (3 - 2 * f)
    return dark[i % 4096] * (1 - f) + dark[(i + 1) % 4096] * f


def wood(which):
    """Veneer that has seen water at the bottom and hands at the edge."""
    def make(w, h):
        s = Skin(w, h, OFFICE, 31 + which, ["#443122", "#3f2e20"][which], 0.42)
        # Two sheets of veneer, mirrored at the seam as a joiner would do it. The year rings
        # of a plank stand in each other like narrow arches.
        bend = (s.noise(3, 3, 1, 3) - 0.5) * 0.06 + (s.noise(12, 5, 2, 3) - 0.5) * 0.012
        u = np.hypot(np.abs(s.x - 0.79) - 0.30 + bend, (s.y - [0.5, 1.6][which]) * 0.13)
        rings = rows(u, 34, s.seed) * 0.5 + rows(u, 95, s.seed + 1) * 0.3 + rows(u, 240, s.seed + 2) * 0.2
        fibre = noise(h, w, (10, 330), s.seed * 100 + 4, 3)
        pores = step(0.62, 0.80, noise(h, w, (60, 380), s.seed * 100 + 5, 2))
        s.colour *= (0.62 + 0.62 * rings + 0.34 * (fibre - 0.5))[..., None]
        s.darken(pores * 0.20)
        s.height -= pores * 0.25 + rings * 0.05
        broad, fine, crumbs = s.noise(4, 3, 6, 6), s.noise(46, 30, 7, 4), s.noise(190, 120, 8, 3)
        s.colour *= (0.86 + 0.28 * broad)[..., None]
        s.rough += (broad - 0.5) * 0.2 + (fine - 0.5) * 0.12
        parts = list(OFFICE_PARTS.values())
        s.darken(s.around(parts) * 0.6)
        # Varnish that has gone white where a wet mop hits it every night.
        foot = np.clip(1 - (s.y - 0.18) / 0.34, 0, 1) * step(0.40, 0.66, s.noise(8, 14, 9, 5))
        s.blend(foot * 0.30, rgb("#8a8172"), 0.8)
        s.darken(np.clip(1 - s.y / 0.5, 0, 1) ** 1.5 * (0.3 + 0.5 * fine))
        # The lower corner has swollen and come apart.
        lost = step(0.60, 0.63, fine * 0.5 + crumbs * 0.25 + np.exp(-np.hypot(s.x - 1.58, s.y - 0.22) / 0.10) * 0.42 + np.exp(-s.edge() / 0.008) * 0.12)
        s.blend(lost, rgb("#7a6242") * (0.6 + 0.6 * crumbs)[..., None], 0.85)
        s.height -= lost * 1.4
        hand = np.exp(-((s.x - 0.06) / 0.11) ** 2 - ((s.y - 1.12) / 0.27) ** 2)
        s.darken(hand * (0.45 + 0.4 * fine))
        s.rough -= hand * 0.12
        grease = s.smears(14, (0.16, 1.24), (0.10, 0.15), 3) + s.smears(4, (0.95, 1.3), (0.25, 0.2), 4)
        s.darken(grease * 0.4)
        s.rough += grease * 0.10
        scuff = s.scratches(24, (0.36, 0.08), (0.04, 0.26), (5, 18), (1.2, 3.6), seed=1) + s.scratches(12, (0.79, 0.03), (0.1, 0.6), (0, 2), (0.8, 2.4), seed=2)
        s.blend(scuff * step(0.3, 0.6, crumbs) * 0.7, rgb("#0e0c0a"), 0.7)
        line = s.scratches(46, (0.95, 0.35), (0.02, 0.22), (0, 26), seed=5) + s.scratches(24, (1.08, 0.10), (0.02, 0.10), (70, 25), x=(0.12, 0.05), seed=6)
        s.blend(line * 0.5, rgb("#a08a68"), 0.7)
        s.height -= line * 0.4
        for kind, x, y, wide, lean, worn in ([("quiet", 0.62, 1.55, 0.18, 1.6, 0.0)], [("code", 0.60, 2.32, 0.08, 0, 0.3)])[which]:
            svg, a, b = label(kind)
            s.stick(svg, x, y, wide, 0, (a, b), lean, worn=worn)
        return s
    return make


def brushed(w, h, size, seed, paint="#7e8385", rough=0.34, along=False):
    """Stainless steel. The lines of the brush run upright, or `along` the piece."""
    s = Skin(w, h, size, seed, paint, rough, 1.0)
    grain = noise(h, w, (6, w // 2) if not along else (h // 2, 6), seed * 100 + 1, 2)
    s.colour *= (0.86 + 0.28 * grain)[..., None]
    s.rough += (grain - 0.5) * 0.22
    s.height += grain * 0.22
    broad = s.noise(3, 3, 2, 5)
    s.colour *= (0.82 + 0.36 * broad)[..., None]
    s.rough += (broad - 0.5) * 0.2
    return s


def lift(which):
    """Everybody in the building has stood in front of this one, with keys in their hand."""
    def make(w, h):
        s = brushed(w, h, LIFT, 51 + which)
        # Dents of trolleys. They bend the mirror image long before they are seen themselves.
        for _ in range(5):
            x, y, a = s.rng.uniform(0.1, 0.7), s.rng.choice([s.rng.uniform(0.2, 0.5), s.rng.uniform(0.8, 1.1)]), s.rng.uniform(0.03, 0.09)
            s.height -= np.exp(-((s.x - x) ** 2 + (s.y - y) ** 2) / a ** 2) * a * 60
        line = s.scratches(120, (0.95, 0.4), (0.02, 0.35), (0, 24), (0.3, 1.0), seed=5) + s.scratches(40, (0.35, 0.12), (0.05, 0.5), (0, 6), (0.4, 1.4), seed=6)
        s.blend(line * 0.6, rgb("#b0b4b4"), 0.45)
        s.height -= line * 0.4
        words = [t(0, 0, 40, "I WAS 4112", "#fff", "Rock Salt", extra='transform="rotate(-7)"'), t(0, 0, 34, "mira + ?", "#fff", "Rock Salt", extra='transform="rotate(4)"')][which]
        x, y = s.px(*[(0.20, 1.44), (0.30, 1.30)][which])
        cut = s.strokes(f'<g transform="translate({x:.0f} {y:.0f}) scale(.46)" stroke="#fff" stroke-width="1">{words}</g>')
        s.blend(cut * 0.75, rgb("#c0c4c4"), 0.4)
        s.height -= cut * 0.7
        grease = s.smears(26, (0.40, 1.24), (0.2, 0.2), 3)
        s.darken(grease * 0.35)
        s.rough += grease * 0.16
        s.darken(np.clip(1 - s.y / 0.55, 0, 1) ** 1.5 * (0.35 + 0.5 * s.noise(40, 14, 7, 4)))
        s.rough += np.clip(1 - s.y / 0.5, 0, 1) * 0.2
        scuff = s.scratches(24, (0.26, 0.10), (0.04, 0.22), (6, 18), (1, 3.4), seed=1)
        s.blend(scuff * 0.7, rgb("#0b0c0d"), 0.75, 0.2)
        drip = step(0.56, 0.78, s.noise(2, 40, 9, 4))
        s.darken(drip * 0.30)
        s.rough += drip * 0.14
        near = np.minimum(s.x, LIFT[0] - s.x)
        s.darken(np.exp(-near / 0.012) * 0.5)
        if which == 0:  # a sticker nobody could scratch off completely
            svg = r(0, 0, 120, 120, "#7a231c", 'rx="60"') + t(60, 52, 27, "ASK FOR", "#d8d2c4", BOLD, "middle") + t(60, 82, 27, "A COPY", "#d8d2c4", BOLD, "middle")
            s.stick(svg, 0.50, 1.86, 0.13, 0, (120, 120), 9, worn=0.47)
        return s
    return make


def pane(which):
    """Black film on glass, cleaned as far as an arm reaches."""
    def make(w, h):
        s = Skin(w, h, FRONT, 71 + which, "#0b0d0f", 0.09)
        broad, fine = s.noise(4, 3, 1, 6), s.noise(50, 20, 2, 4)
        # Wide arcs of a cloth, and a grey rim it never gets to.
        cx, cy = 0.42, 0.9
        arc = rows(np.hypot(s.x - cx, s.y - cy) + 0.05 * s.noise(3, 3, 3, 2), 46, s.seed) * 0.6 + rows(np.hypot(s.x - cx, s.y - cy), 170, s.seed + 1) * 0.4
        wipe = step(0.50, 0.85, arc) * step(0.42, 0.68, broad)
        s.blend(wipe * 0.035, rgb("#7a7d7c"), None)
        s.rough += wipe * 0.14 + (fine - 0.5) * 0.06
        rim = np.exp(-np.minimum(np.minimum(s.x - 0.075, 0.875 - s.x), 9) / 0.03)
        s.blend(np.clip(rim, 0, 1) * (0.10 + 0.16 * fine), rgb("#6a675e"), 0.7)
        # Rain that dried.
        drops = step(0.70, 0.78, s.noise(150, 50, 4, 2))
        run = step(0.60, 0.80, s.noise(3, 60, 5, 4)) * step(0.4, 0.6, s.noise(12, 20, 6, 3))
        s.blend(drops * 0.10 + run * 0.10, rgb("#8d8a80"), 0.6)
        s.blend(np.clip(1 - s.y / 0.6, 0, 1) ** 1.6 * (0.2 + 0.5 * fine), rgb("#4b463d"), 0.85)
        grease = s.smears(34, (0.26, 1.35), (0.16, 0.2), 3)
        s.blend(grease * 0.16, rgb("#8f8c84"), None)
        s.rough += grease * 0.42
        line = s.scratches(40, (1.2, 0.5), (0.02, 0.2), (0, 30), (0.3, 0.8), seed=5)
        s.blend(line * 0.35, rgb("#8a8d8d"), 0.5)
        # A band against people walking into it. Half of the marks have been picked off.
        band = ""
        for i in range(17):
            if (i * 7 + which * 3) % 11 in (2, 5, 6):
                continue
            x, y = s.px(0.115 + i * 0.045, 1.46)
            band += f'<rect x="{x:.1f}" y="{y:.1f}" width="6.4" height="6.4" fill="#fff" transform="rotate({(i * 13) % 5 - 2} {x} {y})"/>'
        s.blend(s.strokes(band) * 0.62 * step(0.25, 0.4, fine), rgb("#a7a9a4"), 0.6)
        if which == 0:
            hours = (t(0, 40, 54, "VOSS", "#c9c9c2", "Anton") + t(0, 78, 25, "NEURAL SYSTEMS", "#c9c9c2", BOLD)
                     + t(0, 124, 21, "Clients   always", "#b5b5ae") + t(0, 150, 21, "Donors   20:00 to 6:00", "#b5b5ae") + t(0, 190, 18, "No weapons. No recordings.", "#b5b5ae") + t(0, 212, 18, "Leave nothing behind.", "#b5b5ae"))
            s.stick(hours, 0.45, 2.20, 0.34, 0, (230, 220), rough=0.6, worn=0.30)
        return s
    return make


def crack(w, h):
    """Somebody has run against a pane. Tape holds it together."""
    s = Skin(w, h, (0.52, 0.52), 75, "#0b0d0f", 0.10)
    s.rough += (s.noise(20, 20, 2, 4) - 0.5) * 0.1
    x, y = s.px(0.27, 0.25)
    rng, web = random.Random(5), ""
    for i in range(15):
        a, px, py = i / 15 * 6.283 + rng.gauss(0, 0.15), x, y
        for _ in range(rng.randint(3, 6)):
            qx, qy = px + math.cos(a) * rng.uniform(8, 26), py + math.sin(a) * rng.uniform(8, 26)
            web += f'<path d="M{px:.1f} {py:.1f}L{qx:.1f} {qy:.1f}" stroke="#fff" stroke-width="{rng.uniform(0.5, 1.3):.1f}" stroke-opacity="{rng.uniform(0.4, 1):.2f}"/>'
            px, py, a = qx, qy, a + rng.gauss(0, 0.2)
    web += "".join(f'<circle cx="{x}" cy="{y}" r="{q}" fill="none" stroke="#fff" stroke-width=".6" stroke-dasharray="{rng.uniform(5, 14):.0f} {rng.uniform(4, 12):.0f}" stroke-opacity=".7"/>' for q in (6, 13, 22, 33))
    s.blend(s.strokes(web) * 0.75 * step(0, 0.05, s.edge()), rgb("#9da3a3"), 0.5)
    for lean, dx, dy, long in ((38, -0.17, 0.15, 0.40), (-44, -0.15, -0.11, 0.37)):
        n = int(long * s.k / 3.2)
        strip = r(0, 0, long * s.k, 0.05 * s.k, "#3c3e3b") + "".join(r(j * 3.2, 0, 1, 0.05 * s.k, "#353735") for j in range(n))
        s.stick(strip, 0.27 + dx, 0.25 + dy, long, 0, (long * s.k, 0.05 * s.k), lean, rough=0.42)
    return s


def kick(which):
    def make(w, h):
        s = brushed(w, h, (1.52, 0.32), 91 + which, "#6f7476", 0.40, True)
        line = s.scratches(150, (0.16, 0.10), (0.02, 0.3), (0, 22), (0.4, 1.6), seed=5)
        s.blend(line * 0.55, rgb("#a5a9a9"), 0.5)
        s.height -= line * 0.5
        s.blend(s.scratches(44, (0.16, 0.09), (0.03, 0.22), (8, 22), (1.4, 5.0), seed=1) * 0.75, rgb("#0b0c0d"), 0.75, 0.2)
        for _ in range(4):
            x, a = s.rng.uniform(0.1, 1.4), s.rng.uniform(0.02, 0.06)
            s.height -= np.exp(-((s.x - x) ** 2 + (s.y - s.rng.uniform(0.08, 0.25)) ** 2) / a ** 2) * a * 70
        s.darken(np.exp(-s.edge() / 0.012) * 0.6 + np.clip(1 - s.y / 0.09, 0, 1) * 0.5)
        rust = step(0.66, 0.84, s.noise(8, 40, 7, 5) + np.exp(-s.y / 0.02) * 0.24)
        s.blend(rust * 0.6, rgb("#3a261b"), 0.85, 0.3)
        return s
    return make


def rail(w, h):
    s = Skin(w, h, (1.2, 0.115), 95, "#17191a", 0.62)
    s.colour *= (0.8 + 0.4 * s.noise(4, 30, 1, 5))[..., None]
    line = s.scratches(90, (0.06, 0.03), (0.03, 0.4), (0, 3), (0.5, 3.0), seed=5)
    s.blend(line * 0.5, rgb("#55585a"), 0.8)
    s.height -= line * 0.8
    s.darken(np.exp(-s.edge() / 0.01) * 0.4)
    return s


def stile(w, h):
    """Anodised aluminium, the colour of old coins. It wears through where hands are."""
    s = Skin(w, h, (0.075, 2.85), 97, "#4a3f31", 0.40, 0.9)
    s.colour *= (0.80 + 0.40 * noise(h, w, (14, 3), 971, 5))[..., None]
    crumbs = noise(h, w, (40, 6), 972, 4)
    worn = np.exp(-((s.y - 1.15) / 0.30) ** 2) * 0.20 + np.exp(-np.minimum(s.x, 0.075 - s.x) / 0.003) * 0.10
    s.blend(step(0.62, 0.92, crumbs + worn) * 0.55, rgb("#7d7468"), 0.34, 1.0)
    s.darken(np.clip(1 - s.y / 0.5, 0, 1) ** 1.3 * 0.6 + np.clip((s.y - 2.6) / 0.25, 0, 1) * 0.35)
    line = s.scratches(60, (1.0, 0.5), (0.01, 0.06), (0, 40), (0.4, 1.0), seed=5)
    s.blend(line * 0.5, rgb("#98968f"), 0.5)
    return s


def glass_slit(w, h):
    """The narrow window of a door. Wire lies in the glass, and behind it it is dark."""
    s = Skin(w, h, (0.18, 0.84), 99, "#0a0c0d", 0.10)
    x, y = (s.x * 1000) % 12.5, (s.y * 1000) % 12.5
    s.blend(np.maximum(np.exp(-((x - 6) / 0.9) ** 2), np.exp(-((y - 6) / 0.9) ** 2)) * 0.22, rgb("#5d6263"), 0.4)
    s.blend(np.exp(-s.edge() / 0.010) * 0.5, rgb("#3b382f"), 0.8)
    grease = s.smears(4, (0.09, 0.45), (0.05, 0.2), 3)
    s.blend(grease * 0.12, rgb("#8f8c84"), None)
    s.rough += grease * 0.4 + step(0.5, 0.8, s.noise(6, 3, 1, 4)) * 0.12
    return s


def frosted(w, h):
    s = Skin(w, h, (0.13, 1.46), 101, "#23282a", 0.34)
    s.colour *= (0.8 + 0.4 * s.noise(8, 2, 1, 5))[..., None]
    s.blend(np.exp(-s.edge() / 0.010) * 0.6, rgb("#14130f"), 0.8)
    grease = s.smears(6, (0.06, 0.62), (0.04, 0.2), 3)
    s.darken(grease * 0.5)
    s.rough -= grease * 0.16
    return s


def patch(paint, rough, metal=0.0, dirt=0.4):
    def make(w, h):
        s = Skin(w, h, (w / 320, h / 320), int(rough * 977) + len(paint), paint, rough, metal)
        s.colour *= (1 - dirt * 0.35 + dirt * 0.7 * s.noise(4, 4, 1, 5))[..., None]
        s.rough += (s.noise(9, 9, 2, 4) - 0.5) * 0.24
        return s
    return make


PATCH = {"_steel": ("#777c7e", 0.38, 1.0), "_dull": ("#4a4e50", 0.55, 0.9), "_black": ("#101213", 0.50), "_rubber": ("#0c0d0d", 0.85), "_bronze": ("#4a3f31", 0.42, 0.9),
         "_paint0": ("#454d4a", 0.50), "_paint1": ("#434a4e", 0.50), "_edge": ("#2c2119", 0.6)}
COLUMN = round(TALL * LIFT[0] / LIFT[1])
LEAF = round(TALL * PLANT[0] / PLANT[1])
GLASS = round(TALL * FRONT[0] / FRONT[1])
SHEETS = {
    "painted": {"plant0": (LEAF, TALL, plant(0)), "plant1": (LEAF, TALL, plant(1)), "kick0": (486, 102, kick(0)), "kick1": (486, 102, kick(1)), "rail": (400, 38, rail), "slit": (58, 230, glass_slit)},
    "veneer": {"wood0": (LEAF, TALL, wood(0)), "wood1": (LEAF, TALL, wood(1)), "kick": (486, 68, kick(2)), "frosted": (24, 236, frosted)},
    "glass": {"pane0": (GLASS, TALL, pane(0)), "pane1": (GLASS, TALL, pane(1)), "lift0": (COLUMN - 6, TALL, lift(0)), "lift1": (COLUMN - 6, TALL, lift(1)), "stile": (22, 236, stile), "low": (250, 60, kick(3)), "crack": (180, 180, crack)},
}
for things in SHEETS.values():
    things |= {name: (40, 40, patch(*look)) for name, look in PATCH.items()}


def paint(sheet):
    """All pieces of one sheet, side by side."""
    colour, rough, metal, height = np.full((SIZE, SIZE, 3), 0.05), np.full((SIZE, SIZE), 0.6), np.zeros((SIZE, SIZE)), np.zeros((SIZE, SIZE))
    for name, (w, h, make) in SHEETS[sheet].items():
        s, (x, y, *_) = make(w, h), ground.AT[sheet, name]
        here = np.s_[y:y + h, x:x + w]
        colour[here], rough[here], metal[here], height[here] = s.colour, s.rough, s.metal, s.height
    rough = np.clip(rough + np.random.default_rng(1).normal(0, 0.02, rough.shape), 0.05, 1)
    folder = shape_home.OUT / NAME / "textures"
    save(folder / f"{sheet}.png", colour)
    save(folder / f"{sheet}_arm.png", arm(np.ones_like(rough), rough, np.clip(metal, 0, 1)))
    save(folder / f"{sheet}_normal.png", bumps(height, 0.5))


# --- Shapes ---------------------------------------------------------------------

class Leaf(Thing):
    """A leaf with its foot at the origin. It opens towards -x, and both of its sides are seen."""

    def __init__(self, sheet, size, thick, z=0.0):
        super().__init__()
        self.on, self.size, self.thick, self.z = sheet, size, thick, z

    def skin(self, name, size, mid, flip=False, part=(0, 0, 1, 1), yaw=0):
        """A flat picture. `flip` mirrors it, `part` is the piece of the picture that is used."""
        x, y, w, h = ground.AT[self.on, name]
        u0, v0, u1, v1 = part
        if flip:
            u0, u1 = u1, u0
        c, s = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
        corners, uv = [], []
        for a, b, u, v in ((-0.5, -0.5, u0, v1), (0.5, -0.5, u1, v1), (0.5, 0.5, u1, v0), (-0.5, 0.5, u0, v0)):
            corners.append((mid[0] + a * size[0] * c, mid[1] + b * size[1], mid[2] - a * size[0] * s))
            uv.append(((x + 0.7 + u * (w - 1.4)) / SIZE, (y + 0.7 + v * (h - 1.4)) / SIZE))
        self.add(self.on, corners, np.tile([s, 0, c], (4, 1)), uv, [(0, 1, 2), (0, 2, 3)])

    def slab(self, faces, edge, soft=0.003):
        """The leaf itself. `faces`: the pictures on its front and on its back."""
        (w, h), d = self.size, self.thick
        k = 0.06
        for side, name in zip((1, -1), faces):
            self.box(self.on, edge, (w, h, d / 2), (0, h / 2, self.z + side * d / 4), soft=soft)
            # The picture lies on it like a skin, so that it can be mirrored on the back.
            self.skin(name, (w - soft * 1.2, h - soft * 1.2), (0, h / 2, self.z + side * (d / 2 + 0.0006)), side < 0, yaw=0 if side > 0 else 180)

    def spot(self, part, side):
        """Middle and size of a part, seen from one of the two sides."""
        x0, x1, y0, y1 = part
        return (x0 + x1) / 2 - self.size[0] / 2, (y0 + y1) / 2, x1 - x0, y1 - y0

    def on_side(self, side, v=0.0):
        """Stand in front of one side. What is built now faces that way; x still runs to the hinge."""
        self.place(0, 0, self.z + side * (self.thick / 2 + v), 0 if side > 0 else 180)
        return side

    def screws(self, spots, side, patch="dull"):
        for x, y in spots:
            self.lathe(self.on, patch, [(0.0058, 0.0), (0.0052, 0.0016), (0.0, 0.002)], (x * side, y, 0), 6, pitch=90)

    def frame(self, x, y, w, h, bar, out, patch, side):
        """Four bars around a hole."""
        for e in (-1, 1):
            self.box(self.on, patch, (w + bar * 2, bar, out), (x * side, y + e * (h + bar) / 2, out / 2), soft=0.003)
            self.box(self.on, patch, (bar, h, out), ((x + e * (w + bar) / 2) * side, y, out / 2), soft=0.003)


def door_plant(first):
    """Behind the scenes: steel, a strip of rubber for the trolleys, a window as wide as a hand."""
    def make():
        k = Leaf("painted", PLANT, 0.062)
        k.slab((f"plant{first}", f"plant{1 - first}"), f"paint{first}")
        for side in (1, -1):
            look = first if side > 0 else 1 - first
            k.on_side(side)
            x, y, w, h = k.spot(PLANT_PARTS["kick"], side)
            k.box(k.on, "steel", (w, h, 0.003), (x * side, y, 0.0015), soft=0.001, front=(k.on, f"kick{look}"))
            k.screws([(x + a * (w / 2 - 0.03), y + b * (h / 2 - 0.03)) for a in (-1, -0.33, 0.33, 1) for b in (-1, 1)], side)
            x, y, w, h = k.spot(PLANT_PARTS["rail"], side)
            k.box(k.on, "rubber", (w, h, 0.022), (x * side, y, 0.011), soft=0.010, front=(k.on, "rail"))
            x, y, w, h = k.spot(PLANT_PARTS["eye"], side)
            k.frame(x, y, w - 0.036, h - 0.036, 0.018, 0.011, "dull", side)
            k.sheet(k.on, "slit", w - 0.036, h - 0.036, (x * side, y, 0.0022))
            pull(k, k.spot(PLANT_PARTS["cup"], side), side)
        k.place()
        # Rubber along the edge that shuts, a brush against the draught below.
        k.box(k.on, "rubber", (0.016, PLANT[1] - 0.02, 0.040), (-PLANT[0] / 2 - 0.004, PLANT[1] / 2, 0), soft=0.006)
        k.box(k.on, "rubber", (PLANT[0] - 0.03, 0.03, 0.02), (0, -0.004, 0), soft=0.003)
        return k
    return make


def pull(k, spot, side, patch="steel"):
    """A trough to reach into. It lets the leaf slide away completely."""
    x, y, w, h = spot
    k.frame(x, y, w - 0.036, h - 0.036, 0.018, 0.005, patch, side)
    k.box(k.on, "black", (w - 0.036, h - 0.036, 0.0016), (x * side, y, 0.0008), soft=0.0004)
    # The lip that the fingers find, bright from all of them.
    k.box(k.on, patch, (0.010, h - 0.040, 0.0075), ((x + (w / 2 - 0.028)) * side, y, 0.0045), soft=0.003)
    k.screws([(x, y + e * (h / 2 - 0.009)) for e in (-1, 1)], side)


def door_office(first):
    """Between offices: veneer, a long window of frosted glass."""
    def make():
        k = Leaf("veneer", OFFICE, 0.052)
        k.slab((f"wood{first}", f"wood{1 - first}"), "edge", 0.002)
        for side in (1, -1):
            k.on_side(side)
            x, y, w, h = k.spot(OFFICE_PARTS["kick"], side)
            k.box(k.on, "steel", (w, h, 0.0024), (x * side, y, 0.0012), soft=0.001, front=(k.on, "kick"))
            k.screws([(x + a * (w / 2 - 0.02), y + b * (h / 2 - 0.02)) for a in (-1, 0, 1) for b in (-1, 1)], side)
            x, y, w, h = k.spot(OFFICE_PARTS["eye"], side)
            k.frame(x, y, w - 0.024, h - 0.024, 0.012, 0.006, "dull", side)
            k.sheet(k.on, "frosted", w - 0.024, h - 0.024, (x * side, y, 0.0016))
            pull(k, k.spot(OFFICE_PARTS["cup"], side), side)
        k.place()
        for e in (-1, 1):
            k.box(k.on, "dull", (0.010, OFFICE[1], 0.056), (e * OFFICE[0] / 2, OFFICE[1] / 2, 0), soft=0.003)
        return k
    return make


def door_front(which, broken=False):
    """Half of a leaf of the main door. Which = 0 reaches the middle, 1 follows it at half speed."""
    def make():
        (w, h), z = FRONT, (0.021, -0.021)[which]
        k = Leaf("glass", FRONT, 0.034, z)
        a, low, mid, bar = 0.075, 0.20, 1.02, 0.11
        for e in (-1, 1):
            for side in (1, -1):
                k.place(e * (w - a) / 2, h / 2, z + side * 0.0095, 0 if side > 0 else 180)
                k.box(k.on, "bronze", (a, h, 0.019), soft=0.003, front=(k.on, "stile"))
        k.place(0, 0, z)
        for y, tall in ((low / 2, low), (mid, bar), (h - 0.05, 0.10)):
            k.box(k.on, "bronze", (w - a * 2 + 0.004, tall, 0.034), (0, y, 0), soft=0.003)
        # The panes, and the rubber that holds them.
        for y0, y1 in ((low, mid - bar / 2), (mid + bar / 2, h - 0.10)):
            tall, wide = y1 - y0, w - a * 2
            for side in (1, -1):
                k.skin(f"pane{which}", (wide, tall), (0, (y0 + y1) / 2, side * 0.004), False, (a / w, 1 - y1 / h, 1 - a / w, 1 - y0 / h), 0 if side > 0 else 180)
                if broken and y0 > 1:
                    k.skin("crack", (0.52, 0.52), (0.04, 1.52, side * 0.0046), side < 0, yaw=0 if side > 0 else 180)
                for e in (-1, 1):
                    k.box(k.on, "rubber", (wide, 0.008, 0.010), (0, (y0 + y1) / 2 + e * (tall / 2 - 0.004), side * 0.008), soft=0.002)
                    k.box(k.on, "rubber", (0.008, tall, 0.010), (e * (wide / 2 - 0.004), (y0 + y1) / 2, side * 0.008), soft=0.002)
        for side in (1, -1):
            k.on_side(side)
            # Steel against shoes, and a lock that is only used when somebody important visits.
            k.box(k.on, "steel", (w - 0.02, low - 0.03, 0.003), (0, low / 2 + 0.002, 0.0015), soft=0.001, front=(k.on, "low"))
            if which == 0:
                k.lathe(k.on, "steel", [(0.021, 0.0), (0.021, 0.006), (0.015, 0.010), (0.0, 0.010)], (-(w - a) / 2 * side, mid, 0), 16, pitch=90)
                k.box(k.on, "black", (0.003, 0.016, 0.002), (-(w - a) / 2 * side, mid, 0.0106), soft=0.0005)
        k.place()
        if which == 0:
            k.box(k.on, "rubber", (0.022, h - 0.01, 0.022), (-w / 2 - 0.006, h / 2, z), soft=0.006)
        k.box(k.on, "rubber", (w - 0.02, 0.03, 0.014), (0, -0.002, z), soft=0.002)
        return k
    return make


def door_lift(which):
    """One of the two sheets in front of the lift. They telescope as well."""
    def make():
        z = (0.020, -0.020)[which]
        k = Leaf("glass", LIFT, 0.030, z)
        k.slab((f"lift{which}", f"lift{1 - which}"), "steel", 0.002)
        if which == 0:
            k.box(k.on, "rubber", (0.012, LIFT[1], 0.016), (-LIFT[0] / 2 - 0.003, LIFT[1] / 2, z), soft=0.004)
        return k
    return make


THINGS = {"door_plant": door_plant(0), "door_plant_b": door_plant(1), "door_office": door_office(0), "door_office_b": door_office(1),
          "door_front": door_front(0), "door_front_b": door_front(1), "door_front_c": door_front(1, True), "door_lift": door_lift(0), "door_lift_b": door_lift(1)}


def main():
    fonts = Path(sys.argv[1]).resolve()
    shape_home.OUT = ground.STORE / "models"
    for sheet, items in SHEETS.items():
        ground.arrange(sheet, items)
    with tempfile.TemporaryDirectory() as work:
        conf = Path(work) / "fonts.conf"
        conf.write_text(f'<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig><dir>{fonts}</dir><cachedir>{work}/cache</cachedir></fontconfig>')
        ENV.update(os.environ, FONTCONFIG_FILE=str(conf))
        with ThreadPoolExecutor(3) as pool:
            list(pool.map(paint, sys.argv[2:] or SHEETS))
    nodes = {}
    for name, make in THINGS.items():
        merged = {}
        for sheet, *rest in make().parts:
            merged.setdefault(sheet, []).append(rest)
        nodes[name] = []
        for sheet, parts in merged.items():
            before = np.cumsum([0] + [len(p[0]) for p in parts])
            nodes[name].append((sheet, *(np.concatenate([p[i] for p in parts]) for i in range(3)), np.concatenate([p[3] + b for p, b in zip(parts, before)])))
        print(name, sum(len(n[4]) for n in nodes[name]))
    shape_home.write(NAME, {s: (f"{s}.png", f"{s}_arm.png", f"{s}_normal.png", False) for s in SHEETS}, nodes)


if __name__ == "__main__":
    main()
