"""Pack the photographed surfaces of buildings, and the dirt that lies on them.

    python3 tools/pack_surfaces.py            check the sources, then write both files
    python3 tools/pack_surfaces.py --fetch    download what is missing first
    python3 tools/pack_surfaces.py --soil     only the dirt

The sources stand in assets/surfaces.json with addresses and checksums. All are CC0. They
are kept in assets/source/extras/surfaces, two files come out of them:

packed/skins.nsk, nine materials of 2048 pixels, block-compressed (101 MB):

    b"NSK1", u32 size, u32 mip levels, u32 count,
    per material: f32 metres per repeat, f32 how much of the stored contrast is real
    per material: DXT5 mip chain (colour compared with the average, gloss in alpha, and of
                  bricks how far they stand out of the joints)
    per material: BC5 mip chain (x and y of the normal)

packed/soil.nsl, twelve tileable masks in three layers of four channels (13 MB):

    b"NSL1", u32 size, u32 layers, RGBA pixels

A mask says where dirt lies first: hall.frag asks for "everything above 0.8" and gets the
fifth of the wall that is dirtiest. That only works if every value is equally frequent, so
the masks that are used like that are sorted by rank here.
"""
import hashlib
import json
import struct
import subprocess
import sys
import tempfile
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from fetch_assets import ROOT, download

SIZE, LEVELS = 2048, 12
SOIL = 1024
PLACE = ROOT / "source" / "extras" / "surfaces"
HOSTS = ("https://dl.polyhaven.org/file/ph-assets/", "https://ambientcg.com/get?file=")
# Lines and drops keep their own brightness, stretched. Everything else is sorted.
LINES = {"scratches", "runs", "chips", "hair", "debris"}


def intact(path, info):
    return path.is_file() and hashlib.sha256(path.read_bytes()).hexdigest() == info["sha256"]


def fetch(entry, allowed):
    """Make sure that all files of an entry are there and are the right ones."""
    folder = PLACE / entry["id"]
    missing = {n: i for n, i in entry["files"].items() if not intact(folder / n, i)}
    if missing and not allowed:
        raise SystemExit(f"Missing or changed: {folder}. Try --fetch.")
    for name, info in missing.items():
        if Path(name).name != name:
            raise ValueError(name)
        folder.mkdir(parents=True, exist_ok=True)
        url = info.get("url") or entry["url"]
        if not url.startswith(HOSTS):
            raise ValueError(url)
        if (folder / name).is_file() and intact(folder / name, info):
            continue
        print("Downloading", name, flush=True)
        with tempfile.TemporaryDirectory() as work:
            got = Path(work) / "download"
            download(url, got)
            if "url" in info:
                members = {name: got.read_bytes()}
            else:
                with zipfile.ZipFile(got) as packed:
                    members = {n: packed.read(n) for n in missing}
        for n, data in members.items():
            if hashlib.sha256(data).hexdigest() != entry["files"][n]["sha256"]:
                raise ValueError(f"Source checksum mismatch: {n}")
            (folder / n).write_bytes(data)
    return {k: folder / v for k, v in entry["maps"].items()}


def magick(*args):
    return subprocess.run(["magick", *map(str, args)], check=True, stdout=subprocess.PIPE).stdout


