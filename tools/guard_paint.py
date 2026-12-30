"""Paint for armour and gear: what a surface is made of, and what years of use did to it.

A paint is a small network of Blender nodes, written here as arithmetic: `Net` wraps the
nodes so that `edge * 0.6 + n.noise(p, 40)` builds them. Every paint returns colour, roughness,
metal and a height in metres. Paint chips where edges stick out, dust lies where
nobody wipes, scratches run where things rub: that comes from the shape itself, by asking how
sharp an edge is and how much of the surroundings a place can see.

`bake` then turns all of it into three pictures (colour, finish, bumps), because the game
has neither the time nor the nodes to work it out for every pixel.
"""

import math
from pathlib import Path
import subprocess
import tempfile

import bpy
import numpy as np

FONT = Path(__file__).resolve().parents[1] / "assets/source/fonts/BarlowCondensed-Bold.ttf"


def rgb(code):
    """A colour like 0x2a2d30 as linear light."""
    c = np.array([code >> 16 & 255, code >> 8 & 255, code & 255]) / 255
    return tuple(c ** 2.2)


class S:
    """An output of a node that one can calculate with."""

    def __init__(self, net, socket):
        self.net, self.socket = net, socket

    def _do(self, what, other=None, third=None):
        return self.net.math(what, self, other, third)

    def __add__(self, o):
        return self._do("ADD", o)

    def __sub__(self, o):
        return self._do("SUBTRACT", o)

    def __rsub__(self, o):
        return self.net.math("SUBTRACT", o, self)

    def __mul__(self, o):
        return self._do("MULTIPLY", o)

    def __truediv__(self, o):
        return self._do("DIVIDE", o)

    __radd__, __rmul__ = __add__, __mul__

    def sin(self):
        return self._do("SINE")

    def abs(self):
        return self._do("ABSOLUTE")

    def max(self, o):
        return self._do("MAXIMUM", o)

    def min(self, o):
        return self._do("MINIMUM", o)

    def pow(self, o):
        return self._do("POWER", o)


