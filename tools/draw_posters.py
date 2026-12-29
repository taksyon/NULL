"""Draw the posters, notices and graffiti of the city into source/posters/textures.

    python3 tools/draw_posters.py FOLDER_WITH_FONTS

Everything here is our own work. The typefaces are open (see licenses/README.md)
and only needed for drawing: the finished pictures are part of the repository, so
this tool does not have to run again unless a poster changes.

Two sheets of six posters (3 by 2, each 341 by 512 pixels) and one sheet of six
graffiti (2 by 3, each 512 by 341). `pack_clutter.py` cuts them up again.
"""
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "assets" / "source" / "posters" / "textures"
W, H = 341, 512


def text(x, y, size, font, colour, words, anchor="middle", extra=""):
    return (f'<text x="{x}" y="{y}" font-family="{font}" font-size="{size}" fill="{colour}" '
            f'text-anchor="{anchor}" {extra}>{words}</text>')


def head(x, y, s, colour):
    """Head and shoulders, seen from the front."""
    return (f'<g transform="translate({x},{y}) scale({s})" fill="{colour}">'
            '<path d="M-34,-60 C-34,-104 34,-104 34,-60 C36,-28 20,6 0,8 C-20,6 -36,-28 -34,-60 Z"/>'
            '<path d="M-15,-4 L15,-4 L18,26 C52,34 84,44 92,84 L92,120 L-92,120 L-92,84 C-84,44 -52,34 -18,26 Z"/></g>')


ANTON, BEBAS, BARLOW, BOLD, TYPE = "Anton", "Bebas Neue", "Barlow Condensed Medium", "Barlow Condensed", "Special Elite"
BARLOW_BOLD = 'font-weight="bold"'

