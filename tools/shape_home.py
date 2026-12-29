"""Make what no free model covers: rugs, curtains, a made bed, framed paintings.

Everything is written as ordinary glTF into source/home/, from where
tools/pack_clutter.py treats it like any downloaded model. Run it with

    nix-shell -p 'python3.withPackages(p: [p.numpy])' imagemagick \\
        --run 'python3 tools/shape_home.py [NAME...]'

* The rugs are drawn knot by knot from a few symmetrical figures, then faded,
  worn along the middle and curled at one corner.
* The bedspread is a small cloth simulation: a sheet of points on springs falls
  onto a mattress and comes to rest in folds.
* The paintings are photographs of real ones, published by the Metropolitan Museum
  of Art under CC0 (assets/paintings.json). Their gilded frames are one moulding
  profile swept around the picture.
"""
import json
import struct
import subprocess
import sys

import numpy as np

from fetch_assets import ROOT

OUT = ROOT / "source" / "home"
CLOTH = ROOT / "source" / "clutter"
FONT = ROOT / "source" / "fonts" / "BarlowCondensed-Bold.ttf"


# --- Files ------------------------------------------------------------------

def save(path, picture):
    """Write an array of 0..1 values (rows, columns, 3 or 4) as a picture."""
    path.parent.mkdir(parents=True, exist_ok=True)
    data = (np.clip(picture, 0, 1) * 255 + 0.5).astype(np.uint8)
    h, w, n = data.shape
    subprocess.run(["magick", "-size", f"{w}x{h}", "-depth", "8", {3: "rgb:-", 4: "rgba:-"}[n], str(path)],
                   input=data.tobytes(), check=True)


def magick(*args):
    subprocess.run(["magick", *map(str, args)], check=True)


