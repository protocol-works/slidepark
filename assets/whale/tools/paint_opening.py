"""Draws what only the finished hall of August 1988 has, and the paint of the mixer:
leaves.webp (four leaves and four flowers, cut out), opening.jpg (the tubs of ice cream, the boards
of the bar, the whale's roundel, straw, the mural) and drum.jpg (worn orange enamel).

  python3 -I assets/whale/tools/paint_opening.py <leaves> <flowers> <tubs> <mural> <enamel>
"""
import math, os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
fonts = os.path.join(os.path.dirname(here), "shared", "fonts")
font = lambda size: ImageFont.truetype(os.path.join(fonts, "Inter-SemiBold.ttf"), size)
leaves, flowers, tubs, mural, enamel = (Image.open(p).convert("RGB") for p in sys.argv[1:6])

# --- Leaves and flowers, 1024 x 1024 -----------------------------------------------------------
def cut(pic, dark, grey):
    """The picture and a mask of what stands on its white ground: the ground is at least as light as
    `dark`, its shadows as well, and no more coloured than `grey`."""
    a = np.asarray(pic, np.float32)
    low, spread = a.min(-1), a.max(-1) - a.min(-1)
    ground = Image.fromarray(np.where((low > dark) & (spread < grey), 255, 0).astype(np.uint8))
    ImageDraw.Draw(ground).rectangle([0, 0, pic.width - 1, pic.height - 1], outline=255, width=3)
    ImageDraw.floodfill(ground, (0, 0), 128)
    # The gaps in the split leaf are shut off from the rest of the ground.
    solid = np.where(np.asarray(ground) == 128, 0, 255).astype(np.uint8)
    mask = Image.fromarray(solid).filter(ImageFilter.MinFilter(3)).filter(ImageFilter.GaussianBlur(0.8))
    return a, np.asarray(mask, np.float32) / 255

def islands(mask, least=24):
    """Left and right of every column that has something in it."""
    has = mask.max(0) > 0.5
    edges = np.flatnonzero(np.diff(np.r_[0, has.astype(int), 0]))
    return [(l, r) for l, r in zip(edges[::2], edges[1::2]) if r - l > least]

def box(x, r):
    """Mean over a square of 2 r + 1 pixels."""
    for axis in (0, 1):
        pad = [(0, 0)] * x.ndim; pad[axis] = (r + 1, r)
        c = np.cumsum(np.pad(x, pad, mode="edge"), axis, dtype=np.float64)
        n = x.shape[axis]; take = lambda a, b: np.take(c, range(a, b), axis)
        x = ((take(2 * r + 1, 2 * r + 1 + n) - take(0, n)) / (2 * r + 1)).astype(np.float32)
    return x

def bleed(rgb, mask):
    """Colours for the transparent part, or the edges go pale when the picture is made smaller."""
    out, have = rgb * (mask[..., None] > 0.98), (mask > 0.98).astype(np.float32)[..., None]
    for r in (2, 4, 8, 16, 32):
        s, n = box(out, r), box(have, r)
        fill = s / np.maximum(n, 1e-4)
        take = (have < 0.5) & (n > 1e-3)
        out = np.where(take, fill, out); have = np.where(take, 1, have)
    return out

