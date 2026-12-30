#!/usr/bin/env python3
"""More real furniture for the game: search two free collections, look at pictures, pack what fits.

    tools/extras.py find office chair       models with all these words in name, kind or material
    tools/extras.py look office chair       the same as a page of pictures: shots/extras.jpg
    tools/extras.py look +48 office chair   the next page
    tools/extras.py look B016ID34BO desk_lamp_arm_01      certain ones, larger
    tools/extras.py pack ground             assets/extras/ground.json -> assets/packed/extra-ground.ncl

8,000 products of the Amazon Berkeley Objects (names like B016ID34BO, CC BY 4.0, credited in
assets/licenses/README.md) and 500 models of Poly Haven (names like desk_lamp_arm_01, CC0).
Both come with photographed materials and in their true size.

A list in assets/extras/ says what to take. Only "model" is needed, the rest are the defaults:

    {"taskchair": {"model": "B016ID34BO", "triangles": 4000, "large": true, "at": "floor",
                   "scale": 1, "turn": 0, "tint": "#ffffff", "parts": null}}

"at" is where it touches the world: "floor" the middle of the underside, "wall" the middle of
the back, "keep" where the model has its own origin. "large" gives it a picture of 1024 pixels, otherwise 512. "turn" (degrees) is for
models that do not look south, "tint" darkens or dyes, "relief" below 1 flattens what is embossed,
as the pile of rugs that lie in low light. See-through parts are left out: look at
the result, some glass tables are only legs. An entry with "print" instead of "model" is a sign,
a poster or a stain from a picture of our own, see tools/prints.py. Afterwards the tool prints the lines that belong
into the table of src/clutter.rs. Everything it downloads stays in assets/source/extras.
"""
import csv
import gzip
import io
import json
import re
import struct
import subprocess
import sys
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pack_clutter
import prints

ROOT = Path(__file__).resolve().parents[1]
STORE = (ROOT / "assets" / "source").resolve() / "extras"
LIST = STORE / "catalog.tsv"
# Sites are told only that a script is asking, never who or for what project.
AGENT = "Mozilla/5.0 (compatible; asset-fetch)"
ABO = "https://amazon-berkeley-objects.s3.amazonaws.com/"
HAVEN = "https://api.polyhaven.com/"
FONT = ROOT / "assets" / "source" / "fonts" / "BarlowCondensed-Medium.ttf"
PAGE = 48


def fetch(url, tries=3):
    """The answer of a site. Only https, and only from the two collections."""
    host = urllib.parse.urlparse(url).netloc
    if not url.startswith("https://") or host not in ("amazon-berkeley-objects.s3.amazonaws.com", "api.polyhaven.com", "dl.polyhaven.org", "cdn.polyhaven.com"):
        raise ValueError(f"not one of the collections: {url}")
    for i in range(tries):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": AGENT}), timeout=120) as r:
                return r.read()
        except OSError:
            if i + 1 == tries:
                raise


def kept(path, url):
    """A file that is downloaded once. Written under another name first, because several
    people may ask for the same one at the same time."""
    if not path.is_file():
        path.parent.mkdir(parents=True, exist_ok=True)
        data = fetch(url)
        tmp = path.with_name(f"{path.name}.{id(data)}.tmp")
        tmp.write_bytes(data)
        tmp.replace(path)
    return path


def catalog():
    """id, kind, width, height, depth, triangles, name, where the model is, where its picture is."""
    if not LIST.is_file():
        print("Reading both collections once, about 100 MB ...", file=sys.stderr)
        rows = []
        for name, m in json.loads(fetch(HAVEN + "assets?type=models")).items():
            x, y, z = (s / 1000 for s in m["dimensions"])
            words = " ".join([m["name"], *m.get("tags", [])])
            rows.append([name, m.get("category", ""), f"{x:.2f}", f"{z:.2f}", f"{y:.2f}", m["polycount"], words, "", f"https://cdn.polyhaven.com/asset_img/thumbs/{name}.png?width=256&height=256"])
        meta = STORE / "meta"
        with ThreadPoolExecutor(8) as pool:
            parts = list(pool.map(lambda x: kept(meta / f"listings_{x}.json.gz", f"{ABO}listings/metadata/listings_{x}.json.gz"), "0123456789abcdef"))
        table = lambda f, url: csv.DictReader(io.StringIO(gzip.decompress(kept(meta / f, ABO + url).read_bytes()).decode()))
        models = {r["3dmodel_id"]: r for r in table("3dmodels.csv.gz", "3dmodels/metadata/3dmodels.csv.gz")}
        pictures = {r["image_id"]: r["path"] for r in table("images.csv.gz", "images/metadata/images.csv.gz")}
        for part in parts:
            for line in gzip.decompress(part.read_bytes()).decode().splitlines():
                d = json.loads(line)
                m = models.pop(d.get("3dmodel_id"), None)
                if not m:
                    continue

                def say(key):
                    said = d.get(key) or [{}]
                    english = [s for s in said if s.get("language_tag", "").startswith("en")]
                    return (english or said)[0].get("value", "")

                words = re.sub(r"\s+", " ", " ".join(filter(None, map(say, ("item_name", "color", "material", "style")))))
                rows.append([d["3dmodel_id"], say("product_type"), *(f"{float(m[k]):.2f}" for k in ("extent_x", "extent_y", "extent_z")), m["faces"],
                             words, m["path"], f"{ABO}images/small/{pictures.get(d.get('main_image_id'), '')}"])
        STORE.mkdir(parents=True, exist_ok=True)
        tmp = LIST.with_suffix(".tmp")
        tmp.write_text("".join("\t".join(str(c).replace("\t", " ") for c in r) + "\n" for r in sorted(rows, key=lambda r: (r[1], r[0]))))
        tmp.replace(LIST)
    return [line.split("\t") for line in LIST.read_text().splitlines()]


