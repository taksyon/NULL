#!/usr/bin/env python3
"""Pack what the streets are paved with into one file, packed/street.ngd.

    tools/pack_street.py          fetches what is missing, then packs

    b"NGD1", u32 number of pictures
    all colours, then all finishes: each a DXT5 mip chain of 1024 pixels

Colour is display-encoded and holds the height of the stones in its opacity, so that water
and paint know what is low and what is high. Finish holds the normal map in opacity (x) and
green (y), roughness in red and metal in blue, like the furniture (pack_clutter.py).

The last pictures are sheets of four: manhole covers and grates, cut out along their edge,
with the opacity saying where they end. src/paving.rs has the same order.

Everything comes from ambientCG (Lennart Demes), CC0, except for the paper and cardboard
that tools/draw_litter.py makes. The originals stay in assets/source/extras/street.
"""
import io
import math
import struct
import subprocess
import sys
import tempfile
import urllib.request
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from pack_clutter import chain, mips

ROOT = Path(__file__).resolve().parents[1]
STORE = (ROOT / "assets" / "source").resolve() / "extras" / "street"
AGENT = "Mozilla/5.0 (compatible; asset-fetch)"
SIDE = 1024
# Pictures that repeat, in the order of `Stuff` in src/paving.rs.
TILES = ["Asphalt031", "Asphalt027C", "Asphalt010", "PavingStones092", "PavingStones127", "Concrete049"]
# Sheets of four things to lay on top: `Lid` in src/paving.rs.
SHEETS = [
    ["ManholeCover005", "ManholeCover008", "ManholeCover010", "ManholeCover011"],
    ["Grate002", "Grate001", "ManholeCover007", "AsphaltDamage001"],
    ["LitterNews", "LitterCarton", "LitterPiece", "LitterLeaves"],
]

# Foundries write their name on what they cast. Nobody shall read a real one in the game, so
# the lettering is covered: on round lids with a piece of the ring from a quarter turn
# before (from which angle to which, how far out), elsewhere by blurring a rectangle.
RINGS = {"ManholeCover008": ([(-60, 0), (115, 185)], 330), "ManholeCover010": ([(-60, 40), (120, 220)], 296)}
BLURS = {"Grate001": ["180x42+438+309", "150x36+456+608", "142x34+462+674"]}


def fetch(name):
    """The pictures of one material: a zip with files called NAME_1K-JPG_Color.jpg and so on."""
    folder = STORE / name
    if (folder / "done").is_file():
        return folder
    if name.startswith("Litter"):
        raise SystemExit(f"{name} is drawn by tools/draw_litter.py, run that first")
    url = f"https://ambientcg.com/get?file={name}_1K-JPG.zip"
    request = urllib.request.Request(url, headers={"User-Agent": AGENT})
    with urllib.request.urlopen(request, timeout=180) as r:
        data = r.read()
    folder.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        for part in ("Color", "NormalGL", "Roughness", "Displacement", "Opacity", "Metalness", "AmbientOcclusion"):
            wanted = f"{name}_1K-JPG_{part}.jpg"
            if wanted in z.namelist():
                (folder / f"{part}.jpg").write_bytes(z.read(wanted))
    (folder / "done").touch()
    return folder


