"""Makes the vehicles of the streets from free models and scans. Runs inside Blender, without a window.

    blender -b --python-exit-code 1 -P tools/vehicles.py -- saloon sedan minivan ...

The originals (credited in assets/licenses/README.md) lie in assets/source/extras/vehicles, named
as in VEHICLES below. Each of them becomes a folder in assets/source/extras/models that
tools/extras.py can pack like every other model: turned so that its front looks south, in its true
size, with as many triangles as the game can afford, without the names of makers, and with a
number plate nobody has. Then: tools/extras.py pack street

Scans have two million triangles and one soft picture. Here the shape pays for the picture: what
the many triangles know about dents, gaps and drops of water is written into a bump picture for a
mesh of twenty thousand.

The opacity of the colour picture says what a place is made of, for src/car.frag:
    255 paint, rubber, cloth, everything ordinary     128 glass     0 the lens of a lamp
and metal of about 115 means varnished paint, which mirrors, and which the game may dye.
"""
import json
import math
import struct
import subprocess
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

ROOT = Path(__file__).resolve().parents[1]
STORE = (ROOT / "assets" / "source").resolve() / "extras"
FONT = ROOT / "assets" / "source" / "fonts" / "BarlowCondensed-Medium.ttf"
WORK = Path("/tmp") / "null-vehicles"
PAINT = 0.45

# name: file, how it is made, length in metres, the way its front looks in the file (x, y),
# triangles, and what has to be kept of a scan: a box in the file's own units.
VEHICLES = {
    "saloon": ("da77a8c75ddd4d7a8391912ba35735b8", "model", 4.40, (0, -1), 17000, None),
    "sedan": ("9fb20dd907f747bf8cd1ddf961d8a3b9", "scan", 4.86, (-0.6, 0.8), 20000, None),
    "minivan": ("14acd80b35004d8b932cb6ee94dca468", "scan", 4.88, (-1, 0), 24000, None),
    "mailcar": ("ad9b0615c802466da827042bb7cf50a0", "scan", 3.36, (0, 1), 22000, ((-8.35, -24.6, -4.4), (8.3, 7.95, 10.75), (-7.6, 7.6, -2.0))),
    "tricycle": ("e226ba450c22452e9efb96adfecdab98", "scan", 3.20, (0, 1), 15000, None),
    "scooter": ("5e3ba0954ffc4a8f853c86cb7fdaa91b", "scan", 1.66, (-1, 0), 9000, ((-999, -999, -999), (999, 999, 302))),
    "moped": ("b6c212a12d85425bb166f43cd3d70248", "scan", 1.72, (0, -1), 12000, None),
    "bicycle": ("1795f6e907634afda88fdaf45f67b279", "atlas", 1.80, (1, 0), 15000, None),
    "pallet_truck": ("0419ee072fa4427aaadc2afbcae2894d", "model", 1.54, (1, 0), 4600, None),
}