class Net:
    """The nodes of one material."""

    def __init__(self, tree):
        self.tree = tree
        self.made = {}

    def node(self, kind, **props):
        n = self.tree.nodes.new(kind)
        for k, v in props.items():
            setattr(n, k, v)
        return n

    def put(self, socket, value):
        """Give an input a value or a line from another node."""
        if isinstance(value, S):
            self.tree.links.new(value.socket, socket)
        elif isinstance(value, (tuple, list, np.ndarray)):
            value = list(value)
            socket.default_value = value + [1.0] if len(value) == 3 and len(socket.default_value) == 4 else value
        elif value is not None:
            socket.default_value = value

    def math(self, what, a, b=None, c=None):
        n = self.node("ShaderNodeMath", operation=what)
        for i, v in enumerate((a, b, c)):
            if v is not None:
                self.put(n.inputs[i], v)
        return S(self, n.outputs[0])

    def once(self, key, make):
        if key not in self.made:
            self.made[key] = make()
        return self.made[key]

    # ---- where am I

    def place(self):
        """Position on the wearer, metres, in Blender's axes."""
        return self.once("place", lambda: S(self, self.node("ShaderNodeAttribute", attribute_name="home").outputs["Vector"]))

    def facing(self):
        """The normal in the space of the wearer."""
        def make():
            n = self.node("ShaderNodeVectorTransform", vector_type="NORMAL", convert_from="WORLD", convert_to="OBJECT")
            self.put(n.inputs[0], self.normal())
            return S(self, n.outputs[0])
        return self.once("facing", make)

    def normal(self):
        return self.once("normal", lambda: S(self, self.node("ShaderNodeNewGeometry").outputs["Normal"]))

    def parts(self, v):
        n = self.node("ShaderNodeSeparateXYZ")
        self.put(n.inputs[0], v)
        return [S(self, n.outputs[i]) for i in range(3)]

    def vector(self, x, y, z):
        n = self.node("ShaderNodeCombineXYZ")
        for i, v in enumerate((x, y, z)):
            self.put(n.inputs[i], v)
        return S(self, n.outputs[0])

    def vmath(self, what, a, b=None):
        n = self.node("ShaderNodeVectorMath", operation=what)
        self.put(n.inputs[0], a)
        if b is not None:
            self.put(n.inputs[1], b)
        return S(self, n.outputs["Value" if what in ("DOT_PRODUCT", "LENGTH", "DISTANCE") else "Vector"])

    def dot(self, a, b):
        return self.vmath("DOT_PRODUCT", a, b)

    def flow(self):
        """Metres along and across, from the shape."""
        def make():
            n = self.node("ShaderNodeUVMap", uv_map="flow")
            return self.parts(S(self, n.outputs[0]))
        return self.once("flow", make)

    # ---- patterns

    def noise(self, v, scale, detail=3.0, rough=0.55, warp=0.0):
        n = self.node("ShaderNodeTexNoise")
        self.put(n.inputs["Vector"], v)
        for k, x in (("Scale", scale), ("Detail", detail), ("Roughness", rough), ("Distortion", warp)):
            n.inputs[k].default_value = x
        return S(self, n.outputs[0])

    def cells(self, v, scale, feature="F1", random=1.0):
        n = self.node("ShaderNodeTexVoronoi", feature=feature)
        self.put(n.inputs["Vector"], v)
        n.inputs["Scale"].default_value = scale
        n.inputs["Randomness"].default_value = random
        return S(self, n.outputs["Distance"])

    def ramp(self, x, low, high):
        """0 below low, 1 above high, soft in between. Works backwards as well."""
        n = self.node("ShaderNodeMapRange", interpolation_type="SMOOTHSTEP", clamp=True)
        a, b, c, d = (low, high, 0, 1) if low < high else (high, low, 1, 0)
        for i, v in enumerate((x, a, b, c, d)):
            self.put(n.inputs[i], v)
        return S(self, n.outputs[0])

    def mix(self, a, b, t):
        """Numbers, or colours if a or b is one."""
        color = any(isinstance(v, (tuple, list)) or isinstance(v, S) and v.socket.type == "RGBA" for v in (a, b))
        n = self.node("ShaderNodeMix", data_type="RGBA" if color else "FLOAT", clamp_factor=True)
        i = (0, 6, 7, 2) if color else (0, 2, 3, 0)
        self.put(n.inputs[i[0]], t)
        self.put(n.inputs[i[1]], a)
        self.put(n.inputs[i[2]], b)
        return S(self, n.outputs[i[3]])

    def tint(self, color, by):
        """A colour times a number."""
        n = self.node("ShaderNodeMix", data_type="RGBA", blend_type="MULTIPLY", clamp_factor=False)
        n.inputs[0].default_value = 1.0
        self.put(n.inputs[6], color)
        c = self.node("ShaderNodeCombineColor")
        for i in range(3):
            self.put(c.inputs[i], by)
        self.tree.links.new(c.outputs[0], n.inputs[7])
        return S(self, n.outputs[2])

    # ---- what the shape knows

    def open(self, far=0.03, inside=False):
        """How much a place sees within `far` metres: 1 on a plain, less in corners."""
        def make():
            n = self.node("ShaderNodeAmbientOcclusion", samples=12, inside=inside, only_local=False)
            n.inputs["Distance"].default_value = far
            return S(self, n.outputs["AO"])
        return self.once(("open", far, inside), make)

    def round(self, radius):
        """The normal as if edges were rounded by this radius."""
        def make():
            n = self.node("ShaderNodeBevel", samples=6)
            n.inputs["Radius"].default_value = radius
            return S(self, n.outputs[0])
        return self.once(("round", radius), make)

    def edge(self, radius=0.004):
        """1 on edges that stick out, 0 elsewhere."""
        def make():
            bent = 1.0 - self.dot(self.round(radius), self.normal())
            return self.ramp(bent, 0.0, 0.10) * self.ramp(self.open(radius * 2.5), 0.45, 0.75)
        return self.once(("edge", radius), make)


# ------------------------------------------------------------------ the paints

