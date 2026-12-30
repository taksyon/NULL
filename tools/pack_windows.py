"""What one sees through the windows of the city: rooms, corridors, offices and curtains.

    blender -b --factory-startup --disable-autoexec -P tools/pack_windows.py -- render WORK [NAME...]
    blender -b --factory-startup --disable-autoexec -P tools/pack_windows.py -- pack WORK

`render` builds each place out of photographed furniture (assets/source/extras, see tools/extras.py),
switches its lamps on and takes one picture of it, WORK/NAME.exr. Names are the ones below, and a
beginning is enough: `room` takes all rooms. DRAFT=1 is quick and grainy. `pack` puts all pictures
together as assets/packed/windows.nwd.

Nobody ever enters these places, so one picture has to do for all directions. That works because
the picture of a room is taken from straight in front of its missing outer wall. For any line of
sight city.frag works out where it hits a wall, the floor or the ceiling, and looks up how that
spot looked from there. So the room shifts behind its window as one walks by.

    room      512 x 512      seen from REACH metres in front of the opening
    corridor  1024 x 512     below the back wall as it is, above it the ceiling, folded up
    office    1024 x 256     the far side of a floor, straight on. A ceiling has 512 x 512
    cloth     256 x 256      what hangs behind the glass, with its transparency

Light has no upper end, a byte has. So 0 to MOST is stored as its square root.
"""
import math
import os
import random
import struct
import subprocess
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parents[1]
SOURCE = (ROOT / "assets" / "source").resolve()
DRAFT = bool(os.environ.get("DRAFT"))
# A room: width, height and depth in metres, and from how far away its picture is taken.
WIDE, HIGH, DEEP, REACH = 3.6, 2.75, 4.2, 3.5
# A stretch of corridor: two flats next to each other.
LONG, CEILING, PASSAGE = 6.8, 2.76, 1.55
MOST = 4.0

# --------------------------------------------------------------------------- tools


def clear():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.device = "CPU"
    s.cycles.samples = 24 if DRAFT else 160
    s.cycles.use_denoising = True
    s.cycles.max_bounces = 6
    s.cycles.sample_clamp_indirect = 4
    s.cycles.caustics_reflective = s.cycles.caustics_refractive = False
    s.render.threads_mode = "FIXED"
    s.render.threads = int(os.environ.get("THREADS", "6"))
    s.render.image_settings.file_format = "OPEN_EXR"
    s.render.image_settings.color_mode = "RGBA"
    s.render.image_settings.color_depth = "16"
    s.render.film_transparent = True
    s.world = bpy.data.worlds.new("night")
    s.world.use_nodes = True
    s.world.node_tree.nodes["Background"].inputs[1].default_value = 0.0


def linear(c):
    """A colour like 0xaabbcc as light."""
    return tuple((((c >> k & 255) / 255) ** 2.2) for k in (16, 8, 0)) + (1.0,)


def picture(path, data=False):
    img = bpy.data.images.load(str(path), check_existing=True)
    if data:
        img.colorspace_settings.name = "Non-Color"
    if max(img.size) > 1024:
        img.scale(1024, 1024 * img.size[1] // img.size[0])
    return img


def surface(name):
    """The pictures of a photographed surface: colour, and roughness with cavities if there are any."""
    for folder in (SOURCE / name, SOURCE / "extras" / "surfaces" / name):
        if folder.is_dir():
            find = lambda *words: next((p for p in sorted(folder.iterdir()) if any(w in p.name for w in words)), None)
            return find("_diff", "_Color"), find("_arm"), find("_nor_gl")
    raise FileNotFoundError(name)


KNOWN = {}


def paint(color, photo=None, size=2.0, rough=0.7, metal=0.0, dirt=0.35, own=0.0, bump=0.6):
    """A material. `photo`: a photographed surface, `size` metres wide, dyed with `color`. `own`: how
    much of its own colour the photograph keeps. `dirt`: soot in the corners and streaks."""
    key = (color, photo, size, rough, metal, dirt, own, bump)
    if key in KNOWN and KNOWN[key] in bpy.data.materials:
        return bpy.data.materials[KNOWN[key]]
    m = bpy.data.materials.new("paint")
    KNOWN[key] = m.name
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    p = n["Principled BSDF"]
    p.inputs["Roughness"].default_value = rough
    p.inputs["Metallic"].default_value = metal
    p.inputs["Base Color"].default_value = linear(color)
    where = n.new("ShaderNodeNewGeometry")
    last = None
    if photo:
        diff, _, nor = surface(photo)
        scale = n.new("ShaderNodeVectorMath")
        scale.operation = "SCALE"
        scale.inputs[3].default_value = 1 / size
        l.new(where.outputs["Position"], scale.inputs[0])

        def look(path, data=False):
            t = n.new("ShaderNodeTexImage")
            t.image = picture(path, data)
            t.projection, t.projection_blend = "BOX", 0.15
            l.new(scale.outputs[0], t.inputs[0])
            return t

        t = look(diff)
        grey = n.new("ShaderNodeRGBToBW")
        l.new(t.outputs[0], grey.inputs[0])
        # The photograph gives light and dark, the paint gives the colour.
        px = np.array(t.image.pixels[:], dtype=np.float32)[::16 * 4 + 1]
        mean = max(float(px.mean()), 0.05)
        even = n.new("ShaderNodeMath")
        even.operation = "DIVIDE"
        even.inputs[1].default_value = mean
        l.new(grey.outputs[0], even.inputs[0])
        mix = n.new("ShaderNodeMix")
        mix.data_type, mix.blend_type = "RGBA", "MULTIPLY"
        mix.inputs["Factor"].default_value = 1.0
        mix.inputs["A"].default_value = linear(color)
        l.new(even.outputs[0], mix.inputs["B"])
        last = mix.outputs["Result"]
        if own:
            keep = n.new("ShaderNodeMix")
            keep.data_type = "RGBA"
            keep.inputs["Factor"].default_value = own
            l.new(last, keep.inputs["A"])
            l.new(t.outputs[0], keep.inputs["B"])
            last = keep.outputs["Result"]
        if nor and bump:
            nm = n.new("ShaderNodeBump")
            nm.inputs["Strength"].default_value = bump * 0.5
            nm.inputs["Distance"].default_value = 0.01
            l.new(grey.outputs[0], nm.inputs["Height"])
            l.new(nm.outputs[0], p.inputs["Normal"])
    if dirt:
        # Soot collects where two surfaces meet, and in clouds everywhere else.
        ao = n.new("ShaderNodeAmbientOcclusion")
        ao.samples = 4
        ao.inputs["Distance"].default_value = 0.5
        noise = n.new("ShaderNodeTexNoise")
        noise.inputs["Scale"].default_value = 1.7
        noise.inputs["Detail"].default_value = 6
        stretch = n.new("ShaderNodeMapping")
        stretch.inputs["Scale"].default_value = (1.6, 1.6, 0.55)
        l.new(where.outputs["Position"], stretch.inputs[0])
        l.new(stretch.outputs[0], noise.inputs["Vector"])
        both = n.new("ShaderNodeMath")
        both.operation = "MULTIPLY_ADD"
        both.inputs[2].default_value = -0.12
        l.new(ao.outputs["AO"], both.inputs[0])
        add = n.new("ShaderNodeMath")
        add.operation = "ADD"
        add.inputs[1].default_value = 0.62
        l.new(noise.outputs[0], add.inputs[0])
        l.new(add.outputs[0], both.inputs[1])
        dark = n.new("ShaderNodeMix")
        dark.data_type, dark.blend_type = "RGBA", "MULTIPLY"
        dark.inputs["Factor"].default_value = dirt
        if last is None:
            dark.inputs["A"].default_value = linear(color)
        else:
            l.new(last, dark.inputs["A"])
        l.new(both.outputs[0], dark.inputs["B"])
        last = dark.outputs["Result"]
    if last is not None:
        l.new(last, p.inputs["Base Color"])
    return m


def shine(color, power):
    """Something that glows by itself."""
    m = bpy.data.materials.new("shine")
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    e = n.new("ShaderNodeEmission")
    e.inputs[0].default_value = linear(color)
    e.inputs[1].default_value = power
    l.new(e.outputs[0], n["Material Output"].inputs[0])
    return m


def cloth(color, through=0.5, own=0.0):
    """Cloth that lets part of the light through."""
    m = bpy.data.materials.new("cloth")
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    front, back, mix = n.new("ShaderNodeBsdfDiffuse"), n.new("ShaderNodeBsdfTranslucent"), n.new("ShaderNodeMixShader")
    front.inputs[0].default_value = back.inputs[0].default_value = linear(color)
    mix.inputs[0].default_value = through
    l.new(front.outputs[0], mix.inputs[1])
    l.new(back.outputs[0], mix.inputs[2])
    last = mix.outputs[0]
    if own:
        clear_ = n.new("ShaderNodeBsdfTransparent")
        thin = n.new("ShaderNodeMixShader")
        thin.inputs[0].default_value = own
        l.new(last, thin.inputs[1])
        l.new(clear_.outputs[0], thin.inputs[2])
        last = thin.outputs[0]
    l.new(last, n["Material Output"].inputs[0])
    return m


def mesh(points, faces, material, smooth=False):
    me = bpy.data.meshes.new("part")
    me.from_pydata([tuple(p) for p in points], [], faces)
    me.materials.append(material)
    if smooth:
        me.polygons.foreach_set("use_smooth", [True] * len(me.polygons))
    ob = bpy.data.objects.new("part", me)
    bpy.context.scene.collection.objects.link(ob)
    return ob


def box(a, b, material, soft=0.0):
    """A box from corner to corner. x to the right, y into the room, z up. `soft`: rounded edges."""
    lo, hi = [min(p, q) for p, q in zip(a, b)], [max(p, q) for p, q in zip(a, b)]
    c = [(x, y, z) for z in (lo[2], hi[2]) for y in (lo[1], hi[1]) for x in (lo[0], hi[0])]
    ob = mesh(c, [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)], material)
    if soft:
        mod = ob.modifiers.new("edge", "BEVEL")
        mod.width, mod.segments = soft, 2
    return ob