# ---- the shape ----------------------------------------------------------------------------------
def load(name):
    """Everything in the file as one object, in the file's own units."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.gltf(filepath=str(STORE / "vehicles" / f"{VEHICLES[name][0]}.glb"))
    parts = [o for o in bpy.data.objects if o.type == "MESH"]
    bpy.ops.object.select_all(action="DESELECT")
    for o in parts:
        o.select_set(True)
        for kind in ("custom_normal", "sharp_edge"):
            if kind in o.data.attributes:
                o.data.attributes.remove(o.data.attributes[kind])
    bpy.context.view_layer.objects.active = parts[0]
    if len(parts) > 1:
        bpy.ops.object.join()
    o = bpy.context.object
    o.data.transform(o.matrix_world)
    o.parent = None
    o.matrix_world = Matrix.Identity(4)
    return o


def points(o):
    p = np.empty(len(o.data.vertices) * 3, np.float32)
    o.data.vertices.foreach_get("co", p)
    return p.reshape(-1, 3)


def keep_faces(o, good):
    """Throw away all faces but these, and the points nobody needs any more."""
    import bmesh

    m = bmesh.new()
    m.from_mesh(o.data)
    m.faces.ensure_lookup_table()
    bmesh.ops.delete(m, geom=[m.faces[i] for i in np.nonzero(~good)[0]], context="FACES")
    bmesh.ops.delete(m, geom=[p for p in m.verts if not p.link_faces], context="VERTS")
    m.to_mesh(o.data)
    m.free()


def middles(o):
    n = len(o.data.polygons)
    c, a = np.empty(n * 3, np.float32), np.empty(n * 3, np.float32)
    o.data.polygons.foreach_get("center", c)
    o.data.polygons.foreach_get("normal", a)
    return c.reshape(-1, 3), a.reshape(-1, 3)


def islands(o):
    """For every face the number of the loose part it belongs to."""
    n = len(o.data.vertices)
    e = np.empty(len(o.data.edges) * 2, np.int32)
    o.data.edges.foreach_get("vertices", e)
    e = e.reshape(-1, 2)
    label = np.arange(n)
    while True:
        low = np.minimum(label[e[:, 0]], label[e[:, 1]])
        new = label.copy()
        np.minimum.at(new, e[:, 0], low)
        np.minimum.at(new, e[:, 1], low)
        new = new[new]
        if (new == label).all():
            break
        label = new
    first = np.empty(len(o.data.polygons), np.int32)
    o.data.polygons.foreach_get("loop_start", first)
    v = np.empty(len(o.data.loops), np.int32)
    o.data.loops.foreach_get("vertex_index", v)
    return label[v[first]]


def weld(o, d):
    import bmesh

    m = bmesh.new()
    m.from_mesh(o.data)
    bmesh.ops.remove_doubles(m, verts=m.verts, dist=d)
    m.to_mesh(o.data)
    m.free()


def crumbs(o, share):
    """Floating bits of a scan: loose parts with less than this share of all faces."""
    part = islands(o)
    _, back, count = np.unique(part, return_inverse=True, return_counts=True)
    keep_faces(o, count[back] > share * len(part))


def settle(o, length, front):
    """True size, straight, front to -y (south in the game), standing on z = 0."""
    p = points(o)
    if front:
        flat = p[:, :2] - np.median(p[:, :2], 0)
        _, axes = np.linalg.eigh(np.cov(flat[:: max(1, len(flat) // 200000)].T))
        along = Vector(axes[:, 1])
        if along.dot(Vector(front)) < 0:
            along = -along
        if abs(along.angle(Vector(front).normalized())) > 0.35:
            raise SystemExit(f"the front is not where it should be: {along}")
        o.data.transform(Matrix.Rotation(-math.pi / 2 - math.atan2(along.y, along.x), 4, "Z"))
        p = points(o)
    low, high = np.percentile(p, 0.05, 0), np.percentile(p, 99.95, 0)
    s = length / (high[1] - low[1])
    o.data.transform(Matrix.Scale(s, 4) @ Matrix.Translation(Vector((-(low[0] + high[0]) / 2, -(low[1] + high[1]) / 2, -low[2]))))


def thin(o, count):
    """A copy with fewer triangles."""
    low = o.copy()
    low.data = o.data.copy()
    bpy.context.collection.objects.link(low)
    for l in bpy.context.selected_objects:
        l.select_set(False)
    bpy.context.view_layer.objects.active = low
    low.select_set(True)
    m = low.modifiers.new("thin", "DECIMATE")
    m.ratio = min(1, count / len(low.data.polygons))
    m.use_collapse_triangulate = True
    bpy.ops.object.modifier_apply(modifier="thin")
    return low


def smooth(o, degrees=42):
    o.data.polygons.foreach_set("use_smooth", np.ones(len(o.data.polygons), bool))
    o.data.set_sharp_from_angle(angle=math.radians(degrees))


# ---- the pictures -------------------------------------------------------------------------------
def unwrap(o):
    """A fresh layout of the surface on one picture. What can hardly be seen, below the floor or
    behind the seats, gets a third of the sharpness."""
    while o.data.uv_layers:
        o.data.uv_layers.remove(o.data.uv_layers[0])
    o.data.uv_layers.new(name="sheet")
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(62), island_margin=0.0, scale_to_bounds=False)
    bpy.ops.object.mode_set(mode="OBJECT")
    tree = BVHTree.FromPolygons([v.co for v in o.data.vertices], [p.vertices[:] for p in o.data.polygons])
    mid, nor = middles(o)
    dim = np.array([n[2] < -0.5 and c[2] < 0.6 or tree.ray_cast(Vector(c + n * 0.02), Vector(n), 2.2)[0] is not None for c, n in zip(mid, nor)])
    # The parts of the layout are found again as sets of loops that share points and places.
    n = len(o.data.loops)
    uv, v, start = np.empty(n * 2, np.float32), np.empty(n, np.int32), np.empty(len(o.data.polygons), np.int32)
    o.data.uv_layers[0].data.foreach_get("uv", uv)
    o.data.loops.foreach_get("vertex_index", v)
    o.data.polygons.foreach_get("loop_start", start)
    uv = uv.reshape(-1, 2)
    key = np.stack([v, np.round(uv[:, 0] * 2e5), np.round(uv[:, 1] * 2e5)], 1).astype(np.int64)
    _, node = np.unique(key, axis=0, return_inverse=True)
    face = np.stack([node[start], node[start + 1], node[start + 2]], 1)
    label = np.arange(node.max() + 1)
    while True:
        low = label[face].min(1)
        new = label.copy()
        for k in range(3):
            np.minimum.at(new, face[:, k], low)
        new = new[new]
        if (new == label).all():
            break
        label = new
    part = label[face[:, 0]]
    names, back = np.unique(part, return_inverse=True)
    hidden = np.bincount(back, dim) / np.bincount(back)
    scale = np.where(hidden > 0.6, 0.38, 1.0)[back]
    for k in range(3):
        uv[start + k] *= scale[:, None]
    o.data.uv_layers[0].data.foreach_set("uv", uv.ravel())
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.select_all(action="SELECT")
    bpy.ops.uv.pack_islands(rotate=True, scale=True, margin_method="FRACTION", margin=0.0022, shape_method="CONCAVE")
    bpy.ops.object.mode_set(mode="OBJECT")


def glow(o, socket):
    """Give the object one material that shines with whatever `socket(nodes, links)` returns."""
    m = bpy.data.materials.new("glow")
    m.use_nodes = True
    nodes, links = m.node_tree.nodes, m.node_tree.links
    e = nodes.new("ShaderNodeEmission")
    links.new(socket(m.node_tree), e.inputs[0])
    links.new(e.outputs[0], nodes["Material Output"].inputs[0])
    return m


def baked(kind, high, low, size, data=True, samples=1, reach=0.03):
    """One picture of the low mesh, measured on the high one."""
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.device = "CPU"
    s.cycles.samples = samples
    s.render.bake.margin = 6
    s.render.bake.use_selected_to_active = high is not None
    s.render.bake.cage_extrusion = reach
    s.render.bake.max_ray_distance = reach * 2.2
    image = bpy.data.images.new(kind, size, size, alpha=False, float_buffer=True, is_data=True)
    m = bpy.data.materials.new("target")
    m.use_nodes = True
    n = m.node_tree.nodes.new("ShaderNodeTexImage")
    n.image = image
    m.node_tree.nodes.active = n
    low.data.materials.clear()
    low.data.materials.append(m)
    bpy.ops.object.select_all(action="DESELECT")
    if high:
        high.select_set(True)
    low.select_set(True)
    bpy.context.view_layer.objects.active = low
    bpy.ops.object.bake(type=kind)
    out = np.empty(size * size * 4, np.float32)
    image.pixels.foreach_get(out)
    return out.reshape(size, size, 4)[::-1, :, :3].copy()


def srgb(x):
    x = np.clip(x, 0, 1)
    return np.where(x < 0.0031308, x * 12.92, 1.055 * x ** (1 / 2.4) - 0.055)


def pixels(image):
    """What is in the file, as it is, row 0 at the top."""
    w, h = image.size
    out = np.empty(w * h * 4, np.float32)
    image.pixels.foreach_get(out)
    return out.reshape(h, w, 4)[::-1].copy()


def resized(a, w, h):
    """Bilinear, good enough for soft pictures."""
    H, W = a.shape[:2]
    y, x = (np.arange(h) + 0.5) * H / h - 0.5, (np.arange(w) + 0.5) * W / w - 0.5
    y0, x0 = np.clip(np.floor(y).astype(int), 0, H - 1), np.clip(np.floor(x).astype(int), 0, W - 1)
    y1, x1 = np.minimum(y0 + 1, H - 1), np.minimum(x0 + 1, W - 1)
    fy, fx = np.clip(y - y0, 0, 1)[:, None, None], np.clip(x - x0, 0, 1)[None, :, None]
    return (a[y0][:, x0] * (1 - fx) + a[y0][:, x1] * fx) * (1 - fy) + (a[y1][:, x0] * (1 - fx) + a[y1][:, x1] * fx) * fy


def store(path, a):
    """A picture from numbers between 0 and 1, row 0 at the top."""
    path.parent.mkdir(parents=True, exist_ok=True)
    a = np.clip(a, 0, 1)
    if a.ndim == 2:
        a = a[:, :, None].repeat(3, 2)
    kind = {3: b"P6", 4: b"P7"}[a.shape[2]]
    raw = WORK / f"{path.parent.parent.name}-{path.stem}.pam"
    raw.parent.mkdir(exist_ok=True)
    h, w = a.shape[:2]
    head = f"P6\n{w} {h}\n255\n" if a.shape[2] == 3 else f"P7\nWIDTH {w}\nHEIGHT {h}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n"
    assert kind
    raw.write_bytes(head.encode() + (a * 255 + 0.5).astype(np.uint8).tobytes())
    subprocess.run(["magick", str(raw), f"png:{path}"], check=True)


def plate(text, w, h, back="#c9c4b2"):
    """A number plate, a little dirty. Numbers between 0 and 1, row 0 at the top."""
    path = WORK / "plate.png"
    path.parent.mkdir(exist_ok=True)
    k = 4
    subprocess.run(["magick", "-size", f"{w * k}x{h * k}", f"xc:{back}", "-fill", "none", "-stroke", "#23221f", "-strokewidth", str(k * 1.3),
                    "-draw", f"roundrectangle {k * 1.5},{k * 1.5} {w * k - k * 1.5},{h * k - k * 1.5} {k * 4},{k * 4}", "-stroke", "none", "-fill", "#1c1b1a",
                    "-font", str(FONT), "-pointsize", str(h * k * 0.86), "-gravity", "center", "-annotate", "0", text,
                    "-resize", f"{w}x{h}!", "-depth", "8", f"png:{path}"], check=True)
    image = bpy.data.images.load(str(path))
    image.colorspace_settings.name = "Non-Color"
    out = pixels(image)[:, :, :3]
    bpy.data.images.remove(image)
    return out


def noise(size, seed, steps):
    """Soft spots between 0 and 1."""
    r = np.random.default_rng(seed)
    out, total = np.zeros((size, size, 1), np.float32), 0
    for i, n in enumerate(steps):
        out += resized(r.random((n, n, 1), np.float32), size, size) / (i + 1)
        total += 1 / (i + 1)
    out = out[:, :, 0] / total
    return np.clip((out - 0.5) * 2.2 + 0.5, 0, 1)


def soft(a, r):
    """The average of a square around every pixel, twice, so that a rule about colours gives
    whole areas and not a camouflage of dots."""
    for _ in range(2):
        for axis in (0, 1):
            s = np.cumsum(np.pad(a, [(r + 1, r) if k == axis else (0, 0) for k in (0, 1)], mode="edge"), axis)
            a = (np.take(s, range(2 * r + 1, s.shape[axis]), axis) - np.take(s, range(0, s.shape[axis] - 2 * r - 1), axis)) / (2 * r + 1)
    return a


def grey(c):
    return c @ np.array([0.30, 0.59, 0.11], np.float32)


def ramp(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


# ---- the file -----------------------------------------------------------------------------------
def write(name, shapes, sheets):
    """A folder with a .gltf, as tools/extras.py wants it. `sheets` are the pictures of each
    material: colour with opacity, then roughness and metal, then bumps. `shapes` is one object,
    or several with their names, which share these pictures."""
    folder = STORE / "models" / f"street_{name}"
    blob, views, accessors, meshes, materials, images = bytearray(), [], [], [], [], []
    shapes = shapes if isinstance(shapes, dict) else {name: shapes}
    for o in shapes.values():
        meshes.append({"primitives": primitives(o, len(sheets), blob, views, accessors)})
    for i, sheet in enumerate(sheets):
        slots = []
        for kind, a in zip(("colour", "finish", "bumps"), sheet):
            store(folder / "textures" / f"{name}_{i}_{kind}.png", a)
            images.append({"uri": f"textures/{name}_{i}_{kind}.png"})
            slots.append({"index": len(images) - 1})
        materials.append({"name": f"{name}_{i}", "alphaMode": "MASK", "cavities": True, "normalTexture": slots[2],
                          "pbrMetallicRoughness": {"baseColorTexture": slots[0], "metallicRoughnessTexture": slots[1]}})
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"street_{name}.bin").write_bytes(blob)
    doc = {"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": list(range(len(shapes)))}],
           "nodes": [{"mesh": i, "name": n} for i, n in enumerate(shapes)],
           "meshes": meshes, "materials": materials, "images": images, "textures": [{"source": i} for i in range(len(images))],
           "accessors": accessors, "bufferViews": views, "buffers": [{"uri": f"street_{name}.bin", "byteLength": len(blob)}]}
    (folder / f"street_{name}.gltf").write_text(json.dumps(doc))
    for n, o in shapes.items():
        size = points(o)
        print(f"MADE {n}: {len(o.data.loop_triangles)} triangles, size {np.round(size.max(0) - size.min(0), 2)}")


def primitives(o, count, blob, views, accessors):
    """The triangles of one object, sorted by material, added to the binary part of the file."""
    mesh = o.data
    mesh.calc_loop_triangles()
    n = len(mesh.loops)
    where, uv, normal = np.empty(n, np.int32), np.empty(n * 2, np.float32), np.empty(n * 3, np.float32)
    mesh.loops.foreach_get("vertex_index", where)
    mesh.uv_layers[0].data.foreach_get("uv", uv)
    mesh.corner_normals.foreach_get("vector", normal)
    corner = np.concatenate([points(o)[where], normal.reshape(-1, 3), uv.reshape(-1, 2)], 1)
    # Blender's z is up, the game's is south.
    corner = corner[:, [0, 2, 1, 3, 5, 4, 6, 7]] * np.array([1, 1, -1, 1, 1, -1, 1, 1], np.float32)
    corner[:, 7] = 1 - corner[:, 7]
    t = np.empty(len(mesh.loop_triangles) * 3, np.int32)
    mesh.loop_triangles.foreach_get("loops", t)
    t = t.reshape(-1, 3)
    m = np.empty(len(mesh.loop_triangles), np.int32)
    mesh.loop_triangles.foreach_get("material_index", m)
    prims = []

    def add(a, kind, code, target):
        views.append({"buffer": 0, "byteOffset": len(blob), "byteLength": a.nbytes, "target": target})
        blob.extend(a.tobytes())
        blob.extend(b"\0" * (-len(blob) % 4))
        acc = {"bufferView": len(views) - 1, "componentType": code, "count": a.shape[0], "type": kind}
        if kind == "VEC3":
            acc.update(min=[float(x) for x in a.min(0)], max=[float(x) for x in a.max(0)])
        accessors.append(acc)
        return len(accessors) - 1

    for i in range(count):
        used = t[m == i]
        if not len(used):
            continue
        keys, index = np.unique(np.round(corner[used.ravel()], 5), axis=0, return_inverse=True)
        keys = keys.astype(np.float32)
        a = {"POSITION": add(keys[:, 0:3].copy(), "VEC3", 5126, 34962), "NORMAL": add(keys[:, 3:6].copy(), "VEC3", 5126, 34962),
             "TEXCOORD_0": add(keys[:, 6:8].copy(), "VEC2", 5126, 34962)}
        prims.append({"attributes": a, "indices": add(index.astype(np.uint32).reshape(-1), "SCALAR", 5125, 34963), "material": i})
    return prims


def picture_of(material, socket):
    """The picture that feeds one input of a material."""
    tree = material.node_tree
    p = next((n for n in tree.nodes if n.type == "BSDF_PRINCIPLED"), None)
    if not p:  # a scan that brings its own light
        return next(n.image for n in tree.nodes if n.type == "TEX_IMAGE")
    todo = [p.inputs[socket]]
    while todo:
        for link in todo.pop().links:
            if link.from_node.type == "TEX_IMAGE":
                return link.from_node.image
            todo += list(link.from_node.inputs)
    return None


# ---- one after the other ------------------------------------------------------------------------
def saloon():
    """A clean model of a dirty car, with seats behind real glass."""
    o = load("saloon")
    kinds = {m.name: i for i, m in enumerate(o.data.materials)}
    body, glass, wheels = (next(i for n, i in kinds.items() if w in n) for w in ("body", "glass", "wheels"))
    pic = lambda i, s: pixels(picture_of(o.data.materials[i], s))
    colour = pic(body, "Base Color")[:, :, :3]
    fin = resized(pic(body, "Roughness"), 1024, 1024)
    bumps = pic(body, "Normal")[:, :, :3]
    mask = np.ones((1024, 1024), np.float32)
    # The lamps: two lights and a corner in front, the cluster behind, the small one at the side.
    mask[919:955, 220:309] = 0
    mask[705:739, 586:671] = 0
    y, x = np.mgrid[0:1024, 0:1024]
    amber = (colour[:, :, 0] > colour[:, :, 2] + 0.18) & (colour[:, :, 0] > 0.42)
    mask[amber & (np.hypot(x - 379, y - 655) < 24)] = 0
    # A plate of our own. The place for it lies on its side, seen from behind.
    p = plate("N7 40-71", 176, 42)
    side = p[:, ::-1].transpose(1, 0, 2)[::-1]
    x0, y0 = 935, 439
    colour[y0:y0 + side.shape[0], x0:x0 + side.shape[1]] = side * 0.82
    bumps[y0:y0 + side.shape[0], x0:x0 + side.shape[1]] = (0.5, 0.5, 1)
    fin[y0:y0 + side.shape[0], x0:x0 + side.shape[1]] = (0, 0.45, 0, 1)
    # The old picture has the light of its workshop in it. Rougher where the dirt is.
    rough, metal = fin[:, :, 1], fin[:, :, 2]
    paint = (metal > 0.36) & (metal < 0.56)
    dirt = np.clip((colour[:, :, 0] - colour[:, :, 2]) * 5, 0, 1)
    rough = np.where(paint, 0.26 + 0.5 * dirt, rough)
    metal = np.where(paint, PAINT, metal)
    sheets = [(np.dstack([colour, mask]), np.dstack([np.ones_like(rough), rough, metal]), bumps)]
    # Wheels and glass share the second picture.
    wc, wn = pic(wheels, "Base Color")[:, :, :3], pic(wheels, "Normal")[:, :, :3]
    gc, gf = resized(pic(glass, "Base Color")[:, :, :3], 1024, 512), resized(pic(glass, "Roughness"), 1024, 512)
    low = np.ones((512, 1024), np.float32)
    second = (np.dstack([np.vstack([wc, gc]), np.vstack([low, low * 0.5])]),
              np.dstack([np.ones((1024, 1024)), np.vstack([low * 0.8, gf[:, :, 1]]), np.vstack([low * np.where(wc.min(2) > 0.32, 0.8, 0.0), low * 0])]),
              np.vstack([wn, np.dstack([low * 0.5, low * 0.5, low])]))
    sheets.append(second)
    n = len(o.data.polygons)
    m, start = np.empty(n, np.int32), np.empty(n, np.int32)
    o.data.polygons.foreach_get("material_index", m)
    o.data.polygons.foreach_get("loop_start", start)
    uv = np.empty(len(o.data.loops) * 2, np.float32)
    o.data.uv_layers[0].data.foreach_get("uv", uv)
    uv = uv.reshape(-1, 2)
    if uv.min() < -0.001 or uv.max() > 1.001:
        print("NOTE: places outside the picture", uv.min(0), uv.max(0))
    for k in range(3):
        at = start + k
        uv[at[m == wheels], 1] = uv[at[m == wheels], 1] * 0.5 + 0.5
        uv[at[m == glass], 1] = uv[at[m == glass], 1] * 0.5
    o.data.uv_layers[0].data.foreach_set("uv", uv.ravel())
    o.data.polygons.foreach_set("material_index", np.where(m == body, 0, 1).astype(np.int32))
    settle(o, *VEHICLES["saloon"][2:4])
    smooth(o, 38)
    # The original has a place for a plate and nothing on it.
    for x, z, way in ((-0.046, 0.615, 1), (0.036, 0.455, -1)):
        hang(o, x, z, way, (0.42, 0.105), [(u / 1024, 1 - v / 1024) for u, v in ((x0, y0), (x0, y0 + 176), (x0 + 42, y0 + 176), (x0 + 42, y0))])
    write("saloon", o, sheets)


def hang(o, x, z, way, size, places):
    """A flat plate on the outside: behind (way 1) or in front (-1), its corners from the top
    left on around, as somebody sees them who stands there and reads."""
    import bmesh

    tree = BVHTree.FromPolygons([v.co for v in o.data.vertices], [p.vertices[:] for p in o.data.polygons])
    hits = [tree.ray_cast(Vector((x + dx, 9 * way, z + dz)), Vector((0, -way, 0)))[0] for dx in np.linspace(-0.2, 0.2, 7) for dz in np.linspace(-0.05, 0.05, 5)]
    y = max(h.y * way for h in hits) * way + 0.010 * way
    m = bmesh.new()
    m.from_mesh(o.data)
    uv = m.loops.layers.uv.active
    w, h = size[0] / 2 * -way, size[1] / 2
    corners = [m.verts.new((x + a * w, y, z + b * h)) for a, b in ((-1, 1), (1, 1), (1, -1), (-1, -1))]
    face = m.faces.new(corners)
    face.material_index = 0
    for loop, at in zip(face.loops, places):
        loop[uv].uv = at
    face.normal_update()
    if face.normal.y * way < 0:
        face.normal_flip()
    m.to_mesh(o.data)
    m.free()


def scan(name):
    """A scan: cut free, thinned, and its fine shape kept as a picture."""
    _, _, length, front, count, box = VEHICLES[name]
    high = load(name)
    weld(high, 1e-5)
    if box:
        c, _ = middles(high)
        good = ((c > np.array(box[0])) & (c < np.array(box[1]))).all(1)
        if len(box) > 2:  # the plants beside it, up to a height
            good &= (c[:, 0] > box[2][0]) & (c[:, 0] < box[2][1]) | (c[:, 2] > box[2][2])
        keep_faces(high, good)
    crumbs(high, 0.004)
    settle(high, length, front)
    image = picture_of(high.data.materials[0], "Base Color")
    image.colorspace_settings.name = "Non-Color"
    high.data.materials.clear()

    def paint(tree):
        t = tree.nodes.new("ShaderNodeTexImage")
        t.image = image
        return t.outputs[0]

    high.data.materials.append(glow(high, paint))
    low = thin(high, count)
    smooth(low)
    unwrap(low)
    size = 1024
    colour = baked("EMIT", high, low, size)
    bumps = baked("NORMAL", high, low, size)
    high.data.materials.clear()
    high.data.materials.append(glow(high, lambda tree: tree.nodes.new("ShaderNodeNewGeometry").outputs["Position"]))
    place = baked("EMIT", high, low, size)
    low.data.materials.clear()
    # The two shapes cut through each other everywhere. Only one of them may cast shade.
    high.hide_render = True
    dark = baked("AO", None, low, size, samples=64)[:, :, 0]
    colour, rough, metal = FINISH[name](colour, place, dark)
    write(name, low, [(np.dstack([colour, np.ones((size, size))]), np.dstack([np.clip(dark * 1.15, 0, 1), rough, metal]), bumps)])


def smudge(colour, place, box, letters):
    """Lettering and badges disappear below grime. A box in metres, and whether the letters are
    "dark" or "light": only what stands out from its surroundings that way is painted over."""
    inside = ((place > np.array(box[0])) & (place < np.array(box[1]))).all(2)
    if not inside.any():
        return print("NOTE: nothing to paint over in", box)
    middle = np.median(colour[inside], 0) if len(box) < 3 else np.array(box[2])
    change = np.maximum(colour, middle * 0.95) if letters == "dark" else np.minimum(colour, middle * 1.08)
    if letters == "all":
        change = middle * (0.9 + 0.2 * np.random.default_rng(3).random(colour.shape[:2])[:, :, None])
    colour[inside] = change[inside]


def finish_sedan(c, p, dark):
    for box, letters in BADGES["sedan"]:
        smudge(c, p, box, letters)
    g = grey(c)
    brown = np.clip((c[:, :, 0] - c[:, :, 2]) * 6, 0, 1)
    # White spots on the bonnet are light that fooled the camera.
    white = ramp(0.42, 0.62, g) * (p[:, :, 2] > 0.62) * (np.abs(p[:, :, 1]) > 1.0) * (np.abs(p[:, :, 1]) < 2.2)
    c = c * (1 - white[:, :, None]) + white[:, :, None] * np.array([0.085, 0.085, 0.09])
    # Mud from below, as far up as it splashed.
    low = p[:, :, 2] < 0.27 + 0.05 * np.sin(p[:, :, 1] * 7) + 0.03 * np.sin(p[:, :, 1] * 23 + p[:, :, 0] * 5)
    good = soft(((brown < 0.55) & ~low).astype(np.float32), 5) > 0.5
    rough = np.where(good, 0.20 + 0.25 * brown, 0.75)
    metal = np.where(good, PAINT, 0.0)
    return c, rough, metal


def finish_minivan(c, p, dark):
    for box, letters in BADGES["minivan"]:
        smudge(c, p, box, letters)
    g = grey(c)
    even = np.abs(c.max(2) - c.min(2)) < 0.10
    white = ramp(0.42, 0.55, g) * even
    outside = (np.abs(p[:, :, 0]) > 0.62) | (np.abs(p[:, :, 1]) > 1.55)
    good = soft(((white > 0.4) & outside).astype(np.float32), 7) > 0.45
    # The dark dots are drops of the rain that fell on the original. Ours has its own.
    calm = np.dstack([soft(c[:, :, k], 5) for k in range(3)])
    c = np.where(good[:, :, None], np.maximum(c, calm * 0.97), c)
    rough = np.where(good, 0.30, 0.72)
    metal = np.where(good, PAINT, 0.0)
    return c, rough, metal


def finish_mailcar(c, p, dark):
    for box, letters in BADGES["mailcar"]:
        smudge(c, p, box, letters)
    g = grey(c)
    even = np.abs(c[:, :, 0] - c[:, :, 2]) < 0.09
    leaves = np.clip((c[:, :, 1] - np.maximum(c[:, :, 0], c[:, :, 2])) * 14, 0, 1)
    c = c * (1 - leaves[:, :, None]) + leaves[:, :, None] * (g[:, :, None] * np.array([0.62, 0.52, 0.42]))
    white = ramp(0.45, 0.6, g) * even
    good = soft((white > 0.5).astype(np.float32), 6) > 0.5
    return c, np.where(good, 0.48, 0.78), np.where(good, PAINT, 0.0)


def finish_tricycle(c, p, dark):
    for box, letters in BADGES["tricycle"]:
        smudge(c, p, box, letters)
    rust = np.clip((c[:, :, 0] - c[:, :, 2]) * 3.5, 0, 1)
    # Darker than in the sunshine of the original.
    c = c * np.array([0.80, 0.74, 0.72]) * (1 - 0.15 * rust[:, :, None])
    return c, 0.55 + 0.3 * rust, np.zeros_like(rust)


def finish_scooter(c, p, dark):
    # The painted signs in pink and red become scratches, the plate gets a number of ours.
    pink = np.clip((np.minimum(c[:, :, 0], c[:, :, 2]) - c[:, :, 1]) * 9, 0, 1)
    red = np.clip((c[:, :, 0] - np.maximum(c[:, :, 1], c[:, :, 2])) * 7 - 0.3, 0, 1) * (p[:, :, 1] < 0.45)
    k = np.maximum(pink, red)[:, :, None]
    c = c * (1 - k) + k * np.array([0.16, 0.18, 0.19])
    number = ((p[:, :, 1] > 0.55) & (c[:, :, 2] > c[:, :, 0] + 0.05) & (grey(c) > 0.35))[:, :, None]
    c = np.where(number, grey(c)[:, :, None].clip(0.62, 1) * np.array([0.95, 0.93, 0.86]), c)
    # Old plastic, dull from many summers.
    return c, 0.62 - 0.25 * ramp(0.2, 0.5, grey(c)), np.zeros(c.shape[:2])


def finish_moped(c, p, dark):
    return c, np.full(c.shape[:2], 0.40), np.where(grey(c) > 0.45, 0.9, 0.0)


def bicycle():
    """A model with seven materials. All of them move together onto one picture."""
    o = load("bicycle")
    names = [m.name for m in o.data.materials]
    n = len(o.data.polygons)
    m, start = np.empty(n, np.int32), np.empty(n, np.int32)
    o.data.polygons.foreach_get("material_index", m)
    print("MATERIALS", [(names[i], int((m == i).sum())) for i in range(len(names))])
    colour, bumps, cell = np.zeros((1024, 1024, 3), np.float32), np.zeros((1024, 1024, 3), np.float32), 340
    bumps[:] = (0.5, 0.5, 1)
    for i, material in enumerate(o.data.materials):
        x, y = i % 3 * 342, i // 3 * 342
        c = pixels(picture_of(material, "Base Color"))[:, :, :3]
        # Stickers on the frame have readable names.
        if c[:, :, 0].mean() > c[:, :, 1].mean() * 2:
            odd = (c[:, :, 1] > 0.16) & (np.abs(c.max(2) - c.min(2)) > 0.12) | (c[:, :, 2] > c[:, :, 0] + 0.02)
            c[odd] = np.median(c.reshape(-1, 3), 0)
        colour[y:y + cell, x:x + cell] = resized(resized(c, 512, 512), cell, cell)
        bump = picture_of(material, "Normal")
        if bump:
            bumps[y:y + cell, x:x + cell] = resized(resized(pixels(bump)[:, :, :3], 512, 512), cell, cell)
    o.data.polygons.foreach_get("loop_start", start)
    uv = np.empty(len(o.data.loops) * 2, np.float32)
    o.data.uv_layers[0].data.foreach_get("uv", uv)
    uv = uv.reshape(-1, 2)
    print("PLACES", uv.min(0), uv.max(0))
    for i in range(len(names)):
        x, y = i % 3 * 342, i // 3 * 342
        for k in range(3):
            at = (start + k)[m == i]
            uv[at, 0] = (x + np.clip(uv[at, 0], 0.004, 0.996) * cell) / 1024
            uv[at, 1] = 1 - (y + (1 - np.clip(uv[at, 1], 0.004, 0.996)) * cell) / 1024
    o.data.uv_layers[0].data.foreach_set("uv", uv.ravel())
    o.data.polygons.foreach_set("material_index", np.zeros(n, np.int32))
    settle(o, *VEHICLES["bicycle"][2:4])
    low = thin(o, VEHICLES["bicycle"][4])
    smooth(low, 50)
    g = grey(colour)
    metal = np.where((np.abs(colour.max(2) - colour.min(2)) < 0.06) & (g > 0.22), 0.8, 0.0)
    red = colour[:, :, 0] > colour[:, :, 1] * 2.2
    write("bicycle", low, [(np.dstack([colour, np.ones((1024, 1024))]), np.dstack([np.ones((1024, 1024)), np.where(red, 0.3, 0.5), np.where(red, PAINT, metal)]), bumps)])


def pallet_truck():
    """A model whose maker's name has to go."""
    o = load("pallet_truck")
    m = o.data.materials[0]
    colour, fin, bumps = (pixels(picture_of(m, s))[:, :, :3] for s in ("Base Color", "Roughness", "Normal"))
    colour, fin, bumps = (resized(a, 512, 512) for a in (colour, fin, bumps))
    for x0, y0, x1, y1, how in ((455, 246, 476, 312, np.minimum), (6, 262, 48, 312, np.maximum)):
        part = colour[y0:y1, x0:x1]
        part[:] = how(part, np.median(part.reshape(-1, 3), 0) * (1.05 if how is np.minimum else 0.93))
        for a in (fin, bumps):
            a[y0:y1, x0:x1] = np.median(a[y0:y1, x0:x1].reshape(-1, 3), 0)
    settle(o, *VEHICLES["pallet_truck"][2:4])
    write("pallet_truck", o, [(np.dstack([colour, np.ones((512, 512))]), fin, bumps)])


