"""Draws the words about calling the whale over their places in pictures that the other tools make: the
roundel round the gong in opening.jpg, the boards at the deck in signs.jpg, on the lower end of the
striped towels, and what the drawings say of its rail. Run it after paint_opening.py and
paint_site.py:

  python3 -I assets/whale/tools/paint_calls.py
"""
import math, os, site, sys
sys.path.append(site.getusersitepackages())
from PIL import Image, ImageDraw, ImageFilter, ImageFont

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
fonts = os.path.join(os.path.dirname(here), "shared", "fonts")
font = lambda size: ImageFont.truetype(os.path.join(fonts, "Inter-SemiBold.ttf"), size)
NAVY, CREAM, GOLD, SEA = (24, 52, 92), (242, 236, 220), (238, 190, 84), (46, 132, 148)

def put(name, box, part):
    """`part`, drawn at four times the size, into `box` of the picture."""
    path = os.path.join(here, name); pic = Image.open(path).convert("RGB")
    pic.paste(part.resize((box[2] - box[0], box[3] - box[1]), Image.LANCZOS), box[:2])
    pic.save(path, quality=88)

# The roundel: 512 512 1024 1024.
A = Image.new("RGB", (2048, 2048), CREAM); d = ImageDraw.Draw(A)
c, R = 1024, 1000
d.ellipse([c - R + 28, c - R + 28, c + R - 28, c + R - 28], fill=NAVY)
d.ellipse([c - 600, c - 600, c + 600, c + 600], fill=SEA, outline=CREAM, width=20)
def ring(text, size, radius, colour, below=False):
    """Letters round the rim, upright at the top or at the bottom."""
    f = font(size); way = -1 if below else 1
    at = (math.pi if below else 0) - way * d.textlength(text, font=f) / 2 / radius
    for k, letter in enumerate(text):
        half = way * d.textlength(letter, font=f) / 2 / radius; at += half
        g = Image.new("L", (size * 2, size * 2), 0)
        ImageDraw.Draw(g).text((size, size), letter, font=f, fill=255, anchor="mm")
        g = g.rotate(-math.degrees(at) + (180 if below else 0), Image.BICUBIC)
        A.paste(colour, (round(c + radius * math.sin(at)) - size, round(c - radius * math.cos(at)) - size), g); at += half
ring("CALL THE WHALE", 208, 790, CREAM); ring("SHE COMES TO THE DECK", 148, 790, GOLD, True)
put("opening.jpg", (512, 512, 1024, 1024), A)

# Two boards: 0 904 512 1024 and 512 904 1024 1024.
for x, ground, words, size, ink in ((0, NAVY, "WHALE STOP", 250, CREAM), (512, SEA, "SHE WAITS FOR YOU", 166, CREAM)):
    B = Image.new("RGB", (2048, 480), ground); q = ImageDraw.Draw(B)
    q.rectangle([24, 24, 2023, 455], outline=CREAM, width=12)
    q.text((1024, 240), words, font=font(size), fill=ink, anchor="mm")
    put("signs.jpg", (x, 904, x + 512, 1024), B)

# The drawings: the paper under the old words, taken from beside them, and the new words on it.
path = os.path.join(here, "drawings.jpg"); pic = Image.open(path).convert("RGB"); d = ImageDraw.Draw(pic)
INK, RED, WHITE = (28, 44, 84), (176, 40, 32), (214, 226, 238)
for box, clean, at, words, size, ink in (
    ((490, 376, 626, 406), (0, 34), (494, 381), "WHALE (ON RAIL)", 17, INK),
    ((684, 126, 806, 166), (0, 44), (692, 134), "no rail?", 20, RED),
    ((1288, 30, 1450, 56), (340, 0), (1292, 33), "2 No. STEEL CABLES", 15, WHITE),
):
    part = pic.crop([box[0] + clean[0], box[1] + clean[1], box[2] + clean[0], box[3] + clean[1]])
    soft = Image.new("L", part.size, 0); ImageDraw.Draw(soft).rectangle([5, 4, part.width - 6, part.height - 5], fill=255)
    pic.paste(part, box[:2], soft.filter(ImageFilter.GaussianBlur(2)))
    d.text(at, words, font=font(size), fill=ink)
pic.save(path, quality=88)
