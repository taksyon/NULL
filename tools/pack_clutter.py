"""Pack furniture and litter from Poly Haven into one file, packed/clutter.ncl.

    b"NCL1", u32 large layers, u32 small layers, u32 items
    per item: 24 bytes name, 3 f32 lowest corner, 3 f32 highest corner,
              u32 vertices, u32 indices
    per item: vertices (position, normal, uv, layer: 9 f32), then u32 indices
    large colour layers, large finish layers, small colour, small finish

Every layer is a DXT5 mip chain, large ones of 1024 pixels and small ones of 512.
Colour holds display-encoded colour times cavities, with holes in the opacity.
Finish holds the normal map in opacity (x) and green (y), roughness in red and
metal in blue: opacity is the channel that survives compression best.

`ITEMS` below says which parts of a model to take, how many triangles to keep and
where its origin goes: "floor" is the middle of the underside, "wall" the middle of
the back, which then points towards -Z. "keep" leaves it where it is.
"""
import json
import math
import struct
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import relabel
from fetch_assets import ROOT, fetch_catalog

SOURCE = ROOT / "source" / "clutter"
LARGE, SMALL = 1024, 512

# name: (model, wanted nodes or None for all, triangles, origin, large?, scale)
ITEMS = {
    # Streets, yards and cellars.
    "can": ("metal_trash_can", ["metal_trash_can_rust", "metal_trash_can_rust_handle_left", "metal_trash_can_rust_handle_right"], 2600, "floor", True, 1),
    "bag": ("trashbag", None, 1800, "floor", True, 1),
    "box": ("cardboard_box_01", None, 1800, "floor", True, 1),
    "tyre": ("old_tyre", None, 1200, "floor", False, 1),
    "aircon": ("exterior_aircon_unit", ["exterior_aircon_unit_rusted"], 3200, "wall", True, 1),
    "barrier": ("concrete_road_barrier", None, 1600, "floor", True, 1),
    "utility": ("utility_box_01", None, 1800, "floor", True, 1),
    "cabinet": ("utility_box_02", None, 2200, "floor", True, 1),
    "crate": ("plastic_crate_02", None, 2600, "floor", False, 1),
    "chest": ("wooden_military_crate", None, 3600, "floor", True, 1),
    "shelves": ("steel_frame_shelves_01", None, 2600, "floor", True, 0.1),
    "rack": ("worn_metal_rack", None, 3200, "floor", True, 1),
    "toolcart": ("tool_cart", None, 5200, "floor", True, 1),
    "handtruck": ("hand_truck", None, 2600, "floor", False, 1),
    "propane": ("propane_tank", None, 1500, "floor", False, 1),
    "cement": ("cement_bag", None, 844, "floor", False, 1),
    "tub": ("industrial_pastic_container", None, 2600, "floor", False, 1),
    "toolbox": ("metal_toolbox", None, 2600, "floor", False, 1),
    "jerrycan": ("metal_jerrycan_green", None, 2200, "floor", False, 1),
    "spray": ("spray_paint_bottles_02", None, 1200, "floor", False, 1),
    "powerbox": ("power_box_01", None, 2600, "wall", False, 1),
    # Offices, labs and corridors.
    "laptop": ("classic_laptop", None, 3000, "floor", False, 1),
    "clipboard": ("clipboard", None, 900, "floor", False, 1),
    "binder": ("binder_notebook", ["binder_notebook_closed"], 1400, "floor", False, 1),
    "notebook": ("binder_notebook", ["binder_notebook"], 1500, "floor", False, 1),
    "papers": ("office_notepads", ["office_notepads_a4_stack", "office_notepads_a4_a", "office_notepads_a4_b"], 400, "floor", False, 1),
    "lamp": ("desk_lamp_arm_01", None, 3600, "floor", False, 1),
    "thermos": ("modified_thermos", None, 1200, "floor", False, 1),
    "kettle": ("vintage_electric_kettle", None, 2200, "floor", False, 1),
    "clock": ("wall_clock", None, 900, "wall", False, 1),
    "screen": ("projector_screen", None, 3200, "floor", False, 1),
    "drawers": ("drawer_cabinet", None, 4200, "floor", True, 1),
    "coffee": ("CoffeeCart_01", None, 8000, "floor", True, 1),
    "wetfloor": ("WetFloorSign_01", None, 228, "floor", False, 1),
    "extinguisher": ("korean_fire_extinguisher_01", None, 2600, "floor", False, 1),
    "firealarm": ("fire_alarm", None, 700, "wall", False, 1),
    "microscope": ("industrial_microscope", None, 3400, "floor", False, 1),
    "medkit": ("medical_box", None, 1500, "floor", False, 1),
    "wheelchair": ("wheelchair_01", None, 7000, "floor", True, 1),
    "meter": ("retro_multimeter", None, 1800, "floor", False, 1),
    "circuit": ("circuit_board", None, 2600, "floor", False, 1),
    # Where the money sits.
    "sofa": ("sofa_02", None, 2400, "floor", True, 1),
    "armchair": ("modern_arm_chair_01", None, 3200, "floor", True, 1),
    "table": ("modern_coffee_table_01", None, 1600, "floor", True, 1),
    "ottoman": ("Ottoman_01", None, 1800, "floor", True, 1),
    "bust": ("marble_bust_01", None, 4200, "floor", True, 1),
    "vase": ("ceramic_vase_01", None, 1200, "floor", False, 1),
    "urn": ("brass_vase_02", None, 1200, "floor", False, 1),
    "portrait": ("hanging_picture_frame_01", None, 700, "wall", False, 1),
    "landscape": ("hanging_picture_frame_02", None, 900, "wall", False, 1),
    "picture": ("hanging_picture_frame_03", None, 1200, "wall", False, 1),
    # Seats, desks and beds. The level has plain boxes in their places.
    "chair": ("SchoolChair_01", None, 1800, "floor", False, 1),
    "stool": ("metal_stool_01", None, 2000, "floor", False, 0.92),
    "barstool": ("metal_stool_03", None, 2000, "floor", False, 1),
    "dining": ("dining_chair_02", None, 2600, "floor", False, 1),
    "lounge": ("mid_century_lounge_chair", None, 4200, "floor", True, 1),
    "barber": ("BarberShopChair_01", None, 4280, "floor", True, 1),
    "monobloc": ("plastic_monobloc_chair_01", None, 1800, "floor", False, 1),
    "bedframe": ("old_bed_frame", None, 7000, "floor", False, 1),
    "desk": ("metal_office_desk", None, 3600, "floor", True, 0.95),
    # Machines.
    "crt": ("television_02", None, 1600, "floor", False, 1),
    "television": ("Television_01", None, 1700, "floor", False, 1),
    "camera": ("security_camera_02", None, 3200, "wall", False, 1.5),
    "cart": ("industrial_storage_cart", None, 5000, "floor", True, 0.8),
    "drill": ("old_drill_press", ["old_drill_press"], 3600, "floor", False, 1),
    "hydrant": ("fire_hydrant", ["fire_hydrant_aged", "fire_hydrant_cap_01_aged", "fire_hydrant_cap_02_aged", "fire_hydrant_cap_03_aged"], 3000, "floor", False, 1),
    # Everything green.
    "tree_a": ("pachira_aquatica_01", ["pachira_aquatica_01_bark_d", "pachira_aquatica_01_leaves_d"], 7000, "floor", False, 1.15),
    "tree_b": ("pachira_aquatica_01", ["pachira_aquatica_01_bark_c", "pachira_aquatica_01_leaves_c"], 5000, "floor", False, 1.45),
    "fern_a": ("fern_02", ["fern_02_b"], 2384, "floor", False, 1),
    "fern_b": ("fern_02", ["fern_02_c"], 2248, "floor", False, 1),
    "broadleaf": ("calathea_orbifolia_01", ["calathea_orbifolia_01_a"], 3000, "floor", False, 1.1),
    "anthurium": ("anthurium_botany_01", ["anthurium_botany_01_b"], 4200, "floor", False, 1.1),
    "potplant": ("potted_plant_02", None, 6000, "floor", False, 1),
    # What Elias Voss collects, and what other people have left.
    "statue": ("gothic_statue", None, 9000, "floor", True, 1),
    "tallclock": ("vintage_grandfather_clock_01", None, 4200, "floor", True, 1),
    "mirror": ("ornate_mirror_01", None, 3000, "wall", False, 1.6),
    "chess": ("chess_set", None, 18000, "floor", False, 1),
    "horse": ("horse_head", None, 3000, "floor", False, 1),
    "shark": ("bronze_shark_statue", None, 2600, "floor", False, 1),
    "commode": ("GothicCommode_01", None, 3000, "floor", True, 1),
    "candles": ("brass_candleholders", ["brass_candleholder_01"], 3000, "floor", False, 1),
    "photo": ("standing_picture_frame_01", None, 800, "floor", False, 1),
    "pillows": ("throw_pillows_01", None, 2400, "floor", False, 1),
    "sidetable": ("side_table_01", None, 700, "floor", False, 1),
    "suitcase": ("vintage_suitcase", ["vintage_suitcase_01_bottom", "vintage_suitcase_01_clasp", "vintage_suitcase_01_handle", "vintage_suitcase_01_top"], 2400, "floor", False, 1),
    "suitcase_b": ("vintage_suitcase", ["vintage_suitcase_02_bottom", "vintage_suitcase_02_clasp", "vintage_suitcase_02_handle", "vintage_suitcase_02_top"], 2400, "floor", False, 1),
    "bookshelf": ("wooden_bookshelf_worn", None, 3600, "floor", True, 1),
    "gasmask": ("old_gas_mask", None, 3400, "floor", False, 1),
    "boots": ("rubber_boots", ["rubber_boots_dirty_l", "rubber_boots_dirt_r"], 2200, "floor", False, 1),
    "alarm": ("alarm_clock_01", None, 2000, "floor", False, 1),
    "cat": ("concrete_cat_statue", None, 2200, "floor", False, 1),
    "duck": ("rubber_duck_toy", None, 1600, "floor", False, 1),
    "mousetrap": ("mousetrap", None, 900, "floor", False, 1),
    "rat": ("street_rat", None, 2600, "floor", False, 2.2),
    # The alley, the market and the kitchens of Lethe House.
    "car": ("covered_car", None, 9000, "floor", True, 1),
    "payphone": ("korean_public_payphone_01", None, 4200, "wall", True, 1),
    "stove": ("barrel_stove", None, 3200, "floor", True, 1),
    "picnic": ("wooden_picnic_table", None, 3600, "floor", True, 0.86),
    "daybed": ("vintage_day_bed", None, 2700, "floor", True, 1),
    "floodlight": ("flood_lights", ["flood_lights_standing_double_b_bar", "flood_lights_standing_double_b_handle", "flood_lights_standing_double_b_light_01",
                                    "flood_lights_standing_double_b_light_02", "flood_lights_standing_double_b_stand", "flood_lights_standing_double_b_support_01",
                                    "flood_lights_standing_double_b_support_02"], 5200, "floor", False, 1),
    "cooker": ("electric_stove", None, 2600, "floor", False, 1),
    "microwave": ("vintage_microwave", None, 2200, "floor", False, 0.55),
    "toolchest": ("metal_tool_chest", None, 3000, "floor", False, 1),
    "compressor": ("old_military_compressor", None, 8000, "floor", True, 0.85),
    "boombox": ("boombox", None, 3200, "floor", False, 1),
    "register": ("CashRegister_01", None, 3600, "floor", False, 0.8),
    "teaset": ("tea_set_01", None, 6000, "floor", False, 0.9),
    "food": ("long_life_food", None, 1500, "floor", False, 1),
    "encyclopedia": ("book_encyclopedia_set_01", None, 5000, "floor", False, 1),
    "photocamera": ("Camera_01", ["Camera_01"], 2600, "floor", False, 1),
    "cassette": ("cassette_player", None, 1500, "floor", False, 1),
    "megaphone": ("Megaphone_01", None, 2600, "floor", False, 1),
    "searchlight": ("portable_searchlight", None, 2600, "floor", False, 1),
    "manhole": ("water_manhole_cover", None, 1800, "floor", False, 1),
    "ladder": ("wooden_ladder", None, 1600, "floor", False, 1),
    "dartboard": ("dartboard", None, 1200, "wall", False, 1),
    "folding": ("chinese_screen_panels", None, 784, "floor", True, 1.1),
    # Made by tools/shape_home.py.
    "bed": ("../home/bed", None, 99999, "keep", False, 1),
    "blanket": ("../home/blanket", None, 6500, "keep", False, 1),
    "curtain": ("../home/curtain", None, 5200, "wall", False, 1),
    "rug_red": ("../home/rug_red", None, 1850, "floor", True, 1),
    "rug_long": ("../home/rug_long", None, 1850, "floor", True, 1),
    "rug_grey": ("../home/rug_grey", None, 1850, "floor", True, 1),
    "mat": ("../home/mat", None, 1850, "floor", True, 1),
    **{f"p_{name}": ("../home/paintings", [name], 800, "wall", True, 1) for name in (
        "island", "socrates", "fortune", "wheat", "moon", "quill", "strandgade", "rembrandt", "toledo", "vanitas", "pareja")},
}
# Flat things on walls, cut from the sheets of tools/draw_posters.py:
# sheet: (columns, rows, width and height in metres, names row by row)
SHEETS = {
    "posters_1": (3, 2, 0.62, 0.93, ["sell_memory", "forget_more", "voss_remembers", "missing", "curfew", "live_twice"]),
    "posters_2": (3, 2, 0.62, 0.93, ["recall", "employee", "danger", "consent", "we_keep", "lost_cat"]),
    "graffiti": (2, 3, 2.7, 1.8, ["g_remember", "g_null", "g_who", "g_eye", "g_kept", "g_look_up"]),
}
CELL = {"posters_1": (341, 512), "posters_2": (341, 512), "graffiti": (512, 341)}