def scratches(n, density=0.5, long=1.0):
    """Fine lines in three directions, here and there, some of them deep. 0 to 1."""
    p = n.place()
    total = None
    for i, (a, b, c) in enumerate(((1.0, 0.25, 0.15), (0.2, 1.0, -0.35), (-0.3, 0.45, 1.0))):
        way = np.array([a, b, c]) / math.sqrt(a * a + b * b + c * c)
        side = np.cross(way, (0.3, 0.2, 0.9))
        side /= np.linalg.norm(side)
        up = np.cross(way, side)
        # A little bent, or they look like rain.
        bend = (n.noise(p, 9.0, 1.0) - 0.5) * 0.006
        along, x, y = (n.dot(p, tuple(d)) for d in (way, side, up))
        q = n.vector(along * (9.0 / long), (x + bend) * 460.0, (y + bend) * 460.0)
        line = n.ramp(n.noise(q, 1.0, 0.0, 0.4), 0.815 - 0.03 * density, 0.870 - 0.03 * density)
        where = n.ramp(n.noise(p, 13.0 + 4 * i, 3.0, 0.65), 0.66 - 0.16 * density, 0.80 - 0.12 * density)
        total = line * where if total is None else total.max(line * where)
    return total


def grime(n, much=1.0, dust=(0.105, 0.094, 0.078)):
    """Where dirt lies: (share, colour). In corners, and on what looks up."""
    p = n.place()
    cloud = n.noise(p, 9.0, 5.0, 0.65)
    fine = n.noise(p, 60.0, 4.0, 0.6)
    _, _, up = n.parts(n.normal())
    corner = n.ramp(n.open(0.022), 0.92, 0.35)
    top = n.ramp(up, 0.35, 1.0) * n.ramp(cloud, 0.35, 0.75) * 0.55
    share = (corner * (0.35 + fine * 0.9) + top * (0.4 + fine)) * much
    return share.min(0.92), dust


def streaks(n):
    """Rain that ran down and dried: 0 to 1."""
    x, y, z = n.parts(n.place())
    q = n.vector(x * 85.0, y * 85.0, z * 5.0)
    return n.ramp(n.noise(q, 1.0, 3.0, 0.6), 0.50, 0.72) * n.ramp(n.noise(n.place(), 11.0, 2.0), 0.4, 0.65)