def wanted(words):
    """All models for a search, or the ones that are named."""
    rows = catalog()
    names = {r[0]: r for r in rows}
    if words and all(w in names for w in words):
        return [names[w] for w in words]
    words = [w.lower() for w in words]
    return [r for r in rows if all(w in f"{r[1]} {r[6]}".lower() for w in words)]


def line(r):
    return f"{r[0]:28} {r[2]:>5} x {r[3]:>5} x {r[4]:>5} m {r[5]:>7}  {r[1][:18]:18} {r[6][:90]}"


def look(rows, big):
    """One page of pictures with names below them."""
    def picture(r):
        try:
            return kept(STORE / "thumbs" / f"{r[0]}.img", r[8])
        except OSError:
            return None

    with ThreadPoolExecutor(12) as pool:
        files = list(pool.map(picture, rows))
    side = 380 if big else 190
    args = []
    for r, f in zip(rows, files):
        label = f"{r[0]}\n{r[2]} x {r[3]} x {r[4]}"
        args += ["-label", label, f"{kind(f)}:{f}[0]" if f else "xc:grey"]
    out = ROOT / "shots" / "extras.jpg"
    out.parent.mkdir(exist_ok=True)
    subprocess.run(["montage", "-font", str(FONT), "-pointsize", "17", *args, "-geometry", f"{side}x{side}+4+4",
                    "-tile", f"{4 if big else 8}x", "-background", "white", "-quality", "88", f"jpeg:{out}"], check=True)
    print("shots/extras.jpg")


def kind(path):
    """What a downloaded picture really is. Nothing else is given to ImageMagick."""
    head = path.read_bytes()[:12]
    if head[:3] == b"\xff\xd8\xff":
        return "jpeg"
    if head[:8] == b"\x89PNG\r\n\x1a\n":
        return "png"
    if head[:4] == b"RIFF" and head[8:12] == b"WEBP":
        return "webp"
    raise ValueError(f"{path.name} is not a picture")


def shrink(data, path):
    """Pictures are kept at the largest size the game uses."""
    raw = path.with_suffix(".raw")
    raw.write_bytes(data)
    subprocess.run(["magick", f"{kind(raw)}:{raw}", "-resize", "1024x1024>", f"png:{path}"], check=True)
    raw.unlink()


def unpack(r):
    """Folder of a model as pack_clutter.py wants it: a .gltf, its shapes, its pictures."""
    name, where = r[0], r[7]
    if not re.fullmatch(r"[A-Za-z0-9_-]+", name):
        raise ValueError(f"odd name: {name}")
    folder = STORE / "models" / name
    if folder.is_dir():
        return folder
    work = STORE / "models" / f"{name}.{id(r)}.tmp"
    (work / "textures").mkdir(parents=True)
    if where:
        data = fetch(f"{ABO}3dmodels/original/{where}")
        if data[:4] != b"glTF":
            raise ValueError(f"{name} is not a model")
        size = struct.unpack_from("<I", data, 12)[0]
        doc = json.loads(data[20:20 + size])
        blob = data[28 + size:]
        views = doc["bufferViews"]
        for i, image in enumerate(doc.get("images", [])):
            view = views[image.pop("bufferView")]
            start = view.get("byteOffset", 0)
            shrink(blob[start:start + view["byteLength"]], work / "textures" / f"{name}_{i}.png")
            image.clear()
            image["uri"] = f"textures/{name}_{i}.png"
        # The pictures were at the end of the block. Only the shapes in front of them are kept.
        used = {a["bufferView"] for a in doc["accessors"]}
        end = max(views[i].get("byteOffset", 0) + views[i]["byteLength"] for i in used)
        for i, view in enumerate(views):
            if i not in used:
                view.update(byteOffset=0, byteLength=4)
        (work / f"{name}.bin").write_bytes(blob[:end])
        doc["buffers"] = [{"uri": f"{name}.bin", "byteLength": end}]
        for m in doc.get("materials", []):
            # Without a picture of the cavities its red part means nothing.
            m["cavities"] = "occlusionTexture" in m
            # The whole thing is one material. A net or a glass pane makes all of it "see-through".
            if m.get("alphaMode") == "BLEND":
                m["alphaMode"] = "MASK"
    else:
        files = json.loads(fetch(f"{HAVEN}files/{name}"))["gltf"]
        best = files.get("1k") or files[min(files)]
        doc = json.loads(fetch(best["gltf"]["url"]))
        for uri, info in best["gltf"]["include"].items():
            data = fetch(info["url"])
            if uri.startswith("textures/"):
                shrink(data, work / "textures" / (Path(uri).stem + ".png"))
            else:
                (work / Path(uri).name).write_bytes(data)
        for image in doc.get("images", []):
            image["uri"] = f"textures/{Path(image['uri']).stem}.png"
        for buffer in doc["buffers"]:
            buffer["uri"] = Path(buffer["uri"]).name
    (work / f"{name}.gltf").write_text(json.dumps(doc))
    work.rename(folder)
    return folder


