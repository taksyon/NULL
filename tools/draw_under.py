"""Draw what is written, glued, sprayed and spilled below the street: five sheets of pictures.

    python3 tools/draw_under.py FOLDER_WITH_FONTS [MORE FOLDERS]

Everything here is our own work: enamel signs and the map of a railway that never was, posters
on top of posters, a name on a train, a child's chalk, and the marks that water, oil and smoke
leave. The typefaces (Barlow Condensed, Liberation) are open and only needed for drawing. The
finished sheets are in assets/extras/textures and part of the repository, so this tool does not
have to run again unless a picture changes. assets/extras/under.json cuts them up.
"""
import math
import os
import random
import subprocess
import sys
import tempfile
import threading
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "assets" / "extras" / "textures"
BOLD, MEDIUM, SANS, MONO, SERIF = "Barlow Condensed", "Barlow Condensed Medium", "Liberation Sans", "Liberation Mono", "Liberation Serif"
WORK, ENV = None, None
# Two copies of Inkscape that start at the same moment bring each other down.
ONE_AT_A_TIME = threading.Lock()


def magick(*args):
    subprocess.run(["magick", *map(str, args)], check=True, env=ENV)


def text(x, y, size, words, colour, font=BOLD, anchor="middle", weight="bold", extra=""):
    extra = extra.replace('textLength=', 'lengthAdjust="spacingAndGlyphs" textLength=')
    return (f'<text x="{x}" y="{y}" font-family="{font}" font-weight="{weight}" font-size="{size}" fill="{colour}" '
            f'text-anchor="{anchor}" {extra}>{words}</text>')


def by_hand(x, y, size, words, colour, seed=1, thick=0.09, font=MEDIUM):
    """Capitals with a broad pen: every letter stands a little differently."""
    dice, out = random.Random(seed), ""
    for c in words:
        if c != " ":
            t = f"translate({x:.1f},{y + dice.uniform(-.03, .03) * size:.1f}) rotate({dice.uniform(-6, 6):.1f}) scale({dice.uniform(.92, 1.1):.2f},1)"
            out += (f'<text transform="{t}" font-family="{font}" font-size="{size}" fill="{colour}" stroke="{colour}" '
                    f'stroke-width="{size * thick:.1f}" stroke-linejoin="round">{c}</text>')
        x += size * ((0.23 if c in " I" else 0.62 if c in "MW" else 0.44) + thick * .8)
    return out