def coated(n, color=0x2b2e31, wear=0.5, dirt=0.7, under="metal", rough=0.56, scratch=0.6, grain=1.0, seams=(), stain=0.0, age=0.0):
    """Hard plates with a matt coat: chipped along the edges, scratched, dusty. `seams` are
    grooves between panels, ("u" or "v", metres); `stain` lets rust and soot run down. `age`
    is for what has hung outside for years: flakes off in the middle of a surface, rust that
    creeps out from under the paint and runs down, patches bleached by the sun."""
    p = n.place()
    big, mid = n.noise(p, 5.0, 4.0, 0.6), n.noise(p, 42.0, 5.0, 0.68)
    tiny = n.noise(p, 850.0, 1.0)
    edge, near = n.edge(0.0028), n.edge(0.0075)
    lines = scratches(n, scratch)
    chip = n.ramp(edge * (0.50 + wear * 0.8) + near * (0.10 + wear * 0.35) + (mid - 0.5) * 1.5 + (big - 0.5) * 0.9, 0.72, 0.80)
    rub = n.ramp(near * (0.7 + wear) + (mid - 0.5) * 0.9, 0.30, 0.95)     # polished before it chips
    if age:
        x, y, z = n.parts(p)
        flock = n.ramp(n.noise(p, 8.0, 3.0, 0.6) + near * 0.10, 0.50, 0.62)
        flake = n.noise(p, 105.0, 6.0, 0.72) + near * 0.10 + (flock - 1.0) * 0.16
        chip = chip.max(n.ramp(flake, 0.655, 0.672) * min(1.0, age * 1.3))
        drip = n.ramp(n.noise(n.vector(x * 74.0, y * 74.0, z * 3.4), 1.0, 4.0, 0.62), 0.50, 0.74) * n.ramp(n.noise(n.vector(x * 10.0, y * 10.0, z * 3.0), 1.0, 3.0), 0.46, 0.60)
        rust = ((n.ramp(flake, 0.585, 0.668) + n.ramp(edge + near * 0.4 + (mid - 0.5) * 1.6, 0.55, 0.95) * 0.7) * n.ramp(big, 0.36, 0.58) * 0.9 + drip * 0.62).min(1.0) * age
        big = 0.5 + (big - 0.5) * (1.0 + age * 1.1)
    base = n.tint(rgb(color), 0.74 + big * 0.34 + mid * 0.18)
    base = n.mix(base, n.tint(rgb(color), 1.75), rub * 0.45)
    bare = {"metal": rgb(0x9b9c99), "resin": rgb(0x5d564a), "primer": rgb(0x6e6a63), "dark": rgb(0x15171a)}[under]
    base = n.mix(base, n.tint(bare, 0.6 + mid * 0.7), (chip * 0.95 + lines * 0.38).min(1.0))
    share, dust = grime(n, dirt)
    run = streaks(n)
    if age:
        base = n.mix(base, n.tint((0.150, 0.058, 0.021), 0.35 + mid * 1.1 + (tiny - 0.5) * 0.4), rust * 0.86)
    base = n.mix(base, dust, share * 0.72)
    base = n.tint(base, 1.0 - run * 0.16)
    shine = rough + (mid - 0.5) * 0.22 + (big - 0.5) * 0.16 - rub * 0.14 + run * 0.08
    shine = n.mix(shine, 0.36 if under == "metal" else 0.62, chip)
    shine = n.mix(shine, 0.88, share * 0.8)
    metal = chip * (0.9 if under == "metal" else 0.0)
    if age:
        shine = n.mix(shine, 0.86, rust * 0.8)
        metal = metal * (1.0 - rust * 0.85)
    height = (tiny - 0.5) * (0.00005 * grain) + (n.noise(p, 22.0, 1.0) - 0.5) * 0.0007 - chip * 0.00022 - lines * 0.00006
    if stain:
        x, y, z = n.parts(p)
        drop = n.noise(n.vector(x * 46.0, y * 46.0, z * 3.2), 1.0, 4.0, 0.62)
        soot = (n.ramp(drop + (big - 0.5) * 0.5, 0.52, 0.80) * 0.75 + n.ramp(n.noise(p, 17.0, 5.0, 0.7), 0.56, 0.78) * 0.55).min(1.0) * stain
        base = n.mix(base, (0.060, 0.047, 0.034), soot * 0.62)
        shine = shine + soot * 0.12
    if seams:
        u, v = n.flow()[:2]
        cut = None
        for way, where in seams:
            d = ((u if way == "u" else v) - where).abs()
            k = n.ramp(d, 0.0011, 0.0004)
            cut = k if cut is None else cut.max(k)
            near = n.ramp(d, 0.007, 0.0) * n.ramp(mid, 0.35, 0.7)
            base = n.mix(base, (0.045, 0.038, 0.030), near * 0.45 * dirt)
        base = n.mix(base, (0.006, 0.006, 0.006), cut * 0.92)
        height = height - cut * 0.0009
    return base, shine, metal, height


def steel(n, color=0x33353a, wear=0.6, dirt=0.4, rough=0.40, bright=0x8f9294):
    """Dark, oiled weapon steel that shines through at the edges."""
    p = n.place()
    big, mid = n.noise(p, 7.0, 4.0, 0.6), n.noise(p, 70.0, 5.0, 0.7)
    edge = n.edge(0.0030)
    rub = n.ramp(edge * (0.60 + wear) + (mid - 0.5) * 1.1 + (big - 0.5) * 0.7, 0.35, 0.80)
    lines = scratches(n, 0.65, 0.7)
    base = n.tint(rgb(color), 0.72 + big * 0.55)
    base = n.mix(base, n.tint(rgb(bright), 0.7 + mid * 0.6), (rub * 0.85 + lines * 0.4).min(1.0))
    share, dust = grime(n, dirt)
    base = n.mix(base, dust, share * 0.6)
    shine = rough + (mid - 0.5) * 0.24 + (big - 0.5) * 0.22 - rub * 0.08
    shine = n.mix(shine, 0.85, share * 0.85)
    metal = (1.0 - share * 0.8) * 0.94
    height = (n.noise(p, 700.0, 1.0) - 0.5) * 0.00003 - lines * 0.00004
    return base, shine, metal, height


