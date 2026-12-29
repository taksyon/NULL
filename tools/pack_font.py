"""Turn the typeface of the user interface into one picture the game can scale freely.

    nix-shell -p 'python3.withPackages(p: [p.freetype-py])' --run 'python3 -B tools/pack_font.py'

The picture does not hold the letters themselves but, for every pixel, how far away
the nearest edge of a letter is (a "distance field"). The graphics card finds the
exact edge from that at any size, so the same small picture gives sharp subtitles
and a sharp title. FreeType calculates the distances.

assets/packed/font.nfn, little endian:
    b"NFN1", u32 width, u32 height, u32 number of faces
    per face, for each character from space to ~ :
        f32 x7: left, top, right, bottom in the picture (0..1, zeros if empty),
                offset right and up from the pen, and the step to the next letter.
                Offsets and steps are in units of the letter size (em).
    width * height bytes of distances: 128 is the edge, more is inside
"""
from pathlib import Path
import struct

import freetype

ROOT = Path(__file__).resolve().parents[1] / "assets"
FACES = ["BarlowCondensed-Medium.ttf", "BarlowCondensed-Bold.ttf"]
SIZE = 60            # pixels per em
WIDTH = 1024
RENDER_SDF = 5       # FT_RENDER_MODE_SDF. Distances reach 8 pixels to each side.

x = y = tall = 0
canvas = bytearray()


def blit(bitmap, left, top):
    """Copy a letter into the picture, making it taller when needed."""
    need = (top + bitmap.rows + 1) * WIDTH
    if len(canvas) < need:
        canvas.extend(bytes(need - len(canvas)))
    data = bytes(bitmap.buffer)
    for row in range(bitmap.rows):
        start = (top + row) * WIDTH + left
        canvas[start:start + bitmap.width] = data[row * bitmap.pitch:row * bitmap.pitch + bitmap.width]


boxes = []
for name in FACES:
    face = freetype.Face(str(ROOT / "source" / "fonts" / name))
    face.set_pixel_sizes(0, SIZE)
    for code in range(32, 127):
        face.load_char(chr(code), freetype.FT_LOAD_NO_HINTING)
        step = face.glyph.linearHoriAdvance / 65536 / SIZE
        if face.glyph.outline.n_points == 0:
            boxes.append((0, 0, 0, 0, 0., 0., step))
            continue
        face.glyph.render(RENDER_SDF)
        b = face.glyph.bitmap
        if x + b.width + 1 > WIDTH:
            x, y, tall = 0, y + tall + 1, 0
        blit(b, x, y)
        boxes.append((x, y, x + b.width, y + b.rows, face.glyph.bitmap_left / SIZE, face.glyph.bitmap_top / SIZE, step))
        x, tall = x + b.width + 1, max(tall, b.rows)

height = (len(canvas) // WIDTH + 3) // 4 * 4
canvas.extend(bytes(height * WIDTH - len(canvas)))
out = b"NFN1" + struct.pack("<3I", WIDTH, height, len(FACES))
for left, top, right, bottom, *rest in boxes:
    out += struct.pack("<7f", left / WIDTH, top / height, right / WIDTH, bottom / height, *rest)
(ROOT / "packed" / "font.nfn").unlink(missing_ok=True)  # It may be a link to a shared file.
(ROOT / "packed" / "font.nfn").write_bytes(out + canvas)
print(f"{len(boxes)} letters, {WIDTH}x{height}")
