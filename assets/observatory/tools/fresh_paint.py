#!/usr/bin/env python3
"""fresh_paint.py FONT OUT.png   the signs of `paint.png` as they were when the paint was new.

Same places and sizes as in `paint.png`, so that the same cards show either. FONT is any narrow bold
face; nothing of it is kept but the drawn letters."""
import sys
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

S = 4
W, H = 1024, 512
RED, CREAM, TEAL, NAVY = (172, 62, 46), (226, 218, 196), (34, 112, 104), (36, 54, 70)
font, out = sys.argv[1:3]
art = Image.new("RGB", (W * S, H * S), RED)
mask = Image.new("L", (W * S, H * S), 0)


def shape(colour, draw):
    """Puts down one colour: wherever `draw` draws, and a little beyond it under the edge."""
    own = Image.new("L", art.size, 0)
    draw(ImageDraw.Draw(own))
    wide = own.resize((W, H)).filter(ImageFilter.MaxFilter(5)).resize(art.size)
    art.paste(colour, mask=ImageChops.subtract(wide, mask))
    art.paste(colour, mask=own)
    mask.paste(255, mask=own)


def words(text, box, colour):
    """`text` drawn to fill `box` from edge to edge."""
    face = ImageFont.truetype(font, 600)
    x0, y0, x1, y1 = face.getbbox(text)
    glyphs = Image.new("L", (x1 - x0, y1 - y0), 0)
    ImageDraw.Draw(glyphs).text((-x0, -y0), text, font=face, fill=255)
    glyphs = glyphs.resize(((box[2] - box[0]) * S, (box[3] - box[1]) * S), Image.LANCZOS)
    shape(colour, lambda d: d.bitmap((box[0] * S, box[1] * S), glyphs, fill=255))


def at(*points):
    return [(x * S, y * S) for x, y in points]


arrow = at((31, 122), (166, 37), (166, 90), (310, 90), (310, 159), (166, 159), (166, 208))
shape(RED, lambda d: d.polygon(arrow, fill=255))
words("SLIDES", (349, 24, 666, 133), CREAM)
words("MOON CHUTE  ·  1 OF 4", (349, 165, 662, 198), TEAL)


def waves(d):
    import math
    for y in (75, 122, 170):
        for k in range(241 * 2):
            x = 748 + k / 2
            c = y + 15 * math.sin((x - 748) / 241 * math.tau * 1.5 + 2.6)
            d.ellipse([(x - 8) * S, (c - 8) * S, (x + 8) * S, (c + 8) * S], fill=255)


shape(TEAL, waves)
shape(RED, lambda d: d.rectangle([0, 264 * S, W * S, 301 * S], fill=255))
shape(CREAM, lambda d: d.rectangle([0, 305 * S, W * S, 314 * S], fill=255))
shape(NAVY, lambda d: d.rounded_rectangle([4 * S, 332 * S, 377 * S, 508 * S], 10 * S, fill=255))
shape((232, 226, 208), lambda d: d.rounded_rectangle([10 * S, 338 * S, 371 * S, 502 * S], 6 * S, fill=255))
words("ONE RIDER AT A TIME", (23, 346, 294, 377), NAVY)
words("FEET FIRST · ARMS CROSSED", (23, 396, 309, 420), RED)
words("Wait for the green lamp before you go.", (23, 443, 293, 459), NAVY)
words("No glass, no running, no diving.", (23, 467, 245, 483), NAVY)
shape(TEAL, lambda d: d.ellipse([400 * S, 336 * S, 558 * S, 496 * S], fill=255))
shape(CREAM, lambda d: d.ellipse([415 * S, 351 * S, 543 * S, 481 * S], fill=255))
words("1", (460, 366, 494, 466), TEAL)
small = art.resize((W, H), Image.LANCZOS).convert("RGBA")
small.putalpha(mask.resize((W, H), Image.LANCZOS))
small.quantize(64, method=Image.Quantize.FASTOCTREE).convert("RGBA").save(out, optimize=True)