def polymer(n, color=0x1b1c1f, wear=0.5, dirt=0.7, rough=0.60, pebble=1.0):
    """Moulded plastic with a fine leather grain: grips, housings, buckles."""
    p = n.place()
    big, mid = n.noise(p, 6.0, 4.0, 0.6), n.noise(p, 55.0, 4.0, 0.65)
    bump = n.cells(p, 640.0)
    edge = n.edge(0.0032)
    rub = n.ramp(edge * (0.50 + wear) + (mid - 0.5) * 0.9 + (big - 0.5) * 0.4, 0.35, 0.9)
    lines = scratches(n, 0.45, 0.6)
    base = n.tint(rgb(color), 0.8 + big * 0.3 + mid * 0.15)
    base = n.mix(base, n.tint((0.16, 0.16, 0.165), 0.7 + mid * 0.6), (rub * 0.42 + lines * 0.35).min(1.0))
    share, dust = grime(n, dirt)
    base = n.mix(base, dust, share * 0.65)
    shine = n.mix(rough + (mid - 0.5) * 0.2 + rub * -0.12, 0.88, share * 0.8)
    height = (bump - 0.4) * (0.00007 * pebble) - lines * 0.00005 + (n.noise(p, 25.0, 1.0) - 0.5) * 0.0003
    return base, shine, 0.0, height


def rubber(n, color=0x131416, wear=0.5, dirt=0.9, rough=0.72, ribs=0.0):
    """Black rubber gone grey where it bends and where hands were."""
    p = n.place()
    big, mid = n.noise(p, 8.0, 5.0, 0.65), n.noise(p, 65.0, 4.0, 0.6)
    edge = n.edge(0.003)
    bloom = n.ramp(big + (mid - 0.5) * 0.5, 0.42, 0.78)
    base = n.tint(rgb(color), 0.85 + mid * 0.3)
    base = n.mix(base, (0.038, 0.038, 0.040), (bloom * 0.55 + edge * wear * 0.7).min(1.0))
    share, dust = grime(n, dirt)
    base = n.mix(base, dust, share * 0.6)
    shine = n.mix(rough + (mid - 0.5) * 0.18 - bloom * 0.10, 0.90, share * 0.7)
    height = (n.noise(p, 420.0, 2.0) - 0.5) * 0.00006 + (n.noise(p, 30.0, 2.0) - 0.5) * 0.0005
    if ribs:
        u, _ = n.flow()[:2]
        height = height + (u * (math.tau / ribs)).sin() * (ribs * 0.12)
    return base, shine, 0.0, height


def webbing(n, color=0x202224, dirt=0.9):
    """Woven nylon band: ribs across, stitches along both edges, fluff where it is old."""
    u, v = n.flow()[:2]
    p = n.place()
    big, mid = n.noise(p, 12.0, 4.0, 0.6), n.noise(p, 150.0, 3.0, 0.6)
    rib = (u * (math.tau / 0.0021)).sin() * 0.5 + 0.5
    warp = (v * (math.tau / 0.0030)).sin() * 0.5 + 0.5
    base = n.tint(rgb(color), 0.62 + rib * 0.42 + warp * 0.12 + big * 0.25)
    worn = n.ramp(n.edge(0.0016) + (mid - 0.5) * 0.9, 0.35, 0.9)
    base = n.mix(base, (0.075, 0.074, 0.070), worn * 0.45)
    share, dust = grime(n, dirt)
    base = n.mix(base, dust, share * 0.55)
    height = rib * 0.00022 + warp * 0.00010 + (mid - 0.5) * 0.00012
    return base, n.mix(0.86 + (mid - 0.5) * 0.12, 0.95, share), 0.0, height