POSTERS = [
    # --- the streets ---
    # A shop for memories.
    ("#0c2b33", '<defs><linearGradient id="a" x2="0" y2="1"><stop offset="0" stop-color="#1f7f86"/><stop offset="1" stop-color="#071a20"/></linearGradient></defs>'
     f'<rect width="{W}" height="{H}" fill="url(#a)"/>'
     + head(170, 262, 1.55, "#08161b")
     + '<rect x="140" y="140" width="60" height="44" fill="#9ff4ee"/><rect x="214" y="118" width="60" height="44" fill="none" stroke="#9ff4ee" stroke-width="3" stroke-dasharray="7 5"/>'
     + '<path d="M204,150 L212,146" stroke="#9ff4ee" stroke-width="3"/>'
     + text(170, 66, 52, ANTON, "#e8fbf8", "SELL A MEMORY")
     + text(170, 420, 24, BOLD, "#9ff4ee", "ONE SUMMER = TWO MONTHS' RENT", extra=BARLOW_BOLD)
     + text(170, 450, 20, BARLOW, "#c8e9e6", "Painless. Private. You won't miss it.")
     + text(170, 490, 22, BEBAS, "#e8fbf8", "VOSS NEURAL SYSTEMS")),
    ("#c9c2ae", f'<rect width="{W}" height="{H}" fill="#cfc7b2"/>'
     '<ellipse cx="170" cy="196" rx="122" ry="66" fill="none" stroke="#1b1a18" stroke-width="17"/><circle cx="170" cy="196" r="36" fill="#1b1a18"/>'
     '<path d="M34,300 L306,92" stroke="#b3202a" stroke-width="24"/>'
     + text(170, 404, 106, ANTON, "#1b1a18", "FORGET")
     + text(170, 484, 72, ANTON, "#b3202a", "MORE")),
    # The great man.
    ("#8d1b22", f'<rect width="{W}" height="{H}" fill="#8d1b22"/>'
     + "".join(f'<path d="M170,250 L{170 + 600 * __import__("math").cos(a / 9 * 3.14159):.0f},{250 - 600 * __import__("math").sin(a / 9 * 3.14159):.0f} L{170 + 600 * __import__("math").cos((a + .5) / 9 * 3.14159):.0f},{250 - 600 * __import__("math").sin((a + .5) / 9 * 3.14159):.0f} Z" fill="#a83a34"/>' for a in range(-1, 11))
     + head(170, 268, 1.75, "#170f10")
     + '<path d="M118,156 L160,150 M182,150 L224,156" stroke="#e6d6b8" stroke-width="7"/>'
     + f'<rect y="392" width="{W}" height="120" fill="#170f10"/>'
     + text(170, 446, 60, ANTON, "#e6d6b8", "VOSS")
     + text(170, 492, 42, ANTON, "#c8413d", "REMEMBERS")),
    # Somebody looks for somebody who does not know she is gone.
    ("#d9d6cc", f'<rect width="{W}" height="{H}" fill="#dbd8ce"/>'
     + text(170, 78, 80, ANTON, "#1d1d1d", "MISSING")
     + '<rect x="70" y="98" width="200" height="214" fill="#8f9190"/>' + head(170, 216, 0.8, "#4a4c4d")
     + '<rect x="70" y="140" width="200" height="26" fill="#dbd8ce" opacity="0.93"/>'
     + text(170, 346, 25, TYPE, "#1d1d1d", "INES MORROW, 34")
     + text(170, 374, 17, TYPE, "#1d1d1d", "Last seen at the clinic, Level 2.")
     + text(170, 398, 17, TYPE, "#1d1d1d", "She will say she is someone else.")
     + text(170, 422, 17, TYPE, "#1d1d1d", "Please tell her about the lake.")
     + "".join(f'<path d="M{i * 38},440 V512" stroke="#8a877e" stroke-width="1.5" stroke-dasharray="4 3"/>' + text(i * 38 + 22, 476, 11, TYPE, "#444", "09-4471", extra=f'transform="rotate(90 {i * 38 + 22} 476)"') for i in range(9))),
    ("#c39a1e", f'<rect width="{W}" height="{H}" fill="#c9a122"/>'
     + "".join(f'<path d="M{x},0 L{x + 28},0 L{x - 14},42 L{x - 42},42 Z M{x},470 L{x + 28},470 L{x - 14},512 L{x - 42},512 Z" fill="#17150f"/>' for x in range(0, 420, 56))
     + text(170, 134, 88, ANTON, "#17150f", "CURFEW")
     + text(170, 262, 128, ANTON, "#17150f", "22:00")
     + text(170, 316, 34, BOLD, "#17150f", "SECTOR 09", extra=BARLOW_BOLD)
     + text(170, 366, 22, BARLOW, "#17150f", "Persons without a purpose will be")
     + text(170, 392, 22, BARLOW, "#17150f", "given one.")
     + text(170, 444, 22, BEBAS, "#17150f", "MERIDIAN DISTRICT SECURITY")),
    ("#2a2030", f'<rect width="{W}" height="{H}" fill="#231a2b"/>'
     '<circle cx="170" cy="206" r="116" fill="#d9508a"/><circle cx="170" cy="206" r="92" fill="#231a2b"/><circle cx="170" cy="206" r="66" fill="#d9508a"/><circle cx="170" cy="206" r="40" fill="#231a2b"/>'
     + text(170, 66, 62, ANTON, "#f3dfe8", "LIVE TWICE")
     + text(170, 386, 26, BOLD, "#f3dfe8", "OTHER PEOPLE'S BEST DAYS", extra=BARLOW_BOLD)
     + text(170, 416, 26, BOLD, "#f3dfe8", "FROM 40 CR", extra=BARLOW_BOLD)
     + text(170, 484, 24, BEBAS, "#d9508a", "DREAMS   /   MARKET ROW 6")),
    # --- inside the tower ---
    ("#d5d9d8", f'<rect width="{W}" height="{H}" fill="#d9dddb"/><rect width="{W}" height="86" fill="#2c6b74"/>'
     + text(170, 58, 38, BEBAS, "#eef4f3", "REPORT UNUSUAL RECALL")
     + head(170, 268, 1.1, "#2c6b74") + '<path d="M176,152 q26,-40 60,-14 q34,24 4,52 q-18,18 -40,10" fill="none" stroke="#c4543a" stroke-width="9"/>'
     + text(170, 432, 21, BARLOW, "#22302f", "If you remember something that is")
     + text(170, 456, 21, BARLOW, "#22302f", "not yours, tell your supervisor.")
     + text(170, 492, 19, BOLD, "#2c6b74", "VOSS NEURAL  /  STAFF WELLNESS", extra=BARLOW_BOLD)),
    ("#e2dfd6", f'<rect width="{W}" height="{H}" fill="#e2dfd6"/>'
     + text(170, 60, 40, BEBAS, "#26241f", "EMPLOYEE OF THE YEAR")
     + '<rect x="62" y="84" width="216" height="250" fill="#b9b3a2"/>' + head(170, 230, 0.86, "#26241f")
     + '<path d="M62,334 h216" stroke="#a88434" stroke-width="10"/>'
     + text(170, 388, 40, ANTON, "#26241f", "ELIAS VOSS")
     + text(170, 424, 22, BARLOW, "#26241f", "2158, 2159, 2160, 2161, 2162, 2163,")
     + text(170, 450, 22, BARLOW, "#26241f", "2164, 2165, 2166, 2167, 2168, 2169,")
     + text(170, 476, 22, BARLOW, "#26241f", "2170 and every year since")),
    ("#d8a51c", f'<rect width="{W}" height="{H}" fill="#d8a51c"/><rect x="14" y="14" width="{W - 28}" height="{H - 28}" fill="none" stroke="#15130d" stroke-width="7"/>'
     '<path d="M170,60 L296,276 L44,276 Z" fill="#15130d"/><path d="M182,112 L142,190 L168,190 L156,254 L204,170 L176,170 L194,112 Z" fill="#d8a51c"/>'
     + text(170, 366, 76, ANTON, "#15130d", "DANGER")
     + text(170, 410, 34, BOLD, "#15130d", "HIGH VOLTAGE", extra=BARLOW_BOLD)
     + text(170, 454, 21, BARLOW, "#15130d", "Water on the floor? Stay off the floor.")),
    ("#cfd6d8", f'<rect width="{W}" height="{H}" fill="#e6e9e8"/>'
     + text(170, 74, 52, ANTON, "#7c2430", "CONSENT")
     + text(170, 118, 34, ANTON, "#7c2430", "IS ON FILE")
     + '<path d="M36,142 h270" stroke="#7c2430" stroke-width="4"/>'
     + "".join(text(36, 178 + i * 29, 19, BARLOW, "#2a2f31", line, "start") for i, line in enumerate((
         "1. The subject has agreed.", "2. The subject may not remember", "    having agreed.", "3. This is normal.",
         "4. Do not discuss dates, names or", "    children with the subject.", "5. Smile. They keep that part.")))
     + '<rect x="36" y="400" width="270" height="52" fill="none" stroke="#2a2f31" stroke-width="2"/>'
     + text(48, 434, 21, "Rock Salt", "#24407c", "E. Voss", "start")
     + text(170, 490, 18, BOLD, "#7c2430", "NEURAL LABS  /  LEVEL 2", extra=BARLOW_BOLD)),
    ("#1c2a3a", f'<rect width="{W}" height="{H}" fill="#1a2838"/>'
     '<g stroke="#5fb7d8" stroke-width="3" fill="none">' + "".join(f'<path d="M0,{150 + i * 17} q42,{-46 + i * 7} 85,0 t85,0 t85,0 t86,0"/>' for i in range(9)) + "</g>"
     + text(170, 78, 60, ANTON, "#dcebf2", "WE KEEP")
     + text(170, 396, 60, ANTON, "#dcebf2", "WHAT YOU")
     + text(170, 456, 60, ANTON, "#5fb7d8", "LOSE")
     + text(170, 494, 20, BEBAS, "#dcebf2", "VOSS NEURAL  /  THE ARCHIVE")),
    ("#d8d2c0", f'<rect width="{W}" height="{H}" fill="#ddd6c2"/>'
     + text(170, 62, 46, TYPE, "#1d1d1d", "LOST CAT")
     + '<rect x="58" y="84" width="224" height="190" fill="#9a968a"/><path d="M110,274 C104,196 118,170 128,130 L148,158 L192,158 L212,130 C222,170 236,196 230,274 Z" fill="#2c2b29"/>'
     '<circle cx="152" cy="192" r="8" fill="#d8c14a"/><circle cx="188" cy="192" r="8" fill="#d8c14a"/>'
     + text(170, 318, 21, TYPE, "#1d1d1d", "Black. Answers to PIXEL.")
     + text(170, 350, 18, TYPE, "#1d1d1d", "My sister says we never had a cat.")
     + text(170, 378, 18, TYPE, "#1d1d1d", "I have a food bowl. I have a")
     + text(170, 402, 18, TYPE, "#1d1d1d", "scratch on my hand.")
     + text(170, 452, 24, TYPE, "#8d1b22", "Please help me find out.")),
]