def dxt5(args, work, name):
    """Run ImageMagick and return the raw blocks of all levels, without the DDS header."""
    path = Path(work) / f"{name}.dds"
    magick(*args, "-define", "dds:compression=dxt5", "-define", f"dds:mipmaps={LEVELS - 1}", path)
    data = path.read_bytes()
    want = sum(max(1, (SIZE >> i) // 4) ** 2 * 16 for i in range(LEVELS))
    if data[:4] != b"DDS " or len(data) != 128 + want:
        raise ValueError(f"unexpected DDS: {len(data)} instead of {128 + want}")
    return data[128:]


def spread(channel, middle, gain):
    """Stretch one channel around its average so that block compression, which only knows 32
    shades, does not eat the fine grain. Far away from the average the curve flattens, so
    that a dark hole stays a dark hole. photo() in surfaces.glsl turns it back."""
    table = bytearray(256)
    for v in range(256):
        x = gain * (v / 255 / middle - 1)
        table[v] = max(0, min(255, round(255 * (.5 + .5 * x / (1 + abs(x))))))
    return channel.translate(bytes(table))


def average(channel):
    count = [0] * 256
    for v in channel:
        count[v] += 1
    mean = sum(v * c for v, c in enumerate(count)) / len(channel)
    apart = (sum((v - mean) ** 2 * c for v, c in enumerate(count)) / len(channel)) ** .5
    return mean / 255, apart / 255


def straightened(entry, files, work):
    """A photographed wall whose bricks all have the same size and lie in columns: the grid
    `brickWall` in surfaces.glsl picks them from, each one from somewhere else. `rows` and
    `heads` in surfaces.json say where the joints are in the photograph. Returns the new
    pictures, and how far every place stands out of the joints."""
    rows, heads = entry["rows"], entry["heads"]
    side = SIZE
    n, m = len(rows), len(heads[0])
    ys, xs = [round(side * i / n) for i in range(n + 1)], [round(side * j / m) for j in range(m + 1)]
    made = {}
    for kind, path in files.items():
        # Twice side by side, because the last brick of a row ends where the first one began.
        args = ["-size", f"{side * 2}x{side * 2}", f"tile:{path}", "-write", "mpr:wall", "+delete"]
        for i, top in enumerate(rows):
            low = rows[i + 1] if i + 1 < n else rows[0] + side
            args += ["("]
            for j, left in enumerate(heads[i]):
                right = heads[i][j + 1] if j + 1 < m else heads[i][0] + side
                cut = f"{round(right) - round(left)}x{round(low) - round(top)}+{round(left)}+{round(top)}"
                args += ["(", "mpr:wall", "-crop", cut, "+repage", "-resize", f"{xs[j + 1] - xs[j]}x{ys[i + 1] - ys[i]}!", ")"]
            args += ["+append", ")"]
        made[kind] = Path(work) / f"{kind}.png"
        magick(*args, "-append", "+repage", made[kind])
    # The relief of a photograph wanders up and down over the whole wall. Compare every brick
    # with its own joints instead.
    high = bytearray(magick(made["disp"], "-colorspace", "gray", "-blur", "0x0.8", "-depth", "8", "gray:-"))
    for i in range(n):
        for j in range(m):
            (top, low), (left, right) = ys[i:i + 2], xs[j:j + 2]
            lines = [high[y * side + left:y * side + right] for y in range(top, low)]
            rim = sorted(lines[0] + lines[-1] + bytes(v for line in lines for v in (line[0], line[1], line[-2], line[-1])))
            core = sorted(b"".join(line[60:-60] for line in lines[36:-36]))
            floor, face = rim[len(rim) // 3], core[len(core) // 3]
            table = bytes(max(0, min(255, round(255 * (v - floor) / max(12, face - floor)))) for v in range(256))
            for y, line in zip(range(top, low), lines):
                high[y * side + left:y * side + right] = line.translate(table)
    return made, bytes(high)


def skin(entry, files):
    """Header, colour chain and normal chain of one material."""
    if "rows" not in entry:
        return packed(entry, files, None)
    with tempfile.TemporaryDirectory() as work:
        return packed(entry, *straightened(entry, files, work))


def packed(entry, files, high):
    size = f"{SIZE}x{SIZE}!"
    if "arm" in files:
        ao = ["(", files["arm"], "-channel", "R", "-separate", "+channel", "-resize", size]
        rough = [files["arm"], "-channel", "G", "-separate", "+channel", "-resize", size]
    else:
        ao = ["(", files["ao"], "-colorspace", "gray", "-resize", size] if "ao" in files else None
        rough = [files["rough"], "-colorspace", "gray", "-resize", size]
    colour = [files["Diffuse"], "-resize", size, "-alpha", "off"]
    if ao:
        # Cavities lie in the shade. The lamps of the game shade them as well, so half of it is enough.
        colour += [*ao, "+level", "45%,100%", ")", "-compose", "multiply", "-composite"]
    pixels = magick(*colour, "-depth", "8", "rgb:-")
    dull = magick(*rough, "-depth", "8", "gray:-")
    if len(pixels) != SIZE * SIZE * 3 or len(dull) != SIZE * SIZE:
        raise ValueError(entry["name"])
    parts = [pixels[k::3] for k in range(3)]
    stats = [average(p) for p in parts]
    gain = max(1.5, min(10., .35 / (sum(d / m for m, d in stats) / 3)))
    rgba = bytearray(SIZE * SIZE * 4)
    for k, (part, (mean, _)) in enumerate(zip(parts, stats)):
        rgba[k::4] = spread(part, mean, gain)
    # Only how the gloss varies. How glossy the thing is on average, its paint decides.
    # Bricks are equally dull all over. In its place they say how far they stand out.
    mean, _ = average(dull)
    rgba[3::4] = high or dull.translate(bytes(max(0, min(255, round(127.5 + 3 * (v - 255 * mean)))) for v in range(256)))
    with tempfile.TemporaryDirectory() as work:
        flat = Path(work) / "colour.rgba"
        flat.write_bytes(rgba)
        paint = dxt5(["-size", f"{SIZE}x{SIZE}", "-depth", "8", f"rgba:{flat}"], work, "paint")
        # The alpha half of a DXT5 block is exactly what one half of a BC5 block looks like.
        # So two pictures that carry x and y in alpha are cut apart and put together anew.
        halves, bent = [], []
        for channel in "RG":
            one = [files["nor_gl"], "-channel", channel, "-separate", "+channel", "-resize", size]
            _, apart = average(magick(*one, "-depth", "8", "gray:-"))
            bent.append(apart)
        # The same relief for all, about 0.05. How deep it is in the end, surfaces.glsl decides.
        lift = max(1., min(6., .05 / (sum(bent) / 2)))
        for channel in "RG":
            one = ["(", files["nor_gl"], "-channel", channel, "-separate", "+channel", "-resize", size,
                   "-virtual-pixel", "tile", "-blur", "0x0.6", "-function", "polynomial", f"{lift:.4f},{.5 - .5 * lift:.4f}", ")"]
            halves.append(dxt5(["-size", f"{SIZE}x{SIZE}", "xc:gray50", *one, "-alpha", "off",
                                "-compose", "copy-opacity", "-composite"], work, channel))
    bumps = bytearray(len(halves[0]))
    for half, blocks in enumerate(halves):
        for i in range(8):
            bumps[half * 8 + i::16] = blocks[i::16]
    print(f"{entry['name']:10} {entry['id']:26} grain x{gain:.1f}, relief x{lift:.1f}", flush=True)
    return struct.pack("<2f", entry["metres"], 1 / gain), paint, bytes(bumps)


def mask(entry, files):
    """One channel: 0 is clean, 255 the dirtiest spot."""
    size = f"{SOIL}x{SOIL}!"
    args = [files["mask"], "-colorspace", "gray", "-resize", size]
    if entry["name"] == "runs":  # Water left the smooth, dark tracks in this one.
        args += ["-negate"]
    if entry["name"] == "flakes":
        # A blurred copy tells how far the next flake is, so that a flake can start small and grow.
        args += ["(", "+clone", "-virtual-pixel", "tile", "-blur", "0x14", ")",
                 "-compose", "blend", "-define", "compose:args=50,50", "-composite"]
    pixels = magick(*args, "-depth", "8", "gray:-")
    count = [0] * 256
    for v in pixels:
        count[v] += 1
    table, below = bytearray(256), 0
    if entry["name"] in LINES:
        ranks, total = [], 0
        for v in range(256):
            total += count[v]
            ranks.append(total / len(pixels))
        low = next(v for v in range(256) if ranks[v] > .20)
        high = next(v for v in range(256) if ranks[v] > .992)
        for v in range(256):
            table[v] = max(0, min(255, round((v - low) * 255 / max(1, high - low))))
    else:
        for v in range(256):
            table[v] = round(255 * below / len(pixels))
            below += count[v]
    return pixels.translate(bytes(table))


def write(name, parts):
    path = ROOT / "packed" / name
    path.unlink(missing_ok=True)  # It may be a link to a shared file.
    with path.open("wb") as f:
        for part in parts:
            f.write(part)
    print(name, path.stat().st_size, flush=True)


if __name__ == "__main__":
    listed = json.loads((ROOT / "surfaces.json").read_text())
    allowed = "--fetch" in sys.argv
    found = {e["name"]: fetch(e, allowed) for e in listed["skins"] + listed["soil"]}
    with ThreadPoolExecutor(6) as pool:
        soil = list(pool.map(lambda e: mask(e, found[e["name"]]), listed["soil"]))
        layers = []
        for i in range(0, len(soil), 4):
            data = bytearray(SOIL * SOIL * 4)
            for k in range(4):
                data[k::4] = soil[i + k]
            layers.append(data)
        write("soil.nsl", [b"NSL1" + struct.pack("<II", SOIL, len(layers)), *layers])
        if "--soil" not in sys.argv:
            skins = list(pool.map(lambda e: skin(e, found[e["name"]]), listed["skins"]))
            write("skins.nsk", [b"NSK1" + struct.pack("<III", SIZE, LEVELS, len(skins)),
                                *(s[0] for s in skins), *(s[1] for s in skins), *(s[2] for s in skins)])