def cordura(n, color=0x1f2123, dirt=0.9, fold=1.0, weave=0.0021, hems=(), mud=None):
    """Coarse cloth of packs and pads, with folds and a visible weave. `hems` are lines where it
    is folded over and stitched, ("u" or "v", metres); `mud` says up to which v it dragged
    through the wet and dried again."""
    u, v = n.flow()[:2]
    p = n.place()
    big, mid = n.noise(p, 10.0, 4.0, 0.6), n.noise(p, 120.0, 3.0, 0.6)
    a = (u * (math.tau / weave)).sin()
    b = (v * (math.tau / weave)).sin()
    knit = (a * b) * 0.5 + 0.5
    soft = n.noise(p, 17.0, 3.0, 0.5, 0.6)
    base = n.tint(rgb(color), 0.66 + knit * 0.30 + soft * 0.35)
    worn = n.ramp(n.edge(0.005) + (mid - 0.5) * 0.8, 0.40, 1.0)
    base = n.mix(base, (0.085, 0.083, 0.078), worn * 0.40)
    share, dust = grime(n, dirt)
    base = n.mix(base, dust, share * 0.6)
    height = knit * 0.00016 + (soft - 0.5) * (0.0030 * fold) + (mid - 0.5) * 0.0001
    if mud:
        edge = v + (big - 0.5) * 0.09 + (n.noise(p, 40.0, 4.0, 0.65) - 0.5) * 0.03
        wet = n.ramp(edge, mud, mud * 0.55)
        rim = n.ramp((edge - mud).abs(), 0.006, 0.0)
        base = n.mix(base, (0.040, 0.034, 0.027), wet * (0.35 + mid * 0.5))
        base = n.mix(base, (0.150, 0.140, 0.120), rim * 0.30)
        spots = n.ramp(n.cells(p, 150.0), 0.22, 0.12) * n.ramp(n.noise(p, 14.0, 2.0), 0.50, 0.62)
        base = n.mix(base, (0.110, 0.098, 0.080), spots * 0.6)
    for way, where in hems:
        d, along = ((u - where).abs(), v) if way == "u" else ((v - where).abs(), u)
        line = n.ramp(d, 0.0016, 0.0005)
        stitch = line * n.ramp((along * (math.tau / 0.0046)).sin(), -0.1, 0.5)
        near = n.ramp(d, 0.010, 0.0)
        base = n.tint(base, 1.0 - near * 0.35 + stitch * 0.9)
        height = height - near * 0.0005 + stitch * 0.0004
    return base, n.mix(0.92, 0.97, share), 0.0, height


def leather(n, color=0x1d1510, dirt=0.9, rough=0.55):
    """Straps of old leather: cracked, dark at the edges, shiny where they rub."""
    p = n.place()
    big, mid = n.noise(p, 9.0, 5.0, 0.65), n.noise(p, 90.0, 4.0, 0.65)
    crack = n.cells(p, 760.0, "DISTANCE_TO_EDGE")
    x, y, z = n.parts(p)
    crease = n.ramp((n.noise(n.vector(x * 30.0, y * 30.0, z * 30.0), 1.0, 3.0, 0.6, 1.4) - 0.5).abs(), 0.030, 0.0)
    edge = n.edge(0.003)
    rub = n.ramp(edge + (mid - 0.5), 0.35, 0.95)
    base = n.tint(rgb(color), 0.55 + big * 0.7 + mid * 0.2)
    base = n.mix(base, n.tint(rgb(0x5e4a38), 0.5 + mid * 0.6), rub * 0.34)
    stain = n.ramp(n.noise(p, 13.0, 5.0, 0.7), 0.50, 0.72)
    base = n.mix(base, (0.012, 0.010, 0.009), stain * 0.65)
    base = n.tint(base, (0.78 + n.ramp(crack, 0.0, 0.10) * 0.22) * (1.0 - crease * 0.10))
    share, dust = grime(n, dirt)
    base = n.mix(base, dust, share * 0.55)
    height = n.ramp(crack, 0.0, 0.14) * 0.00006 + (n.noise(p, 28.0, 2.0) - 0.5) * 0.0012 - crease * 0.00010
    return base, n.mix(rough + 0.08 + (mid - 0.5) * 0.30 + stain * 0.12 - rub * 0.10, 0.94, share), 0.0, height


def glass(n, color=0x0a0b0d, dirt=1.0):
    """The dirt on a visor: smears, dust at the rim, scratches. What it mirrors is up to actor.frag."""
    p = n.place()
    big, mid = n.noise(p, 11.0, 4.0, 0.6, 1.2), n.noise(p, 90.0, 4.0, 0.7)
    lines = scratches(n, 0.55, 0.6)
    rim = n.ramp(n.open(0.018), 0.95, 0.55)
    smear = n.ramp(big + (mid - 0.5) * 0.35, 0.52, 0.80) * 0.5
    spots = n.ramp(n.cells(p, 190.0), 0.20, 0.10) * n.ramp(n.noise(p, 21.0, 2.0), 0.52, 0.62)
    share = (rim * (0.4 + mid) + smear * 0.35 + spots * 0.5 + lines * 0.55).min(1.0) * dirt
    base = n.mix(rgb(color), (0.10, 0.095, 0.085), share * 0.55)
    return base, 0.07 + share * 0.45 + smear * 0.08, 0.0, lines * -0.00003