FINISH = {"sedan": finish_sedan, "minivan": finish_minivan, "mailcar": finish_mailcar, "tricycle": finish_tricycle, "scooter": finish_scooter, "moped": finish_moped}
# Boxes in metres (Blender's axes: x across, y along with the front at -y, z up).
FAR = 9
BADGES = {
    "sedan": [(((-0.56, 2.0, 0.72), (0.56, FAR, 0.89)), "light")],
    "minivan": [(((-0.36, 2.1, 0.745), (1.05, FAR, 0.835)), "dark"), (((0.33, -FAR, 0.76), (0.46, -1.9, 0.87)), "dark"),
                (((0.7, -1.80, 0.755), (FAR, -0.2, 0.845)), "dark"), (((-FAR, -1.80, 0.755), (-0.7, -0.2, 0.845)), "dark")],
    "mailcar": [(((0.46, 1.2, 1.11), (0.80, FAR, 1.29)), "all")],
    "tricycle": [(((-0.27, 1.2, 0.345), (0.77, FAR, 0.475), (0.10, 0.10, 0.11)), "light"), (((0.56, 1.2, 0.665), (0.77, FAR, 0.82)), "all"),
                 (((0.28, -0.3, 1.11), (0.54, 0.35, 1.30), (0.09, 0.09, 0.10)), "light"), (((-0.50, -FAR, 0.45), (-0.06, -1.0, 0.63), (0.12, 0.10, 0.09)), "light")],
}


def main():
    for name in sys.argv[sys.argv.index("--") + 1:]:
        kind = VEHICLES[name][1]
        if kind == "scan":
            scan(name)
        else:
            globals()[name]()


if __name__ == "__main__":
    main()