def flat(sheet, i):
    """One rectangle with its part of a sheet, in the form `shape` returns."""
    columns, _, wide, tall, names = SHEETS[sheet]
    mat = {"name": sheet, "alphaMode": "MASK", "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}
    doc = {"textures": [{"source": 0}], "images": [{"uri": f"{sheet}.png"}]}
    w, h = CELL[sheet]
    u, v = i % columns * w / LARGE, i // columns * h / LARGE
    du, dv, edge = w / LARGE, h / LARGE, 1.5 / LARGE
    x, y = wide / 2, tall / 2
    points = [[-x, -y, 0.006], [x, -y, 0.006], [x, y, 0.006], [-x, y, 0.006]]
    uv = [(u + edge, v + dv - edge), (u + du - edge, v + dv - edge), (u + du - edge, v + edge), (u + edge, v + edge)]
    part = (mat, points, [[0, 0, 1]] * 4, uv, [0, 1, 2, 0, 2, 3], doc)
    return names[i], [part], 1, [0, 0, 0], [-x, -y, 0], [x, y, 0.006]


# See-through materials are left out, except for these: labels and mesh with holes.
KEEP = ("plastic_crate_02", "korean_fire_extinguisher_01_paper", "Lantern_01_brass")


def mips(size):
    return size.bit_length()


def chain(size):
    """Bytes of a DXT5 mip chain."""
    return sum(max(1, ((size >> i) + 3) // 4) ** 2 * 16 for i in range(mips(size)))


def rotated(q, v):
    """Turn a vector by a quaternion (x, y, z, w)."""
    x, y, z, w = q
    cross = lambda a, b: (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
    t = [2 * c for c in cross((x, y, z), v)]
    u = cross((x, y, z), t)
    return [v[k] + w * t[k] + u[k] for k in range(3)]


def placed(doc, node, above):
    """Matrix of a node (three rows of four) below another one."""
    if "matrix" in node:
        m = node["matrix"]
        own = [[m[c * 4 + r] for c in range(4)] for r in range(3)]
    else:
        size, turn, move = (node.get(k, d) for k, d in (("scale", [1, 1, 1]), ("rotation", [0, 0, 0, 1]), ("translation", [0, 0, 0])))
        axes = [rotated(turn, [size[c] if k == c else 0 for k in range(3)]) for c in range(3)]
        own = [[axes[0][r], axes[1][r], axes[2][r], move[r]] for r in range(3)]
    return [[sum(above[r][k] * own[k][c] for k in range(3)) + (above[r][3] if c == 3 else 0) for c in range(4)] for r in range(3)]


def shape(name, item=None, source=SOURCE):
    """Simplified triangles of one item, one list of vertices per material."""
    model, nodes, budget, origin, large, scale, *turn = item or ITEMS[name]
    folder = source / model
    source = next(folder.glob("*.gltf"))
    doc = json.loads(source.read_text())
    if nodes:
        scene = doc["scenes"][doc.get("scene", 0)]
        kept = [i for i in scene["nodes"] if doc["nodes"][i]["name"] in nodes]
        if len(kept) != len(nodes):
            raise ValueError(f"{name}: missing parts of {model}")
        scene["nodes"] = kept
    # gltfpack calls a material solid when its picture has no opacity, so ask the source.
    glass = {m["name"] for m in doc["materials"]
             if m.get("alphaMode") == "BLEND" or "KHR_materials_transmission" in m.get("extensions", {})} - set(KEEP)
    total, below = 0, list(doc["scenes"][doc.get("scene", 0)]["nodes"])
    while below:
        node = doc["nodes"][below.pop()]
        below += node.get("children", [])
        if "mesh" in node:
            total += sum(doc["accessors"][p["indices"]]["count"] // 3 for p in doc["meshes"][node["mesh"]]["primitives"])
    with tempfile.TemporaryDirectory() as work:
        work = Path(work)
        for buffer in doc["buffers"]:
            (work / buffer["uri"]).symlink_to(folder / buffer["uri"])
        # Without its pictures in reach, gltfpack forgets their names.
        (work / "textures").symlink_to(folder / "textures")
        (work / "in.gltf").write_text(json.dumps(doc))
        ratio = min(1, budget / max(1, total))
        subprocess.run(["gltfpack", "-noq", "-kv", "-km", "-si", f"{ratio:.4f}", "-sa", "-i", str(work / "in.gltf"),
                        "-o", str(work / "out.gltf")], check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        doc = json.loads((work / "out.gltf").read_text())
        blob = (work / "out.bin").read_bytes()

    def read(index, width):
        acc = doc["accessors"][index]
        view = doc["bufferViews"][acc["bufferView"]]
        code = {5126: "f", 5121: "B", 5123: "H", 5125: "I"}[acc["componentType"]]
        fmt = struct.Struct(f"<{width}{code}")
        stride = view.get("byteStride", fmt.size)
        start = view.get("byteOffset", 0) + acc.get("byteOffset", 0)
        return [fmt.unpack_from(blob, start + i * stride) for i in range(acc["count"])]

    parts = []
    # Parts outside the scene are still listed, but only the scene is merged.
    start = [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0]]
    queue = [(doc["nodes"][i], start) for i in doc["scenes"][doc.get("scene", 0)]["nodes"]]
    while queue:
        node, above = queue.pop(0)
        m = placed(doc, node, above)
        queue += [(doc["nodes"][i], m) for i in node.get("children", [])]
        if "mesh" not in node:
            continue
        size = [sum(m[r][c] ** 2 for r in range(3)) ** 0.5 for c in range(3)]
        if max(size) - min(size) > 1e-3 * max(size):
            raise ValueError(f"{name}: uneven scale")
        for part in doc["meshes"][node["mesh"]]["primitives"]:
            mat = doc["materials"][part["material"]]
            if mat["name"] in glass:
                continue
            at = part["attributes"]
            points = [[sum(m[r][k] * p[k] for k in range(3)) + m[r][3] for r in range(3)] for p in read(at["POSITION"], 3)]
            normals = [[sum(m[r][k] * n[k] for k in range(3)) / size[0] for r in range(3)] for n in read(at["NORMAL"], 3)]
            parts.append((mat, points, normals, read(at["TEXCOORD_0"], 2),
                          [i for (i,) in read(part["indices"], 1)], doc))
    if turn and turn[0]:
        c, s = math.cos(math.radians(turn[0])), math.sin(math.radians(turn[0]))
        for part in parts:
            for v in part[1] + part[2]:
                v[0], v[2] = c * v[0] + s * v[2], c * v[2] - s * v[0]
    # Move the origin to where the item touches the world.
    points = [p for part in parts for p in part[1]]
    low, high = ([f(p[k] for p in points) * scale for k in range(3)] for f in (min, max))
    shift = [(low[k] + high[k]) / 2 for k in range(3)]
    if origin == "keep":  # made in its place by tools/shape_home.py
        shift = [0, 0, 0]
    elif origin == "floor":
        shift[1] = low[1]
    else:
        shift[2] = low[2]
    return name, parts, scale, shift, [a - b for a, b in zip(low, shift)], [a - b for a, b in zip(high, shift)]


def picture(doc, slot):
    """File of a texture slot, or nothing."""
    if slot is None:
        return None
    return "textures/" + Path(doc["images"][doc["textures"][slot["index"]]["source"]]["uri"]).name


def layer(job):
    """Compress colour and finish of one material."""
    folder, mat, doc, size = job
    pbr = mat.get("pbrMetallicRoughness", {})
    grey = lambda v: f"rgb({v * 255:.0f},{v * 255:.0f},{v * 255:.0f})"
    plain = lambda colour: ["-size", f"{size}x{size}", f"xc:{colour}"]
    fit = ["-resize", f"{size}x{size}!"]
    colour, arm, normal = picture(doc, pbr.get("baseColorTexture")), picture(doc, pbr.get("metallicRoughnessTexture")), picture(doc, mat.get("normalTexture"))
    with tempfile.TemporaryDirectory() as work:
        out = []
        arm_file = ["(", str(folder / arm), *fit, "-alpha", "off", ")"] if arm else ["(", *plain("rgb(255,150,0)"), ")"]
        normal_file = ["(", str(folder / normal), *fit, "-alpha", "off", ")"] if normal else ["(", *plain("rgb(128,128,255)"), ")"]
        if mat.get("relief") is not None:       # 1 as photographed, 0 flat
            normal_file[-1:] = ["-fill", "rgb(128,128,255)", "-colorize", f"{100 * (1 - mat['relief']):.0f}%", ")"]
        if colour:
            paint = ["(", str(relabel.english(folder / colour, work)), *fit, ")"]
        else:
            paint = ["(", *plain(grey(pbr.get("baseColorFactor", [0.5])[0] ** (1 / 2.2))), ")"]
        if mat.get("tint"):
            paint = ["(", *paint, *plain(mat["tint"]), "-compose", "multiply", "-composite", ")"]
        cavities = "35%,100%" if mat.get("cavities", True) else "100%,100%"
        holes = mat.get("alphaMode") in ("BLEND", "MASK") and colour and colour.endswith(".png")
        mask = ["(", str(folder / colour), *fit, "-alpha", "extract", ")"] if holes else ["(", *plain("white"), ")"]
        # Colour, darkened a little in the cavities.
        jobs = [("colour", [*paint, "-alpha", "off", "(", *arm_file, "-channel", "R", "-separate", "+channel", "+level", cavities, ")",
                            "-compose", "multiply", "-composite", *mask, "-compose", "copy-opacity", "-composite"]),
                # Red roughness, green normal y, blue metal, opacity normal x.
                ("finish", ["(", *arm_file, "-channel", "G", "-separate", "+channel", ")",
                            "(", *normal_file, "-channel", "G", "-separate", "+channel", ")",
                            "(", *arm_file, "-channel", "B", "-separate", "+channel", ")",
                            "-set", "colorspace", "sRGB", "-combine", "-set", "colorspace", "sRGB",
                            "(", *normal_file, "-channel", "R", "-separate", "+channel", ")",
                            "-compose", "copy-opacity", "-composite"])]
        for kind, args in jobs:
            path = Path(work) / f"{kind}.dds"
            subprocess.run(["magick", *args, "-define", "dds:compression=dxt5",
                            "-define", f"dds:mipmaps={mips(size) - 1}", str(path)], check=True)
            data = path.read_bytes()
            if data[:4] != b"DDS " or len(data) != 128 + chain(size):
                raise ValueError(f"unexpected DDS for {mat['name']}: {len(data)}")
            out.append(data[128:])
    return out


def main():
    fetch_catalog(check_only=True)
    with ThreadPoolExecutor(8) as pool:
        shapes = list(pool.map(shape, ITEMS))
    # Where the pictures of an item come from, and whether they are large ones.
    origin = {name: (SOURCE / item[0], item[4]) for name, item in ITEMS.items()}
    for sheet, (*_, names) in SHEETS.items():
        for i, name in enumerate(names):
            shapes.append(flat(sheet, i))
            origin[name] = (SOURCE / "../posters", True)
    write(ROOT / "packed" / "clutter.ncl", shapes, origin)


def write(path, shapes, origin):
    """One file from what `shape` returns, and the folder and picture size of every item."""
    layers, places, head, body = {True: [], False: []}, {}, bytearray(), bytearray()
    for name, parts, scale, shift, low, high in shapes:
        folder, large = origin[name]
        vertices, indices = bytearray(), bytearray()
        for mat, pos, normals, uv, order, doc in parts:
            key = (folder, mat["name"], mat.get("tint"))
            if key not in places:
                places[key] = (large, len(layers[large]))
                layers[large].append((folder, mat, doc, LARGE if large else SMALL))
            # Small layers are numbered from 100 up.
            size, slot = places[key]
            base = len(vertices) // 36
            for p, n, t in zip(pos, normals, uv, strict=True):
                vertices += struct.pack("<9f", *(p[k] * scale - shift[k] for k in range(3)), *n, *t, slot + (0 if size else 100))
            indices += struct.pack(f"<{len(order)}I", *(base + i for i in order))
        head += struct.pack("<24s6f2I", name.encode(), *low, *high, len(vertices) // 36, len(indices) // 4)
        body += vertices + indices
        print(f"{name:13} {len(indices) // 12:6} triangles  {high[0] - low[0]:.2f} x {high[1] - low[1]:.2f} x {high[2] - low[2]:.2f} m", flush=True)
    data = bytearray(b"NCL1" + struct.pack("<3I", len(layers[True]), len(layers[False]), len(shapes))) + head + body
    with ThreadPoolExecutor(8) as pool:
        for large in (True, False):
            done = list(pool.map(layer, layers[large]))
            for k in range(2):
                for pair in done:
                    data += pair[k]
    tmp = path.with_suffix(".tmp")
    tmp.write_bytes(data)
    tmp.replace(path)
    print(path.name, len(data), "bytes,", len(layers[True]), "large and", len(layers[False]), "small layers")


if __name__ == "__main__":
    main()