def scrubbed(folder, part):
    """The picture without the name of the foundry."""
    path, name = folder / f"{part}.jpg", folder.name
    clean = folder / f"{part}-clean.png"
    if clean.is_file() or not path.is_file() or not (name in RINGS or name in BLURS):
        return clean if clean.is_file() else path
    if name in BLURS:
        args = [str(path), *(a for area in BLURS[name] for a in ("-region", area, "-blur", "0x6")), "+region"]
    else:
        sectors, inner = RINGS[name]
        rim = lambda a: f"{512 + 900 * math.cos(math.radians(a)):.0f},{512 + 900 * math.sin(math.radians(a)):.0f}"
        pies = [a for s, e in sectors for a in ("-draw", f"polygon 512,512 {rim(s)} {rim((s + e) / 2)} {rim(e)}")]
        mask = ["(", "-size", "1024x1024", "xc:black", "-fill", "white", *pies, "-fill", "black", "-draw", f"circle 512,512 512,{512 - inner}", "-blur", "0x5", "-colorspace", "Gray", "-alpha", "off", ")"]
        turned = ["(", str(path), "-rotate", "90", ")"]
        if part.startswith("Normal"):
            # What leaned to the right leans down after a quarter turn.
            pick = lambda c, *more: ["(", str(path), "-rotate", "90", "-channel", c, "-separate", "+channel", *more, ")"]
            turned = ["(", *pick("G"), *pick("R", "-negate"), *pick("B"), "-set", "colorspace", "sRGB", "-combine", "-set", "colorspace", "sRGB", ")"]
        args = [str(path), "-alpha", "off", "(", *turned, *mask, "-compose", "copy-opacity", "-composite", ")", "-compose", "over", "-composite"]
    subprocess.run(["magick", *args, "-alpha", "off", str(clean)], check=True)
    return clean


def picture(folder, part, plain, side):
    """One picture of a material as arguments for magick, or a plain colour if it has none."""
    path = scrubbed(folder, part)
    if path.is_file():
        return ["(", str(path), "-resize", f"{side}x{side}!", "-alpha", "off", "-depth", "8", ")"]
    return ["(", "-size", f"{side}x{side}", f"xc:{plain}", ")"]


def grey(args, *more):
    return ["(", *args, "-colorspace", "Gray", *more, ")"]


def one(folder, kind, side, cut):
    """Colour or finish of one material. `cut`: the opacity says where it ends."""
    if kind == "colour":
        crevices = grey(picture(folder, "AmbientOcclusion", "white", side), "+level", "35%,100%")
        paint = [*picture(folder, "Color", "gray", side), *crevices, "-compose", "multiply", "-composite"]
        mask = grey(picture(folder, "Opacity", "white", side)) if cut else grey(picture(folder, "Displacement", "gray", side), "-auto-level")
        return ["(", *paint, *mask, "-compose", "copy-opacity", "-composite", ")"]
    normal = picture(folder, "NormalGL", "rgb(128,128,255)", side)
    channel = lambda c: ["(", *normal, "-channel", c, "-separate", "+channel", ")"]
    return ["(", *grey(picture(folder, "Roughness", "rgb(200,200,200)", side)), *channel("G"), *grey(picture(folder, "Metalness", "black", side)),
            "-set", "colorspace", "sRGB", "-combine", "-set", "colorspace", "sRGB", *channel("R"), "-compose", "copy-opacity", "-composite", ")"]


def sheet(job):
    names, kind = job
    if len(names) == 1:
        args = one(STORE / names[0], kind, SIDE, False)
    else:
        a, b, c, d = (one(STORE / n, kind, SIDE // 2, True) for n in names)
        args = ["(", *a, *b, "+append", ")", "(", *c, *d, "+append", ")", "-append"]
    with tempfile.TemporaryDirectory() as work:
        path = Path(work) / "out.dds"
        subprocess.run(["magick", *args, "-define", "dds:compression=dxt5", "-define", f"dds:mipmaps={mips(SIDE) - 1}", str(path)], check=True)
        data = path.read_bytes()
    if data[:4] != b"DDS " or len(data) != 128 + chain(SIDE):
        raise ValueError(f"unexpected DDS for {names}: {len(data)}")
    return data[128:]


def main():
    pages = [[t] for t in TILES] + SHEETS
    with ThreadPoolExecutor(6) as pool:
        list(pool.map(fetch, [n for page in pages for n in page]))
        layers = list(pool.map(sheet, [(page, kind) for kind in ("colour", "finish") for page in pages]))
    path = ROOT / "assets" / "packed" / "street.ngd"
    tmp = path.with_suffix(".tmp")
    tmp.write_bytes(b"NGD1" + struct.pack("<I", len(pages)) + b"".join(layers))
    tmp.replace(path)
    print(path.name, path.stat().st_size, "bytes,", len(pages), "pictures")


if __name__ == "__main__":
    sys.exit(main())