atlas = np.zeros((1024, 1024, 4), np.float32); atlas[..., :3] = (70, 100, 40)
def lay(pic, box, upright):
    """Every island of `pic` into a cell of its own in `box` = (left, top, cell width, height)."""
    rgb, mask = cut(pic, *((140, 30) if upright else (242, 10)))
    if upright:  # the gaps between the fingers of the second leaf
        gap = (rgb.min(-1) > 150) & (rgb.max(-1) - rgb.min(-1) < 30)
        mask = np.minimum(mask, 1 - np.asarray(Image.fromarray((gap * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(3)), np.float32) / 255)
    x0, y0, w, h = box
    for k, (l, r) in enumerate(islands(mask)[:4]):
        part = mask[:, l:r]; rows = np.flatnonzero(part.max(1) > 0.5); t, b = rows[0], rows[-1] + 1
        c, m = bleed(rgb[t:b, l:r], mask[t:b, l:r]), mask[t:b, l:r]
        size = (w - 12, h - 12)
        if not upright:
            s = min(size[0] / (r - l), size[1] / (b - t)); size = (round((r - l) * s), round((b - t) * s))
        im = Image.fromarray(c.clip(0, 255).astype(np.uint8)).resize(size, Image.LANCZOS)
        mk = Image.fromarray((m * 255).astype(np.uint8)).resize(size, Image.LANCZOS)
        x, y = x0 + k * w + (w - size[0]) // 2, y0 + (h - size[1]) // 2
        cell = atlas[y0:y0 + h, x0 + k * w:x0 + (k + 1) * w]
        cell[..., :3] = np.asarray(im, np.float32).mean((0, 1))
        atlas[y:y + size[1], x:x + size[0]] = np.dstack([np.asarray(im, np.float32), np.asarray(mk, np.float32)])
lay(leaves, (0, 0, 256, 768), True)
lay(flowers, (0, 768, 256, 256), False)
Image.fromarray(atlas.clip(0, 255).astype(np.uint8)).save(os.path.join(here, "leaves.webp"), quality=84, method=6, exact=True)

# --- The opening, an atlas of 1024 x 1024 (drawn at twice that) ----------------------------------
NAVY, CREAM, CORAL, GOLD, SEA = (24, 52, 92), (242, 236, 220), (206, 78, 54), (238, 190, 84), (46, 132, 148)
A = Image.new("RGB", (2048, 2048), CREAM); d = ImageDraw.Draw(A)
A.paste(tubs.resize((1024, 768), Image.LANCZOS), (0, 0))                       # 0 0 512 384
A.paste(mural.resize((1024, 1024), Image.LANCZOS), (1024, 0))                  # 512 0 1024 512
# The price board of the bar: 0 384 512 640.
d.rectangle([0, 768, 1023, 1279], fill=NAVY); d.rectangle([20, 788, 1003, 1259], outline=CREAM, width=6)
d.text((512, 872), "ICES", font=font(150), fill=GOLD, anchor="mm")
for k, (name, price) in enumerate((("ONE SCOOP", "45p"), ("TWO SCOOPS", "80p"), ("THE WHALE", "1.20"))):
    y = 1000 + k * 92
    d.text((80, y), name, font=font(62), fill=CREAM, anchor="lm"); d.text((944, y), price, font=font(62), fill=CREAM, anchor="rm")
    d.line([(90 + d.textlength(name, font=font(62)), y + 18), (930 - d.textlength(price, font=font(62)), y + 18)], fill=(96, 124, 160), width=4)
# The roundel round the hooter: 512 512 1024 1024.
cx, cy, R = 1536, 1536, 500
d.rectangle([1024, 1024, 2047, 2047], fill=CREAM)
d.ellipse([cx - R, cy - R, cx + R, cy + R], fill=CREAM); d.ellipse([cx - R + 14, cy - R + 14, cx + R - 14, cy + R - 14], fill=NAVY)
d.ellipse([cx - 300, cy - 300, cx + 300, cy + 300], fill=SEA, outline=CREAM, width=10)
def ring(text, size, radius, start, flip=False):
    """Letters round the rim, upright at the top or, with `flip`, at the bottom."""
    f = font(size); total = sum(d.textlength(c, font=f) for c in text); at = start - total / 2 / radius * (-1 if flip else 1)
    for c in text:
        w = d.textlength(c, font=f); half = w / 2 / radius * (-1 if flip else 1); at += half
        g = Image.new("L", (size * 2, size * 2), 0); ImageDraw.Draw(g).text((size, size), c, font=f, fill=255, anchor="mm")
        g = g.rotate(-math.degrees(at) + (180 if flip else 0), Image.BICUBIC)
        A.paste(CREAM, (round(cx + radius * math.sin(at)) - size, round(cy - radius * math.cos(at)) - size), g); at += half
ring("SAY HELLO TO THE WHALE", 92, 396, 0.0); ring("SHE ANSWERS", 92, 396, math.pi, True)
# Three strips, 512 x 64 each, from 640: take a ring, one at a time, towels.
for k, (ground, text) in enumerate(((SEA, "TAKE A RING"), (NAVY, "ONE AT A TIME"), (CORAL, "TOWELS  50p"))):
    d.rectangle([0, 1280 + 128 * k, 1023, 1407 + 128 * k], fill=ground)
    d.text((512, 1344 + 128 * k), text, font=font(92), fill=CREAM, anchor="mm")
# Straw, plaited: 0 832 256 1024.
h, w = 384, 512; yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
band = (yy % 32) / 32; way = np.where((yy // 32) % 2 == 0, 1, -1)
strand = np.abs(((xx + way * (band - 0.5) * 34) / 16) % 1 - 0.5) * 2
r = np.random.default_rng(3).random((h // 32 + 1, w // 16 + 1))
tone = r[(yy // 32).astype(int), (xx // 16).astype(int)]
shade = (0.62 + 0.38 * np.sin(band * math.pi)) * (0.70 + 0.30 * np.sqrt(np.clip(1 - strand, 0, 1))) * (0.86 + 0.18 * tone)
A.paste(Image.fromarray((shade[..., None] * np.array([232, 200, 136])).clip(0, 255).astype(np.uint8)), (0, 1664))
# The water level, in decimetres: 256 832 512 896 of the atlas, read along its length.
L = Image.new("RGB", (512, 128), GOLD); q = ImageDraw.Draw(L)
for k in range(26):
    x = k * 20; q.rectangle([x, 0, x + 2, 64 if k % 5 == 0 else 34], fill=NAVY)
for k in range(5):
    q.text((k * 100 + 44, 92), f"0.{k + 2}", font=font(44), fill=NAVY, anchor="mm")
A.paste(L, (512, 1664))
# Sand bucket, fish and shells round it: 256 896 512 1024.
B = Image.new("RGB", (512, 256), CORAL); q = ImageDraw.Draw(B)
for k in range(4):
    x = 64 + k * 128; s = [(x + 46 * math.cos(a) * (1 if j % 2 == 0 else 0.46), 128 - 46 * math.sin(a) * (1 if j % 2 == 0 else 0.46)) for j in range(10) for a in [math.pi / 2 + j * math.pi / 5]]
    q.polygon(s, fill=GOLD)
q.rectangle([0, 0, 512, 22], fill=CREAM); q.rectangle([0, 234, 512, 256], fill=CREAM)
A.paste(B, (512, 1792))
g = np.asarray(A.resize((1024, 1024), Image.LANCZOS), np.float32)
Image.fromarray(g.clip(0, 255).astype(np.uint8)).save(os.path.join(here, "opening.jpg"), quality=86)

# --- Enamel, 512, carries on over its sides -------------------------------------------------------
e = np.asarray(enamel.resize((640, 512), Image.LANCZOS), np.float32); k = np.linspace(0, 1, 128)[None, :, None]
e[:, :128] = e[:, :128] * k + e[:, 512:] * (1 - k)
Image.fromarray(e[:, :512].clip(0, 255).astype(np.uint8)).save(os.path.join(here, "drum.jpg"), quality=84)