def draw(name, w, h, body, defs=""):
    """An SVG as a picture with opacity."""
    page, out = WORK / f"{name}.svg", WORK / f"{name}.png"
    page.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs>{defs}</defs>{body}</svg>')
    with ONE_AT_A_TIME:
        subprocess.run(["inkscape", str(page), "-o", str(out), "-w", str(w), "-h", str(h)], check=True, env=ENV,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return out


def cloud(w, h, seed, soft=2.0, level="0%,100%", stretch=None):
    """Clouds in gray, as arguments. `stretch` (x, y) pulls them long."""
    a, b = (max(8, int(w / stretch[0])), max(8, int(h / stretch[1]))) if stretch else (w, h)
    return ["(", "-size", f"{a}x{b}", "-seed", seed, "plasma:fractal", "-colorspace", "gray", "-auto-level", "-resize", f"{w}x{h}!",
            "-blur", f"0x{soft}", "-auto-level", "+level", level, ")"]


# ----------------------------------------------------------------- enamel

def enamel(name, w, h, body, seed, rust=0.5, holes=()):
    """A sign of enamelled iron: chipped at the rim and around its screws, and rust below that."""
    plain = draw(name, w, h, body)
    edge = max(2, h * .035)
    near = f"rectangle {edge:.0f},{edge:.0f} {w - edge - 1:.0f},{h - edge - 1:.0f}"
    spots = " ".join(f"circle {x},{y} {x + h * .05:.0f},{y}" for x, y in holes)
    rim = ["(", "-size", f"{w}x{h}", "xc:white", "-fill", "black", "-draw", near, *(["-fill", "white", "-draw", spots] if spots else []), "-blur", f"0x{h * .04:.1f}", ")"]
    chips = WORK / f"{name}_chips.png"
    # Where the noise and the nearness of an edge add up, the glass has come off.
    magick(*cloud(w, h, seed, 1.1), *rim, "-compose", "plus", "-composite", "-level", f"{112 - rust * 26:.0f}%,{116 - rust * 26:.0f}%", "-blur", "0x0.5", chips)
    out = WORK / f"{name}_done.png"
    magick(plain,
           # Brown water ran down from every chip.
           "(", "-size", f"{w}x{h}", "xc:#3a1d0e", "(", chips, "-motion-blur", "0x34+90", "-evaluate", "multiply", "1.5", ")", "-alpha", "off", "-compose", "copy-opacity", "-composite", ")",
           "-compose", "over", "-composite",
           "(", "-size", f"{w}x{h}", "xc:#150b06", "(", chips, "-morphology", "dilate", "disk:1.6", ")", "-alpha", "off", "-compose", "copy-opacity", "-composite", ")", "-compose", "over", "-composite",
           "(", *cloud(w, h, seed + 7, 0.6), "+level-colors", "#24110a,#6b3a1d", chips, "-alpha", "off", "-compose", "copy-opacity", "-composite", ")", "-compose", "over", "-composite",
           *cloud(w, h, seed + 3, 4, "50%,100%"), "-compose", "multiply", "-composite",
           *cloud(w, h, seed + 5, 1.5, "68%,100%", (1, 14)), "-compose", "multiply", "-composite", "-modulate", "92,84", "PNG32:" + str(out))
    return out


NAMES = ["TERMINUS", "PALE HILL", "ORCHARD", "ST. ADA", "FOUNDRY", "OLD MARKET", "MERIDIAN", "LETHE GATE", "GLASSWORKS", "WEIR STREET", "INFIRMARY", "NORTH BASIN", "HARBOUR"]


def signs():
    green, cream = "#12342f", "#d9d0b4"

    def name_sign(tag, seed, rust, more=""):
        w, h = 1024, 176
        return enamel(tag, w, h, f'<rect width="{w}" height="{h}" fill="{green}"/><rect x="13" y="13" width="{w - 26}" height="{h - 26}" fill="none" stroke="{cream}" stroke-width="5"/>'
                      + text(w / 2, 129, 128, "MERIDIAN", cream, SANS, extra='textLength="760"') + more, seed, rust, [(34, 34), (w - 34, 34), (34, h - 34), (w - 34, h - 34)])

    def strip():
        w, h = 1024, 128
        body = f'<rect width="{w}" height="{h}" fill="#cfc6aa"/><rect y="84" x="26" width="{w - 52}" height="11" fill="#a8531c"/>'
        for i, n in enumerate(NAMES):
            x = 46 + i * 75
            body += f'<circle cx="{x}" cy="89.5" r="8.5" fill="#cfc6aa" stroke="#1c1a17" stroke-width="4"/>'
            body += f'<text transform="translate({x + 3},74) rotate(-32)" font-family="{MEDIUM}" font-size="19" fill="#1c1a17">{n}</text>'
        body += text(w - 30, 120, 17, "LINE 4  -  CHANGE AT OLD MARKET FOR LINES 1 AND 2", "#1c1a17", MEDIUM, "end", "normal")
        # Somebody has gone over the last four with a pen.
        body += '<path d="M640,60 L1000,22 M650,92 L1004,86 M645,84 L1002,97" stroke="#0f1620" stroke-width="5" fill="none" stroke-linecap="round" opacity=".85"/>' + by_hand(748, 58, 34, "ALL WATER NOW", "#0f1620", 4)
        return enamel("strip", w, h, body, 31, 0.12)

    def plan():
        w, h = 560, 432
        paper = "#c9c0a4"
        lines = [("#9c2b20", [(40, 360), (150, 250), (300, 250), (400, 150), (520, 150)]), ("#1f4f7a", [(60, 90), (180, 90), (300, 210), (300, 390)]),
                 ("#a8531c", [(300, 62), (300, 170), (300, 210), (380, 290), (508, 290), (532, 314)]), ("#2e6a3d", [(90, 400), (200, 400), (400, 200), (400, 60)])]
        body = f'<rect width="{w}" height="{h}" fill="{paper}"/><rect width="{w}" height="38" fill="#17332f"/>' + text(16, 28, 25, "METROPOLITAN LINES", "#d9d0b4", BOLD, "start")
        body += text(w - 14, 27, 15, "VALID UNTIL FURTHER NOTICE", "#d9d0b4", MEDIUM, "end", "normal")
        # The river that later came in.
        body += '<path d="M-10,330 C120,300 190,330 260,300 S420,240 570,262 L570,330 C430,300 330,350 250,356 S90,372 -10,392 Z" fill="#8fa5a4" opacity=".8"/>'
        for colour, points in lines:
            body += f'<polyline points="{" ".join(f"{x},{y}" for x, y in points)}" fill="none" stroke="{colour}" stroke-width="9" stroke-linejoin="round" stroke-linecap="round"/>'
        for x, y, n, a in [(40, 360, "WEIR ST.", "start"), (96, 304, "CANAL", "start"), (222, 250, "COLLEGE", "end"), (300, 250, "OLD MARKET", "start"), (400, 150, "LANTERN ROW", "end"), (520, 150, "PALE HILL", "end"),
                           (60, 90, "ORCHARD", "start"), (180, 90, "ST. ADA", "start"), (240, 150, "FOUNDRY", "end"), (300, 320, "GLASSWORKS", "end"), (300, 390, "HARBOUR", "start"), (300, 62, "TERMINUS", "start"),
                           (300, 120, "NORTH BASIN", "start"), (380, 290, "MERIDIAN", "end"), (456, 290, "LETHE GATE", "start"), (532, 314, "INFIRMARY", "end"), (90, 400, "TANNERY", "end"), (260, 340, "", "start"), (400, 60, "ASHFIELD", "start")]:
            body += f'<circle cx="{x}" cy="{y}" r="6.5" fill="{paper}" stroke="#1c1a17" stroke-width="3.4"/>'
            body += text(x + (11 if a == "start" else -11), y - 9, 14.5, n, "#1c1a17", MEDIUM, a, "normal")
        # Rubbed away by everybody who ever asked where they were.
        body += f'<ellipse cx="384" cy="292" rx="30" ry="21" fill="#e4dcc4" filter="url(#s)" opacity=".95"/>'
        body += '<path d="M352,262 C330,312 436,330 424,276 C414,246 366,244 350,268" fill="none" stroke="#7a1712" stroke-width="4"/>' + by_hand(428, 330, 22, "HERE", "#7a1712", 3)
        body += '<path d="M518,300 L546,328 M546,300 L518,328 M286,376 L314,404 M314,376 L286,404 M508,138 L532,162 M532,138 L508,162" stroke="#101418" stroke-width="5" stroke-linecap="round"/>'
        plain = draw("plan", w, h, body, '<filter id="s"><feGaussianBlur stdDeviation="7"/></filter>')
        out = WORK / "plan_done.png"
        magick(plain, *cloud(w, h, 77, 5, "46%,100%"), "-compose", "multiply", "-composite", *cloud(w, h, 78, 1.2, "72%,100%", (1, 16)), "-compose", "multiply", "-composite", "-modulate", "94,72", "PNG32:" + str(out))
        return out

    def small(tag, w, h, body, seed, rust, holes=()):
        return enamel(tag, w, h, body, seed, rust, holes)

    arrow = '<path d="M34,75 L84,33 V60 H132 V90 H84 V117 Z" fill="#d9d0b4"/>'
    parts = [
        (name_sign("name_a", 5, 0.42), 0, 0), (name_sign("name_b", 6, 1.0, by_hand(560, 128, 104, "DROWNED", "#8f1f19", 8, 0.09)), 0, 176), (strip(), 0, 352), (plan(), 0, 480),
        (small("exit", 464, 150, f'<rect width="464" height="150" fill="#17332f"/><rect x="10" y="10" width="444" height="130" fill="none" stroke="#d9d0b4" stroke-width="4"/>' + arrow + text(158, 82, 74, "WAY OUT", "#d9d0b4", SANS, "start", extra='textLength="276"') + text(160, 121, 29, "ALLEY  -  TOWER YARD", "#d9d0b4", SANS, "start", "normal", 'textLength="272"'), 41, 0.5, [(24, 24), (440, 24), (24, 126), (440, 126)]), 560, 480),
        (small("blind", 464, 72, '<rect width="464" height="72" fill="#0c0c0b"/>' + text(232, 57, 60, "NOT IN SERVICE", "#c98a2a", MONO, extra='textLength="410"'), 43, 0.05), 560, 630),
        (small("staff", 232, 120, '<rect width="232" height="120" fill="#c9bfa0"/><rect x="7" y="7" width="218" height="106" fill="none" stroke="#7a1712" stroke-width="6"/>' + text(116, 56, 42, "NO ENTRY", "#7a1712", SANS, extra='textLength="186"') + text(116, 92, 26, "LINE STAFF ONLY", "#1c1a17", SANS, extra='textLength="186"'), 44, 0.55, [(18, 18), (214, 18), (18, 102), (214, 102)]), 560, 702),
        (small("rail", 232, 232, '<rect width="232" height="232" fill="#a98419"/><path d="M116,22 L212,190 H20 Z" fill="#a98419" stroke="#14130f" stroke-width="13" stroke-linejoin="round"/><path d="M126,56 L88,122 H114 L102,170 L146,104 H119 Z" fill="#14130f"/>' + text(116, 222, 29, "LIVE RAIL", "#14130f", SANS, extra='textLength="150"'), 45, 0.62, [(14, 14), (218, 14), (14, 218), (218, 218)]), 792, 702),
        (small("tickets", 464, 90, '<rect width="464" height="90" fill="#cbbf98"/>' + text(232, 69, 74, "TICKETS", "#18332f", SANS, extra='textLength="392"'), 46, 0.1), 560, 934),
        (small("news", 560, 71, '<rect width="560" height="71" fill="#1d2b26"/>' + text(280, 56, 58, "NEWS TOBACCO TICKETS", "#8d8262", SERIF, extra='textLength="528"'), 47, 0.5), 0, 912),
        (small("number", 160, 41, '<rect width="160" height="41" fill="#3b382f"/>' + text(80, 34, 38, "4127", "#cbbf98", SANS, extra='textLength="120"'), 48, 0.3), 0, 983),
        (small("plate", 232, 112, '<rect width="232" height="112" fill="#6e6654"/><rect x="5" y="5" width="222" height="102" fill="none" stroke="#14130f" stroke-width="2"/>' + text(116, 30, 24, "HALDANE AND WREN", "#14130f", SERIF, extra='textLength="196"')
               + "".join(text(16, 52 + 17 * i, 14, a, "#14130f", SANS, "start", "normal") + text(216, 52 + 17 * i, 14, c, "#14130f", MONO, "end", "bold") for i, (a, c) in enumerate([("STEAM TURBINE No.", "118"), ("KILOWATTS", "6300"), ("REV / MIN", "3000"), ("YEAR", "2041")])), 49, 0.35, [(12, 12), (220, 12), (12, 100), (220, 100)]), 560, 822),
        (small("tag_out", 160, 41, '<rect width="160" height="41" fill="#8e2219"/>' + text(80, 32, 29, "DO NOT START", "#d9d0b4", SANS, extra='textLength="142"'), 50, 0.2), 168, 983),
        (small("volts", 224, 41, '<rect width="224" height="41" fill="#a98419"/>' + text(112, 32, 31, "10 000 VOLTS", "#14130f", SANS, extra='textLength="196"'), 51, 0.4), 336, 983),
    ]
    sheet("under_signs", parts, 0.42, [((0, 480, 560, 432), 0.3)])


# ------------------------------------------------------------------ paper

def head(x, y, s, colour):
    return (f'<g transform="translate({x},{y}) scale({s})" fill="{colour}"><path d="M-34,-60 C-34,-104 34,-104 34,-60 C36,-28 20,6 0,8 C-20,6 -36,-28 -34,-60 Z"/>'
            '<path d="M-15,-4 L15,-4 L18,26 C52,34 84,44 92,84 L92,140 L-92,140 L-92,84 C-84,44 -52,34 -18,26 Z"/></g>')


def bills():
    """What was glued to these walls in forty years, on sheets of 341 by 480."""
    rays = "".join(f'<path d="M170,300 L{170 + 700 * math.cos(a):.0f},{300 + 700 * math.sin(a):.0f} L{170 + 700 * math.cos(a + .13):.0f},{300 + 700 * math.sin(a + .13):.0f} Z" fill="#b5622a"/>' for a in [i * .26 for i in range(24)])
    small = "".join(f'<rect x="24" y="{300 + i * 13}" width="{290 - (i * 37) % 90}" height="5" fill="#2a2824"/>' for i in range(11))
    stripes = "".join(f'<rect y="{i * 40}" width="341" height="20" fill="#24463f"/>' for i in range(12))
    return [
        '<rect width="341" height="480" fill="#16283c"/><circle cx="246" cy="110" r="58" fill="#d8cfae"/><circle cx="222" cy="96" r="54" fill="#16283c"/>' + text(170, 330, 92, "SLEEP", "#d8cfae") + text(170, 390, 48, "WITHOUT DREAMS", "#d8cfae") + text(170, 446, 24, "FROM 14 A NIGHT", "#c86a3c"),
        '<rect width="341" height="480" fill="#c4702c"/>' + rays + head(170, 330, 1.35, "#231512") + '<rect y="400" width="341" height="80" fill="#231512"/>' + text(170, 456, 54, "VOTE HARROW", "#dccfae"),
        '<rect width="341" height="480" fill="#cfc6ab"/><rect x="18" y="18" width="305" height="7" fill="#1d1b18"/>' + text(170, 110, 86, "LAST TRAIN", "#1d1b18") + text(170, 212, 104, "23.50", "#8e2219", SANS) + text(170, 256, 32, "EVERY NIGHT EXCEPT SUNDAY", "#1d1b18", MEDIUM) + small,
        '<rect width="341" height="480" fill="#1c1a1d"/>' + text(170, 92, 80, "NIGHT", "#c8b98c", SERIF) + text(170, 164, 80, "CHOIR", "#c8b98c", SERIF) + '<path d="M60,360 q110,-190 220,0" fill="none" stroke="#c8b98c" stroke-width="5"/>' + "".join(f'<circle cx="{70 + 25 * i}" cy="{330 - 60 * math.sin(i / 8 * 3.14):.0f}" r="11" fill="#c8b98c"/>' for i in range(9)) + text(170, 420, 34, "ST. ADA  14 NOVEMBER", "#c8b98c", MEDIUM) + text(170, 456, 24, "BRING A CANDLE", "#8e5a3a", MEDIUM),
        '<rect width="341" height="480" fill="#35594f"/>' + stripes + '<ellipse cx="170" cy="230" rx="120" ry="120" fill="#d6cba8"/>' + text(170, 262, 104, "OOLA", "#8e2219", SERIF) + text(170, 440, 40, "COLD. SWEET. YOURS.", "#d6cba8"),
        '<rect width="341" height="480" fill="#b9b096"/>' + text(170, 74, 60, "MISSING", "#1d1b18") + '<rect x="70" y="96" width="200" height="220" fill="#8d8873"/>' + head(170, 260, 0.95, "#3b3830") + text(170, 356, 28, "LINE 4, LAST CARRIAGE", "#1d1b18", MEDIUM) + text(170, 390, 28, "SHE WORE A YELLOW COAT", "#1d1b18", MEDIUM) + text(170, 446, 38, "PLEASE.", "#8e2219"),
        '<rect width="341" height="480" fill="#7a2018"/>' + text(170, 130, 118, "WE", "#d8cfae") + text(170, 250, 118, "WERE", "#d8cfae") + text(170, 370, 118, "HERE", "#d8cfae") + text(170, 444, 26, "MEETING UNDER THE CLOCK", "#d8cfae", MEDIUM),
        '<rect width="341" height="480" fill="#d2c9b0"/>' + "".join(f'<rect x="{30 + (i % 4) * 72}" y="{70 + (i // 4) * 58}" width="60" height="46" fill="{["#7f8f8a", "#a7927a", "#8a8370", "#94a08f"][i % 4]}"/>' for i in range(20)) + text(170, 50, 36, "ROOMS  ROOMS  ROOMS", "#1d1b18") + text(170, 420, 44, "FROM 2 SQUARE METRES", "#8e2219", BOLD, extra='textLength="290"') + text(170, 458, 24, "LETHE HOUSE, 3RD FLOOR", "#1d1b18", MEDIUM),
    ]


def torn(name, w, h, layers, seed, paste="#6e6552"):
    """Paper on paper. Every layer has holes that show the one below, with a white torn rim."""
    now = WORK / f"{name}_0.png"
    magick("-size", f"{w}x{h}", f"xc:{paste}", *cloud(w, h, seed, 1.5, "70%,100%"), "-compose", "multiply", "-composite", now)
    for i, (sheet_, (x, y, sw, sh), left) in enumerate(layers):
        full, mask, nxt = WORK / f"{name}_f{i}.png", WORK / f"{name}_m{i}.png", WORK / f"{name}_{i + 1}.png"
        magick("-size", f"{w}x{h}", "xc:none", "(", sheet_, "-resize", f"{sw}x{sh}!", ")", "-geometry", f"{'+' if x >= 0 else ''}{x}{'+' if y >= 0 else ''}{y}", "-compose", "over", "-composite", full)
        # `left` is how much of it is still there, from 0 to 1.
        cutoff = f"{(1 - left) * 74 + 12:.0f}%"
        magick("(", full, "-alpha", "extract", ")", "(", *cloud(w, h, seed * 7 + i * 13, 2.2)[1:-1], "-threshold", cutoff, ")", "-compose", "multiply", "-composite", "-blur", "0x0.6", mask)
        magick(now,
               "(", "-size", f"{w}x{h}", "xc:black", "(", mask, "-morphology", "dilate", "disk:2", "-roll", "+3+4", "-blur", "0x3", "-evaluate", "multiply", "0.75", ")", "-alpha", "off", "-compose", "copy-opacity", "-composite", ")", "-compose", "over", "-composite",
               "(", *cloud(w, h, seed + i + 90, 0.5), "+level-colors", "#8f8770,#c9c1a8", "(", mask, "-morphology", "dilate", "disk:2.6", ")", "-alpha", "off", "-compose", "copy-opacity", "-composite", ")", "-compose", "over", "-composite",
               "(", full, "-alpha", "off", mask, "-compose", "copy-opacity", "-composite", ")", "-compose", "over", "-composite", nxt)
        now = nxt
    out = WORK / f"{name}_done.png"
    # Wrinkles from the brush, water from above, and years.
    magick(now, "-alpha", "off", *cloud(w, h, seed + 40, 1.2, "78%,100%", (9, 1)), "-compose", "multiply", "-composite", *cloud(w, h, seed + 41, 1.5, "58%,100%", (1, 11)), "-compose", "multiply", "-composite",
           *cloud(w, h, seed + 42, 6, "50%,100%"), "-compose", "multiply", "-composite", "-modulate", "92,66",
           "(", "-size", f"{w}x{h}", "xc:black", "-fill", "white", "-draw", f"rectangle 4,4 {w - 5},{h - 5}", "-blur", "0x5", *cloud(w, h, seed + 43, 1, "0%,74%"), "-compose", "plus", "-composite", "-threshold", "64%", "-blur", "0x0.6", ")",
           "-alpha", "off", "-compose", "copy-opacity", "-composite", "PNG32:" + str(out))
    return out


def paper():
    pages = [draw(f"bill{i}", 341, 480, body) for i, body in enumerate(bills())]
    b = lambda i, x=0, y=0, w=341, h=480, left=0.7: (pages[i], (x, y, w, h), left)
    kid = lambda body: f'<rect width="256" height="192" fill="#cfc8b4"/><g fill="none" stroke-linecap="round" stroke-linejoin="round" stroke-width="5">{body}</g>'

    def aged(name, w, h, body, seed):
        plain, out = draw(name, w, h, body), WORK / f"{name}_done.png"
        magick(plain, *cloud(w, h, seed, 4, "66%,100%"), "-compose", "multiply", "-composite", "(", "-size", f"{w}x{h}", "-seed", seed, "xc:gray(50%)", "+noise", "Gaussian", "-colorspace", "gray", "-blur", "0x0.7", "-auto-level", "+level", "80%,112%", ")", "-compose", "multiply", "-composite", *cloud(w, h, seed + 1, 0.8, "86%,100%", (1, 20)), "-compose", "multiply", "-composite", "-modulate", "95,80", "PNG32:" + str(out))
        return out

    house = '<path d="M30,150 V90 L75,50 L120,90 V150 Z M60,150 V115 H88 V150" stroke="#7a2a20"/><path d="M200,24 a18,18 0 1 0 1,0 M200,10 V2 M224,20 l8,-7 M230,42 h10 M176,20 l-8,-7" stroke="#b98a1e"/><path d="M8,152 H248" stroke="#2f5a34"/>'
    folk = "".join(f'<path d="M{x},{y} a9,9 0 1 0 1,0 M{x},{y + 18} V{y + 48} L{x - 10},{y + 70} M{x},{y + 48} L{x + 10},{y + 70} M{x - 16},{y + 30} H{x + 16}" stroke="{c}"/>' for x, y, c in [(158, 78, "#1f3f6a"), (194, 78, "#7a2a20"), (226, 98, "#2b2925")])
    train = '<path d="M20,70 H190 L226,104 V140 H20 Z M40,84 H70 V108 H40 Z M86,84 H116 V108 H86 Z M132,84 H162 V108 H132 Z" stroke="#a8531c"/><path d="M52,150 a12,12 0 1 0 1,0 M104,150 a12,12 0 1 0 1,0 M176,150 a12,12 0 1 0 1,0" stroke="#2b2925"/><path d="M176,60 q14,-24 34,-14 M150,46 q14,-24 34,-14" stroke="#6b675c"/><path d="M196,112 a3,3 0 1 0 1,0 M206,124 q8,6 14,-2" stroke="#2b2925"/>'
    mama = '<path d="M128,34 a34,38 0 1 0 1,0" stroke="#2b2925"/><path d="M92,60 C70,20 120,4 130,20 C150,0 196,20 168,66 M92,60 C80,90 84,110 78,124 M168,62 C180,90 176,110 184,126" stroke="#8e2219" stroke-width="7"/><path d="M116,66 a3,3 0 1 0 1,0 M142,66 a3,3 0 1 0 1,0 M112,86 q16,14 32,0" stroke="#1f3f6a"/><path d="M104,108 L84,176 H174 L152,108" stroke="#b98a1e" stroke-width="7"/>'
    menu = '<rect width="256" height="320" fill="#6f5636"/>' + by_hand(66, 62, 62, "SOUP", "#17120c", 21, 0.12) + by_hand(24, 122, 40, "BOWL      3", "#17120c", 22) + by_hand(24, 168, 40, "TEA        1", "#17120c", 23) + by_hand(24, 214, 40, "WASH      2", "#17120c", 24) + by_hand(20, 270, 32, "KIDS EAT FREE", "#6e1812", 25) + by_hand(30, 306, 25, "DONT ASK WHATS IN IT", "#17120c", 26, 0.07)
    note = f'<rect width="256" height="192" fill="#c4bda6"/>' + by_hand(20, 48, 36, "WATER IS OK", "#1b2b45", 31, 0.07) + by_hand(20, 92, 36, "IF YOU BOIL IT", "#1b2b45", 32, 0.07) + by_hand(20, 140, 36, "TWICE", "#8e2219", 33, 0.1) + by_hand(150, 178, 24, "- NAN", "#1b2b45", 34, 0.06)
    parts = [
        (torn("layers_a", 341, 480, [b(4, left=.95), b(2, -8, 26, left=.86), b(0, 10, -30, left=.62), b(6, 24, 90, left=.42)], 101), 0, 0),
        (torn("layers_b", 341, 480, [b(1, left=.95), b(7, 6, -14, left=.8), b(3, -14, 40, left=.66), b(5, 60, 130, 200, 281, .9)], 102), 341, 0),
        (torn("layers_c", 341, 480, [b(6, left=.95), b(0, -10, 10, left=.75), b(4, 12, -40, left=.55), b(2, 30, 60, 300, 420, .5)], 103), 682, 0),
        (torn("bill", 1024, 352, [b(0, 0, -40, 360, 506, .95), b(1, 330, -30, 360, 506, .95), b(7, 672, -30, 360, 506, .95), b(3, 90, -20, 330, 464, .78), b(6, 440, -10, 330, 464, .74), b(2, 760, -30, 330, 464, .72), b(4, -60, -20, 300, 420, .5), b(5, 300, 60, 170, 240, .85), b(5, 610, 40, 170, 240, .8), b(1, 860, 10, 260, 366, .55)], 104), 0, 480),
        (aged("kid_a", 256, 192, kid(house + folk), 61), 0, 832), (aged("kid_b", 256, 192, kid(train), 62), 256, 832), (aged("kid_c", 256, 192, kid(mama), 63), 512, 832), (aged("note", 256, 192, note, 65), 768, 832),
    ]
    sheet("under_paper", parts, 0.86)
    return menu, aged


# ------------------------------------------------------- paint, chalk, stains

LETTERS = {
    "O": "M50,24 C14,24 12,116 50,116 C88,116 86,24 50,24",
    "R": "M24,118 V24 H48 C86,22 84,72 48,72 H26 M50,72 L82,118",
    "F": "M26,118 V24 H78 M26,70 H66",
    "E": "M78,24 H26 V116 H80 M28,70 H68",
}


def painted(name, w, h, body, seed, grain="18%x70%", defs=""):
    """Paint or chalk: the picture's own opacity, with holes where the wall is rough."""
    plain, out = draw(name, w, h, body, defs), WORK / f"{name}_done.png"
    magick("(", plain, "(", "+clone", "-blur", "0x12", "-channel", "A", "-evaluate", "multiply", "60", "+channel", ")", "-compose", "dst-over", "-composite", "-alpha", "off", ")",
           "(", plain, "-alpha", "extract", "(", *cloud(w, h, seed, 0.7)[1:-1], "-contrast-stretch", grain, "+level", "12%,100%", ")", "-compose", "multiply", "-composite", ")",
           "-compose", "copy-opacity", "-composite", "PNG32:" + str(out))
    return out


HAND = {
    "V": "M0,8 L26,96 L50,0", "E": "M52,6 C10,0 4,40 30,44 C-4,50 0,100 54,90", "X": "M0,6 L56,96 M54,0 L2,92", "N": "M4,98 L8,4 L46,94 L54,2", "O": "M34,2 C-8,10 -4,96 30,94 C66,90 62,4 28,4",
    "A": "M0,96 L30,0 L56,98 M8,62 L62,54", "Z": "M2,10 L56,4 L0,92 L62,88", "K": "M8,0 L4,98 M56,2 L8,52 L60,98", "9": "M50,26 C44,-6 0,4 6,34 C12,60 50,50 52,18 L42,98", "L": "M10,0 L2,90 L50,84", "U": "M4,2 C0,70 6,100 30,94 C54,88 52,40 54,0",
    "T": "M-4,8 L62,2 M30,6 L24,98", "H": "M6,0 L2,98 M52,0 L50,98 M-2,52 L62,46", "M": "M0,98 L10,2 L32,60 L56,0 L62,98",
}


def tag(words, x, y, s, colour, thick=9, lean=-14, tail=""):
    """A name that somebody has written ten thousand times: fast, leaning, underlined."""
    out = "".join(f'<path transform="translate({i * 62 + (i % 2) * 3},{(-8, 6, -3, 9)[i % 4]})" d="{HAND[c]}"/>' for i, c in enumerate(words))
    n = len(words) * 62
    out += f'<path d="M{n + 6},{84} C{n * .6:.0f},116 {n * .3:.0f},112 -26,128 L{n * .7:.0f},122"/>{tail}'
    return f'<g transform="translate({x},{y}) scale({s}) rotate(-5) skewX({lean})" fill="none" stroke="{colour}" stroke-width="{thick}" stroke-linecap="round" stroke-linejoin="round">{out}</g>'


def paint(menu, aged):
    # A name on the side of the train: outline, fill, light on the letters, drips.
    def piece(widths):
        out = ""
        for i, c in enumerate("ORFEO"):
            t = f"translate({52 + i * 183},{34 + (18 if i % 2 else 0)}) rotate({[-7, 4, -3, 6, -5][i]},90,130) scale(2.0,1.95) skewX(-7)"
            out += f'<g transform="{t}"><path d="{LETTERS[c]}" fill="none" stroke-linecap="round" stroke-linejoin="round" {widths}/></g>'
        return out

    dice = random.Random(5)
    drips = "".join(f'<path d="M{x},{y} v{dice.randint(20, 90)}" stroke="#a9b7b4" stroke-width="{dice.choice([4, 5, 7])}" stroke-linecap="round"/>' for x, y in [(dice.randint(70, 960), dice.randint(210, 270)) for _ in range(13)])
    name = ('<g opacity=".55" filter="url(#soft)">' + piece('stroke="#7a2438" stroke-width="66"') + "</g>" + piece('stroke="#0f1012" stroke-width="56"') + drips
           + piece('stroke="url(#fill)" stroke-width="41"') + '<g transform="translate(-5,-8)" opacity=".75">' + piece('stroke="#cfd6d2" stroke-width="5" stroke-dasharray="26 74"') + "</g>"
           + '<path d="M930,60 l16,-38 M950,74 l36,-24 M24,300 q-18,20 6,34" stroke="#0f1012" stroke-width="9" stroke-linecap="round" fill="none"/>' + tag("VEX", 800, 290, .42, "#c9d0cc", 11))
    defs = '<filter id="soft" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="9"/></filter><linearGradient id="fill" x1="0" y1="0" x2="0" y2="1" gradientUnits="objectBoundingBox"><stop offset="0" stop-color="#a9b0ac"/><stop offset=".55" stop-color="#7f8b8c"/><stop offset="1" stop-color="#3c4c58"/></linearGradient>'
    # objectBoundingBox does not work for strokes of straight lines, so use the canvas.
    defs = defs.replace('x1="0" y1="0" x2="0" y2="1" gradientUnits="objectBoundingBox"', 'x1="0" y1="10" x2="0" y2="130" gradientUnits="userSpaceOnUse"')
    crown = '<path d="M60,-20 L66,-48 L84,-28 L98,-54 L112,-28 L132,-48 L132,-20 Z"/>'
    drip = '<path d="M20,96 v40 M150,96 v52 M88,120 v26" stroke-width="5"/>'
    # Two rows, and none of them touches another: each is cut out for itself.
    tags = (tag("VEX", 48, 56, .64, "#0f1115", 14, tail=crown) + tag("NOAH", 282, 34, .7, "#7c1d28", 14, -8, drip) + tag("LUZ", 34, 172, .7, "#a9b2ad", 9)
            + tag("ZEK9", 214, 176, .68, "#0f1115", 12, -16) + tag("MOTH", 412, 196, .33, "#28605f", 17, -8))
    chalk = lambda c, d, w=9: f'<path d="{d}" fill="none" stroke="{c}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>'
    white, pink, blue, yellow = "#c9c6bb", "#b57a80", "#7f97a8", "#b8a468"
    squares = [(40, 420), (40, 340), (0, 260), (80, 260), (40, 180), (0, 100), (80, 100), (40, 20)]
    hop = "".join(chalk(white, f"M{x + 6},{y + 4} L{x + 82},{y + 8} L{x + 80},{y + 82} L{x + 4},{y + 78} Z", 7) + text(x + 43, y + 62, 54, str(i + 1), white, SANS, weight="normal") for i, (x, y) in enumerate(squares))
    floor = (hop + chalk(yellow, "M420,70 a34,34 0 1 0 1,0 M420,40 v-24 M464,60 l18,-16 M476,106 h26 M462,146 l18,16 M376,60 l-18,-16 M364,106 h-24")
             + chalk(white, "M250,300 V200 L320,140 L392,200 V300 Z M298,300 V246 H338 V300 M262,214 h30 v26 h-30 Z") + chalk(blue, "M196,306 q40,-20 80,0 t80,0 t80,0 t76,0")
             + "".join(chalk(c, f"M{x},{y} a17,17 0 1 0 1,0 M{x},{y + 34} V{y + 86} L{x - 17},{y + 124} M{x},{y + 86} L{x + 17},{y + 124} M{x - 32},{y + 58} H{x + 32}", 8) for x, y, c in [(262, 350, pink), (330, 350, white), (398, 372, blue)]))
    # The third one has been rubbed out with a sleeve.
    floor += '<ellipse cx="398" cy="430" rx="46" ry="70" fill="#8c8a82" opacity=".45" filter="url(#rub)"/>'
    parts = [
        (painted("tag_train", 1024, 352, name, 201, "14%x60%", defs), 0, 0),
        (painted("tags", 512, 288, tags, 202, "10%x50%"), 0, 352),
        (aged("menu", 256, 320, menu, 64), 0, 640),
        (painted("chalk", 512, 512, floor, 203, "38%x46%", '<filter id="rub" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="12"/></filter>'), 512, 512),
    ]
    sheet("under_paint", parts, 0.94, [((0, 0, 1024, 352), 0.62)])


def stain(name, w, h, colour, shape_, seed, pattern, strength=0.8):
    """A soft mark: `shape_` draws where it can be (white on black), `pattern` breaks it up."""
    out = WORK / f"{name}_done.png"
    magick("(", *cloud(w, h, seed + 50, 5), "+level-colors", colour, ")",
           "(", "-size", f"{w}x{h}", "xc:black", *shape_, "(", *pattern[1:-1], ")", "-compose", "multiply", "-composite", "-evaluate", "multiply", str(strength), ")",
           "-alpha", "off", "-compose", "copy-opacity", "-composite", "PNG32:" + str(out))
    return out


def stains():
    fade = lambda w, h, top, end: ["(", "-size", f"{w}x{h}", f"gradient:gray({top}%)-gray({end}%)", ")", "-compose", "over", "-composite"]
    sides = lambda w, h, m: ["(", "-size", f"{w}x{h}", "xc:black", "-fill", "white", "-draw", f"rectangle {m},0 {w - m},{h}", "-blur", f"0x{m * .55}", ")", "-compose", "multiply", "-composite"]
    round_ = lambda w, h, m: ["-fill", "white", "-draw", f"ellipse {w // 2},{h // 2} {w // 2 - m},{h // 2 - m} 0,360", "-blur", f"0x{m * .6}"]
    run = lambda w, h, seed, low, high: ["(", *cloud(w, h, seed, 1.4, stretch=(1.4, 46))[1:-1], "-level", f"{low}%,{high}%", ")"]
    blot = lambda w, h, seed, low, high, soft=3: ["(", *cloud(w, h, seed, soft)[1:-1], "-level", f"{low}%,{high}%", ")"]
    parts = [
        # Rust that ran down from something of iron, lime that water left, soot above a fire.
        (stain("rust", 256, 512, "#1c0d06,#4a2511", fade(256, 512, 100, 0) + sides(256, 512, 26), 301, run(256, 512, 311, 40, 66), 0.85), 0, 0),
        (stain("lime", 256, 512, "#8a8473,#b3ab95", fade(256, 512, 100, 0) + sides(256, 512, 26), 302, run(256, 512, 312, 46, 74), 0.55), 256, 0),
        (stain("soot", 512, 512, "#070605,#100d0a", fade(512, 512, 40, 100) + sides(512, 512, 110) + ["(", "-size", "512x512", "xc:white", "-fill", "black", "-draw", "rectangle 0,0 512,60", "-blur", "0x40", ")", "-compose", "multiply", "-composite"], 303, blot(512, 512, 313, 12, 62, 6), 0.9), 512, 0),
        # Water that came through, and oil on a floor: one large and one with drops around it.
        (stain("damp", 512, 512, "#0a0806,#171208", round_(512, 512, 74), 304, blot(512, 512, 314, 34, 60, 3), 0.62), 0, 512),
        (stain("oil", 512, 512, "#050404,#0d0a07", ["(", "-size", "512x512", "radial-gradient:white-black", "-level", "28%,92%", ")", "-compose", "over", "-composite", *cloud(512, 512, 319, 5), "-compose", "plus", "-composite", "-level", "86%,97%", "-blur", "0x1.4", "-fill", "black", "-draw", "rectangle 0,0 511,70 rectangle 0,0 70,511 rectangle 441,0 511,511 rectangle 0,441 511,511"], 305,
               blot(512, 512, 325, -40, 40, 2), 0.86), 512, 512),
    ]
    sheet("under_stains", parts, 0.95, [((512, 512, 512, 512), 0.16)])


# ---------------------------------------------- where people work, and a dog

def stencil(name, w, h, rows, colour, seed, grain="16%x62%", more=""):
    """Letters sprayed through a sheet of tin, with the bridges that hold the middle of an O.
    `rows` are (x, y, size, words)."""
    out, cuts = "", ""
    for x, y, size, words in rows:
        for c in words:
            wide = size * (0.27 if c in "I1.-" else 0.66 if c in "MW" else 0.24 if c == " " else 0.5)
            if c != " ":
                out += text(f"{x + wide / 2:.1f}", y, size, c, colour)
                if c in "ABCDEGOPQRSU04689":
                    cuts += f'<rect x="{x + wide / 2 - size * .026:.1f}" y="{y - size}" width="{size * .052:.1f}" height="{size * 1.3}" fill="black"/>'
            x += wide
    defs = f'<mask id="m"><rect width="{w}" height="{h}" fill="white"/>{cuts}</mask><filter id="mist"><feGaussianBlur stdDeviation="7"/></filter>'
    body = f'<g opacity=".2" filter="url(#mist)">{out}{more}</g><g mask="url(#m)">{out}</g>{more}'
    return painted(name, w, h, body, seed, grain, defs)


def pinned(x, y, w, h, body, turn=0, paper_="#cfc8b2", pin="#8e2219"):
    """A sheet on a board, with its shadow and its pin."""
    return (f'<g transform="translate({x},{y}) rotate({turn})"><rect x="3" y="4" width="{w}" height="{h}" fill="#1c130a" opacity=".55"/><rect width="{w}" height="{h}" fill="{paper_}"/>{body}'
            f'<circle cx="{w / 2}" cy="6" r="4" fill="{pin}" stroke="#1c130a" stroke-width="1"/></g>')


def works():
    dice = random.Random(12)
    cream, black, red = "#d9d0b4", "#14130f", "#8e2219"
    lines = lambda x, y, w, n, gap=9, c="#4a463c": "".join(f'<rect x="{x}" y="{y + i * gap}" width="{w * (1 - .35 * dice.random()):.0f}" height="3" fill="{c}"/>' for i in range(n))

    # The board where one learns what has been decided.
    rota = text(75, 24, 17, "SHIFTS, WEEK 46", black, SANS, extra='textLength="126"') + "".join(f'<path d="M8,{36 + 14 * i} H142" stroke="#4a463c" stroke-width="1"/>' for i in range(8)) + "".join(f'<path d="M{8 + 26.8 * i:.0f},36 V134" stroke="#4a463c" stroke-width="1"/>' for i in range(6))
    rota += "".join(f'<rect x="{10 + 26.8 * dice.randint(1, 4):.0f}" y="{38 + 14 * i}" width="22" height="10" fill="{dice.choice(["#6b7f8a", "#a8531c", "#6b7f8a", "#8d8873"])}"/>' for i in range(7) for _ in range(2)) + '<path d="M40,84 l60,24 M42,108 l54,-22" stroke="#8e2219" stroke-width="3"/>'
    beach = '<rect width="96" height="38" fill="#8fb0b8"/><rect y="30" width="96" height="12" fill="#3f7f8c"/><rect y="42" width="96" height="22" fill="#c9b27c"/><path d="M70,58 C66,40 72,26 78,20 M78,20 q-16,-6 -24,4 M78,20 q12,-8 20,2 M78,20 q-6,10 -18,12" stroke="#2c3a22" stroke-width="3" fill="none"/>' + text(30, 20, 13, "SOON.", "#f0e8d0", SERIF)
    board = '<rect width="480" height="320" fill="#5a412a"/>' + "".join(f'<circle cx="{dice.randint(0, 480)}" cy="{dice.randint(0, 320)}" r="{dice.uniform(.6, 2):.1f}" fill="{dice.choice(["#3a2818", "#7a5c3c", "#49341f"])}"/>' for _ in range(900))
    board += pinned(24, 26, 150, 142, rota, -1.5) + pinned(196, 20, 118, 150, text(59, 34, 24, "LOST", black, SANS) + text(59, 60, 16, "ONE BOOT", black, SANS) + text(59, 80, 13, "LEFT, SIZE 44", black, SANS) + '<path d="M44,92 h20 v26 l22,10 v10 h-42 Z" fill="#3b3830"/>', 2, "#c4bda6")
    board += pinned(332, 30, 122, 104, text(61, 30, 15, "OVERTIME IS", black, SANS) + text(61, 48, 15, "VOLUNTARY.", black, SANS) + text(61, 74, 11, "VOLUNTEERS ARE", red, SANS) + text(61, 88, 11, "LISTED BELOW.", red, SANS), -2.5, "#d2ccba", "#1f4f7a")
    board += pinned(338, 146, 112, 150, lines(10, 16, 92, 13), 1, "#c9c2ae", "#1f4f7a") + pinned(30, 186, 176, 104, text(88, 26, 13, "DAYS WITHOUT ACCIDENT", black, SANS, extra='textLength="150"') + '<rect x="46" y="36" width="84" height="56" fill="#2a2824"/>' + text(88, 84, 54, "0", cream, SANS) + by_hand(136, 70, 26, "2", red, 5), 1.6, "#cbbf6a")
    board += pinned(226, 190, 96, 64, beach, -4, "#cfc8b2", "#3a5a34") + pinned(232, 264, 90, 40, by_hand(7, 25, 11.5, "WHO HAS MY CUP", "#1b2b45", 3, .07), 3, "#c9b84a")
    board += '<path d="M0,0 H480 V320 H0 Z M12,12 V308 H468 V12 Z" fill="#3a2c1e" fill-rule="evenodd"/><path d="M12,12 H468 V20 H12 Z" fill="#000" opacity=".4"/>'

    # Cards that have to go through the clock. Every fourth one is not needed any more.
    names = ["ADLER J", "BERG M", "CASTILLO", "DUMONT P", "EKWE O", "FARAH S", "GRUBER T", "HOLLIS K", "IBARRA N", "JANSEN", "KOVAC D", "LINDT E", "MORROW", "NAKAI R", "OSEI B", "PRUITT"]
    rack = '<rect width="304" height="320" fill="#3b423d"/>' + text(152, 24, 17, "ON DUTY", cream, SANS)
    for i, n in enumerate(names):
        x, y = 14 + 142 * (i // 8), 34 + 35 * (i % 8)
        rack += f'<rect x="{x}" y="{y}" width="134" height="33" fill="#161815"/>'
        if i % 4 != 3 or i == 7:
            up, c = dice.randint(0, 7), "#8d3a2c" if i == 7 else "#c4bb9d"
            rack += f'<rect x="{x + 6}" y="{y + 5 + up}" width="122" height="{28 - up}" fill="{c}"/>' + text(x + 12, y + 20 + up * .6, 14, n, black, MONO, "start") + f'<rect x="{x + 100}" y="{y + 9 + up}" width="22" height="3" fill="#6a1f18"/>'
        rack += f'<path d="M{x},{y + 24} H{x + 134} V{y + 33} H{x} Z" fill="#4c544e"/><path d="M{x},{y + 24} H{x + 134}" stroke="#7a8078" stroke-width="1.5"/>'

    # A dog seen from the side, sitting very still.
    dog = 'M52,150 C54,120 62,104 78,92 L82,72 L92,84 C104,82 116,88 124,96 L146,102 L148,112 L128,120 C116,122 112,130 114,146 L120,196 L124,206 H104 L98,160 L88,198 L98,206 H52 C38,206 34,190 44,182 Z'
    beware = f'<rect width="240" height="320" fill="#a98419"/><rect x="8" y="8" width="224" height="304" fill="none" stroke="{black}" stroke-width="6"/><path transform="translate(26,-42)" d="{dog}" fill="{black}"/>'
    beware += text(120, 206, 38, "STAND STILL.", black, SANS, extra='textLength="196"') + text(120, 236, 22, "DO NOT RUN.", black, SANS, extra='textLength="196"') + text(120, 262, 22, "DO NOT CALL HER.", black, SANS, extra='textLength="196"') + text(120, 292, 15, "SECURITY, KENNEL B1", black, SANS, extra='textLength="150"')

    gone = '<path d="M12,20 L268,30 M16,34 L262,18 M10,28 L270,24 M30,38 L250,12" stroke="#2b1a10" stroke-width="4" opacity=".9"/>'
    plates = f'<rect width="288" height="128" fill="#2a2722"/>'
    for i, (n, more) in enumerate([("ASTA", gone), ("BRUNO", gone.replace("M12,20", "M12,34")), ("", "")]):
        plates += f'<g transform="translate(4,{4 + 41 * i})"><rect width="280" height="38" fill="{cream if i < 2 else "#8f8a78"}"/>' + (text(140, 31, 32, n, black, SANS) if n else by_hand(78, 31, 32, "ZERO FOUR", "#1b1a17", 9, .1)) + more + "</g>"

    # Marks on the floor: a pallet truck, boots that came out of the water, and claws.
    soft = '<filter id="b"><feGaussianBlur stdDeviation="1.6"/></filter><filter id="e"><feGaussianBlur stdDeviation="24"/></filter><mask id="fade"><rect x="40" y="40" width="272" height="272" fill="white" filter="url(#e)"/></mask>'
    track = "".join(f'<path d="{d}" stroke="#0d0b09" stroke-width="{w}" opacity="{o}" fill="none"/>' for d, w, o in [
        ("M70,0 C80,140 120,220 352,262", 13, .8), ("M118,0 C126,110 160,176 352,214", 13, .75), ("M0,300 C120,290 170,180 176,0", 12, .5), ("M0,346 C160,330 214,190 220,0", 12, .5), ("M270,0 V352", 11, .3), ("M318,0 C316,120 306,240 312,352", 11, .34)])
    sole = "".join(f'<path d="M{-13 + (i > 5) * 3},{-34 + i * 9} q13,{5 if i < 6 else -3} {26 - (i > 5) * 6},0 v5 q-13,5 -{26 - (i > 5) * 6},0 Z"/>' for i in range(8) if i != 5)
    steps = "".join(f'<g transform="translate({64 + (-22 if i % 2 else 22) + dice.randint(-4, 4)},{306 - i * 84}) rotate({(-8 if i % 2 else 8) + dice.randint(-5, 5)}) scale(.92)" fill="#0c0a07" opacity="{.95 - i * .19:.2f}">{sole}</g>' for i in range(4))
    claws = "".join(f'<path d="M{x + k * 13 + dice.randint(-2, 2)},{y + abs(k - 1.5) * 5:.0f} q{bend},{long * .5} {bend * .4:.0f},{long - abs(k - 1.5) * 16:.0f}" stroke="#9a9484" stroke-width="{dice.choice([1.1, 1.5, 1.9, 2.6])}" stroke-linecap="round" fill="none" opacity="{dice.uniform(.35, .9):.2f}"/>'
                    for x, y, bend, long in [(30, 24, 14, 150), (92, 60, -10, 170), (156, 20, 9, 130), (60, 130, 18, 100), (180, 110, -14, 126), (128, 150, 6, 86), (18, 176, 8, 60)] for k in range(4))
    hatch = "".join(f'<path d="M{x},96 L{x + 60},0 H{x + 92} L{x + 32},96 Z" fill="{"#a07c1a" if i % 2 else "#12110f"}"/>' for i, x in enumerate(range(-92, 560, 32)))
    tube = lambda i, words, way, c, ink=black: enamel(f"tube{i}", 256, 48, f'<rect width="256" height="48" fill="{c}"/>' + (f'<path d="M{8 if way < 0 else 248},24 l{28 * -way},-15 v30 Z" fill="{ink}"/>' if way else "") + text(128 + (14 if way < 0 else -14 if way else 0), 35, 30, words, ink, SANS, extra=f'textLength="{184 if way else 226}"'), 400 + i, 0.4)
    arrow_r = '<path d="M836,66 h92 v-26 l62,38 l-62,38 v-26 h-92 Z" fill="#b9b19a"/>'
    arrow_l = '<path d="M186,66 h-92 v-26 l-62,38 l62,38 v-26 h92 Z" fill="#b9b19a"/>'
    parts = [
        (stencil("to_hall", 1024, 128, [(30, 116, 128, "GENERATORS")], "#b9b19a", 401, more=arrow_r), 0, 0),
        (stencil("to_train", 640, 128, [(222, 116, 128, "STATION")], "#b9b19a", 402, more=arrow_l), 0, 128),
        (stencil("clear", 384, 128, [(34, 106, 66, "KEEP CLEAR")], "#a07c1a", 403, more='<path d="M10,22 H374 M10,122 H374" stroke="#a07c1a" stroke-width="7"/>'), 640, 128),
        (painted("hatch", 512, 96, hatch, 404, "44%x40%"), 0, 256),
        (tube(1, "STEAM 14 BAR", 1, "#8f8a78"), 512, 256), (tube(2, "SEA WATER", -1, "#3f6b4a", cream), 768, 256), (tube(3, "CONDENSATE", -1, "#8f8a78"), 512, 304), (tube(4, "CHANGING ROOM", 0, "#c9bfa0"), 768, 304),
        (enamel("board", 480, 320, board, 405, 0.0), 0, 352),
        (enamel("beware", 240, 320, beware, 406, 0.3, [(18, 18), (222, 18), (18, 302), (222, 302)]), 480, 352),
        (enamel("rack", 304, 320, rack, 407, 0.12), 720, 352),
        (painted("track", 352, 352, f'<g mask="url(#fade)"><g filter="url(#b)">{track}</g></g>', 408, "30%x44%", soft), 0, 672),
        (painted("steps", 128, 352, f'<g filter="url(#b)">{steps}</g>', 409, "14%x50%", soft.replace("1.6", ".7")), 352, 672),
        (painted("claws", 256, 256, claws, 410, "14%x50%"), 480, 672),
        (enamel("load", 288, 216, f'<rect width="288" height="216" fill="{cream}"/><rect x="8" y="8" width="272" height="200" fill="none" stroke="{black}" stroke-width="5"/>' + text(144, 58, 42, "GOODS ONLY", black, SANS, extra='textLength="236"') + text(144, 128, 72, "2500 KG", red, SANS, extra='textLength="236"') + text(144, 164, 20, "OR 33 PERSONS, IF THERE IS A FIRE", black, SANS, extra='textLength="236"') + text(144, 192, 16, "THEN USE THE STAIRS", black, SANS, extra='textLength="150"'), 411, 0.3, [(20, 20), (268, 20), (20, 196), (268, 196)]), 736, 672),
        (enamel("plates", 288, 128, plates, 412, 0.35), 736, 888),
        (enamel("wash", 256, 96, f'<rect width="256" height="96" fill="#c9bfa0"/><rect x="5" y="5" width="246" height="86" fill="none" stroke="#1f4f7a" stroke-width="4"/>' + text(128, 42, 32, "WASH HANDS", "#1f4f7a", SANS, extra='textLength="214"') + text(128, 76, 26, "NOT CLOTHES", "#1f4f7a", SANS, extra='textLength="214"'), 413, 0.4, [(14, 14), (242, 14), (14, 82), (242, 82)]), 480, 928),
    ]
    sheet("under_works", parts, 0.62, [((0, 0, 1024, 256), 0.94), ((0, 256, 512, 96), 0.94), ((0, 352, 480, 320), 0.9), ((0, 672, 736, 256), 0.92), ((0, 928, 480, 96), 0.92)])


def sheet(name, parts, rough=0.6, places=()):
    """Put the parts together. `rough` is how dull the sheet is, `places` are rectangles that differ."""
    args = ["-size", "1024x1024", "xc:none"]
    for picture, x, y in parts:
        args += [picture, "-geometry", f"+{x}+{y}", "-compose", "over", "-composite"]
    magick(*args, "-depth", "8", "-define", "png:compression-level=9", "PNG32:" + str(OUT / f"{name}.png"))
    # Red: open to light, green: dull, blue: metal. One pixel for 16.
    grey = lambda r: f"rgb(255,{r * 255:.0f},0)"
    spots = [a for (x, y, w, h), r in places for a in ("-fill", grey(r), "-draw", f"rectangle {x // 16},{y // 16} {(x + w) // 16 - 1},{(y + h) // 16 - 1}")]
    magick("-size", "64x64", f"xc:{grey(rough)}", *spots, "-depth", "8", "PNG24:" + str(OUT / f"{name}_finish.png"))
    print(name)


def main():
    global WORK, ENV
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as work:
        WORK = Path(work)
        conf = WORK / "fonts.conf"
        folders = "".join(f"<dir>{Path(f).resolve()}</dir>" for f in sys.argv[1:])
        conf.write_text(f'<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig>{folders}<cachedir>{work}/cache</cachedir></fontconfig>')
        ENV = {**os.environ, "FONTCONFIG_FILE": str(conf)}
        with ThreadPoolExecutor(3) as pool:
            jobs = [pool.submit(signs), pool.submit(lambda: paint(*paper())), pool.submit(stains), pool.submit(works)]
            for job in jobs:
                job.result()


if __name__ == "__main__":
    main()
