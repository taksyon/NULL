"""Convert the verified Poly Haven sources into NULL's offline runtime formats."""
import json
import math
import struct
import subprocess
import sys
import tempfile
from pathlib import Path
from fetch_assets import ROOT, fetch


INTERIOR = ["concrete_wall_008", "painted_plaster_wall", "marble_01", "dirty_carpet",
            "smoked_walnut_veneer", "marble_tiles", "long_white_tiles", "brick_wall_10",
            "metal_grate_rusty", "metal_plate_02", "leather_white", "corrugated_iron_02"]


def rgb(path, size):
    pixels = subprocess.check_output(["magick", str(path), "-resize", f"{size}x{size}!",
                                      "-depth", "8", "rgb:-"])
    if len(pixels) != size * size * 3:
        raise ValueError(f"Bad image size for {path}")
    return pixels


def material(folder, maps, size):
    diffuse, normal, arm = (rgb(folder / maps[k], size) for k in ("Diffuse", "nor_gl", "arm"))
    # Raw top-down rows match glTF UVs. Only albedo is display-encoded.
    result = bytearray(b"NMT1" + struct.pack("<I", size))
    for channels in [(diffuse[::3], diffuse[1::3], diffuse[2::3], arm[::3]),
                     (normal[::3], normal[1::3], arm[1::3], arm[2::3])]:
        data = bytearray(size * size * 4)
        for index, channel in enumerate(channels):
            data[index::4] = channel
        result.extend(data)
    return result


def heights(names, catalog, size):
    """The relief of the interior materials, one byte per texel: 255 is the surface,
    0 the bottom of the deepest joint. Materials without a height map stay flat."""
    result = bytearray(b"NDH1" + struct.pack("<II", size, len(names)))
    for name in names:
        file = catalog[name]["maps"].get("Displacement")
        if not file:
            result.extend(b"\xff" * (size * size))
            continue
        raw = subprocess.check_output(["magick", str(ROOT / "source" / name / file), "-resize", f"{size}x{size}!",
                                       "-colorspace", "Gray", "-depth", "16", "-endian", "LSB", "gray:-"])
        texels = struct.unpack(f"<{size * size}H", raw)
        # The maps use as much of the range as their author happened to. Stretch
        # them, leaving out the few most extreme points.
        order = sorted(texels)
        low, high = order[len(order) // 200], order[-len(order) // 200]
        result.extend(max(0, min(255, round((t - low) * 255 / (high - low)))) for t in texels)
    return result


def geometry(source):
    # gltfpack bakes static node transforms and optimizes the indexed primitives.
    with tempfile.TemporaryDirectory() as work:
        path = Path(work) / "mesh.gltf"
        subprocess.run(["gltfpack", "-noq", "-i", str(source), "-o", str(path)], check=True)
        doc = json.loads(path.read_text())
        blob = path.with_suffix(".bin").read_bytes()
    if doc["nodes"] != [{"mesh": 0}] or len(doc["meshes"]) != 1 or doc.get("animations"):
        raise ValueError("Expected one baked static mesh")

    def read(index, kind):
        acc = doc["accessors"][index]
        view = doc["bufferViews"][acc["bufferView"]]
        if acc["type"] != kind or acc.get("sparse") or view["buffer"] != 0:
            raise ValueError("Unsupported accessor")
        fmt = struct.Struct("<" + ({"VEC3": "3f", "VEC2": "2f"}[kind] if kind != "SCALAR"
                                  else {5121: "B", 5123: "H", 5125: "I"}[acc["componentType"]]))
        if kind != "SCALAR" and acc["componentType"] != 5126:
            raise ValueError("Expected float attributes")
        stride = view.get("byteStride", fmt.size)
        start = view.get("byteOffset", 0) + acc.get("byteOffset", 0)
        return [fmt.unpack_from(blob, start + i * stride) for i in range(acc["count"])]

    vertices, indices = bytearray(), bytearray()
    for part in doc["meshes"][0]["primitives"]:
        if part.get("mode", 4) != 4:
            raise ValueError("Only triangle meshes supported")
        # Skip the transmissive dial cover. Keep the gauge underneath visible.
        mat = doc["materials"][part["material"]]
        if "KHR_materials_transmission" in mat.get("extensions", {}):
            continue
        attrs = part["attributes"]
        pos = read(attrs["POSITION"], "VEC3")
        normals = read(attrs["NORMAL"], "VEC3")
        uv = read(attrs["TEXCOORD_0"], "VEC2")
        base = len(vertices) // 32
        for v, n, t in zip(pos, normals, uv, strict=True):
            if not all(map(math.isfinite, v+n+t)):
                raise ValueError("Non-finite vertex")
            vertices.extend(struct.pack("<8f", *v, *n, *t))
        for (i,) in read(part["indices"], "SCALAR"):
            if i >= len(pos):
                raise ValueError("Invalid index")
            indices.extend(struct.pack("<I", base + i))
    if not indices or len(indices) % 12:
        raise ValueError("Incomplete triangles")
    return struct.pack("<4sII", b"NMS1", len(vertices)//32, len(indices)//4) + vertices + indices


def write(path, data):
    tmp = path.with_suffix(path.suffix + ".tmp")
    tmp.write_bytes(data)
    tmp.replace(path)
    print(path.name, len(data), flush=True)


if __name__ == "__main__":
    fetch(check_only=True)
    out = ROOT / "packed"
    out.mkdir(exist_ok=True)
    catalog = json.loads((ROOT / "catalog.json").read_text())
    # In the order of MATERIALS in src/hall.rs.
    write(out / "relief.ndh", heights(INTERIOR, catalog, 512))
    if "--relief" in sys.argv:
        sys.exit()
    for name, item in catalog.items():
        folder = ROOT / "source" / name
        # Interior materials share one texture array, so they are all 1024.
        write(out / (name + ".nmt"), material(folder, item["maps"], item.get("size", 2048)))
        if "mesh" in item:
            write(out / (name + ".nms"), geometry(folder / item["mesh"]))