def carbon(n, color=0x141518, dirt=0.6, wear=0.5):
    """Woven carbon under a clear lacquer that has seen a few things."""
    u, v = n.flow()[:2]
    p = n.place()
    mid = n.noise(p, 90.0, 4.0, 0.65)
    k = math.tau / 0.0052
    a, b = (u * k).sin(), (v * k).sin()
    over = n.ramp(a * b, -0.15, 0.15)
    thread = (u * (k * 5)).sin() * over + (v * (k * 5)).sin() * (1.0 - over)
    base = n.tint(rgb(color), 0.55 + over * 0.75 + thread * 0.12)
    lines = scratches(n, wear, 0.6)
    base = n.mix(base, (0.16, 0.16, 0.16), lines * 0.6)
    share, dust = grime(n, dirt)
    base = n.mix(base, dust, share * 0.5)
    return base, n.mix(0.30 + (mid - 0.5) * 0.12 + over * 0.08 + lines * 0.3, 0.85, share), 0.0, thread * 0.000012 - lines * 0.00004


def china(n, color=0xd6d1c4, dirt=0.6, back=None):
    """Glazed porcelain with hairline cracks that took up dirt. What faces the point `back` is
    lined with black cloth."""
    p = n.place()
    big, mid = n.noise(p, 6.0, 4.0, 0.6), n.noise(p, 80.0, 4.0, 0.7)
    warp = n.noise(p, 16.0, 3.0, 0.6, 1.0)
    crack = n.cells(n.vmath("ADD", p, n.vector(warp * 0.03, warp * 0.02, warp * 0.025)), 34.0, "DISTANCE_TO_EDGE")
    line = n.ramp(crack, 0.022, 0.0) * n.ramp(n.noise(p, 13.0, 2.0), 0.42, 0.60)
    base = n.tint(rgb(color), 0.88 + big * 0.16)
    base = n.mix(base, (0.055, 0.042, 0.030), line * 0.75)
    share, dust = grime(n, dirt)
    base = n.mix(base, (0.10, 0.075, 0.050), share * 0.55)
    # Years of hands and rain: a yellow veil below, dull patches.
    veil_ = n.ramp(n.noise(p, 24.0, 5.0, 0.7), 0.48, 0.74) * 0.5 + streaks(n) * 0.35
    base = n.mix(base, n.tint(rgb(0x7d6a48), 0.7 + mid * 0.6), veil_ * 0.55)
    shine = 0.16 + share * 0.45 + (mid - 0.5) * 0.06 + line * 0.2 + veil_ * 0.22
    if back:
        G = lambda a: (float(a[0]), float(-a[2]), float(a[1]))
        way = n.vmath("SUBTRACT", p, G(back))
        inner = n.ramp(n.dot(n.normal(), n.vmath("NORMALIZE", way)), 0.0, -0.15)
        base, shine = n.mix(base, (0.010, 0.010, 0.011), inner), n.mix(shine, 0.95, inner)
    return base, shine, 0.0, line * -0.00008


PAINTS = {f.__name__: f for f in (coated, steel, polymer, rubber, webbing, cordura, leather, glass, china, carbon)}


# ------------------------------------------------------------------ letters

def words(text, height=220, spacing=6):
    """A picture of a text, white on black, and how wide it is compared with its height."""
    path = Path(tempfile.gettempdir()) / f"null-words-{abs(hash((text, height)))}.png"
    subprocess.run(["magick", "-background", "black", "-fill", "white", "-font", str(FONT), "-pointsize", str(height),
                    "-kerning", str(spacing), f"label:{text}", "-trim", "+repage", "-bordercolor", "black", "-border", "6",
                    "-alpha", "off", str(path)], check=True)
    image = bpy.data.images.load(str(path))
    image.colorspace_settings.name = "Non-Color"
    return image, image.size[0] / image.size[1]