# Sprayed on walls: colour, and what.
def spray(words, size, colour, font="Permanent Marker", y=200, turn=-3):
    drips = "".join(f'<path d="M{x},{y - 4} v{d}" stroke="{colour}" stroke-width="5" stroke-linecap="round" opacity="0.8"/>'
                    for x, d in ((120, 46), (214, 24), (350, 62), (402, 30)))
    return (f'<g transform="rotate({turn} 256 170)"><g opacity="0.35" filter="url(#soft)">' + text(256, y, size, font, colour, words) + "</g>"
            + text(256, y, size, font, colour, words) + drips + "</g>")


GRAFFITI = [
    spray("REMEMBER", 88, "#d8dcd6", y=140) + spray("US", 120, "#d8dcd6", y=262, turn=2),
    spray("NULL", 210, "#36c9c0", "Sedgwick Ave Display", 236, -6),
    spray("who were", 72, "#c8313c", "Rock Salt", 150) + spray("you", 84, "#c8313c", "Rock Salt", 268),
    '<g fill="none" stroke="#e0b030" stroke-width="17" stroke-linecap="round"><path d="M60,170 C140,60 372,60 452,170 C372,280 140,280 60,170 Z"/><circle cx="256" cy="170" r="48"/><path d="M120,40 L396,304" stroke="#c8313c"/><path d="M396,40 L120,304" stroke="#c8313c"/></g>',
    spray("THEY KEPT", 82, "#cfd3cf", y=130, turn=2) + spray("MY MOTHER", 78, "#cfd3cf", y=236, turn=-2),
    spray("LOOK UP", 104, "#d9508a", "Rubik Wet Paint", 170, -2) + '<path d="M256,330 V214 M206,262 L256,206 L306,262" fill="none" stroke="#d9508a" stroke-width="20" stroke-linecap="round"/>',
]