def write(name, materials, nodes):
    """One glTF file. materials: {name: (colour, arm, normal, cut out?)},
    nodes: {name: [(material, points, normals, uv, triangles)]}"""
    folder = OUT / name
    folder.mkdir(parents=True, exist_ok=True)
    blob, views, accessors, images, textures, mats, meshes = bytearray(), [], [], [], [], [], []

    def data(array, code, kind, bounds=False):
        array = np.ascontiguousarray(array, code)
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": array.nbytes})
        blob.extend(array.tobytes())
        entry = {"bufferView": len(views) - 1, "componentType": 5126 if code == "<f4" else 5125,
                 "count": array.size if kind == "SCALAR" else len(array), "type": kind}
        if bounds:
            entry |= {"min": array.min(0).tolist(), "max": array.max(0).tolist()}
        accessors.append(entry)
        return len(accessors) - 1

    def texture(file):
        images.append({"uri": f"textures/{file}"})
        textures.append({"source": len(images) - 1})
        return {"index": len(textures) - 1}

    order = list(materials)
    for key, (colour, arm, normal, cut) in materials.items():
        mats.append({"name": f"{name}_{key}", "alphaMode": "MASK" if cut else "OPAQUE", "doubleSided": True,
                     "normalTexture": texture(normal),
                     "pbrMetallicRoughness": {"baseColorTexture": texture(colour), "metallicRoughnessTexture": texture(arm)}})
    for parts in nodes.values():
        meshes.append({"primitives": [
            {"material": order.index(m), "indices": data(np.ravel(i), "<u4", "SCALAR"),
             "attributes": {"POSITION": data(p, "<f4", "VEC3", True), "NORMAL": data(n, "<f4", "VEC3"),
                            "TEXCOORD_0": data(t, "<f4", "VEC2")}} for m, p, n, t, i in parts]})
    doc = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": list(range(len(nodes)))}],
           "nodes": [{"name": k, "mesh": i} for i, k in enumerate(nodes)], "meshes": meshes, "materials": mats,
           "textures": textures, "images": images, "accessors": accessors, "bufferViews": views,
           "buffers": [{"uri": f"{name}.bin", "byteLength": len(blob)}]}
    (folder / f"{name}.bin").write_bytes(blob)
    (folder / f"{name}.gltf").write_text(json.dumps(doc))
    print(name, sum(len(np.ravel(p[4])) // 3 for parts in nodes.values() for p in parts), "triangles")


# --- Surfaces ---------------------------------------------------------------

def noise(h, w, cells, seed, octaves=4):
    """Soft random patches between 0 and 1."""
    rng = np.random.default_rng(seed)
    total, weight, out = 0, 1, np.zeros((h, w))
    for _ in range(octaves):
        grid = rng.random((cells[0] + 2, cells[1] + 2))
        y, x = np.linspace(0, cells[0], h, endpoint=False), np.linspace(0, cells[1], w, endpoint=False)
        i, j = y.astype(int), x.astype(int)
        smooth = lambda t: t * t * (3 - 2 * t)
        v, u = smooth(y - i)[:, None], smooth(x - j)[None]
        g = lambda a, b: grid[np.ix_(i + a, j + b)]
        out += weight * ((g(0, 0) * (1 - u) + g(0, 1) * u) * (1 - v) + (g(1, 0) * (1 - u) + g(1, 1) * u) * v)
        total, weight, cells = total + weight, weight / 2, (cells[0] * 2, cells[1] * 2)
    return out / total


def bumps(height, strength):
    """Normal map of a height map."""
    dx = (np.roll(height, -1, 1) - np.roll(height, 1, 1)) * strength
    dy = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) * strength
    n = np.stack([-dx, dy, np.ones_like(dx)], -1)  # glTF: green points up
    return n / np.linalg.norm(n, axis=-1, keepdims=True) * 0.5 + 0.5


def arm(cavity, rough, metal):
    return np.stack([np.broadcast_to(v, np.shape(rough)) for v in (cavity, rough, metal)], -1)


def grid_mesh(points, uv):
    """Triangles and smooth normals for a grid of points (rows, columns, 3)."""
    h, w, _ = points.shape
    du, dv = np.gradient(points, axis=1), np.gradient(points, axis=0)
    normals = np.cross(dv, du)
    normals /= np.linalg.norm(normals, axis=-1, keepdims=True) + 1e-9
    a = np.arange(h * w).reshape(h, w)
    a, b, c, d = a[:-1, :-1], a[:-1, 1:], a[1:, 1:], a[1:, :-1]
    faces = np.stack([a, d, c, a, c, b], -1).reshape(-1, 3)
    return points.reshape(-1, 3), normals.reshape(-1, 3), uv.reshape(-1, 2), faces


def merge(*parts):
    """Several pieces of the same material."""
    base, out = 0, [[], [], [], []]
    for p, n, t, f in parts:
        for k, v in enumerate((p, n, t, np.asarray(f) + base)):
            out[k].append(v)
        base += len(p)
    return tuple(np.concatenate(v) for v in out)


# --- Rugs -------------------------------------------------------------------

def rgb(value):
    return np.array([value >> 16 & 255, value >> 8 & 255, value & 255]) / 255


def flower(x, y, size, petals, turn=0.):
    """Distance-like figure: below 1 inside a blossom."""
    r, a = np.hypot(x, y), np.arctan2(y, x) + turn
    return r / (size * (0.78 + 0.22 * np.cos(petals * a)))


def persian(w, h, wide, tall, runner=False):
    """Colours of a knotted carpet, one value per pixel, before it got old."""
    red, navy, ivory, ochre, sage, dark = map(rgb, (0x6e211c, 0x17213a, 0xb9a67f, 0x96682c, 0x4c5a44, 0x24110f))
    # One knot covers a few pixels, and everything mirrors around both middles.
    knot = 0.0062
    x = np.abs((np.floor((np.arange(w) + 0.5) / w * wide / knot) + 0.5) * knot - wide / 2)[None].repeat(h, 0)
    y = np.abs((np.floor((np.arange(h) + 0.5) / h * tall / knot) + 0.5) * knot - tall / 2)[:, None].repeat(w, 1)
    image = np.empty((h, w, 3))
    image[:] = red

    def paint(mask, colour):
        image[mask] = colour

    # The field: a net of vines and small blossoms.
    cell = 0.17
    fx, fy = (x + cell / 2) % cell - cell / 2, (y + cell / 2) % cell - cell / 2
    gx, gy = x % cell - cell / 2, y % cell - cell / 2
    vine = np.abs(np.sin(x / cell * np.pi) * np.sin(y / cell * np.pi) - 0.42 - 0.1 * np.sin(x * 74) * np.sin(y * 74))
    paint(vine < 0.055, navy)
    f = flower(fx, fy, 0.05, 6)
    paint(f < 1, ochre), paint(f < 0.72, navy), paint(f < 0.36, ivory)
    f = flower(gx, gy, 0.036, 4, np.pi / 4)
    paint(f < 1, sage), paint(f < 0.55, ivory)

    edge = np.minimum(wide / 2 - x, tall / 2 - y)  # distance from the rim
    border = min(wide, tall) * (0.17 if not runner else 0.2)
    # Corner pieces: scalloped quarter circles.
    cx, cy = wide / 2 - border - x, tall / 2 - border - y
    corner = np.hypot(cx, cy * 1.12) / (min(wide, tall) * 0.235 * (1 + 0.05 * np.cos(np.arctan2(cy, cx) * 20)))
    inner = (cx % 0.085 - 0.0425), (cy % 0.085 - 0.0425)
    if not runner:
        paint(corner < 1, ivory), paint(corner < 0.96, navy)
        f = flower(*inner, 0.027, 5)
        paint((corner < 0.9) & (f < 1), red), paint((corner < 0.9) & (f < 0.5), ivory)
    # The medallion, rings inside rings.
    mx, my = x, y
    if runner:
        step = tall / 5
        my = (y + step / 2) % step - step / 2
    a = np.arctan2(my, mx)
    size = min(wide, tall) * (0.27 if not runner else 0.27)
    body = np.hypot(mx / (1.28 if not runner else 1), my / (1 if not runner else 1.35)) / size
    for limit, colour, lobes, depth in ((1.0, ivory, 16, 0.06), (0.95, navy, 16, 0.06), (0.74, ochre, 16, 0.05),
                                        (0.70, red, 16, 0.05), (0.44, ivory, 8, 0.12), (0.39, sage, 8, 0.12),
                                        (0.2, ochre, 8, 0.2), (0.13, navy, 8, 0.2)):
        paint(body < limit * (1 + depth * np.cos(a * lobes)), colour)
    for ring, n, r, colour in ((0.845, 16, 0.075, red), (0.57, 16, 0.055, navy), (0.3, 8, 0.05, ivory)):
        t = (a + np.pi / n) % (2 * np.pi / n) - np.pi / n
        f = flower(body * np.cos(t) - ring, body * np.sin(t), r, 5)
        paint(f < 1, colour), paint(f < 0.45, ochre)
    if not runner:  # Pendants at both ends of the medallion.
        px, py = mx - size * 1.28 * 1.2, my
        f = flower(px, py * 1.2, size * 0.17, 4)
        paint(f < 1, ivory), paint(f < 0.8, navy), paint(f < 0.4, ochre)

    # Borders, painted last so that they cut off the field.
    paint(edge < border, navy)
    along = np.where(wide / 2 - x < tall / 2 - y, y, x)
    middle = border * 0.5
    step = border * 0.62
    u, v = (along + step / 2) % step - step / 2, edge - middle
    wave = np.abs(v - np.sin(along / step * np.pi) * border * 0.17)
    paint((wave < 0.006) & (edge < border * 0.8), sage)
    f = flower(u, v, border * 0.2, 8)
    paint(f < 1, red), paint(f < 0.8, ivory), paint(f < 0.55, red), paint(f < 0.25, ochre)
    u2 = along % step - step / 2
    f = flower(u2, v, border * 0.1, 4)
    paint(f < 1, ochre), paint(f < 0.5, ivory)
    for low, high, colour in ((0.8, 1.0, ochre), (0.83, 0.97, red), (0.03, 0.2, ochre), (0.06, 0.17, red), (0, 0.03, dark)):
        paint((edge >= border * low) & (edge < border * high), colour)
    for at in (0.9, 0.115):
        tooth = np.abs((along / (border * 0.11)) % 1 - 0.5) * 2
        paint((np.abs(edge - border * at) < border * 0.05 * tooth), ivory)
    return image


def aged(image, seed, wear, knot):
    """Fade, tread and stain a carpet. Returns colour and height."""
    h, w, _ = image.shape
    # Every batch of wool took the dye a little differently, row by row.
    batch = noise(h, 1, (34, 1), seed, 3)
    image = image * (0.78 + 0.44 * batch)[..., None]
    grey = image.mean(-1, keepdims=True)
    image = (image * 0.8 + grey * 0.2) * 0.86
    yy, xx = np.mgrid[0:h, 0:w]
    path = np.exp(-(((yy / h - 0.5) / 0.3) ** 2)) * 0.6 + 0.4
    worn = np.clip((noise(h, w, (5, 7), seed + 1, 5) * path * 1.5 - 0.62) * 3.2, 0, 1) * wear
    image = image * (1 - worn[..., None] * 0.65) + rgb(0x6d6352) * worn[..., None] * 0.65
    dirt = np.clip(noise(h, w, (4, 5), seed + 2, 5) * 2.4 - 1.05, 0, 1)
    image = image * (1 - 0.45 * dirt[..., None])
    weave = 0.5 + 0.5 * np.sin(yy * np.pi / knot) * np.sin(xx * np.pi / knot + (yy // knot % 2) * np.pi / 2)
    grain = np.random.default_rng(seed).random((h, w))
    image *= (0.86 + 0.14 * weave + 0.12 * (grain - 0.5))[..., None]
    height = weave * 0.6 * (1 - worn * 0.7) + grain * 0.4 + noise(h, w, (60, 80), seed + 3, 2) * 1.2
    return image, height


def rug(name, image, wide, tall, seed, fringe=0.0, wear=1.0, curl=0.05):
    """A flat carpet: picture, slightly uneven surface, one corner turned up."""
    h, w, _ = image.shape
    colour, height = aged(image, seed, wear, 3)
    folder = OUT / name / "textures"
    alpha = np.ones((h, w))
    if fringe:
        # The warp threads stick out at both short ends, in uneven bundles.
        rows, cols = np.arange(h), int(round(fringe / wide * w))
        rng = np.random.default_rng(seed)
        for side in (slice(0, cols), slice(w - cols, w)):
            reach = np.repeat(0.55 + 0.45 * rng.random(h // 6 + 1), 6)[:h]
            t = (np.arange(cols) + 0.5) / cols
            t = 1 - t if side.start == 0 else t
            thread = (rows % 6 < 4)[:, None] & (t[None] < reach[:, None])
            alpha[:, side] = thread
            colour[:, side] = rgb(0x8d7f64) * (0.55 + 0.45 * rng.random((h, 1, 1)))
    save(folder / "colour.png", np.dstack([colour, alpha]))
    save(folder / "arm.png", arm(0.9, np.full((h, w), 0.96), 0.0))
    save(folder / "normal.png", bumps(height, 0.55))
    ny, nx = 26, 38
    v, u = np.meshgrid(np.linspace(0, 1, ny), np.linspace(0, 1, nx), indexing="ij")
    x, z = (u - 0.5) * wide, (v - 0.5) * tall
    rim = np.minimum(np.minimum(u, 1 - u) * wide, np.minimum(v, 1 - v) * tall)
    y = 0.004 + 0.007 * np.clip(rim / 0.05, 0, 1) + 0.006 * noise(ny, nx, (4, 6), seed + 5, 2) * np.clip(rim / 0.2, 0, 1)
    turned = np.clip(1 - np.hypot((1 - u) * wide, (1 - v) * tall) / 0.36, 0, 1)
    y += curl * turned ** 2
    x -= curl * 0.4 * turned ** 2
    points = np.stack([x, y, z], -1)
    write(name, {"cloth": ("colour.png", "arm.png", "normal.png", bool(fringe))},
          {name: [("cloth", *grid_mesh(points, np.stack([u, v], -1)))]})


def modern(w, h, wide, tall):
    """What a very expensive decorator calls "Forgetting": year rings, rubbed out."""
    y, x = np.mgrid[0:h, 0:w]
    x, y = x / w * wide - wide * 0.38, y / h * tall - tall * 0.56
    image = np.empty((h, w, 3))
    image[:] = rgb(0x24272b)
    r = np.hypot(x, y) + 0.16 * (noise(h, w, (4, 5), 71, 3) - 0.5) + 0.03 * noise(h, w, (14, 18), 72, 2)
    ring = np.floor(r / 0.082)
    line = np.abs(r / 0.082 - ring - 0.5) < 0.09 + 0.05 * np.sin(ring * 2.4)
    # The rings fade out towards one side, a few at a time.
    lost = noise(h, w, (5, 6), 73, 4) + 0.42 * np.clip((x - 0.35) / 1.5, -1, 1) + 0.06 * np.sin(ring * 1.9)
    image[line & (lost < 0.56)] = rgb(0x7d7a6c)
    image[line & (ring == 9) & (lost < 0.7)] = rgb(0x8a3a22)
    x, y = x + wide * 0.38, y + tall * 0.56
    image[np.minimum(np.minimum(x, wide - x), np.minimum(y, tall - y)) < 0.05] = rgb(0x15171a)
    return image


def mat(w, h, wide, tall):
    """The rubber mat behind a front door, with the name of the house."""
    path = OUT / "mat" / "letters.png"
    path.parent.mkdir(parents=True, exist_ok=True)
    magick("-size", f"{w}x{h}", "xc:black", "-fill", "white", "-font", FONT, "-gravity", "center", "-pointsize", h * 0.36,
           "-kerning", h * 0.05, "-annotate", f"+0-{h // 14}", "HEURA", "-pointsize", h * 0.082, "-kerning", h * 0.02,
           "-annotate", f"+0+{h // 5}", "REMEMBER WHO WE SAY YOU ARE", "-depth", "8", "gray:" + str(path.with_suffix(".raw")))
    letters = np.frombuffer(path.with_suffix(".raw").read_bytes(), np.uint8).reshape(h, w)[..., None] / 255
    path.with_suffix(".raw").unlink()
    y, x = np.mgrid[0:h, 0:w]
    rim = np.minimum(np.minimum(x, w - x) * wide / w, np.minimum(y, h - y) * tall / h)[..., None]
    image = np.where(rim < 0.05, rgb(0x0f1012), rgb(0x1f2225))
    return image * (1 - letters) + rgb(0x6f7678) * letters


# --- Curtain ----------------------------------------------------------------

def tinted(source, name, texture, colour, repeat=1):
    """Dye a fabric: keep its weave, replace its colour."""
    folder = OUT / name / "textures"
    folder.mkdir(parents=True, exist_ok=True)
    cloth = CLOTH / source
    magick(cloth / f"{source}_diff_1k.jpg", "-colorspace", "gray", "-auto-level", "+level", "55%,100%",
           "-set", "colorspace", "sRGB", "-type", "TrueColor",
           "(", "-clone", "0", "-fill", colour, "-colorize", "100", ")", "-compose", "multiply", "-composite", folder / f"{texture}.jpg")
    magick(cloth / f"{source}_nor_gl_1k.jpg", folder / f"{texture}_normal.jpg")
    magick(cloth / f"{source}_arm_1k.jpg", folder / f"{texture}_arm.jpg")
    return f"{texture}.jpg", f"{texture}_arm.jpg", f"{texture}_normal.jpg", False


def curtain():
    """Heavy velvet, drawn aside: deep folds that open towards the floor."""
    ny, nx, tall = 26, 150, 3.62
    v, s = np.meshgrid(np.linspace(0, 1, ny), np.linspace(0, 1, nx), indexing="ij")
    rng = np.random.default_rng(5)
    phase = np.cumsum(0.7 + 0.6 * rng.random(nx))
    phase = np.interp(np.linspace(0, nx - 1, nx), np.arange(nx), np.convolve(np.pad(phase, 8, "edge"), np.ones(17) / 17, "valid"))
    phase = phase / phase[-1] * 2 * np.pi * 9
    deep = 0.045 + 0.055 * v ** 0.8
    wide = 0.62 + 0.26 * v ** 1.4 - 0.06 * np.sin(v * np.pi)
    x = (s - 0.5) * wide + 0.014 * np.sin(2 * phase[None] + 2 * v)
    z = 0.12 + deep * np.sin(phase[None] + 0.5 * np.sin(3 * v)) + 0.02 * np.sin(phase[None] * 0.5 + 4 * v)
    y = tall * (1 - v) - 0.006 * np.sin(phase * 0.5)[None] * (v > 0.98)
    points = np.stack([x, y, z], -1)
    length = 2.4  # metres of fabric before it was gathered
    uv = np.stack([s * length / 0.8, v * tall / 0.8], -1)
    front = grid_mesh(points, uv)
    write("curtain", {"velvet": tinted("velour_velvet", "curtain", "velvet", "#4a1418")}, {"curtain": [("velvet", *front)]})


# --- Bed --------------------------------------------------------------------

def box(low, high, scale=1.0):
    """A plain box with pictures one metre wide on each side."""
    parts = []
    for axis in range(3):
        a, b = [k for k in range(3) if k != axis]
        for side in (0, 1):
            corner = np.empty((2, 2, 3))
            corner[..., axis] = (low, high)[side][axis]
            corner[:, :, a] = np.array([low[a], high[a]])[None, :]
            corner[:, :, b] = np.array([low[b], high[b]])[:, None]
            uv = np.stack([corner[..., a], corner[..., b]], -1) / scale
            p, n, t, f = grid_mesh(corner, uv)
            want = np.zeros(3)
            want[axis] = side * 2 - 1
            if n[0] @ want < 0:
                f = f[:, ::-1]
            parts.append((p, np.tile(want, (4, 1)), t, f))
    return merge(*parts)


def cushion(at, size, tilt=0.0, seed=0, turn=0.0, puff=1.0):
    """A pillow: two sheets sewn together at the rim, creased towards the corners."""
    n = 18
    v, u = np.meshgrid(np.linspace(-1, 1, n), np.linspace(-1, 1, n), indexing="ij")
    full = (1 - np.abs(u) ** 2.6) * (1 - np.abs(v) ** 2.6)
    bulge = np.clip(full, 0, 1) ** 0.42
    crease = 0.012 * np.sin(np.arctan2(v, u) * 14 + seed) * np.hypot(u, v) ** 2 * full ** 0.25
    parts = []
    for side in (1, -0.55):
        x = u * size[0] / 2 * (1 - 0.06 * np.abs(v) ** 3 * 0 - 0.07 * (1 - np.abs(v) ** 2) * np.abs(u) ** 4)
        z = v * size[2] / 2 * (1 - 0.07 * (1 - np.abs(u) ** 2) * np.abs(v) ** 4)
        y = side * (size[1] / 2 * bulge * puff + crease)
        p = np.stack([x, y, z], -1)
        c, s = np.cos(tilt), np.sin(tilt)
        p = np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)
        c, s = np.cos(turn), np.sin(turn)
        p = np.stack([p[..., 0] * c + p[..., 2] * s, p[..., 1], p[..., 2] * c - p[..., 0] * s], -1) + at
        q, nn, t, f = grid_mesh(p, np.stack([u, v], -1) * 0.9)
        parts.append((q, nn, t, f) if side > 0 else (q, -nn, t, f[:, ::-1]))
    return merge(*parts)


def drape(wide, long, step, solids, start, seed, rumple=1.0, seconds=2.2):
    """Let a sheet of cloth fall onto rounded boxes (centre, half size, rounding)."""
    ny, nx = int(long / step) + 1, int(wide / step) + 1
    rng = np.random.default_rng(seed)
    z, x = np.meshgrid(np.linspace(-long / 2, long / 2, ny), np.linspace(-wide / 2, wide / 2, nx), indexing="ij")
    # Pushed together a little, so that it has to fold.
    squeeze = 1 - 0.055 * rumple
    y = 0.05 + 0.16 * rumple * (noise(ny, nx, (5, 5), seed, 3) - 0.5)
    p = np.stack([x * squeeze, y, z * squeeze], -1) + np.array(start)
    p += rng.normal(0, 0.002, p.shape)
    old = p.copy()
    dt = 1 / 120
    # Springs to the next point, across the corners, and two points on (stiffness).
    links = [((0, 1), 1.0), ((1, 0), 1.0), ((1, 1), 0.55), ((1, -1), 0.55), ((0, 3), 0.12), ((3, 0), 0.12)]
    for frame in range(int(seconds / dt)):
        move = (p - old) * 0.985
        old = p.copy()
        p = p + move + np.array([0, -9.8 * dt * dt, 0])
        for _ in range(14):
            for (i, j), stiff in links:
                a = (slice(0, ny - i), slice(0, nx - j) if j >= 0 else slice(-j, nx))
                b = (slice(i, ny), slice(j, nx) if j >= 0 else slice(0, nx + j))
                rest = step * np.hypot(i, j)
                d = p[b] - p[a]
                far = np.linalg.norm(d, axis=-1, keepdims=True) + 1e-9
                fix = d * (0.5 * stiff * (1 - rest / far)) * 0.5
                # Averaging instead of adding keeps the sheet calm.
                p[a] += fix
                p[b] -= fix
        for centre, half, round_ in solids:
            q = p - np.array(centre)
            core = np.array(half) - round_
            near = np.clip(q, -core, core)
            out = q - near
            deep = np.linalg.norm(out, axis=-1, keepdims=True)
            inside = (deep[..., 0] < round_)
            # Points caught right inside go up, the others to the closest skin.
            way = np.where(deep > 1e-6, out / (deep + 1e-9), np.array([0, 1, 0]))
            up = (deep[..., 0] < 1e-6)
            near[..., 1] = np.where(up, core[1], near[..., 1])
            target = near + way * round_ + np.array(centre)
            p[inside] = target[inside]
            old[inside] += (p[inside] - old[inside]) * 0.6  # friction
        floor = p[..., 1] < 0.012
        p[floor, 1] = 0.012
        old[floor] = p[floor]
    return p


def thick(points, uv, depth):
    """Give a sheet two sides and a hem."""
    p, n, t, f = grid_mesh(points, uv)
    # Which way is out? Most of a bedspread looks up.
    if n[:, 1].mean() < 0:
        n, f = -n, f[:, ::-1]
    h, w, _ = points.shape
    a = np.arange(h * w).reshape(h, w)
    rim = np.concatenate([a[0, :-1], a[:-1, -1], a[-1, :0:-1], a[:0:-1, 0]])
    after = np.roll(rim, -1)
    top, low = p + n * depth, p - n * depth * 0.1
    hem = np.concatenate([np.stack([rim, rim + len(p), after], -1), np.stack([after, rim + len(p), after + len(p)], -1)])
    return np.concatenate([top, low]), np.concatenate([n, -n]), np.concatenate([t, t]), np.concatenate([f, f[:, ::-1] + len(p), hem])


def bed():
    """The director's bed: walnut platform, headboard, slept in by one person."""
    wide, long = 2.2, 2.4
    head = -long / 2
    wood = merge(
        box((-wide / 2, 0.06, head), (wide / 2, 0.26, long / 2)),
        box((-wide / 2 + 0.12, 0, head + 0.12), (wide / 2 - 0.12, 0.06, long / 2 - 0.12)),
        box((-wide / 2 - 0.0, 0.0, head - 0.07), (wide / 2 + 0.0, 1.12, head)),
        *(box((-wide / 2 + 0.03 + i * 0.72, 0.4, head), (-wide / 2 + 0.03 + i * 0.72 + 0.70, 1.08, head + 0.035)) for i in range(3)))
    mattress = ((0, 0.40, 0.03), (0.98, 0.145, 1.1), 0.05)
    # The mattress itself: a rounded box, sampled as a deformed grid of its skin.
    n = 11
    sides = []
    for axis in range(3):
        for sign in (-1, 1):
            a, b = [k for k in range(3) if k != axis]
            v, u = np.meshgrid(np.linspace(-1, 1, n), np.linspace(-1, 1, n), indexing="ij")
            q = np.empty((n, n, 3))
            q[..., axis], q[..., a], q[..., b] = sign, u, v
            half, r = np.array(mattress[1]), mattress[2]
            q *= half
            core = np.clip(q, -(half - r), half - r)
            away = q - core
            q = core + away / np.maximum(np.linalg.norm(away, axis=-1, keepdims=True), 1e-9) * r
            pt, nn, t, f = grid_mesh(q + np.array(mattress[0]), np.stack([u * half[a], v * half[b]], -1) / 0.6)
            out = away.reshape(-1, 3)
            out = out / np.maximum(np.linalg.norm(out, axis=-1, keepdims=True), 1e-9)
            if np.mean(np.sum(nn * out, -1)) < 0:
                f = f[:, ::-1]
            sides.append((pt, out, t, f))
    pillows = [
        cushion((-0.48, 0.63, -0.82), (0.78, 0.2, 0.5), 0.34, 1, 0.04), cushion((0.5, 0.62, -0.80), (0.78, 0.19, 0.5), 0.3, 4, -0.07),
        cushion((0.44, 0.74, -0.66), (0.74, 0.19, 0.48), 0.52, 7, 0.16)]
    # The duvet: thrown back on the side he slept on.
    solids = [mattress, ((0, 0.16, 0), (wide / 2, 0.10, long / 2), 0.01), ((0.42, 0.52, 0.3), (0.2, 0.09, 0.55), 0.08)]
    cloth = drape(2.35, 1.75, 0.048, solids, (0.06, 0.72, 0.42), 11, 1.25, 2.4)
    ny, nx, _ = cloth.shape
    v, u = np.meshgrid(np.linspace(0, 1.75, ny), np.linspace(0, 2.35, nx), indexing="ij")
    duvet = thick(cloth, np.stack([u, v], -1) / 0.55, 0.022)
    # A throw across the foot of the bed.
    solids2 = [((0, 0.42, 0.03), (1.03, 0.195, 1.14), 0.06), solids[1], ((0.42, 0.55, 0.3), (0.24, 0.12, 0.6), 0.09)]
    cloth2 = drape(2.5, 0.62, 0.044, solids2, (-0.05, 0.8, 0.72), 23, 0.7, 2.2)
    ny, nx, _ = cloth2.shape
    v, u = np.meshgrid(np.linspace(0, 0.62, ny), np.linspace(0, 2.5, nx), indexing="ij")
    throw = thick(cloth2, np.stack([u, v], -1) / 0.45, 0.016)
    walnut = ROOT / "source" / "smoked_walnut_veneer"
    folder = OUT / "bed" / "textures"
    folder.mkdir(parents=True, exist_ok=True)
    for kind, name in (("diff", "walnut.jpg"), ("arm", "walnut_arm.jpg"), ("nor_gl", "walnut_normal.jpg")):
        # Stained almost black, as fashion has it.
        stain = ["-fill", "#1c0f08", "-colorize", "62"] if kind == "diff" else []
        magick(walnut / f"smoked_walnut_veneer_{kind}_1k.jpg", *stain, folder / name)
    write("bed", {
        "walnut": ("walnut.jpg", "walnut_arm.jpg", "walnut_normal.jpg", False),
        "linen": tinted("rough_linen", "bed", "linen", "#a59f94"),
        "duvet": tinted("rough_linen", "bed", "duvet", "#53565c"),
        "throw": tinted("poly_wool_herringbone", "bed", "throw", "#5b1f1e"),
    }, {"bed": [("walnut", *wood), ("linen", *merge(*sides, *pillows)), ("duvet", *duvet), ("throw", *throw)]})


def blanket():
    """For the narrow beds: a grey army blanket and a flat pillow, nothing else."""
    solids = [((0, 0.40, 0), (0.50, 0.105, 0.99), 0.04), ((0.05, 0.49, 0.12), (0.17, 0.06, 0.5), 0.05)]
    cloth = drape(1.45, 1.36, 0.036, solids, (0.05, 0.72, 0.2), 31, 1.2, 2.0)
    ny, nx, _ = cloth.shape
    v, u = np.meshgrid(np.linspace(0, 1.36, ny), np.linspace(0, 1.45, nx), indexing="ij")
    write("blanket", {"wool": tinted("poly_wool_herringbone", "blanket", "wool", "#4d5049"),
                      "linen": tinted("rough_linen", "blanket", "linen", "#8d897c")},
          {"blanket": [("wool", *thick(cloth, np.stack([u, v], -1) / 0.5, 0.012)),
                       ("linen", *cushion((0.02, 0.555, -0.72), (0.58, 0.14, 0.38), 0.12, 2, 0.12))]})


# --- Paintings --------------------------------------------------------------

# name: width and height of the canvas in metres. Small ones hang a little larger
# than they are in the museum. The museum would not notice: they are all burnt.
CANVAS = {
    "island": (1.75, 1.06), "socrates": (1.86, 1.24), "fortune": (1.24, 1.02), "wheat": (1.30, 1.01),
    "moon": (0.80, 0.64), "quill": (0.62, 0.42), "strandgade": (0.76, 0.60),
    "rembrandt": (0.67, 0.80), "toledo": (1.08, 1.20), "vanitas": (0.55, 0.83), "pareja": (0.70, 0.81),
}
# Cut the photographer's dark margin off: left, top, right, bottom, in percent.
CROP = {"island": (2.7, 3.6, 2.7, 4.4), "moon": (2.4, 2.8, 2.2, 3.4), "rembrandt": (2.6, 2.6, 2.6, 3.4), "pareja": (1.6, 1.6, 1.6, 1.4),
        "quill": (1.6, 2.2, 1.6, 2.2), "vanitas": (1.6, 1.4, 1.6, 1.4), "socrates": (1, 1.4, 1, 1.4), "toledo": (1, 1, 1, 1),
        "fortune": (0.8, 1, 0.8, 1), "wheat": (1.2, 1.4, 1.2, 1.4), "strandgade": (0.8, 1, 0.8, 1)}


def frame(w, h):
    """The moulding: a profile of (outwards, forwards) in metres, mitred at the corners."""
    big = 0.075 + 0.045 * min(1, w * h / 1.6)
    k = big / 0.12
    profile = np.array([(-0.012, 0.012), (-0.008, 0.022), (0.004, 0.024), (0.010, 0.016), (0.024, 0.020), (0.042, 0.034),
                        (0.064, 0.056), (0.078, 0.064), (0.094, 0.062), (0.104, 0.052), (0.108, 0.040), (0.120, 0.036), (0.120, 0.0)]) * k
    run = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(profile, axis=0), axis=1))])
    run /= run[-1]
    parts = []
    for turn in range(4):
        a, b = (w, h) if turn % 2 == 0 else (h, w)
        along = np.linspace(-0.5, 0.5, 9)
        points = np.empty((len(profile), len(along), 3))
        for i, (out, front) in enumerate(profile):
            points[i, :, 0] = along * (a + 2 * out)
            points[i, :, 1] = b / 2 + out
            points[i, :, 2] = front
        uv = np.stack([points[..., 0] / 0.3 / k, np.repeat(1 - run[:, None], len(along), 1)], -1)
        c, s = np.cos(turn * np.pi / 2), np.sin(turn * np.pi / 2)
        points = np.stack([points[..., 0] * c - points[..., 1] * s, points[..., 0] * s + points[..., 1] * c, points[..., 2]], -1)
        p, n, t, f = grid_mesh(points, uv)
        if n[:, 2].mean() < 0:
            n, f = -n, f[:, ::-1]
        parts.append((p, n, t, f))
    return merge(*parts)


