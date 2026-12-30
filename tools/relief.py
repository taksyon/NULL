"""Paints the fronts of machines: for every texel how far it stands out, and what it is made of.

Servers, instruments and switch panels are too small and too many to be built from boxes. So
draw_prints.py paints them with the tools in here. A `Sheet` starts as a bare plate. Plates,
holes, knobs, screws, cables and letters are put on it one after another, each with a height, a
colour, a roughness and a share of metal. At the end `finish` lets years pass: paint comes off
where edges stick out, dirt stays where they do not, and corners are darker because less light
gets there. What comes out is a picture, and a second one that tells the graphics card which way
every texel faces, so that knobs and screws catch the light of the room.

Sizes are texels of the finished picture. Everything is worked out twice as fine.
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage

S = 2


def shade(c):
    """'#3a4048' or three numbers from 0 to 1."""
    if isinstance(c, str):
        return np.array([int(c[i:i + 2], 16) / 255 for i in (1, 3, 5)], "f4")
    return np.asarray(c, "f4")


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def clouds(h, w, cell, rng, octaves=4, wrap=False):
    """Soft noise from 0 to 1. `cell` is the size of its largest blobs."""
    total, weight = np.zeros((h, w), "f4"), 0.
    for i in range(octaves):
        c = max(1., cell / 2 ** i)
        ny, nx = max(1, round(h / c)), max(1, round(w / c))
        grid = rng.random((ny, nx), "f4") if wrap else rng.random((ny + 3, nx + 3), "f4")
        y = (np.arange(h) + .5) / h * ny
        x = (np.arange(w) + .5) / w * nx
        if not wrap:
            y, x = y + 1, x + 1
        part = ndimage.zoom(grid, 1) if False else _sample(grid, y, x, wrap)
        total += part * .5 ** i
        weight += .5 ** i
    out = total / weight
    return np.clip((out - .5) * (1.25 + .25 * octaves) + .5, 0, 1)


def _sample(grid, y, x, wrap):
    """A coarse grid read in between its points, rows and columns apart (that is fast)."""
    def along(g, t, axis):
        i = np.floor(t).astype(int)
        f = (t - i).astype("f4")
        f = f * f * (3 - 2 * f)
        n = g.shape[axis]
        a, b = (i % n, (i + 1) % n) if wrap else (np.clip(i, 0, n - 1), np.clip(i + 1, 0, n - 1))
        f = f[:, None] if axis == 0 else f[None, :]
        return np.take(g, a, axis) * (1 - f) + np.take(g, b, axis) * f
    return along(along(grid, y, 0), x, 1)


_fonts = {}


def font(path, size):
    key = (str(path), round(size * S, 1))
    if key not in _fonts:
        _fonts[key] = ImageFont.truetype(str(path), key[1])
    return _fonts[key]


class Sheet:
    def __init__(self, w, h, col="#2b2e32", rough=.5, metal=0., seed=1):
        self.w, self.h = w, h
        n = (h * S, w * S)
        self.z = np.zeros(n, "f4")
        self.c = np.empty(n + (3,), "f4")
        self.c[:] = shade(col)
        self.r = np.full(n, rough, "f4")
        self.m = np.full(n, metal, "f4")
        self.g = np.zeros(n, "f4")      # light of its own
        self.p = np.zeros(n, "f4")      # when that light blinks, 0: never
        self.keep = np.zeros(n, "f4")   # places that do not age: glass, lights
        self.rng = np.random.default_rng(seed)

    # --- tools ------------------------------------------------------------
    def _window(self, x0, y0, x1, y1, pad=2):
        a, b = max(0, int(np.floor((y0 - pad) * S))), min(self.h * S, int(np.ceil((y1 + pad) * S)))
        c, d = max(0, int(np.floor((x0 - pad) * S))), min(self.w * S, int(np.ceil((x1 + pad) * S)))
        if a >= b or c >= d:
            return None, None, None
        y, x = np.ogrid[a:b, c:d]
        return (slice(a, b), slice(c, d)), (x + .5) / S, (y + .5) / S

    def _put(self, at, d, z=0., bevel=1., col=None, rough=None, metal=None, glow=None, phase=None, to=None, profile=None, keep=None, alpha=1.):
        """Change everything inside of a shape, given by the distance `d` to its edge."""
        m = np.clip(.5 - d * S, 0, 1) * alpha
        if z or to is not None or profile is not None:
            if profile is None:
                profile = np.clip(-d / max(bevel, .25), 0, 1)
            target = self.z[at] + z * profile if to is None else to + z * profile
            self.z[at] += (target - self.z[at]) * np.clip(m, 0, 1)
        if col is not None:
            self.c[at] += (shade(col) - self.c[at]) * m[..., None]
        for layer, value in ((self.r, rough), (self.m, metal), (self.g, glow), (self.p, phase), (self.keep, keep)):
            if value is not None:
                layer[at] += (value - layer[at]) * m

    @staticmethod
    def _box(x, y, cx, cy, hw, hh, r):
        r = min(r, hw, hh)
        qx, qy = np.abs(x - cx) - hw + r, np.abs(y - cy) - hh + r
        return np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - r

    # --- shapes -----------------------------------------------------------
    def plate(self, x, y, w, h, z=2., bevel=1.2, r=1.5, **k):
        """A rectangle that stands out (z > 0) or a hole (z < 0). `x`, `y` is its corner."""
        at, X, Y = self._window(x, y, x + w, y + h)
        if at:
            self._put(at, self._box(X, Y, x + w / 2, y + h / 2, w / 2, h / 2, r), z, bevel, **k)

    def disc(self, cx, cy, r, z=2., bevel=1.2, **k):
        at, X, Y = self._window(cx - r, cy - r, cx + r, cy + r)
        if at:
            self._put(at, np.hypot(X - cx, Y - cy) - r, z, bevel, **k)

    def dome(self, cx, cy, r, z=3., **k):
        at, X, Y = self._window(cx - r, cy - r, cx + r, cy + r)
        if at:
            d = np.hypot(X - cx, Y - cy)
            self._put(at, d - r, z, profile=np.sqrt(np.clip(1 - (d / r) ** 2, 0, 1)), **k)

    def ring(self, cx, cy, r, wide, z=2., **k):
        """A round bar bent into a circle."""
        out = r + wide
        at, X, Y = self._window(cx - out, cy - out, cx + out, cy + out)
        if at:
            d = np.abs(np.hypot(X - cx, Y - cy) - r)
            self._put(at, d - wide / 2, z, profile=np.sqrt(np.clip(1 - (2 * d / wide) ** 2, 0, 1)), **k)

    def bar(self, x0, y0, x1, y1, wide, z=2., round_=True, **k):
        """A straight line with a width: wires, needles, scratches, handles."""
        w = wide / 2
        at, X, Y = self._window(min(x0, x1) - w, min(y0, y1) - w, max(x0, x1) + w, max(y0, y1) + w)
        if not at:
            return
        dx, dy = x1 - x0, y1 - y0
        t = np.clip(((X - x0) * dx + (Y - y0) * dy) / max(dx * dx + dy * dy, 1e-9), 0, 1)
        d = np.hypot(X - x0 - dx * t, Y - y0 - dy * t)
        profile = np.sqrt(np.clip(1 - (d / w) ** 2, 0, 1)) if round_ and z else None
        self._put(at, d - w, z, profile=profile, **k)

    def cable(self, points, wide, col, z=None, rough=.5):
        """A cable through these points, lying on whatever is there."""
        p = np.array(points, "f4")
        n = max(8, int(np.hypot(*np.diff(p, axis=0).T).sum() / max(2., wide * .5)))
        t = np.linspace(0, len(p) - 1, n)
        x, y = (ndimage.map_coordinates(p[:, k], [t], order=3 if len(p) > 3 else 1, mode="nearest") for k in (0, 1))
        w = wide / 2
        at, X, Y = self._window(x.min() - w, y.min() - w, x.max() + w, y.max() + w)
        if not at:
            return
        best = np.full(np.broadcast_shapes(X.shape, Y.shape), 1e9, "f4")
        for i in range(n - 1):
            a0, a1 = min(y[i], y[i + 1]) - w - 1, max(y[i], y[i + 1]) + w + 1
            b0, b1 = min(x[i], x[i + 1]) - w - 1, max(x[i], x[i + 1]) + w + 1
            oy, ox = at[0].start, at[1].start
            s = (slice(max(0, int(a0 * S) - oy), max(0, int(a1 * S) - oy + 1)), slice(max(0, int(b0 * S) - ox), max(0, int(b1 * S) - ox + 1)))
            xx, yy = X[:, s[1]], Y[s[0], :]
            if not xx.size or not yy.size:
                continue
            dx, dy = x[i + 1] - x[i], y[i + 1] - y[i]
            u = np.clip(((xx - x[i]) * dx + (yy - y[i]) * dy) / max(dx * dx + dy * dy, 1e-9), 0, 1)
            best[s] = np.minimum(best[s], np.hypot(xx - x[i] - dx * u, yy - y[i] - dy * u))
        top = ndimage.maximum_filter(self.z[at], size=int(wide * S) | 1) if z is None else z
        m = best - w
        profile = np.sqrt(np.clip(1 - (best / w) ** 2, 0, 1))
        cover = np.clip(.5 - m * S, 0, 1)
        lift = ndimage.gaussian_filter(top, wide * .7) + wide * .9 * profile if z is None else z + wide * .9 * profile
        self.z[at] += (np.maximum(lift, self.z[at]) - self.z[at]) * cover
        self.c[at] += (shade(col) * (.8 + .2 * profile[..., None]) - self.c[at]) * cover[..., None]
        for layer, value in ((self.r, rough), (self.m, 0.), (self.g, 0.)):
            layer[at] += (value - layer[at]) * cover

    def holes(self, x, y, w, h, pitch=6., r=2.2, z=-4., col="#050607", slot=0., row=None):
        """A field of round holes, or of slots if `slot` says how much longer they are."""
        at, X, Y = self._window(x, y, x + w, y + h, 0)
        if not at:
            return
        row = row or pitch * .866
        wide = pitch + slot
        j = np.floor((Y - y) / row)
        shift = np.where(j % 2 == 1, wide / 2, 0)
        u = (X - x - shift) % wide - wide / 2
        v = (Y - y) % row - row / 2
        d = np.hypot(np.maximum(np.abs(u) - slot / 2, 0), v) - r
        # No half holes at the border.
        i = np.floor((X - x - shift) / wide)
        whole = ((i + .5) * wide + shift + wide / 2 <= w + .01) & ((i * wide + shift) >= -.01) & ((j + 1) * row <= h + .01)
        self._put(at, np.where(whole, d, 9.), z, .8, col=col, rough=.9, metal=0.)

    def screw(self, cx, cy, r=5., col="#8d9092", kind="cross"):
        self.disc(cx, cy, r, 1.6, 1., col=col, rough=.35, metal=.9)
        a = self.rng.random() * 3.14
        n = 2 if kind == "cross" else 1
        for i in range(n):
            c, s = np.cos(a + i * 1.5708) * r * .62, np.sin(a + i * 1.5708) * r * .62
            self.bar(cx - c, cy - s, cx + c, cy + s, r * .34, -1.4, False, col="#1c1d1e", rough=.8)

    def led(self, cx, cy, r=2.2, col="#53f08c", phase=0., on=True, bezel=True):
        """A small light. `phase` from 0.05 to 1 lets it blink in its own time."""
        if bezel:
            self.disc(cx, cy, r + 1.2, -1., .5, col="#0c0d0e", rough=.7, metal=0.)
        c = shade(col)
        self.dome(cx, cy, r, 1.4, col=c if on else c * .22 + .02, rough=.25, metal=0., glow=1. if on else 0., phase=phase if on else 0., keep=1.)

    def knob(self, cx, cy, r, turn=0., col="#1a1b1d", mark="#d8d4c8", z=9.):
        """A turning knob with a fluted rim and a white line."""
        self.disc(cx, cy, r * 1.28, .8, .6, col="#6d7072", rough=.4, metal=.8)
        at, X, Y = self._window(cx - r * 1.1, cy - r * 1.1, cx + r * 1.1, cy + r * 1.1)
        if not at:
            return
        dx, dy = X - cx, Y - cy
        d = np.hypot(dx, dy) - r * (1 + .035 * np.cos(np.arctan2(dy, dx) * 18))
        self._put(at, d, z, r * .18, col=col, rough=.45, metal=0.)
        self.disc(cx, cy, r * .7, -1.2, .8, col=col)
        c, s = np.sin(turn), -np.cos(turn)
        self.bar(cx + c * r * .3, cy + s * r * .3, cx + c * r * .95, cy + s * r * .95, max(1.2, r * .13), .3, False, col=mark, rough=.6)

    def text(self, x, y, what, size, face, col="#c9cbc8", z=0., anchor="lm", glow=None, turn=0, alpha=1., rough=None, metal=None):
        """Letters. `anchor` as in Pillow: left/middle/right, then top/middle/baseline."""
        f = font(face, size)
        box = f.getbbox(what, anchor=anchor)
        w, h = box[2] - box[0] + 8, box[3] - box[1] + 8
        im = Image.new("L", (int(w), int(h)))
        ImageDraw.Draw(im).text((4 - box[0], 4 - box[1]), what, fill=255, font=f, anchor=anchor)
        ox, oy = x * S + box[0] - 4, y * S + box[1] - 4
        if turn:
            im = im.rotate(turn, expand=True, resample=Image.BICUBIC)
            ox, oy = x * S - im.width / 2, y * S - im.height / 2
        self.stamp(np.asarray(im, "f4") / 255 * alpha, ox, oy, col, z, glow, rough, metal)

    def stamp(self, mask, ox, oy, col, z=0., glow=None, rough=None, metal=None):
        """Colour through a stencil. `ox`, `oy` is its corner in fine texels."""
        ox, oy = int(round(ox)), int(round(oy))
        a, b = max(0, oy), min(self.h * S, oy + mask.shape[0])
        c, d = max(0, ox), min(self.w * S, ox + mask.shape[1])
        if a >= b or c >= d:
            return
        at = (slice(a, b), slice(c, d))
        m = mask[a - oy:b - oy, c - ox:d - ox]
        self.c[at] += (shade(col) - self.c[at]) * m[..., None]
        if z:
            self.z[at] += z * m
        for layer, value in ((self.g, glow), (self.r, rough), (self.m, metal)):
            if value is not None:
                layer[at] += (value - layer[at]) * m

    def picture(self, x, y, image, glow=None):
        """Another picture, given in fine texels (height x width x 3, 0 to 1)."""
        a, c = int(y * S), int(x * S)
        h, w = image.shape[:2]
        h, w = min(h, self.h * S - a), min(w, self.w * S - c)
        self.c[a:a + h, c:c + w] = image[:h, :w]
        if glow is not None:
            self.g[a:a + h, c:c + w] = glow

    # --- years ------------------------------------------------------------
    def finish(self, wear=.5, dirt=.5, dust=.4, under="#83868a", deep=1.):
        """Let time pass, and return colour + light and finish, both as bytes."""
        n = self.z.shape
        rng = self.rng
        fresh = 1 - np.clip(self.keep, 0, 1)
        broad = clouds(*n, 190, rng, 5)
        fine = clouds(*n, 22, rng, 4)
        # Which way it faces, and how much sticks out over its surroundings.
        zy, zx = np.gradient(self.z)
        zy, zx = zy * S, zx * S
        flat = 1 / np.sqrt(1 + zx * zx + zy * zy)
        up = np.clip(zy * flat, -1, 1)      # faces the ceiling
        out = np.clip((self.z - ndimage.gaussian_filter(self.z, 5.)) / 1.6, 0, 1)
        dark = self._corners()
        c, r, m = self.c, self.r, self.m
        if wear:
            bare = smooth(.62, .86, out * .55 + fine * .42 + broad * .22) * wear * fresh
            c += (shade(under) * (.75 + .4 * fine[..., None]) - c) * bare[..., None]
            r += (.36 - r) * bare
            m += (.85 - m) * bare
            # Hair-fine scratches, most of them along the way things are pushed in.
            for _ in range(int(n[0] * n[1] / 26000 * wear)):
                x, y, l = rng.random() * self.w, rng.random() * self.h, rng.exponential(26) + 5
                a = rng.normal(0, .25) + (1.57 if rng.random() < .25 else 0)
                self.bar(x, y, x + np.cos(a) * l, y + np.sin(a) * l, .55, 0, False, col=np.clip(c[min(n[0] - 1, int(y * S)), min(n[1] - 1, int(x * S))] * 1.6 + .05, 0, 1), alpha=.45)
        if dirt:
            grime = np.clip((1 - dark) * 1.1 * (.35 + broad) + smooth(.55, .9, broad) * .34, 0, .8) * dirt * fresh
            c += (c * np.array([.40, .37, .33], "f4") - c) * grime[..., None]
            r += (.85 - r) * grime * .6
        if dust:
            lies = np.clip(smooth(.12, .7, up) * .8 + smooth(.5, .95, broad) * .16, 0, 1) * (.45 + .55 * fine) * dust * fresh
            c += (np.array([.40, .375, .34], "f4") - c) * lies[..., None] * .7
            r += (.95 - r) * lies
            m *= 1 - lies
        c *= (1 + .16 * up * fresh + (fine - .5) * .10 * fresh)[..., None]
        c *= (1 - (1 - dark) * deep * (1 - .6 * np.clip(self.g, 0, 1)))[..., None]
        # Blinking lights keep their beat in the place of the metal, see prints.glsl.
        lit = np.clip(self.g, 0, 1)
        m = m * (1 - lit) + self.p * lit
        small = lambda a: a.reshape(self.h, S, self.w, S, *a.shape[2:]).mean((1, 3))
        nx, ny = small(-zx * flat), small(-zy * flat)
        colour = np.dstack([small(np.clip(c, 0, 1)), small(lit)])
        finish = np.dstack([small(r), ny * .5 + .5, small(m), nx * .5 + .5])
        return tuple((np.clip(a, 0, 1) * 255 + .5).astype("u1") for a in (colour, finish))

    def _corners(self):
        """How much of the room each texel sees, from 0 to 1."""
        z = self.z
        total = np.zeros_like(z)
        ways = 8
        for k in range(ways):
            a = k * np.pi * 2 / ways + .2
            steep = np.zeros_like(z)
            for far in (1.5, 3, 6, 11, 19):
                dy, dx = int(round(np.sin(a) * far * S)), int(round(np.cos(a) * far * S))
                other = _moved(z, dy, dx)
                np.maximum(steep, (other - z) / far, out=steep)
            total += steep / np.sqrt(1 + steep * steep)
        return np.clip(1 - total / ways * .95, 0, 1)


def _moved(z, dy, dx):
    """The picture shifted, with its border repeated."""
    h, w = z.shape
    y = np.clip(np.arange(h) + dy, 0, h - 1)
    x = np.clip(np.arange(w) + dx, 0, w - 1)
    return z[y][:, x]


def chain(image, work, name):
    """All sizes of a picture down to one texel, as DXT5."""
    import subprocess
    side = image.shape[0]
    levels = side.bit_length()
    data, now = b"", image.astype("f4")
    for i in range(levels):
        if i:
            # The fourth channel is light here, not transparency. ImageMagick would throw away
            # the colour of everything that does not shine, so the shrinking is done here.
            now = now.reshape(now.shape[0] // 2, 2, now.shape[1] // 2, 2, 4).mean((1, 3))
        png, dds = Path(work) / f"{name}-{i}.png", Path(work) / f"{name}-{i}.dds"
        Image.fromarray((now + .5).clip(0, 255).astype("u1"), "RGBA").save(png, compress_level=1)
        subprocess.run(["magick", str(png), "-define", "dds:weight-by-alpha=false", "-define", "dds:compression=dxt5", "-define", "dds:mipmaps=0", str(dds)], check=True)
        data += dds.read_bytes()[128:]
    want = sum(max(1, (side >> i) // 4 + ((side >> i) % 4 > 0)) ** 2 * 16 for i in range(levels))
    if len(data) != want:
        raise ValueError(f"{name}: {len(data)} instead of {want} bytes")
    return data