def draw(svg, width, height, out, env, aged, seed):
    """Turn one drawing into a worn picture."""
    with tempfile.TemporaryDirectory() as work:
        page = Path(work) / "page.svg"
        page.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="{width * 2}" height="{height * 2}" viewBox="0 0 {width} {height}">'
                        '<defs><filter id="soft"><feGaussianBlur stdDeviation="7"/></filter></defs>' + svg + "</svg>")
        plain = Path(work) / "plain.png"
        subprocess.run(["magick", "-background", "none", str(page), "-resize", f"{width}x{height}!", str(plain)], check=True, env=env)
        size = f"{width}x{height}"
        # Clouds of dirt, and paper torn at the rim or paint that has flaked off.
        dirt = ["(", "-size", size, "-seed", str(seed), "plasma:fractal", "-colorspace", "gray", "-blur", "0x3", "-auto-level"]
        if aged == "paper":
            rim = ["(", "-size", size, "xc:black", "-fill", "white", "-draw", f"rectangle 5,5 {width - 6},{height - 6}", "-blur", "0x7",
                   "(", "-size", size, "-seed", str(seed + 50), "plasma:fractal", "-colorspace", "gray", "-blur", "0x1", "-auto-level", "+level", "0%,72%", ")",
                   "-compose", "plus", "-composite", "-threshold", "66%", "-blur", "0x0.6", ")"]
            args = [str(plain), *dirt, "+level", "52%,100%", ")", "-compose", "multiply", "-composite", "-modulate", "88,82",
                    *rim, "-alpha", "off", "-compose", "copy-opacity", "-composite"]
        else:
            # Colour goes on under the transparent parts, or the rims turn dark.
            args = ["(", str(plain), "(", "+clone", "-blur", "0x14", "-channel", "A", "-evaluate", "multiply", "60", "+channel", ")",
                    "-compose", "dst-over", "-composite", "-alpha", "off", ")",
                    "(", str(plain), "-alpha", "extract", *dirt, "-contrast-stretch", "6%x58%", "+level", "25%,100%", ")", "-compose", "multiply", "-composite", ")",
                    "-compose", "copy-opacity", "-composite"]
        subprocess.run(["magick", *args, "PNG32:" + str(out)], check=True, env=env)


def main():
    fonts = Path(sys.argv[1]).resolve()
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as work:
        work = Path(work)
        conf = work / "fonts.conf"
        conf.write_text(f'<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig><dir>{fonts}</dir><cachedir>{work}/cache</cachedir></fontconfig>')
        env = {**os.environ, "FONTCONFIG_FILE": str(conf)}
        for sheet in range(2):
            names = [work / f"p{sheet}{i}.png" for i in range(6)]
            with ThreadPoolExecutor(6) as pool:
                list(pool.map(lambda i: draw(POSTERS[sheet * 6 + i][1], W, H, names[i], env, "paper", 11 + sheet * 6 + i), range(6)))
            subprocess.run(["magick", "montage", *map(str, names), "-tile", "3x2", "-geometry", f"{W}x{H}+0+0", "-background", "none", "-depth", "8", "PNG32:" + str(work / "s.png")], check=True, env=env)
            subprocess.run(["magick", str(work / "s.png"), "-background", "none", "-extent", "1024x1024", "PNG32:" + str(OUT / f"posters_{sheet + 1}.png")], check=True)
        names = [work / f"g{i}.png" for i in range(6)]
        with ThreadPoolExecutor(6) as pool:
            list(pool.map(lambda i: draw(GRAFFITI[i], H, W, names[i], env, "paint", 40 + i), range(6)))
        subprocess.run(["magick", "montage", *map(str, names), "-tile", "2x3", "-geometry", f"{H}x{W}+0+0", "-background", "none", "PNG32:" + str(work / "s.png")], check=True, env=env)
        subprocess.run(["magick", str(work / "s.png"), "-background", "none", "-extent", "1024x1024", "PNG32:" + str(OUT / "graffiti.png")], check=True)


if __name__ == "__main__":
    main()