def paintings():
    """All pictures share two sheets of 1024 pixels and one gilded moulding."""
    folder = OUT / "paintings" / "textures"
    folder.mkdir(parents=True, exist_ok=True)
    wide = [n for n, (w, h) in CANVAS.items() if w > h]
    tall = [n for n, (w, h) in CANVAS.items() if w <= h]
    places, materials = {}, {}
    for sheet, names, (cw, ch) in (("wide_1", wide[:6], (512, 341)), ("tall_1", wide[6:] + tall, (341, 512))):
        across = 1024 // cw
        args = ["-size", "1024x1024", "xc:black"]
        for i, n in enumerate(names):
            l, t, r, b = CROP[n]
            source = ROOT / "source" / "paintings" / f"{n}.jpg"
            size = subprocess.run(["magick", "identify", "-format", "%w %h", str(source)], check=True, stdout=subprocess.PIPE).stdout
            iw, ih = map(int, size.split())
            crop = f"{int(iw * (1 - (l + r) / 100))}x{int(ih * (1 - (t + b) / 100))}+{int(iw * l / 100)}+{int(ih * t / 100)}"
            args += ["(", source, "-crop", crop, "+repage", "-resize", f"{cw}x{ch}!", ")", "-geometry",
                     f"+{i % across * cw}+{i // across * ch}", "-composite"]
            places[n] = (sheet, i % across * cw / 1024, i // across * ch / 1024, cw / 1024, ch / 1024)
        # Two centuries of varnish: darker and a little yellow.
        magick(*args, "-modulate", "86,92", "-fill", "#6b5a30", "-colorize", "6", folder / f"{sheet}.jpg")
        # Brush strokes and cracks, guessed from the picture itself.
        magick(folder / f"{sheet}.jpg", "-colorspace", "gray", "-depth", "8", "gray:" + str(folder / "grey.raw"))
        grey = np.frombuffer((folder / "grey.raw").read_bytes(), np.uint8).reshape(1024, 1024) / 255
        (folder / "grey.raw").unlink()
        cracks = np.abs(noise(1024, 1024, (40, 40), 9, 3) - 0.5) < 0.012
        save(folder / f"{sheet}_normal.png", bumps(grey * 1.6 - cracks * 0.5, 0.9))
        save(folder / f"{sheet}_arm.png", arm(1.0, np.full((1024, 1024), 0.42) + cracks * 0.3, 0.0))
        materials[sheet] = (f"{sheet}.jpg", f"{sheet}_arm.png", f"{sheet}_normal.png", False)
    # Gold leaf over red clay: carved leaves and a string of beads, rubbed on top.
    n = 512
    v, u = np.mgrid[0:n, 0:n] / n
    leaf = lambda count, at, tall_: np.clip(1 - np.abs(v - at) / tall_, 0, 1) ** 0.5 * (
        0.5 + 0.5 * np.cos((u * count + np.abs(v - at) / tall_ * 0.5) * 2 * np.pi)) ** 0.6
    height = 0.8 * leaf(8, 0.55, 0.15) + 0.5 * leaf(16, 0.36, 0.05)
    bead = np.hypot(((u * 24) % 1 - 0.5) / 24, (v - 0.86)) / 0.017
    height += 0.7 * np.sqrt(np.clip(1 - bead ** 2, 0, 1))
    height += 0.25 * (noise(n, n, (12, 12), 3, 5) - 0.5)
    rubbed = np.clip((noise(n, n, (6, 6), 4, 6) - 0.52) * 7 + (height - 0.5) * 0.5, 0, 1) * 0.55
    hollow = np.clip(0.55 - height, 0, 1) ** 1.2
    gold, clay = rgb(0xb08a45), rgb(0x4a1c12)
    colour = (gold * (1 - rubbed[..., None]) + clay * rubbed[..., None]) * (1 - 0.85 * hollow[..., None])
    save(folder / "gilt.png", colour)
    save(folder / "gilt_arm.png", arm(1 - 0.5 * hollow, 0.42 + 0.35 * rubbed + 0.2 * hollow, 0.9 * (1 - rubbed)))
    save(folder / "gilt_normal.png", bumps(height, 7))
    materials["gilt"] = ("gilt.png", "gilt_arm.png", "gilt_normal.png", False)
    nodes = {}
    for name, (w, h) in CANVAS.items():
        sheet, u0, v0, du, dv = places[name]
        e = 0.002
        points = np.array([[-w / 2, -h / 2, 0.014], [w / 2, -h / 2, 0.014], [w / 2, h / 2, 0.014], [-w / 2, h / 2, 0.014]])
        uv = np.array([[u0 + e, v0 + dv - e], [u0 + du - e, v0 + dv - e], [u0 + du - e, v0 + e], [u0 + e, v0 + e]])
        nodes[name] = [(sheet, points, np.tile([0., 0, 1], (4, 1)), uv, np.array([[0, 1, 2], [0, 2, 3]])), ("gilt", *frame(w, h))]
    write("paintings", materials, nodes)


MAKE = {
    "rug_red": lambda: rug("rug_red", persian(1024, 1024, 3.3, 2.2), 3.3, 2.2, 1, 0.05),
    "rug_long": lambda: rug("rug_long", persian(1024, 1024, 1.0, 4.4, True), 1.0, 4.4, 2, 0.0, 1.3, 0.0),
    "rug_grey": lambda: rug("rug_grey", modern(1024, 1024, 3.8, 2.8), 3.8, 2.8, 3, 0.0, 0.5, 0.03),
    "mat": lambda: rug("mat", mat(1024, 640, 3.0, 1.9), 3.0, 1.9, 4, 0.0, 0.8, 0.0),
    "curtain": curtain, "bed": bed, "blanket": blanket, "paintings": paintings,
}

if __name__ == "__main__":
    for name in sys.argv[1:] or MAKE:
        MAKE[name]()