def level(shape):
    """A rug loses its narrow sides when it is reduced to a few triangles, but the normals at its
    corners still lean towards them. Then it seems to slope for half a metre from every edge, and
    low light misses it. So the top gets its normals from the faces of the top alone."""
    _, parts, _, _, low, high = shape
    if high[1] - low[1] > 0.06 or min(high[0] - low[0], high[2] - low[2]) < 0.5:
        return
    for _, points, normals, _, order, _ in parts:
        up = [[0.0, 0.0, 0.0] for _ in points]
        for k in range(0, len(order), 3):
            a, b, c = (points[i] for i in order[k:k + 3])
            u, v = [q - p for p, q in zip(a, b)], [q - p for p, q in zip(a, c)]
            face = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
            if face[1] > 0.8 * sum(x * x for x in face) ** 0.5:
                for i in order[k:k + 3]:
                    up[i] = [x + y for x, y in zip(up[i], face)]
        for n, m in zip(normals, up, strict=True):
            size = sum(x * x for x in m) ** 0.5
            if size > 0:
                n[:] = [x / size for x in m]


def pack(lane):
    want = json.loads((ROOT / "assets" / "extras" / f"{lane}.json").read_text())
    # Signs, posters and stains come from pictures of our own.
    flat = {name: w for name, w in want.items() if "print" in w}
    want = {name: w for name, w in want.items() if "print" not in w}
    rows = {r[0]: r for r in catalog()}
    # Models of our own making (tools/vehicles.py, tools/goods.py) lie next to the others.
    for w in want.values():
        if w["model"].startswith("street_") and w["model"] not in rows:
            if not (STORE / "models" / w["model"]).is_dir():
                raise SystemExit(f"{w['model']} has to be made first, see tools/vehicles.py and tools/goods.py")
            rows[w["model"]] = [w["model"]] + [""] * 8
    # What is in neither collection is our own work, made by a tool like shape_ground.py.
    for w in want.values():
        if w["model"] not in rows and not (STORE / "models" / w["model"]).is_dir():
            sys.exit(f"{w['model']}: in neither collection, and no tool has made it yet")
    with ThreadPoolExecutor(4) as pool:
        list(pool.map(lambda w: unpack(rows[w["model"]]), [w for w in want.values() if w["model"] in rows]))
    shapes, origin = [], {}

    def one(entry):
        name, w = entry
        item = (w["model"], w.get("parts"), w.get("triangles", 4000), w.get("at", "floor"), w.get("large", True), w.get("scale", 1), w.get("turn", 0))
        done = pack_clutter.shape(name, item, STORE / "models")
        for mat, *_ in done[1]:
            mat["tint"], mat["relief"] = w.get("tint"), w.get("relief")
        level(done)
        return done

    with ThreadPoolExecutor(8) as pool:
        shapes = list(pool.map(one, want.items()))
    for name, w in want.items():
        origin[name] = (STORE / "models" / w["model"], w.get("large", True))
    for name, w in flat.items():
        shapes.append(prints.shape(name, w))
        origin[name] = (prints.FOLDER, True)
    pack_clutter.write(ROOT / "assets" / "packed" / f"extra-{lane}.ncl", shapes, origin)
    print("\nFor the table in src/clutter.rs, below the line about this file:")
    for name, _, _, _, low, high in shapes:
        size = " ".join(f"{b - a:.2f}" for a, b in zip(low, high))
        word = "".join(p.capitalize() for p in name.split("_"))
        on_wall = want[name].get("at") == "wall" if name in want else not flat[name].get("lies")
        rest = "Rest::Hung(1.7)" if on_wall else "Rest::Loose" if name in want else "Rest::Flat"
        print(f'    {word} "{name}" [{size}] {rest}, false;')


def main():
    if len(sys.argv) < 3 or sys.argv[1] not in ("find", "look", "pack"):
        sys.exit(__doc__)
    what, words = sys.argv[1], sys.argv[2:]
    if what == "pack":
        return pack(words[0])
    skip = int(words.pop(0)[1:]) if words[0].startswith("+") else 0
    rows = wanted(words)
    shown = rows[skip:skip + PAGE]
    for r in shown:
        print(line(r))
    print(f"{len(rows)} models" + (f", these are {skip + 1} to {skip + len(shown)}" if len(shown) < len(rows) else ""))
    if what == "look" and shown:
        look(shown, len(shown) <= 12)


if __name__ == "__main__":
    main()
