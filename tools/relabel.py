"""Puts our own words on photographed things: the pay phone and the fire extinguisher.

Their models come from another country and carried its writing. In this city everything is written
in English, so pack_clutter.py sends the pictures of `LABELS` through here before it compresses
them. The files in assets/source stay as they were downloaded, their checksums are in
assets/clutter.json. To see the result:

    nix-shell -p 'python3.withPackages(p: [p.pillow])' --run 'python3 -B tools/relabel.py FOLDER'

A label is drawn the way it is read, turned into the direction it has in the picture, and rubbed
with the dirt of what was there before, so that it is as old as the thing it sticks to.
"""
import sys
from pathlib import Path

SOURCE = Path(__file__).resolve().parents[1] / "assets" / "source"
FACES = {"bold": "fonts/BarlowCondensed-Bold.ttf", "plain": "fonts/BarlowCondensed-Medium.ttf", "fat": "signs/DelaGothicOne-Regular.ttf",
         "pen": "signs/Sacramento-Regular.ttf", "round": "signs/TiltNeon.ttf"}
FINE = 4  # drawn four times larger and then shrunk, for soft edges


class Label:
    """A piece of paper w x h dots large, as one reads it."""

    def __init__(self, w, h, back=None):
        from PIL import Image, ImageDraw
        self.size = (w, h)
        self.im = Image.new("RGBA", (w * FINE, h * FINE), back or (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.im)

    def box(self, x0, y0, x1, y1, fill=None, line=None, wide=1.0, round_=0):
        f = FINE
        self.d.rounded_rectangle([x0 * f, y0 * f, x1 * f - 1, y1 * f - 1], round_ * f, fill, line, max(1, round(wide * f)) if line else 0)

    def line(self, points, ink, wide=1.0):
        self.d.line([(x * FINE, y * FINE) for x, y in points], ink, max(1, round(wide * FINE)), joint="curve")

    def text(self, x, y, words, size, ink, face="plain", room=None, anchor="ls"):
        """`y` is the line the letters stand on. Too long a text gets smaller letters."""
        from PIL import ImageFont
        font = lambda s: ImageFont.truetype(str(SOURCE / FACES[face]), max(4, round(s * FINE)))
        long = font(size).getlength(words) / FINE
        if room and long > room:
            size *= room / long
        self.d.text((x * FINE, y * FINE), words, ink, font(size), anchor)


def stick(page, label, x, y, turn=0, wear=0.55):
    """Put a label at x, y (its upper left corner in the picture), turned by 90, 180 or 270
    degrees against the clock. `wear` is how much of the old light and dirt stays on it."""
    from PIL import Image, ImageChops, ImageFilter
    small = label.im.resize(label.size, Image.LANCZOS).rotate(turn, expand=True)
    box = (x, y, x + small.width, y + small.height)
    under = page.crop(box)
    # Scratches of the sheet next to it, so that the old letters do not shine through.
    grain = page.crop((GRAIN[0], GRAIN[1], GRAIN[0] + small.width, GRAIN[1] + small.height)).convert("L")
    soft = grain.filter(ImageFilter.GaussianBlur(9))
    dirt = ImageChops.subtract(grain, soft, 1, 240).point(lambda v: min(255, int(255 - (255 - min(v, 255)) * wear * 1.6)))
    worn = ImageChops.multiply(small.convert("RGB"), Image.merge("RGB", [dirt] * 3))
    under.paste(worn, (0, 0), small.getchannel("A"))
    page.paste(under, box[:2])


GRAIN = (520, 730)  # a clean and scratched part of the picture, set for each thing


def payphone(page):
    global GRAIN
    GRAIN = (520, 730)
    from PIL import ImageFilter
    a = Label(95, 42, "#141414")
    a.line([(6, 14), (11, 5), (16, 14), (6, 14)], "#c9c9c9", 0.8)
    a.line([(11, 8), (11, 11.4)], "#c9c9c9", 0.9)
    a.text(20, 13, "BEFORE YOU PAY BY CARD", 8.6, "#d4d4d4", "bold", 72)
    a.text(12, 26, "Hold it below until the light goes out.", 6.6, "#a5a5a5", "plain", 80)
    a.text(12, 36, "Then take it back. Nobody else will.", 6.6, "#a5a5a5", "plain", 80)
    stick(page, a, 18, 24, 0, 0.0)

    a = Label(44, 44)
    a.d.ellipse([4, 4, 43 * FINE, 43 * FINE], "#d9cba8", "#2b2b5c", 4 * FINE)
    a.text(22, 17, "RIDE", 9.5, "#a8431f", "bold", None, "ms")
    a.text(22, 28, "28-1677", 10.5, "#1c1c22", "bold", 35, "ms")
    a.text(22, 36, "all night", 6.5, "#2b2b5c", "plain", None, "ms")
    stick(page, a, 332, 31, 9, 0.9)

    # The two long buttons. Their words stand on top of each other.
    a = Label(13, 39, "#bebebc")
    for i, c in enumerate("HELP"):
        a.text(6.5, 9.6 + i * 9.2, c, 10.6, "#8c2222", "bold", None, "ms")
    stick(page, a, 327, 175, 90, 0.2)
    a = Label(13, 46, "#b9b9b6")
    for i, c in enumerate("REDO"):
        a.text(6.5, 10 + i * 11, c, 11, "#3d6a1c", "bold", None, "ms")
    stick(page, a, 767, 576, 180, 0.2)

    a = Label(112, 10, "#df9a22")
    a.text(56, 8, "LAY YOUR CARD HERE", 9, "#f4efe2", "bold", 104, "ms")
    stick(page, a, 179, 323, 90, 0.1)

    a = Label(82, 128, "#c2c2c1")
    ink = "#1d1d1d"
    a.text(3, 15, "COINS OR CARD", 13, ink, "bold", 78)
    a.text(3, 25, "[ NO FAVOURS ]", 8.6, ink, "plain", 78)
    for i, words in enumerate(("Coins 10, 50, 100", "Phone cards, any year", "World Plus card", "World Pass card", "KL and its banks, as long")):
        a.box(4, 38.5 + i * 11.6, 6.6, 41.1 + i * 11.6, ink)
        a.text(10, 43 + i * 11.6, words, 9, ink, "bold", 71)
    a.text(10, 98.5, "as they answer", 8, ink, "plain", 71)
    a.text(10, 108, "Operator 0, police 117", 7, ink, "plain", 71)
    a.text(4, 125, "KL inkus", 16, ink, "bold", 60)
    stick(page, a, 406, 336, 180, 0.4)
    # Embossed in steel that has rusted since: rubbed until nobody can read it.
    for box in ((958, 158, 990, 200),):
        page.paste(page.crop(box).filter(ImageFilter.GaussianBlur(5)), box[:2])


def extinguisher(page):
    global GRAIN
    GRAIN = (60, 340)
    a = Label(284, 72, "#8a2320")
    a.text(142, 61, "FIRE", 74, "#c4bcb6", "fat", 262, "ms")
    stick(page, a, 27, 33, 0, 1.0)

    # The sheet on its belly. Small print is small print: from half a metre one sees grey lines.
    a = Label(237, 89, "#c9c7c1")
    grey, blue, orange = "#4a4a4a", "#20285f", "#b8653a"
    lines = lambda x0, x1, y, n, step=3.1: [a.box(x0, y + i * step, x1 - (i * 7) % 13, y + 1.1 + i * step, grey) for i in range(n)]
    a.box(5, 4, 77, 11, orange, None, 1, 2)
    a.text(41, 10, "KEEP IT, YOU WILL NEED IT", 6.6, "#efe9df", "bold", 68, "ms")
    lines(7, 76, 14, 5)
    a.box(5, 31, 77, 38, blue, None, 1, 2)
    a.text(41, 37, "NOT FOR WIRES ABOVE 1 kV", 6.6, "#efe9df", "bold", 68, "ms")
    lines(7, 76, 41, 8)
    a.box(5, 68, 77, 75, orange, None, 1, 2)
    a.text(41, 74, "SHAKE ONCE A MONTH", 6.6, "#efe9df", "bold", 68, "ms")
    lines(7, 76, 78, 3)
    a.box(79, 2, 157, 38, blue)
    a.text(118, 16, "EMBER 3.3 kg", 13, "#e8e6e0", "bold", 72, "ms")
    a.text(118, 25, "stored pressure", 7, "#c9b45a", "plain", None, "ms")
    a.text(118, 34, "DRY POWDER (ABC)", 9, "#d9c04a", "bold", 72, "ms")
    a.text(118, 50, "Made in five places", 8, grey, "bold", 72, "ms")
    for i in range(3):
        a.box(80, 54 + i * 5.4, 156, 54.7 + i * 5.4, grey)
    for x in (80, 99, 118, 137, 155.3):
        a.box(x, 54, x + 0.7, 65, grey)
    a.text(118, 76, "UMBER & SONS", 10, "#222222", "bold", 72, "ms")
    lines(90, 150, 80, 2)
    a.box(160, 4, 232, 11, orange, None, 1, 2)
    a.text(196, 10, "PIN, AIM, PRESS", 6.6, "#efe9df", "bold", 68, "ms")
    for i, words in enumerate(("1", "2", "3")):
        x = 170 + i * 26
        a.d.ellipse([(x - 9) * FINE, 15 * FINE, (x + 9) * FINE, 33 * FINE], "#dcd9d2", "#a03028", 5)
        a.text(x, 29, words, 13, "#a03028", "bold", None, "ms")
    a.box(158, 38, 161, 84, blue)
    lines(165, 208, 39, 11)
    for i in range(64):  # a square of dots that some machine could read once
        if (i * i * 7 + i // 3 * 5) % 11 < 6:
            a.box(214 + i % 8 * 2, 42 + i // 8 * 2, 216 + i % 8 * 2, 44 + i // 8 * 2, "#222222")
    a.text(233, 84, "841025", 9, "#222222", "bold", None, "rs")
    stick(page, a, 196, 600, 0, 0.35)


def paper(page):
    """The card on a string, with the names of those who looked at the thing, or say so."""
    from PIL import Image, ImageOps
    # Its own back is empty and just as dirty.
    back = ImageOps.mirror(page.crop((518, 352, 992, 998)))
    front, hole = page.crop((16, 18, 490, 664)), 100
    mix = Image.new("L", front.size, 0)
    mix.paste(255, (24, 34, front.width - 24, front.height - 24))
    mix.paste(0, (54, 0, hole + 34, 60 - 18 + 2))
    front.paste(back, (0, 0), mix)
    red, ink = "#a83a38", "#2b2b2b"
    a = Label(front.width, front.height)
    a.box(40, 43, 451, 612, None, red, 12)
    a.box(40, 43, 451, 119, red)
    a.text(246, 97, "LAST LOOKED AT", 44, "#d5cfc8", "fat", 330, "ms")
    rows = [119, 170, 218]
    for y in rows + [276] + [308 + i * 32 for i in range(9)]:
        a.box(52, y, 303 if 300 < y < 560 else 439, y + 1.6, ink)
    a.box(52, 216, 439, 221, red)
    for x, y0, y1 in ((142, 119, 218), (232, 119, 218), (324, 119, 218), (122, 220, 566), (236, 220, 566), (302, 220, 566)):
        a.box(x, y0, x + 1.6, y1, ink)
    for x, y, words in ((97, 152, "YEAR"), (278, 152, "PLACE"), (97, 201, "NUMBER"), (278, 201, "KIND")):
        a.text(x, y, words, 22, ink, "bold", 80, "ms")
    for x, y, words in ((187, 156, "2188"), (381, 156, "Stair A"), (187, 206, "EX-33"), (381, 206, "Powder")):
        a.text(x, y, words, 36, "#1d2440", "pen", 84, "ms")
    for x, words in ((87, "DATE"), (179, "WHO"), (269, "RESULT"), (370, "LOOK AT")):
        a.text(x, 254, words, 22, ink, "bold", 60, "ms")
    entries = (("3/4", "J. Umber", "good"), ("4/3", "M. Lin", "good"), ("5/3", "R. Vega", "good"), ("6/5", "J. Umber", "light"), ("7/3", "M. Lin", "good"), ("8/7", "R. Vega", "good?"), ("9/5", "nobody", "-"))
    for i, (date, who, how) in enumerate(entries):
        pen = ("#1f1f1f", "#54555c", "#2a3b52")[i % 3]
        for x, words, room in ((87, date, 60), (179, who, 104), (269, how, 56)):
            a.text(x, 301 + i * 32, words, 31, pen, "pen", room, "ms")
    for i, words in enumerate(("Is it there", "Can one reach it", "Is it the right one", "The sign above", "The bottle", "The lever", "Hose and nozzle", "The needle", "The powder", "The pin")):
        a.box(311, 298 + i * 26.5, 315, 302 + i * 26.5, ink)
        a.text(321, 307 + i * 26.5, words, 19, ink, "plain", 112)
    small = a.im.resize(a.size, Image.LANCZOS)
    # Printed on this very paper: where it is rubbed bare, the print is gone too.
    bare = back.convert("L").point(lambda v: 255 if v < 226 else max(60, 255 - (v - 226) * 9))
    from PIL import ImageChops
    print_ = Image.new("RGBA", small.size)
    print_.paste(small, (0, 0))
    front.paste(small.convert("RGB"), (0, 0), ImageChops.multiply(small.getchannel("A"), bare))
    page.paste(front, (16, 18))


LABELS = {"korean_public_payphone_01_diff_1k.jpg": payphone, "korean_fire_extinguisher_01_body_diff_1k.jpg": extinguisher,
          "korean_fire_extinguisher_01_paper_diff_1k.jpg": paper}


def english(path, work):
    """The picture that is to be packed instead of this one: itself, or a repainted copy in the
    folder `work`."""
    paint = LABELS.get(Path(path).name)
    if not paint:
        return path
    from PIL import Image
    page = Image.open(path).convert("RGB")
    paint(page)
    out = Path(work) / (Path(path).stem + ".png")
    page.save(out)
    return out


if __name__ == "__main__":
    for name in LABELS:
        print(english(next((SOURCE / "clutter").glob(f"*/textures/{name}")), sys.argv[1]))
