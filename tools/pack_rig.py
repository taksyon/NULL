"""Pack the pinned Cesium Man GLB skeleton, weights and sampled walk matrices."""

import json
import struct
from fetch_assets import ROOT, fetch


def multiply(a, b):
    return [
        sum(a[r + 4 * k] * b[k + 4 * c] for k in range(4))
        for c in range(4)
        for r in range(4)
    ]


def transform(node):
    if "matrix" in node:
        return node["matrix"]
    x, y, z, w = node["rotation"]
    if abs(x * x + y * y + z * z + w * w - 1) > 0.001 or any(
        abs(f - 1) > 0.001 for f in node["scale"]
    ):
        raise ValueError("Expected rigid joint")
    return [
        1 - 2 * (y * y + z * z),
        2 * (x * y + z * w),
        2 * (x * z - y * w),
        0,
        2 * (x * y - z * w),
        1 - 2 * (x * x + z * z),
        2 * (y * z + x * w),
        0,
        2 * (x * z + y * w),
        2 * (y * z - x * w),
        1 - 2 * (x * x + y * y),
        0,
        *node["translation"],
        1,
    ]


def pack():
    raw = (ROOT / "source/cesium/CesiumMan.glb").read_bytes()
    magic, version, total, size, kind = struct.unpack_from("<4sIII4s", raw)
    if (magic, version, total, kind) != (b"glTF", 2, len(raw), b"JSON"):
        raise ValueError("Invalid GLB")
    doc = json.loads(raw[20 : 20 + size])
    blob = raw[28 + size :]

    def read(i):
        a = doc["accessors"][i]
        v = doc["bufferViews"][a["bufferView"]]
        start = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        width = {"VEC3": 3, "VEC4": 4, "MAT4": 16, "SCALAR": 1}[a["type"]]
        fmt = struct.Struct("<" + {5123: "H", 5126: "f"}[a["componentType"]] * width)
        stride = v.get("byteStride", fmt.size)
        return [fmt.unpack_from(blob, start + i * stride) for i in range(a["count"])]

    part = doc["meshes"][0]["primitives"][0]
    indices = read(part["indices"])
    attrs = part["attributes"]
    vertices = list(
        zip(
            *(read(attrs[k]) for k in ["POSITION", "NORMAL", "JOINTS_0", "WEIGHTS_0"]),
            strict=True
        )
    )
    skin = doc["skins"][0]
    ibm = read(skin["inverseBindMatrices"])
    clip = doc["animations"][0]
    samples = []
    for channel in clip["channels"]:
        sampler = clip["samplers"][channel["sampler"]]
        times = read(sampler["input"])
        if len(times) != 48 or any(
            abs(t[0] - (i + 1) / 24) > 0.0001 for i, t in enumerate(times)
        ):
            raise ValueError("Expected synchronized 24 Hz tracks")
        samples.append((channel["target"], read(sampler["output"])))
    nodes = doc["nodes"]
    data = bytearray(
        struct.pack("<4s4I", b"NSK1", len(vertices), len(indices), len(ibm), 48)
    )
    for p, n, j, w in vertices:
        if max(j) >= len(ibm) or min(w) < 0 or abs(sum(w) - 1) > 0.001:
            raise ValueError("Bad skin weights")
        data += struct.pack("<6f4B4f", *p, *n, *j, *w)
    for (i,) in indices:
        data += struct.pack("<I", i)
    for frame in range(48):
        for t, values in samples:
            nodes[t["node"]][t["path"]] = values[frame]
        matrices = {}

        def visit(i, parent):
            if i == 2:  # Mesh node, already represented by the inverse binds.
                return
            matrices[i] = multiply(parent, transform(nodes[i]))
            for child in nodes[i].get("children", []):
                visit(child, matrices[i])

        visit(0, [int(i % 5 == 0) for i in range(16)])
        for joint, inv in zip(skin["joints"], ibm, strict=True):
            world = matrices[joint]
            palette = multiply(world, inv)
            data += struct.pack(
                "<15f",
                *(palette[c * 4 + r] for r in range(3) for c in range(4)),
                *world[12:15]
            )
    return data


if __name__ == "__main__":
    fetch(check_only=True)
    data = pack()
    (ROOT / "packed/cesium.nsk").unlink(missing_ok=True)  # It may be a link to a shared file.
    (ROOT / "packed/cesium.nsk").write_bytes(data)