def stencil(n, base, shine, sign):
    """Put a painted sign on a surface: (text, middle, axes as rows, height in metres, colour, wear).
    Everything is given in game space."""
    text, at, axes, high, color, wear = sign
    image, ratio = words(text)
    G = lambda a: (float(a[0]), float(-a[2]), float(a[1]))
    d = n.vmath("SUBTRACT", n.place(), G(at))
    # Seen from outside, the letters run against +X of the frame.
    x = n.dot(d, G(np.asarray(axes[0]))) / (high * ratio) + 0.5
    y = n.dot(d, G(np.asarray(axes[1]))) / high + 0.5
    t = n.node("ShaderNodeTexImage", image=image, extension="CLIP", interpolation="Cubic")
    n.put(t.inputs[0], n.vector(x, y, 0.0))
    mask = S(n, t.outputs[0])
    near = n.ramp(n.dot(d, G(np.asarray(axes[2]))).abs(), 0.03, 0.02)
    faces = n.ramp(n.dot(n.facing(), G(np.asarray(axes[2]))), 0.2, 0.4)
    p = n.place()
    old = n.ramp(n.noise(p, 130.0, 4.0, 0.7) + (n.noise(p, 18.0, 2.0) - 0.5) * 0.8, 0.17 + 0.34 * wear, 0.30 + 0.34 * wear)
    share = n.ramp(mask * 1.0, 0.35, 0.65) * near * faces * old * 0.88
    return n.mix(base, rgb(color), share), n.mix(shine, 0.66, share)


# ------------------------------------------------------------------ materials

def material(paint, signs=()):
    """A Blender material for a paint: a name, or (name, options). It has four ends to choose from."""
    name, how = (paint, {}) if isinstance(paint, str) else paint
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    tree = mat.node_tree
    tree.nodes.clear()
    n = Net(tree)
    base, shine, metal, height = PAINTS[name](n, **how)
    for sign in signs:
        base, shine = stencil(n, base, shine, sign)
    bump = n.node("ShaderNodeBump")
    bump.inputs["Strength"].default_value = 1.0
    bump.inputs["Distance"].default_value = 1.0
    n.put(bump.inputs["Height"], height)
    n.put(bump.inputs["Normal"], n.round(0.0011))
    out = n.node("ShaderNodeOutputMaterial", name="end")
    look = n.node("ShaderNodeBsdfPrincipled", name="look")
    n.put(look.inputs["Base Color"], base)
    n.put(look.inputs["Roughness"], shine)
    n.put(look.inputs["Metallic"], metal)
    tree.links.new(bump.outputs[0], look.inputs["Normal"])
    paint_ = n.node("ShaderNodeEmission", name="color")
    n.put(paint_.inputs[0], base)
    finish = n.node("ShaderNodeEmission", name="finish")
    c = n.node("ShaderNodeCombineColor")
    n.put(c.inputs[0], shine)
    n.put(c.inputs[1], metal)
    n.put(c.inputs[2], n.open(0.07))
    tree.links.new(c.outputs[0], finish.inputs[0])
    n.node("ShaderNodeTexImage", name="target")
    tree.links.new(look.outputs[0], out.inputs[0])
    return mat


def end(mat, which):
    """Choose what a material sends out: "look", "color" or "finish"."""
    tree = mat.node_tree
    tree.links.new(tree.nodes[which].outputs[0], tree.nodes["end"].inputs[0])


def bake(ob, size, samples):
    """Three pictures of an object over its texture coordinates "paint": colour, finish
    (roughness, metal, openness) and bumps, each size by size, top row first."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.use_denoising = False
    scene.render.bake.margin = 5
    scene.render.bake.margin_type = "EXTEND"
    out = []
    bpy.ops.object.select_all(action="DESELECT")
    ob.select_set(True)
    ob.data.uv_layers.active = ob.data.uv_layers["paint"]
    bpy.context.view_layer.objects.active = ob
    for which, kind, count in (("color", "EMIT", samples), ("finish", "EMIT", samples), ("look", "NORMAL", max(4, samples // 2))):
        image = bpy.data.images.new(which, size, size, float_buffer=True, is_data=True)
        for m in ob.data.materials:
            end(m, which)
            node = m.node_tree.nodes["target"]
            node.image = image
            m.node_tree.nodes.active = node
        scene.cycles.samples = count
        bpy.ops.object.bake(type=kind, margin=5, use_clear=True, uv_layer="paint")
        px = np.empty(size * size * 4, np.float32)
        image.pixels.foreach_get(px)
        out.append(px.reshape(size, size, 4)[::-1, :, :3].copy())
        bpy.data.images.remove(image)
    return out
