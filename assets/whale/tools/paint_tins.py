"""Draws tins.webp, an atlas of 1024 x 1024: five labels of paint tins unrolled, one above the other,
the wrap of a can for throwing at (1988), and in the last quarter two lids, the top of a can and bare tin.

  python3 -I assets/whale/tools/paint_tins.py [a copy as jpg]
"""
import math, os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
fonts = os.path.join(os.path.dirname(here), "shared", "fonts")
font = lambda size: ImageFont.truetype(os.path.join(fonts, "Inter-SemiBold.ttf"), size)
S, ROW = 1024, 128
PAINTS = [("LAGOON", (38, 140, 146)), ("CORAL", (210, 84, 58)), ("SUNSHINE", (226, 170, 40)), ("DEEP END", (32, 70, 112)), ("FOAM", (232, 227, 212))]
TIN, PAPER, INK = (150, 153, 152), (233, 227, 211), (36, 42, 48)
r = np.random.default_rng(5)

def noise(w, h, cells, seed):
    out, amp, total = np.zeros((h, w), np.float32), 1.0, 0.0
    for k in range(4):
        g = np.random.default_rng(seed * 31 + k)
        n = cells * 2 ** k
        small = g.random((max(2, int(n * h / w)) + 3, n + 3)).astype(np.float32)
        out += np.asarray(Image.fromarray(small).resize((w, h), Image.BICUBIC)) * amp; total += amp; amp *= 0.55
    return out / total

atlas = Image.new("RGB", (S, S), TIN)
BIG = 2
for row, (name, paint) in enumerate(PAINTS):
    im = Image.new("RGB", (S * BIG, ROW * BIG), PAPER); d = ImageDraw.Draw(im)
    for half in (0, 1):
        x0 = half * S * BIG // 2
        d.rectangle([x0 + 26, 14, x0 + 420, 242], fill=paint)
        pale = sum(paint) > 560
        d.text((x0 + 223, 74), "PHASE TWO", font=font(54), fill=INK if pale else PAPER, anchor="mm")
        d.text((x0 + 223, 150), name, font=font(76 if len(name) < 8 else 70), fill=INK if pale else PAPER, anchor="mm")
        d.text((x0 + 223, 214), "POOL PAINT   2.5 L", font=font(30), fill=INK if pale else PAPER, anchor="mm")
        # The small print, a wave and a swatch.
        for k in range(8):
            d.line([x0 + 452, 34 + k * 15, x0 + 640 - 30 * (k % 3), 34 + k * 15], fill=(138, 134, 126), width=4)
        pts = [(x0 + 452 + t, 182 + 14 * math.sin(t / 17)) for t in range(0, 200, 4)]
        d.line(pts, fill=paint, width=12, joint="curve")
        d.line([(x, y + 26) for x, y in pts], fill=INK, width=5, joint="curve")
        d.rectangle([x0 + 686, 30, x0 + 826, 226], outline=INK, width=5)
        d.multiline_text((x0 + 756, 128), "KEEP\nOUT OF\nTHE SEA", font=font(30), fill=INK, anchor="mm", align="center", spacing=8)
    # What ran down it when it was poured.
    for _ in range(7):
        x, long, w = r.uniform(0, S * BIG), r.uniform(0.15, 0.95) * ROW * BIG, r.uniform(7, 17)
        for o in (-S * BIG, 0, S * BIG):
            d.rounded_rectangle([x + o - w, -40, x + o + w, long], radius=w, fill=tuple(int(c * 0.94) for c in paint))
            d.ellipse([x + o - w * 1.25, long - w * 2.2, x + o + w * 1.25, long + w * 0.4], fill=tuple(int(c * 0.94) for c in paint))
            d.line([x + o - w * 0.4, 0, x + o - w * 0.4, long - w], fill=tuple(min(255, int(c * 1.12) + 8) for c in paint), width=3)
    im = im.resize((S, ROW), Image.LANCZOS)
    a = np.asarray(im, np.float32)
    dirt = noise(S, ROW, 14, 20 + row)[..., None]
    a *= 0.80 + 0.28 * dirt
    rust = np.clip((noise(S, ROW, 40, 40 + row) - 0.62) * 9, 0, 1) * np.clip((np.abs(np.linspace(-1, 1, ROW)) - 0.72) * 5, 0, 1)[:, None]
    a = a * (1 - rust[..., None] * 0.7) + np.array([112, 66, 36]) * rust[..., None] * 0.7
    atlas.paste(Image.fromarray(a.clip(0, 255).astype(np.uint8)), (0, row * ROW))

# The can of 1988: stripes with a band of stars.
im = Image.new("RGB", (S * BIG, ROW * BIG), (240, 235, 222)); d = ImageDraw.Draw(im)
for k in range(16):
    if k % 2 == 0:
        d.rectangle([k * 128, 0, k * 128 + 127, 256], fill=(206, 66, 48))
d.rectangle([0, 78, S * BIG, 178], fill=(30, 74, 112))
for k in range(16):
    cx, cy = k * 128 + 64, 128
    pts = [(cx + (40 if j % 2 == 0 else 16) * math.sin(j * math.pi / 5), cy - (40 if j % 2 == 0 else 16) * math.cos(j * math.pi / 5)) for j in range(10)]
    d.polygon(pts, fill=(240, 235, 222))
atlas.paste(im.resize((S, ROW), Image.LANCZOS), (0, 5 * ROW))

# Lids: tin with a pressed ring, dipped in what is inside.
def lid(box, paint, seed):
    n = 256; yy, xx = np.mgrid[0:n, 0:n].astype(np.float32) / n * 2 - 1
    d = np.hypot(xx, yy); a = np.ones((n, n, 3), np.float32) * np.array(TIN)
    a *= (0.86 + 0.16 * noise(n, n, 10, seed))[..., None]
    for ring, dark in [(0.90, 0.62), (0.80, 1.16), (0.76, 0.70), (0.52, 1.10), (0.49, 0.80)]:
        a *= (1 + (dark - 1) * np.exp(-((d - ring) / 0.012) ** 2))[..., None]
    if paint:
        wet = np.clip((noise(n, n, 5, seed + 3) + 0.34 * np.exp(-((d - 0.84) / 0.10) ** 2) - 0.64) * 14, 0, 1)[..., None]
        a = a * (1 - wet) + np.array(paint) * wet
    return Image.fromarray(a.clip(0, 255).astype(np.uint8))
atlas.paste(lid(0, PAINTS[0][1], 60), (0, 768))
atlas.paste(lid(0, PAINTS[1][1], 64), (256, 768))
atlas.paste(lid(0, None, 68), (512, 768))
atlas.save(os.path.join(here, "tins.webp"), quality=86, method=6)
if len(sys.argv) > 1:
    atlas.save(sys.argv[1], quality=90)