def rod(a, b, r, material, sides=12):
    a, b = Vector(a), Vector(b)
    d = (b - a).normalized()
    u = d.orthogonal().normalized()
    v = d.cross(u)
    ring = [u * math.cos(k * math.tau / sides) * r + v * math.sin(k * math.tau / sides) * r for k in range(sides)]
    pts = [a + p for p in ring] + [b + p for p in ring]
    faces = [(k, (k + 1) % sides, sides + (k + 1) % sides, sides + k) for k in range(sides)]
    faces += [tuple(range(sides))[::-1], tuple(range(sides, 2 * sides))]
    return mesh(pts, faces, material, smooth=False)


def path(points, r, material):
    for a, b in zip(points, points[1:]):
        rod(a, b, r, material, 8)


def ball(at, r, material, tall=1.0):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=r, location=at, segments=24, ring_count=14)
    ob = bpy.context.object
    ob.scale[2] = tall
    ob.data.materials.append(material)
    bpy.ops.object.shade_smooth()
    return ob


STOCK = {}


def thing(name, at, turn=0.0, tall=None, dye=None, back=False, lean=0.0):
    """A photographed model. `at`: middle of its underside, or with `back` the middle of its back.
    `turn`: 0 looks out of the window, in degrees. `tall`: another height than its own."""
    folder = next(f for f in (SOURCE / "extras" / "models" / name, SOURCE / "clutter" / name) if f.is_dir())
    file = next(iter(sorted(folder.rglob("*.gltf")) + sorted(folder.rglob("*.glb"))))
    before = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=str(file))
    new = [o for o in bpy.data.objects if o not in before]
    for img in bpy.data.images:
        if max(img.size) > 512:
            img.scale(512, max(1, 512 * img.size[1] // img.size[0]))
    parts = [o for o in new if o.type == "MESH"]
    bpy.context.view_layer.update()
    corner = [o.matrix_world @ Vector(c) for o in parts for c in o.bound_box]
    lo = Vector([min(c[k] for c in corner) for k in range(3)])
    hi = Vector([max(c[k] for c in corner) for k in range(3)])
    size = (tall / (hi.z - lo.z)) if tall else 1.0
    foot = Vector(((lo.x + hi.x) / 2, hi.y if back else (lo.y + hi.y) / 2, lo.z))
    move = (Matrix.Translation(Vector(at)) @ Matrix.Rotation(math.radians(turn), 4, "Z") @ Matrix.Rotation(math.radians(lean), 4, "X")
            @ Matrix.Scale(size, 4) @ Matrix.Translation(-foot))
    for o in new:
        if o.parent is None:
            o.matrix_world = move @ o.matrix_world
    if dye:
        for o in parts:
            for slot in o.material_slots:
                p = slot.material and slot.material.node_tree and slot.material.node_tree.nodes.get("Principled BSDF")
                if not p:
                    continue
                into = p.inputs["Base Color"]
                t = slot.material.node_tree
                mix = t.nodes.new("ShaderNodeMix")
                mix.data_type, mix.blend_type = "RGBA", "MULTIPLY"
                mix.inputs["Factor"].default_value = 1
                mix.inputs["B"].default_value = linear(dye)
                if into.is_linked:
                    t.links.new(into.links[0].from_socket, mix.inputs["A"])
                else:
                    mix.inputs["A"].default_value = into.default_value
                t.links.new(mix.outputs["Result"], into)
    return parts


def lamp(at, power, size=0.12, color=0xffffff):
    """Light from a small ball. What one sees of the lamp itself is built separately."""
    d = bpy.data.lights.new("lamp", "POINT")
    d.energy, d.shadow_soft_size, d.color = power, size, linear(color)[:3]
    o = bpy.data.objects.new("lamp", d)
    o.location = at
    bpy.context.scene.collection.objects.link(o)


def panel(at, size, power, color=0xffffff, down=True, aim=None):
    d = bpy.data.lights.new("panel", "AREA")
    d.shape, d.size, d.size_y, d.energy, d.color = "RECTANGLE", size[0], size[1], power, linear(color)[:3]
    o = bpy.data.objects.new("panel", d)
    o.location = at
    if aim:
        o.rotation_euler = (Vector(aim) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    elif not down:
        o.rotation_euler = (math.pi, 0, 0)
    bpy.context.scene.collection.objects.link(o)


def shoot(name, work, size, eye, aim, ortho=None, angle=None, up="Y"):
    cam = bpy.data.cameras.new("eye")
    ob = bpy.data.objects.new("eye", cam)
    bpy.context.scene.collection.objects.link(ob)
    ob.location = eye
    ob.rotation_euler = (Vector(aim) - Vector(eye)).to_track_quat("-Z", up).to_euler()
    cam.clip_start, cam.clip_end = 0.01, 100
    cam.sensor_fit = "HORIZONTAL"
    if ortho:
        cam.type, cam.ortho_scale = "ORTHO", ortho
    else:
        cam.angle_x = angle
    s = bpy.context.scene
    s.camera = ob
    s.render.resolution_x, s.render.resolution_y = size
    s.render.pixel_aspect_x = s.render.pixel_aspect_y = 1
    s.render.filepath = str(Path(work) / name)
    bpy.ops.render.render(write_still=True)
    return ob


# --------------------------------------------------------------------------- rooms
# x runs from 0 to WIDE as seen from outside, y goes in from the window, z is up.

WALLS = [0xc9c0ac, 0xb9c4bb, 0xcbb7a0, 0xa9b4be, 0xd2cbbb, 0xb8a48e, 0xc4c7c2]


def shell(wall=0xc9c0ac, floor=("linoleum_brown", 0x7a6652), low=None, photo="plastered_wall_04", ceiling=0xcfcbc2):
    """Walls, floor and ceiling. `low`: another colour up to the height of the hip."""
    t = 0.1
    w = paint(wall, photo, 2.4, dirt=0.55)
    box((-t, 0, 0), (0, DEEP, HIGH), w)
    box((WIDE, 0, 0), (WIDE + t, DEEP, HIGH), w)
    box((-t, DEEP, 0), (WIDE + t, DEEP + t, HIGH), w)
    box((-t, 0, HIGH), (WIDE + t, DEEP + t, HIGH + t), paint(ceiling, "concrete_wall_008", 2.6, dirt=0.6))
    box((-t, 0, -t), (WIDE + t, DEEP + t, 0), paint(floor[1], floor[0], 1.6, rough=0.45, dirt=0.4, own=0.6))
    skirting = paint(0x6d5f50, dirt=0.3)
    for a, b in (((0, 0, 0), (0.015, DEEP, 0.09)), ((WIDE - 0.015, 0, 0), (WIDE, DEEP, 0.09)), ((0, DEEP - 0.015, 0), (WIDE, DEEP, 0.09))):
        box(a, b, skirting)
    # A beam under the ceiling, as in every house of slabs, and the pipe of the heating.
    box((0, DEEP - 0.35, HIGH - 0.28), (WIDE, DEEP, HIGH), w)
    rod((WIDE - 0.09, 0.12, 0), (WIDE - 0.09, 0.12, HIGH), 0.028, paint(0xb9b4a6))
    if low:
        l = paint(low, photo, 2.0, dirt=0.5)
        for a, b in (((0, 0, 0.09), (0.006, DEEP, 1.15)), ((WIDE - 0.006, 0, 0.09), (WIDE, DEEP, 1.15)), ((0, DEEP - 0.006, 0.09), (WIDE, DEEP, 1.15))):
            box(a, b, l)


def door(x, y=DEEP, color=0x7b5b40, open_=0.0):
    """An inner door in the back wall."""
    frame, leaf = paint(0x9a8c78, dirt=0.4), paint(color, "smoked_walnut_veneer", 1.3, rough=0.4, dirt=0.4)
    box((x - 0.07, y - 0.04, 0), (x, y + 0.02, 2.1), frame)
    box((x + 0.85, y - 0.04, 0), (x + 0.92, y + 0.02, 2.1), frame)
    box((x - 0.07, y - 0.04, 2.05), (x + 0.92, y + 0.02, 2.13), frame)
    box((x, y - 0.025, 0.01), (x + 0.85, y + 0.02, 2.05), leaf)
    for z0, z1 in ((0.2, 0.9), (1.05, 1.9)):
        box((x + 0.14, y - 0.035, z0), (x + 0.71, y - 0.02, z1), leaf, 0.008)
    ball((x + 0.77, y - 0.07, 1.02), 0.028, paint(0xb8a878, rough=0.25, metal=1.0, dirt=0))


def frame(at, size, art, side="back"):
    """A picture on the wall."""
    x, z = at
    w, h = size
    img = SOURCE / "paintings" / f"{art}.jpg"
    m = bpy.data.materials.new("art")
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    t = n.new("ShaderNodeTexImage")
    t.image = picture(img)
    l.new(t.outputs[0], n["Principled BSDF"].inputs["Base Color"])
    n["Principled BSDF"].inputs["Roughness"].default_value = 0.35
    if side == "back":
        c = [(x, DEEP - 0.03, z), (x + w, DEEP - 0.03, z), (x + w, DEEP - 0.03, z + h), (x, DEEP - 0.03, z + h)]
        box((x - 0.03, DEEP - 0.028, z - 0.03), (x + w + 0.03, DEEP, z + h + 0.03), paint(0x2c241e, dirt=0))
    elif side == "left":
        c = [(0.03, x, z), (0.03, x + w, z), (0.03, x + w, z + h), (0.03, x, z + h)]
        box((0, x - 0.03, z - 0.03), (0.028, x + w + 0.03, z + h + 0.03), paint(0x2c241e, dirt=0))
    else:
        c = [(WIDE - 0.03, x + w, z), (WIDE - 0.03, x, z), (WIDE - 0.03, x, z + h), (WIDE - 0.03, x + w, z + h)]
        box((WIDE - 0.028, x - 0.03, z - 0.03), (WIDE, x + w + 0.03, z + h + 0.03), paint(0x2c241e, dirt=0))
    ob = mesh(c, [(0, 1, 2, 3)], m)
    uv = ob.data.uv_layers.new()
    for i, q in enumerate([(0, 0), (1, 0), (1, 1), (0, 1)]):
        uv.data[i].uv = q


def bulb(x, y, drop=0.45, power=70, shade=None):
    """A bulb on its cable, bare or below a shade: 'tin', 'paper' or 'glass'."""
    z = HIGH - drop
    rod((x, y, HIGH), (x, y, z + 0.08), 0.006, paint(0x1c1c1e, dirt=0), 6)
    rod((x, y, HIGH), (x, y, HIGH - 0.03), 0.05, paint(0xc8c4b8, dirt=0))
    rod((x, y, z + 0.03), (x, y, z + 0.10), 0.02, paint(0x1c1c1e, dirt=0))
    if shade == "paper":
        # Light spreads in the paper: it glows evenly, a little less at its rim.
        m = shine(0xffffff, 2.4)
        o = ball((x, y, z - 0.12), 0.21, m, 0.86)
        o.visible_shadow = False
        for k in range(-4, 5):
            a = k * 0.29
            r = 0.212 * math.cos(a)
            ring = [(x + r * math.cos(q * math.tau / 24), y + r * math.sin(q * math.tau / 24), z - 0.12 + 0.18 * math.sin(a)) for q in range(25)]
            path(ring, 0.0022, paint(0x9a9080, dirt=0))
        lamp((x, y, z - 0.12), power, 0.2)
        return
    if shade == "tin":
        n = 28
        pts = [(x + r * math.cos(k * math.tau / n), y + r * math.sin(k * math.tau / n), h) for r, h in ((0.03, z + 0.06), (0.17, z - 0.05), (0.19, z - 0.09)) for k in range(n)]
        faces = [(i * n + k, i * n + (k + 1) % n, (i + 1) * n + (k + 1) % n, (i + 1) * n + k) for i in range(2) for k in range(n)]
        o = mesh(pts, faces, paint(0x3f5a4c, rough=0.4, dirt=0.2), True)
        o.modifiers.new("t", "SOLIDIFY").thickness = 0.004
    if shade == "glass":
        o = ball((x, y, z - 0.06), 0.12, shine(0xffffff, 4.0), 0.8)
        o.visible_shadow = False
        lamp((x, y, z - 0.06), power, 0.11)
        return
    o = ball((x, y, z - 0.03), 0.032, shine(0xffffff, 60), 1.25)
    o.visible_shadow = False
    lamp((x, y, z - 0.03), power, 0.035)


def ring_light(x, y, power=90, r=0.24):
    """The flat round lamp that hangs under half the ceilings of Asia."""
    rod((x, y, HIGH), (x, y, HIGH - 0.05), r * 1.05, paint(0xd8d6cf, dirt=0), 32)
    o = rod((x, y, HIGH - 0.05), (x, y, HIGH - 0.09), r, shine(0xffffff, 5.0), 32)
    o.visible_shadow = False
    panel((x, y, HIGH - 0.10), (r * 1.6, r * 1.6), power)


def tube(x0, y0, x1, y1, power=80, z=HIGH):
    """A tube in its tray below the ceiling."""
    a, b = Vector((x0, y0, z)), Vector((x1, y1, z))
    d = (b - a).normalized()
    s = Vector((-d.y, d.x, 0)) * 0.05
    white = paint(0xcfcdc4, rough=0.4, dirt=0.3)
    pts = [a + s, a - s, b - s, b + s]
    mesh([p for p in pts] + [p - Vector((0, 0, 0.055)) for p in pts], [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], white)
    low = Vector((0, 0, 0.085))
    o = rod(a - low + d * 0.03, b - low - d * 0.03, 0.014, shine(0xffffff, 22))
    o.visible_shadow = False
    mid = (a + b) / 2
    e = bpy.data.lights.new("tube", "AREA")
    e.shape, e.size, e.size_y, e.energy = "RECTANGLE", (b - a).length, 0.06, power
    ob = bpy.data.objects.new("tube", e)
    ob.location = mid - Vector((0, 0, 0.11))
    ob.rotation_euler = (0, 0, math.atan2(d.y, d.x))
    bpy.context.scene.collection.objects.link(ob)
    lamp(mid - Vector((0, 0, 0.13)), power * 0.18, 0.05)


def clothes_line(x0, x1, y, z, seed, n=6):
    """Washing under the ceiling, on a pole."""
    r = random.Random(seed)
    rod((x0, y, z), (x1, y, z), 0.011, paint(0xa8a8a2, rough=0.3, metal=0.8, dirt=0))
    for x in (x0 + 0.1, x1 - 0.1):
        rod((x, y, z), (x, y, HIGH), 0.003, paint(0x888888, dirt=0), 5)
    colors = [0xb8b4aa, 0x7b4c48, 0x51647a, 0x9d8b5e, 0x3c4650, 0xa79a96, 0x65786a, 0xc9c4b6]
    for k in range(n):
        x = x0 + 0.15 + (x1 - x0 - 0.3) * (k + 0.3 * r.random()) / n
        garment(x, y, z, r.uniform(0.34, 0.5), r.uniform(0.5, 0.85), colors[r.randrange(8)], r)


def garment(x, y, z, w, h, color, r):
    """A shirt or a towel on a hanger, seen from the front: a sheet with folds."""
    nx, nz = 14, 12
    shirt = r.random() > 0.4
    turn = r.uniform(-0.6, 0.6)
    pts, faces = [], []
    for j in range(nz + 1):
        t = j / nz
        for i in range(nx + 1):
            u = i / nx * 2 - 1
            half = w * 0.5
            top = 0.0
            if shirt:
                half *= 0.80 + 0.20 * min(1, t * 6) if t < 0.3 else 0.82
                top = abs(u) * 0.10
            fold = 0.022 * math.sin(u * 7 + r.random() * 0.2 + t * 2) * (0.2 + t)
            px, py = u * half, fold
            pts.append((x + px * math.cos(turn) - py * math.sin(turn), y + px * math.sin(turn) + py * math.cos(turn), z - 0.05 - top * (1 - t) - t * h))
    for j in range(nz):
        for i in range(nx):
            a = j * (nx + 1) + i
            faces.append((a, a + 1, a + nx + 2, a + nx + 1))
    o = mesh(pts, faces, cloth(color, 0.35), True)
    o.modifiers.new("t", "SOLIDIFY").thickness = 0.003


def shelf(x0, x1, y0, y1, z0, z1, rows, color, seed, fill=0.8):
    """An open shelf along the back or a side, full of books and boxes."""
    r = random.Random(seed)
    wood = paint(color, "smoked_walnut_veneer", 1.2, rough=0.5, dirt=0.3)
    along_y = (y1 - y0) > (x1 - x0)
    t = 0.022
    box((x0, y0, z0), (x0 + (0 if along_y else t) + (x1 - x0 if along_y else 0), y0 + (t if along_y else y1 - y0), z1), wood)
    box((x1 - (x1 - x0 if along_y else t), y1 - (t if along_y else y1 - y0), z0), (x1, y1, z1), wood)
    for k in range(rows + 1):
        z = z0 + (z1 - z0 - t) * k / rows
        box((x0, y0, z), (x1, y1, z + t), wood)
        if k == rows:
            break
        room = (z1 - z0) / rows - t - 0.02
        q, end = (y0 if along_y else x0) + 0.04, (y1 if along_y else x1) - 0.04
        while q < end:
            if r.random() > fill:
                q += r.uniform(0.05, 0.25)
                continue
            if r.random() < 0.80:
                w, h, d = r.uniform(0.018, 0.05), room * r.uniform(0.55, 0.95), r.uniform(0.14, 0.22)
            else:
                w, h, d = r.uniform(0.12, 0.3), room * r.uniform(0.4, 0.95), r.uniform(0.16, 0.24)
            if q + w > end:
                break
            c = r.choice([0x8a3a30, 0x2f4a62, 0xc9bfa6, 0x3b3b3e, 0x7a6a3a, 0x4d6652, 0xb4b0a6, 0x8d6a4a, 0x5b3f52, 0xd6d0c0])
            m = paint(c, dirt=0.15, rough=0.6)
            if along_y:
                side = x0 < WIDE / 2
                a = (x0 + 0.02, q, z + t) if side else (x1 - 0.02 - d, q, z + t)
                box(a, (a[0] + d, q + w - 0.002, z + t + h), m)
            else:
                box((q, y0 + 0.03, z + t), (q + w - 0.002, min(y0 + 0.03 + d, y1), z + t + h), m)
            q += w


def screen(x0, x1, y, z0, z1, color=0x6fa8e8, power=3.0, light=14, turn=1):
    """A television or a monitor, lit."""
    box((x0 - 0.02, y, z0 - 0.02), (x1 + 0.02, y + 0.04, z1 + 0.02), paint(0x101113, rough=0.3, dirt=0), 0.004)
    f = y - 0.002 if turn > 0 else y + 0.042
    mesh([(x0, f, z0), (x1, f, z0), (x1, f, z1), (x0, f, z1)], [(0, 1, 2, 3)], shine(color, power))
    panel(((x0 + x1) / 2, f - 0.03 * turn, (z0 + z1) / 2), (x1 - x0, z1 - z0), light, color, aim=((x0 + x1) / 2, f - turn, (z0 + z1) / 2 - 0.2))


def bed(x, y, w=1.0, long=1.95, color=0x8b9bb0, head="far", seed=1):
    """A bed with a mattress, a blanket that nobody has straightened, and a pillow."""
    r = random.Random(seed)
    frame_ = paint(0x5d4a39, "smoked_walnut_veneer", 1.2, dirt=0.3)
    box((x, y, 0.08), (x + w, y + long, 0.32), frame_, 0.01)
    box((x + 0.02, y + 0.02, 0.32), (x + w - 0.02, y + long - 0.02, 0.50), paint(0xc9c4b8, dirt=0.2), 0.04)
    nx, ny = 26, 40
    pts, faces = [], []
    for j in range(ny + 1):
        for i in range(nx + 1):
            u, v = i / nx, j / ny
            px, py = x - 0.05 + u * (w + 0.10), y - 0.03 + v * long * 0.74
            drop = max(0, abs(u - 0.5) * 2 - 0.90) * 3.4
            z = 0.545 + 0.022 * math.sin(u * 9 + 3 * v + seed) + 0.03 * math.sin(v * 13 + 5 * math.sin(u * 4 + seed)) * (0.4 + r.random() * 0.08) - drop
            pts.append((px, py, z))
    for j in range(ny):
        for i in range(nx):
            a = j * (nx + 1) + i
            faces.append((a, a + 1, a + nx + 2, a + nx + 1))
    mesh(pts, faces, paint(color, "dirty_carpet", 0.8, rough=0.9, dirt=0.15, bump=0.3), True)
    o = ball((x + w / 2, y + long - 0.26, 0.56), 0.27, paint(0xcfccc2, dirt=0.1, rough=0.9), 0.34)
    o.scale[1] = 0.62


def counter(x0, x1, y, seed, upper=True):
    """A kitchen along the back wall: cupboards, a worktop with a sink, tiles, cupboards above."""
    r = random.Random(seed)
    front = paint(r.choice([0xb9b3a2, 0x7f8f86, 0x9a7f62]), rough=0.4, dirt=0.4)
    top = paint(0x77716a, "marble_01", 0.9, rough=0.3, dirt=0.3)
    tiles = paint(0xc3c6bd, "long_white_tiles", 0.9, rough=0.25, dirt=0.5)
    steel = paint(0x9b9d9c, rough=0.3, metal=0.9, dirt=0.2)
    n = max(1, round((x1 - x0) / 0.55))
    box((x0, y - 0.55, 0.08), (x1, y, 0.86), front)
    box((x0 - 0.02, y - 0.60, 0.86), (x1 + 0.02, y, 0.90), top)
    box((x0, y - 0.012, 0.90), (x1, y, 1.5), tiles)
    for k in range(n):
        a, b = x0 + (x1 - x0) * k / n, x0 + (x1 - x0) * (k + 1) / n
        box((a + 0.008, y - 0.57, 0.12), (b - 0.008, y - 0.55, 0.84), front, 0.004)
        box((b - 0.05, y - 0.585, 0.70), (b - 0.035, y - 0.57, 0.82), steel)
        if upper:
            box((a + 0.004, y - 0.33, 1.5), (b - 0.004, y, 2.15), front, 0.004)
            box((b - 0.05, y - 0.345, 1.54), (b - 0.035, y - 0.33, 1.66), steel)
    box((x0 + 0.2, y - 0.48, 0.895), (x0 + 0.72, y - 0.12, 0.905), steel)
    path([(x0 + 0.46, y - 0.08, 0.9), (x0 + 0.46, y - 0.08, 1.16), (x0 + 0.46, y - 0.2, 1.2), (x0 + 0.46, y - 0.24, 1.14)], 0.011, steel)


def room_sofa():
    shell(WALLS[0], ("herringbone_parquet", 0x6e543c))
    thing("B075X4R6CT", (1.45, DEEP - 0.62, 0), 0)
    thing("B07HSF58KC", (1.7, 2.2, 0.0), 0)
    thing("B075Z85VX9", (1.5, 2.35, 0), 0)
    thing("B07HK5HDPZ", (3.15, DEEP - 0.35, 0))
    lamp((3.15, DEEP - 0.35, 1.38), 26, 0.1)
    frame((0.6, 1.45), (0.62, 0.80), "strandgade")
    frame((1.5, 1.5), (0.95, 0.70), "island")
    frame((1.2, 1.4), (0.5, 0.65), "quill", "left")
    thing("potted_plant_01", (0.42, 0.75, 0))
    ring_light(1.8, 1.9, 60)
    shelf(3.28, 3.58, 1.0, 2.5, 0.0, 1.9, 5, 0x5c4632, 5)


def room_bed():
    shell(WALLS[3], ("herringbone_parquet", 0x6a5442))
    bed(0.35, 1.9, 1.45, 2.0, 0x8a6a66, seed=3)
    box((2.45, DEEP - 0.6, 0), (3.55, DEEP - 0.01, 2.12), paint(0x8d7a62, "smoked_walnut_veneer", 1.4, dirt=0.4), 0.01)
    box((2.995, DEEP - 0.612, 0.05), (3.0, DEEP - 0.6, 2.08), paint(0x2a2320, dirt=0))
    for x in (2.93, 3.05):
        rod((x, DEEP - 0.63, 0.95), (x, DEEP - 0.63, 1.12), 0.008, paint(0xb0a890, metal=1, rough=0.3, dirt=0))
    thing("B07B7JY9C5", (2.08, DEEP - 0.32, 0))
    thing("B07B4ZXKFQ", (2.08, DEEP - 0.32, 0.46), tall=0.5)
    lamp((2.08, DEEP - 0.36, 0.80), 16, 0.09)
    frame((0.55, 1.35), (0.95, 0.72), "moon")
    bulb(1.75, 1.5, 0.5, 46, "paper")
    thing("cardboard_box_01", (2.72, DEEP - 0.32, 2.13), 12)
    thing("B07SRSJW74", (3.42, 1.2, 0.95), 90, lean=78)


def room_kitchen():
    shell(WALLS[1], ("linoleum_brown", 0x85786a), 0x7d9a8c)
    counter(0.12, 2.35, DEEP, 4)
    thing("electric_stove", (2.62, DEEP - 0.34, 0))
    box((2.95, DEEP - 0.66, 0), (3.55, DEEP - 0.02, 1.72), paint(0xc4c4bc, rough=0.35, dirt=0.35), 0.03)
    box((2.945, DEEP - 0.668, 1.16), (3.555, DEEP - 0.66, 1.17), paint(0x2c2c2c, dirt=0))
    rod((3.03, DEEP - 0.70, 0.75), (3.03, DEEP - 0.70, 1.1), 0.012, paint(0x9a9a96, metal=1, rough=0.3, dirt=0))
    thing("vintage_microwave", (1.55, DEEP - 0.3, 0.9), tall=0.3)
    thing("vintage_electric_kettle", (1.05, DEEP - 0.3, 0.9))
    thing("pot_enamel_01", (2.55, DEEP - 0.4, 0.87))
    thing("wine_bottles_01", (2.0, DEEP - 0.2, 0.9))
    thing("modern_wooden_table" if (SOURCE / "clutter" / "modern_wooden_table").is_dir() else "chinese_tea_table", (1.5, 1.9, 0), tall=0.74)
    thing("metal_stool_01", (0.75, 1.75, 0), 20)
    thing("painted_wooden_stool", (2.35, 2.05, 0), -35)
    thing("wall_clock", (3.0, DEEP - 0.03, 2.0), 0)
    tube(1.2, 2.1, 2.4, 2.1, 80)
    clothes_line(0.3, 3.2, 0.75, 2.42, 7, 7)


def room_workshop():
    shell(WALLS[5], ("concrete_floor_worn_001", 0x8a8680), photo="concrete_wall_009")
    thing("worn_metal_rack", (0.62, DEEP - 0.36, 0))
    thing("worn_metal_rack", (1.6, DEEP - 0.36, 0))
    for k, (n, x, z) in enumerate([("cardboard_box_01", 0.5, 0.32), ("plastic_crate_02", 0.8, 0.95), ("metal_toolbox", 1.5, 0.95), ("oil_tin", 1.8, 0.95), ("plastic_crate_01", 1.45, 1.55), ("boombox", 0.6, 1.56), ("cardboard_box_01", 1.75, 0.32)]):
        thing(n, (x, DEEP - 0.36, z), 15 * (k % 3) - 12)
    thing("drill_press_01", (3.05, DEEP - 0.5, 0.82), -20)
    box((2.45, DEEP - 0.8, 0.74), (3.55, DEEP - 0.05, 0.82), paint(0x8d7657, "smoked_walnut_veneer", 1.0, dirt=0.6))
    for x, y in ((2.5, 3.45), (3.5, 3.45), (2.5, 4.1), (3.5, 4.1)):
        box((x - 0.03, y - 0.03, 0), (x + 0.03, y + 0.03, 0.74), paint(0x4b4f52, dirt=0.3))
    thing("portable_welding_cart", (0.55, 1.9, 0), 60)
    thing("tool_cart", (2.7, 1.7, 0), 25)
    thing("old_tyre", (3.4, 2.7, 0.3), 90, lean=80)
    bulb(1.7, 1.8, 0.65, 75, "tin")
    path([(1.7, 1.8, HIGH - 0.01), (0.9, 1.4, HIGH - 0.03), (0.05, 1.2, HIGH - 0.02), (0.02, 1.2, 1.2)], 0.007, paint(0x1a1a1a, dirt=0))


def room_hoard():
    shell(WALLS[4], ("linoleum_brown", 0x6d6154))
    r = random.Random(4)
    for row in range(3):
        for col in range(6):
            z = 0.0
            while z < 1.0 + 1.2 * r.random() - 0.25 * row:
                n = r.choice(["cardboard_box_01", "cardboard_box_01", "plastic_crate_02", "cardboard_box_01", "industrial_pastic_container"])
                thing(n, (0.35 + col * 0.58, DEEP - 0.35 - row * 0.62, z), r.uniform(-14, 14))
                z += {"cardboard_box_01": 0.34, "plastic_crate_02": 0.25}.get(n, 0.42)
    thing("trashbag", (0.5, 1.5, 0))
    thing("trashbag", (1.0, 1.35, 0), 130)
    thing("television_02", (2.9, 1.6, 0.5), 30)
    thing("wooden_crate_01", (2.9, 1.6, 0.1), 10, tall=0.4)
    bulb(1.9, 1.7, 0.35, 62)


def room_study():
    shell(WALLS[2], ("herringbone_parquet", 0x614a37))
    shelf(0.1, 2.1, DEEP - 0.3, DEEP - 0.01, 0.0, 2.3, 6, 0x5a4330, 9, 0.94)
    shelf(2.15, 3.5, DEEP - 0.3, DEEP - 0.01, 1.25, 2.3, 3, 0x5a4330, 10, 0.9)
    thing("metal_office_desk", (2.8, DEEP - 0.55, 0))
    screen(2.45, 2.98, DEEP - 0.42, 0.92, 1.25, 0x86b8e6, 2.0, 5)
    thing("B00IIFW2L4", (2.55, DEEP - 1.35, 0), 150)
    thing("B07HK68BTZ", (3.32, DEEP - 0.5, 0.76), -40, tall=0.42)
    lamp((3.2, DEEP - 0.62, 1.06), 7, 0.04)
    bulb(1.5, 1.7, 0.4, 60, "glass")
    frame((0.7, 1.35), (0.6, 0.78), "rembrandt", "left")
    frame((1.6, 1.3), (0.7, 0.9), "vanitas", "right")
    thing("B07HSM8NJB", (1.7, 1.9, 0.0), 0)


def room_empty():
    shell(WALLS[6], ("concrete_floor_worn_001", 0x928d84), photo="concrete_wall_009", ceiling=0xb5b1a8)
    door(0.5, color=0xa79f8e)
    thing("B07WSFZWBF", (2.5, 2.6, 0), 35)
    thing("wooden_bucket_02", (1.7, 2.2, 0))
    thing("cement_bag", (3.05, 3.7, 0), 20)
    thing("cement_bag", (2.95, 3.65, 0.16), -10)
    thing("wooden_broom", (3.5, 2.2, 0), 90, lean=-9)
    path([(1.9, 1.7, HIGH), (1.9, 1.7, HIGH - 0.55)], 0.006, paint(0x151515, dirt=0))
    bulb(1.9, 1.7, 0.6, 80)
    # Half of the paper has come off.
    for k, (x, w, z) in enumerate([(1.75, 0.52, 0.35), (2.3, 0.5, 0.9), (2.82, 0.52, 0.2)]):
        box((x, DEEP - 0.004, z), (x + w, DEEP, HIGH - 0.3), paint([0xb79f86, 0xb9a48a, 0xae977c][k], "painted_plaster_wall", 1.5, dirt=0.6))


def room_bunks():
    shell(WALLS[1], ("linoleum_brown", 0x7b7164), 0x6f8b94)
    steel = paint(0x4c5a66, rough=0.4, dirt=0.4)
    for x0 in (0.08, 2.52):
        for x in (x0, x0 + 1.0):
            for y in (1.9, 3.95):
                rod((x, y, 0), (x, y, 2.0), 0.022, steel)
        for z in (0.45, 1.45):
            for y in (1.9, 3.95):
                rod((x0, y, z), (x0 + 1.0, y, z), 0.018, steel)
            for x in (x0, x0 + 1.0):
                rod((x, 1.9, z), (x, 3.95, z), 0.018, steel)
                rod((x, 1.9, z + 0.34), (x, 3.0, z + 0.34), 0.012, steel)
            box((x0 + 0.03, 1.93, z), (x0 + 0.97, 3.92, z + 0.13), paint([0x9aa0a0, 0x8d7f70][z > 1], dirt=0.3), 0.03)
            o = ball((x0 + 0.5, 3.62, z + 0.18), 0.24, paint(0xbfbcb0, dirt=0.2, rough=0.9), 0.36)
            o.scale[1] = 0.6
            o = ball((x0 + 0.5, 2.6, z + 0.12), 0.46, paint([0x6a4a44, 0x4a5a72][int(x0 > 1) ^ int(z > 1)], "dirty_carpet", 0.7, dirt=0.2, rough=0.95), 0.32)
            o.scale[1] = 1.4
    clothes_line(0.2, 3.4, 1.15, 2.45, 21, 8)
    clothes_line(1.15, 2.45, 3.0, 2.35, 23, 3)
    thing("plastic_monobloc_chair_01", (1.8, 2.4, 0), 170)
    thing("long_life_food", (1.8, 3.7, 0))
    thing("B07B7JY9C5", (1.8, 3.92, 0))
    tube(1.2, 1.9, 2.4, 1.9, 75)


def room_dining():
    shell(WALLS[2], ("herringbone_parquet", 0x664b33))
    thing("vintage_cabinet_01", (1.25, DEEP - 0.36, 0))
    thing("B075Z85VX9", (1.8, 2.3, 0), tall=0.76)
    for x, y, t in ((1.0, 2.0, 100), (2.7, 2.5, -80), (1.7, 3.05, 0), (1.9, 1.55, 180)):
        thing("dining_chair_02", (x, y, 0), t)
    thing("ceramic_vase_01", (1.75, 2.3, 0.76))
    bulb(1.8, 2.25, 0.95, 60, "tin")
    lamp((1.8, 2.25, HIGH - 0.35), 9, 0.1)
    frame((2.65, 1.2), (0.62, 0.86), "fortune")
    thing("potted_plant_02", (3.2, DEEP - 0.5, 0))
    thing("mantel_clock_01", (1.25, DEEP - 0.4, 2.24))


def room_plants():
    shell(WALLS[6], ("concrete_floor_worn_001", 0x7d7a72), photo="concrete_wall_009")
    steel = paint(0x6d7276, rough=0.4, dirt=0.3)
    kinds = ["potted_plant_02", "calathea_orbifolia_01", "anthurium_botany_01", "fern_02", "pachira_aquatica_01", "potted_plant_01"]
    kinds = [k for k in kinds if any((SOURCE / f / k).is_dir() for f in ("clutter", "extras/models"))]
    r = random.Random(8)
    for y in (DEEP - 0.4, 2.35):
        for z in (0.35, 1.35):
            box((0.15, y - 0.25, z - 0.03), (3.45, y + 0.25, z), steel)
            for k in range(7):
                thing(r.choice(kinds), (0.4 + k * 0.46, y, z), r.uniform(0, 360), tall=r.uniform(0.35, 0.62))
            rod((0.2, y, z + 0.74), (3.4, y, z + 0.74), 0.016, shine(0xffffff, 9))
            panel((1.8, y, z + 0.72), (3.1, 0.12), 24)
        for x in (0.15, 1.8, 3.45):
            rod((x, y, 0), (x, y, 2.15), 0.018, steel)
    thing("watering_can_metal_01", (1.9, 1.3, 0), 60)
    thing("compost_bag_02", (3.0, 1.2, 0))


def room_clinic():
    shell(0xc9d0cf, ("long_white_tiles", 0xb9bfbd), 0x9fb4b4, photo="painted_plaster_wall")
    thing("BarberShopChair_01", (1.75, 2.5, 0), 25)
    thing("metal_tool_chest", (0.5, DEEP - 0.35, 0))
    counter(1.5, 3.4, DEEP, 12)
    thing("medical_box", (2.6, DEEP - 0.3, 0.9))
    thing("industrial_microscope", (3.0, DEEP - 0.3, 0.9))
    thing("chemistry_set", (2.0, DEEP - 0.3, 0.9), tall=0.36)
    thing("B07YPRSX86", (3.3, 2.6, 0))
    tube(0.8, 1.6, 2.0, 1.6, 60)
    tube(1.9, 2.8, 3.1, 2.8, 60)
    rod((2.6, 2.2, 0), (2.6, 2.2, 1.9), 0.02, paint(0xb8babb, metal=0.8, rough=0.3, dirt=0.1))
    rod((2.6, 2.2, 1.9), (1.95, 2.35, 2.05), 0.018, paint(0xb8babb, metal=0.8, rough=0.3, dirt=0.1))
    rod((1.9, 2.36, 2.02), (1.9, 2.36, 1.97), 0.16, shine(0xffffff, 6), 24)


def room_television():
    """Somebody has fallen asleep in front of it. All light comes from the screen."""
    shell(WALLS[0], ("herringbone_parquet", 0x5c4836))
    thing("B07HPQYW8L", (1.25, DEEP - 0.6, 0))
    frame((0.7, 1.5), (1.1, 0.75), "toledo")
    thing("B07B4VXXJC", (2.5, DEEP - 0.5, 0))
    thing("B07B4ZXKFQ", (2.5, DEEP - 0.5, 0.61), tall=0.45)
    screen(1.1, 2.5, 0.35, 0.72, 1.5, 0x7fb0ff, 3.0, 46, -1)
    box((0.9, 0.2, 0.0), (2.7, 0.55, 0.5), paint(0x3a2e26, "smoked_walnut_veneer", 1.0, dirt=0.3))
    door(2.7, color=0x8d8272)
    thing("B07HSLXH4F", (1.7, 2.2, 0))
    lamp((3.1, DEEP + 0.4, 1.4), 2, 0.1)


def room_shrine():
    shell(0xa9604c, ("herringbone_parquet", 0x4f3a2b), photo="painted_plaster_wall", ceiling=0x9a8878)
    thing("GothicCommode_01" if (SOURCE / "clutter" / "GothicCommode_01").is_dir() else "vintage_cabinet_01", (1.8, DEEP - 0.35, 0))
    red = shine(0xff5a30, 7)
    for x in (1.35, 2.25):
        rod((x, DEEP - 0.35, 1.0), (x, DEEP - 0.35, 1.1), 0.02, paint(0x9a7a30, metal=1, rough=0.3, dirt=0))
        ball((x, DEEP - 0.35, 1.14), 0.035, red, 1.6)
        lamp((x, DEEP - 0.45, 1.16), 7, 0.04, 0xff7a4a)
    thing("bronze_shark_statue" if (SOURCE / "clutter" / "bronze_shark_statue").is_dir() else "brass_vase_02", (1.8, DEEP - 0.35, 0.98), tall=0.4)
    frame((1.4, 1.65), (0.8, 0.62), "vanitas")
    thing("chinese_screen_panels", (0.55, 2.9, 0), 60, tall=1.8)
    thing("chinese_tea_table", (2.0, 2.2, 0))
    thing("tea_set_01", (2.0, 2.2, 0.5))
    bulb(1.8, 2.0, 0.5, 20, "paper")


def room_store():
    shell(0xaeb2ae, ("concrete_floor_worn_001", 0x85827c), photo="concrete_wall_009")
    for x in (0.55, 1.4, 2.25, 3.1):
        thing("B00NUS5GXA", (x, DEEP - 0.25, 0))
    r = random.Random(14)
    for x in (0.55, 1.4, 2.25, 3.1):
        for z in (0.12, 0.46, 0.80, 1.14, 1.50):
            n = r.choice(["cardboard_box_01", "plastic_crate_01", "book_encyclopedia_set_01", "industrial_pastic_container", "long_life_food", "metal_jerrycan"])
            thing(n, (x + r.uniform(-0.05, 0.05), DEEP - 0.27, z), r.uniform(-8, 8), tall=0.27)
    thing("hand_truck", (0.45, 2.0, 0), 70)
    thing("B07WGNT4GG", (2.8, 2.3, 0), -25)
    tube(1.1, 1.3, 2.5, 1.3, 62)
    tube(1.1, 2.9, 2.5, 2.9, 62)


def room_stairs(turn=1):
    """A landing: one flight goes up, one comes from below."""
    shell(0xaeb0a8, ("concrete_floor_worn_001", 0x85827c), 0x5f7a74, photo="concrete_wall_009")
    stone, iron = paint(0x8f8d86, "concrete_floor_worn_001", 1.4, dirt=0.5), paint(0x39474a, rough=0.4, dirt=0.4)
    flip = (lambda x: x) if turn > 0 else (lambda x: WIDE - x)
    n = 9
    for k in range(n):
        y0, z0 = 1.45 + k * 0.28, k * HIGH / 2 / n
        box((flip(1.9), y0, z0), (flip(3.55), y0 + 0.30, z0 + HIGH / 2 / n), stone)
        box((flip(0.05), y0, HIGH / 2 + (n - k - 1) * HIGH / 2 / n), (flip(1.75), y0 + 0.30, HIGH / 2 + (n - k) * HIGH / 2 / n), stone)
    for k in range(0, n + 1):
        y, z = 1.5 + k * 0.28, k * HIGH / 2 / n
        rod((flip(1.88), y, z), (flip(1.88), y, z + 0.95), 0.012, iron, 6)
    rod((flip(1.88), 1.45, 0.95), (flip(1.88), 1.45 + n * 0.28, 0.95 + HIGH / 2), 0.024, iron)
    tube(flip(1.2), 0.75, flip(2.4), 0.75, 90)
    box((flip(0.0), 0.9, 1.35), (flip(0.03), 1.25, 1.75), paint(0x9a2b22, dirt=0.3))


ROOMS = {
    "sofa": room_sofa, "bed": room_bed, "kitchen": room_kitchen, "workshop": room_workshop,
    "hoard": room_hoard, "study": room_study, "empty": room_empty, "bunks": room_bunks,
    "dining": room_dining, "plants": room_plants, "clinic": room_clinic, "store": room_store,
    "television": room_television, "shrine": room_shrine, "stairs-a": room_stairs, "stairs-b": lambda: room_stairs(-1),
}


def take_room(name, work):
    clear()
    KNOWN.clear()
    ROOMS[name]()
    # A trace of the night outside, so that nothing is quite black.
    panel((WIDE / 2, -1.2, HIGH * 0.7), (4, 3), 2.2, 0x8fa4d8, aim=(WIDE / 2, 3, 0.8))
    s = 256 if DRAFT else 512
    eye = (WIDE / 2, -REACH, HIGH / 2)
    # The opening fills the picture from edge to edge, whatever its shape.
    cam_angle = 2 * math.atan(WIDE / 2 / REACH)
    bpy.context.scene.render.pixel_aspect_x = 1
    shoot_stretched(f"room-{name}", work, (s, s), eye, (WIDE / 2, 0, HIGH / 2), cam_angle, WIDE / HIGH)


def shoot_stretched(name, work, size, eye, aim, angle, shape):
    """Like shoot, but the picture shows `shape` times as much width as height."""
    s = bpy.context.scene
    cam = bpy.data.cameras.new("eye")
    ob = bpy.data.objects.new("eye", cam)
    s.collection.objects.link(ob)
    ob.location = eye
    ob.rotation_euler = (Vector(aim) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
    cam.clip_start, cam.clip_end = 0.01, 100
    cam.sensor_fit = "HORIZONTAL"
    cam.angle_x = angle
    s.camera = ob
    s.render.resolution_x, s.render.resolution_y = size
    # Pixels wider than high.
    s.render.pixel_aspect_x, s.render.pixel_aspect_y = shape * size[1] / size[0], 1
    s.render.filepath = str(Path(work) / name)
    bpy.ops.render.render(write_still=True)


# --------------------------------------------------------------------------- corridors
# Open corridors along the front of old blocks. x runs along the house, y goes in from the
# parapet to the doors, z is up. PANES collects the glass of the kitchens: whether somebody is
# at home is decided in the game.

PANES = []


def writing(text, at, high, material, turn=0.0, font="DelaGothicOne-Regular.ttf", flat=True):
    """Painted or printed letters, `at` their middle. They stand upright and look out."""
    c = bpy.data.curves.new("text", "FONT")
    c.body, c.size, c.align_x, c.align_y = text, high, "CENTER", "CENTER"
    c.font = bpy.data.fonts.load(str(SOURCE / ("fonts" if font.startswith("Barlow") else "signs") / font), check_existing=True)
    c.extrude = 0.0006 if flat else 0.006
    o = bpy.data.objects.new("text", c)
    o.location, o.rotation_euler = at, (math.pi / 2, math.radians(turn), 0)
    c.materials.append(material)
    bpy.context.scene.collection.objects.link(o)


def gate(x, y, color, kind, r):
    """The front door of a flat, and the iron gate that everybody has before it."""
    w, h = 0.86, 2.04
    stone, leaf = paint(0x77746c, dirt=0.4), paint(color, "painted_plaster_wall", 1.4, rough=0.5, dirt=0.5, bump=0.2)
    iron = paint(r.choice([0x6f7674, 0x8b8a82, 0x4d5a58, 0x7c5a48]), rough=0.4, dirt=0.35, metal=0.3)
    for a, b in (((x - 0.09, y - 0.05, 0), (x, y + 0.01, h + 0.09)), ((x + w, y - 0.05, 0), (x + w + 0.09, y + 0.01, h + 0.09)), ((x - 0.09, y - 0.05, h), (x + w + 0.09, y + 0.01, h + 0.09))):
        box(a, b, stone, 0.006)
    box((x, y + 0.03, 0), (x + w, y + 0.06, h), leaf)
    for z0, z1 in ((0.15, 0.85), (1.0, 1.55), (1.65, 1.92)):
        box((x + 0.12, y + 0.02, z0), (x + w - 0.12, y + 0.032, z1), leaf, 0.006)
    # Above the door a small window with bars.
    if kind == "bars":
        for k in range(9):
            rod((x + 0.04 + k * 0.0975, y - 0.02, 0.05), (x + 0.04 + k * 0.0975, y - 0.02, h - 0.03), 0.008, iron, 6)
        for z in (0.06, 0.55, 1.05, 1.55, h - 0.04):
            box((x + 0.01, y - 0.03, z - 0.015), (x + w - 0.01, y - 0.012, z + 0.015), iron)
        box((x + 0.02, y - 0.028, 0.06), (x + w - 0.02, y - 0.016, 0.5), iron)
    elif kind == "fold":
        # A gate that folds up to the side like an accordion.
        n = 10
        for k in range(n + 1):
            q = x + 0.02 + (w - 0.04) * k / n
            box((q - 0.008, y - 0.035, 0.03), (q + 0.008, y - 0.015, h - 0.03), iron)
        for j in range(5):
            for k in range(n):
                a, b = x + 0.02 + (w - 0.04) * k / n, x + 0.02 + (w - 0.04) * (k + 1) / n
                z = 0.12 + j * 0.385
                rod((a, y - 0.037, z), (b, y - 0.037, z + 0.26), 0.005, iron, 5)
                rod((a, y - 0.034, z + 0.26), (b, y - 0.034, z), 0.005, iron, 5)
    elif kind == "steel":
        box((x + 0.01, y - 0.03, 0.02), (x + w - 0.01, y - 0.008, h - 0.02), iron, 0.004)
        for k in range(5):
            box((x + 0.1, y - 0.036, 1.12 + k * 0.13), (x + w - 0.1, y - 0.03, 1.2 + k * 0.13), paint(0x15171a, dirt=0))
        box((x + 0.1, y - 0.038, 0.2), (x + w - 0.1, y - 0.03, 0.95), iron, 0.01)
    lock = paint(0xb8a468, metal=1, rough=0.3, dirt=0)
    box((x + w - 0.10, y - 0.05, 0.98), (x + w - 0.045, y - 0.03, 1.16), lock, 0.004)
    # The number, a bell, and what brings luck.
    plate = paint(0xd9d6cc, rough=0.4, dirt=0.2)
    box((x + w / 2 - 0.09, y - 0.06, h + 0.12), (x + w / 2 + 0.09, y - 0.045, h + 0.22), plate)
    writing(str(r.randrange(1, 4) * 1000 + r.randrange(10, 60)), (x + w / 2, y - 0.062, h + 0.17), 0.075, paint(0x26231f, dirt=0), font="BarlowCondensed-Bold.ttf")
    box((x + w + 0.13, y - 0.02, 1.32), (x + w + 0.19, y, 1.42), plate, 0.004)
    red, gold = paint(0xa31d14, rough=0.8, dirt=0.25), paint(0xd2a240, rough=0.5, dirt=0)
    if r.random() < 0.55:
        for q in (x - 0.17, x + w + 0.10 if r.random() < 0.3 else x - 0.17):
            box((q - 0.055, y - 0.004, 0.95), (q + 0.055, y, 1.95), red)
            for k, c in enumerate("\u51fa\u5165\u5e73\u5b89"):
                writing(c, (q, y - 0.006, 1.84 - 0.22 * k), 0.085, gold)
    if r.random() < 0.6:
        o = box((-0.10, -0.002, -0.10), (0.10, 0.002, 0.10), red)
        o.rotation_euler, o.location = (0, math.radians(45 + r.uniform(-4, 4)), 0), (x + w / 2, y - 0.045, 1.62)
        writing("\u798f", (x + w / 2, y - 0.05, 1.62), 0.13, gold, 180 if r.random() < 0.5 else 0)


def kitchen_window(x0, x1, y, r):
    """The kitchen looks onto the corridor: frosted glass, bars, a fan in the wall."""
    z0, z1 = 1.12, 2.02
    alu, iron = paint(0x9a9c98, rough=0.35, metal=0.6, dirt=0.35), paint(0x5a5f5c, rough=0.4, dirt=0.4)
    stone = paint(0x7c796f, dirt=0.5)
    box((x0 - 0.06, y - 0.05, z0 - 0.07), (x1 + 0.06, y + 0.02, z0), stone)
    # The glass, with something standing behind it.
    glass = bpy.data.materials.new("glass")
    glass.use_nodes = True
    n, l = glass.node_tree.nodes, glass.node_tree.links
    e, noise, ramp = n.new("ShaderNodeEmission"), n.new("ShaderNodeTexNoise"), n.new("ShaderNodeMapRange")
    place = n.new("ShaderNodeNewGeometry")
    noise.inputs["Scale"].default_value = r.uniform(2.2, 4.0)
    noise.inputs["Detail"].default_value = 1.5
    l.new(place.outputs["Position"], noise.inputs["Vector"])
    l.new(noise.outputs[0], ramp.inputs[0])
    ramp.inputs[1].default_value, ramp.inputs[2].default_value = 0.35, 0.65
    ramp.inputs[3].default_value, ramp.inputs[4].default_value = 0.45, 1.35
    l.new(ramp.outputs[0], e.inputs[1])
    l.new(e.outputs[0], n["Material Output"].inputs[0])
    parts = 2 if x1 - x0 < 1.3 else 3
    for k in range(parts):
        a, b = x0 + (x1 - x0) * k / parts, x0 + (x1 - x0) * (k + 1) / parts
        o = mesh([(a, y + 0.03, z0), (b, y + 0.03, z0), (b, y + 0.03, z1), (a, y + 0.03, z1)], [(0, 1, 2, 3)], glass)
        PANES.append(o)
        for p, q in (((a, y + 0.005, z0), (a + 0.03, y + 0.028, z1)), ((b - 0.03, y + 0.005, z0), (b, y + 0.028, z1)), ((a, y + 0.005, z0), (b, y + 0.028, z0 + 0.035)), ((a, y + 0.005, z1 - 0.035), (b, y + 0.028, z1))):
            box(p, q, alu)
    # Bottles, pans and a sponge: dark shapes against the light.
    black = paint(0x16171a, dirt=0)
    q = x0 + 0.06
    while q < x1 - 0.1:
        if r.random() < 0.6:
            w, h = r.uniform(0.05, 0.12), r.uniform(0.08, 0.30)
            rod((q + w / 2, y + 0.024, z0 + 0.03), (q + w / 2, y + 0.024, z0 + 0.03 + h), w / 2, black, 8).scale[1] = 1
            q += w
        q += r.uniform(0.02, 0.14)
    for k in range(int((x1 - x0) / 0.11) + 1):
        rod((x0 + 0.02 + k * 0.11, y - 0.045, z0 - 0.02), (x0 + 0.02 + k * 0.11, y - 0.045, z1 + 0.02), 0.006, iron, 5)
    for z in (z0 + 0.02, (z0 + z1) / 2, z1 - 0.02):
        box((x0 - 0.02, y - 0.05, z - 0.01), (x1 + 0.02, y - 0.04, z + 0.01), iron)
    if r.random() < 0.6:
        # The fan, and the fat of thirty years below it.
        c = r.choice([x0 + 0.2, x1 - 0.2])
        box((c - 0.15, y - 0.06, z1 + 0.10), (c + 0.15, y, z1 + 0.40), paint(0x8a8880, dirt=0.6), 0.006)
        rod((c, y - 0.064, z1 + 0.25), (c, y - 0.058, z1 + 0.25), 0.12, black, 20)
        for k in range(5):
            a = k * math.tau / 5
            rod((c, y - 0.066, z1 + 0.25), (c + 0.11 * math.cos(a), y - 0.066, z1 + 0.25 + 0.11 * math.sin(a)), 0.012, paint(0x4a4a48, dirt=0), 5)


def bicycle(x, y, r):
    """It leans on the wall like all the others."""
    iron, black = paint(r.choice([0x7a2a22, 0x2f4a5e, 0x3a5a44, 0x9a968a]), rough=0.35, dirt=0.4), paint(0x15161a, dirt=0.2)
    steel = paint(0xa8a8a4, metal=1, rough=0.3, dirt=0.2)
    R, w = 0.33, 1.02
    for c in (x, x + w):
        for k in range(28):
            a, b = k * math.tau / 28, (k + 1) * math.tau / 28
            rod((c + R * math.cos(a), y, R + R * math.sin(a)), (c + R * math.cos(b), y, R + R * math.sin(b)), 0.016, black, 6)
        for k in range(12):
            a = k * math.tau / 12
            rod((c, y, R), (c + R * math.cos(a), y, R + R * math.sin(a)), 0.0022, steel, 4)
    seat, crank, head = (x + 0.28, y, 0.86), (x + 0.42, y, 0.30), (x + 0.86, y, 0.82)
    for a, b in ((seat, crank), (crank, head), (seat, head), ((x, y, R), crank), ((x, y, R), (x + 0.31, y, 0.76)), (head, (x + w, y, R)), (head, (x + 0.83, y, 1.0))):
        rod(a, b, 0.016, iron, 8)
    path([(x + 0.95, y - 0.24, 1.0), (x + 0.83, y - 0.06, 1.02), (x + 0.83, y + 0.06, 1.02), (x + 0.95, y + 0.24, 1.0)], 0.011, steel)
    box((x + 0.14, y - 0.07, 0.86), (x + 0.42, y + 0.07, 0.92), black, 0.03)
    box((x - 0.1, y - 0.09, 0.70), (x + 0.24, y + 0.09, 0.72), steel)
    if r.random() < 0.7:
        thing("plastic_crate_02", (x + 0.08, y, 0.72), 90, tall=0.22)


def meters(x, y, r, n=4):
    """Who has used how much electricity, behind small panes, and the cables of all of them."""
    tin = paint(0x7f8682, rough=0.45, dirt=0.5, metal=0.2)
    for k in range(n):
        q = x + k * 0.24
        z = 1.75 + 0.0 * k
        box((q, y - 0.13, z), (q + 0.20, y, z + 0.30), tin, 0.01)
        rod((q + 0.10, y - 0.135, z + 0.19), (q + 0.10, y - 0.128, z + 0.19), 0.062, paint(0xd8d4c4, rough=0.15, dirt=0), 18)
        box((q + 0.05, y - 0.137, z + 0.17), (q + 0.15, y - 0.135, z + 0.20), paint(0x1a1a1a, dirt=0))
        path([(q + 0.1, y - 0.04, z + 0.3), (q + 0.1 + r.uniform(-0.03, 0.03), y - 0.03, 2.4), (q + 0.1, y - 0.03, CEILING)], 0.010, paint(0x24262a, dirt=0))
        path([(q + 0.1, y - 0.04, z), (q + 0.1, y - 0.03, z - 0.18), (x - 0.06, y - 0.03, z - 0.2), (x - 0.06, y - 0.03, 0)], 0.008, paint(0x2a2c30, dirt=0))
    box((x - 0.05, y - 0.02, 1.68), (x + n * 0.24, y, 2.12), paint(0x6a5a48, "smoked_walnut_veneer", 1.0, dirt=0.6))


def corridor(seed, upper, lower, doors, lit=True, extra=()):
    r = random.Random(seed)
    PANES.clear()
    y = PASSAGE
    wall, half = paint(upper, "plastered_wall_04", 2.6, dirt=0.75), paint(lower, "plastered_wall_04", 2.2, dirt=0.7)
    # The wall has holes where the windows are, so it is built from pieces around them.
    holes = []
    for f in (0, 1):
        x = f * LONG / 2
        holes.append((x + 1.72, x + LONG / 2 - 0.42 - 0.35 * r.random()))
    cuts = [0.0] + [v for h in holes for v in h] + [LONG]
    for i in range(0, len(cuts), 2):
        for z0, z1, m, d in ((0, 1.16, half, 0.0), (1.16, CEILING, wall, 0.004)):
            box((cuts[i] - (1 if i == 0 else 0), y + d, z0), (cuts[i + 1] + (1 if i + 2 == len(cuts) else 0), y + 0.12, z1), m)
    for a, b in holes:
        box((a, y, 0), (b, y + 0.12, 1.12), half)
        box((a, y + 0.004, 2.02), (b, y + 0.12, CEILING), wall)
        kitchen_window(a, b, y, r)
    box((-1, y - 0.02, 0), (LONG + 1, y, 0.10), paint(0x4c4a46, dirt=0.5))
    box((-1, -0.3, -0.1), (LONG + 1, y + 0.2, 0), paint(0x7b7770, "concrete_floor_worn_001", 1.8, dirt=0.5, own=0.4))
    top = paint(0xb7b4aa, "concrete_wall_008", 2.2, dirt=0.85)
    box((-1, -0.3, CEILING), (LONG + 1, y + 0.2, CEILING + 0.1), top)
    # A beam at every second flat carries the floor above.
    for x in (0.0, LONG):
        box((x - 0.11, -0.3, CEILING - 0.26), (x + 0.11, y, CEILING), top)
    for f in (0, 1):
        gate(f * LONG / 2 + 0.42, y, doors[f][0], doors[f][1], r)
    # Pipes and cables run along under the ceiling, and nobody knows any more what most are for.
    grey, rust, dark = paint(0x8d8f88, rough=0.4, dirt=0.5), paint(0x7a5542, "corrugated_iron_02", 0.8, rough=0.7, dirt=0.4, own=0.4), paint(0x1d1f23, dirt=0)
    for q, z, rr, m in ((y - 0.07, 2.62, 0.035, grey), (y - 0.16, 2.66, 0.022, rust), (0.22, 2.69, 0.045, rust if seed % 2 else grey), (0.33, 2.71, 0.02, dark), (0.36, 2.725, 0.011, dark)):
        rod((-1, q, z), (LONG + 1, q, z), rr, m)
        for k in range(5):
            box((0.7 + k * 1.5, q - rr - 0.01, z - rr - 0.008), (0.73 + k * 1.5, q + rr + 0.01, CEILING), grey)
    x = r.choice([1.52, LONG / 2 + 1.52])
    rod((x, y - 0.06, 0), (x, y - 0.06, CEILING), 0.045, rust)
    rod((x, y - 0.06, 1.2), (x, y - 0.06, 1.28), 0.056, rust)
    for k in range(3):
        a = r.uniform(0.3, LONG - 0.3)
        path([(a, y - 0.02, CEILING), (a + r.uniform(-0.05, 0.05), y - 0.015, 2.35), (a + r.uniform(-0.2, 0.2), y - 0.012, r.uniform(1.9, 2.25))], 0.006, dark)
    for e in extra:
        e(r, y)
    mid = LONG / 2 + (0.3 * r.random() - 0.15)
    if lit:
        tube(mid - 0.6, PASSAGE * 0.45, mid + 0.6, PASSAGE * 0.45, 100, CEILING)
    else:
        tray = paint(0x9a988f, rough=0.4, dirt=0.5)
        box((mid - 0.6, PASSAGE * 0.45 - 0.05, CEILING - 0.055), (mid + 0.6, PASSAGE * 0.45 + 0.05, CEILING), tray)
        rod((mid - 0.57, PASSAGE * 0.45, CEILING - 0.085), (mid + 0.5, PASSAGE * 0.45, CEILING - 0.10), 0.014, paint(0xb8b8b4, rough=0.2, dirt=0.3))
        # Without a lamp of its own there is what comes in from outside.
        panel((LONG / 2, -3.2, 1.6), (9, 5), 430, aim=(LONG / 2, y, 1.4))


def washing(x0, x1, n):
    return lambda r, y: clothes_line_at(x0, x1, 0.42, 2.36, r, n)


def clothes_line_at(x0, x1, y, z, r, n):
    rod((x0, y, z), (x1, y, z), 0.012, paint(0xa8a8a2, rough=0.3, metal=0.8, dirt=0))
    colors = [0xb8b4aa, 0x7b4c48, 0x51647a, 0x9d8b5e, 0x3c4650, 0xa79a96, 0x65786a, 0xc9c4b6]
    for k in range(n):
        garment(x0 + 0.2 + (x1 - x0 - 0.4) * (k + 0.4 * r.random()) / n, y, z, r.uniform(0.36, 0.55), r.uniform(0.5, 0.95), r.choice(colors), r)


def stuff(*list_):
    def put(r, y):
        for name, x, d, z, turn, tall in list_:
            thing(name, (x, y - d, z), turn, tall=tall)
    return put


def cooler(x, z):
    def put(r, y):
        thing("exterior_aircon_unit", (x, y - 0.24, z), 0)
        for q in (x - 0.3, x + 0.3):
            box((q - 0.02, y - 0.45, z - 0.04), (q + 0.02, y, z), paint(0x6a5a4c, dirt=0.4))
        path([(x + 0.35, y - 0.1, z + 0.3), (x + 0.52, y - 0.05, z + 0.25), (x + 0.55, y - 0.04, 0.02)], 0.018, paint(0xb8b4a8, dirt=0.3))
    return put


CORRIDORS = [
    lambda: corridor(3, 0xb9bdb0, 0x4f7468, ((0x7a4a34, "fold"), (0x5f6f7a, "bars")), True, (washing(0.9, 3.1, 5), stuff(("plastic_monobloc_chair_01", 3.05, 0.35, 0, 10, None), ("potted_plant_02", 5.1, 0.3, 0, 0, None), ("korean_fire_extinguisher_01", 3.2, 0.14, 0.9, 0, 0.5)), lambda r, y: bicycle(5.35, y - 0.16, r))),
    lambda: corridor(8, 0xc4bda8, 0x7d4a3a, ((0x3f5c58, "steel"), (0x7c5a3c, "fold")), True, (lambda r, y: meters(3.02, y, r, 3), cooler(2.3, 2.16), stuff(("cardboard_box_01", 6.3, 0.3, 0, 8, None), ("cardboard_box_01", 6.28, 0.3, 0.34, -6, None), ("trashbag", 5.6, 0.3, 0, 40, None), ("propane_tank", 1.5, 0.3, 0, 0, 0.6)))),
    lambda: corridor(15, 0xa9b2b4, 0x44606e, ((0x8a7a62, "bars"), (0x6b2f28, "steel")), True, (lambda r, y: bicycle(1.6, y - 0.16, r), washing(4.3, 6.3, 4), stuff(("wooden_bookshelf_worn", 5.7, 0.2, 0, 0, 1.5), ("rubber_boots", 3.1, 0.3, 0, 0, None), ("potted_plant_01", 3.1, 0.35, 0, 0, 1.5)))),
    lambda: corridor(23, 0xbcb49c, 0x5c6a4a, ((0x4a4038, "fold"), (0x90826a, "fold")), True, (cooler(5.8, 2.14), lambda r, y: meters(1.42, y, r, 2), stuff(("B07TWQTVXL" if (SOURCE / "extras/models/B07TWQTVXL").is_dir() else "metal_stool_01", 2.4, 0.25, 0, 0, None), ("fern_02", 6.3, 0.25, 1.9, 0, 0.5), ("wooden_ladder", 3.1, 0.12, 0, 0, 2.1)))),
    lambda: corridor(31, 0xb0b0a4, 0x4a6a66, ((0x6e5a48, "steel"), (0x46565c, "bars")), False, (washing(0.6, 2.9, 5), lambda r, y: bicycle(5.0, y - 0.16, r), stuff(("cardboard_box_01", 3.0, 0.3, 0, 8, None)))),
    lambda: corridor(44, 0xbdb7a4, 0x70463a, ((0x5a4a3c, "fold"), (0x3c5650, "steel")), False, (cooler(2.4, 2.15), washing(3.9, 6.4, 5), stuff(("potted_plant_02", 3.05, 0.3, 0, 0, None), ("trashbag", 1.55, 0.3, 0, 0, None)))),
    lambda: corridor(52, 0xa8aeb0, 0x50606c, ((0x7a6248, "bars"), (0x6a4238, "fold")), False, (lambda r, y: meters(3.02, y, r, 3), cooler(5.7, 2.16), stuff(("wooden_ladder", 1.6, 0.12, 0, 0, 2.1), ("plastic_monobloc_chair_01", 6.2, 0.35, 0, 30, None)))),
    lambda: corridor(67, 0xb8b0a0, 0x566a50, ((0x46403a, "steel"), (0x7e6a50, "fold")), True, (washing(3.6, 5.2, 3), cooler(1.95 + 0.3, 2.15), stuff(("worn_metal_rack", 6.25, 0.3, 0, 0, 1.7), ("cardboard_box_01", 6.2, 0.3, 0.35, 10, None), ("wheelchair_01", 3.05, 0.4, 0, 60, None)))),
]


def take_corridor(k, work):
    clear()
    KNOWN.clear()
    CORRIDORS[k]()
    s = 512 if DRAFT else 1024
    wall_px, top_px = round(s * CEILING / LONG), round(s * PASSAGE / LONG)
    shoot(f"corridor-{k}-wall", work, (s, wall_px), (LONG / 2, -6, CEILING / 2), (LONG / 2, 0, CEILING / 2), ortho=LONG)
    # From below, with the outside at the upper edge: that is how it folds up.
    cam = shoot(f"corridor-{k}-top", work, (s, top_px), (LONG / 2, PASSAGE / 2, 2.12), (LONG / 2, PASSAGE / 2, 3), ortho=LONG, up="Y")
    # Where the glass is: the same picture once more, in which only the panes are see-through.
    for o in PANES:
        o.is_holdout = True
    bpy.context.scene.cycles.samples = 8
    bpy.context.scene.cycles.use_denoising = False
    shoot(f"corridor-{k}-mask", work, (s, wall_px), (LONG / 2, -6, CEILING / 2), (LONG / 2, 0, CEILING / 2), ortho=LONG)


# --------------------------------------------------------------------------- the rest is below


def main():
    args = sys.argv[sys.argv.index("--") + 1:]
    what, work, names = args[0], Path(args[1]), args[2:]
    work.mkdir(parents=True, exist_ok=True)
    if what == "render":
        for name in ROOMS:
            if any(f"room-{name}".startswith(n) for n in names) or not names:
                take_room(name, work)
        for k in range(len(CORRIDORS)):
            if any(f"corridor-{k}".startswith(n) for n in names) or not names:
                take_corridor(k, work)


if __name__ == "__main__":
    main()
