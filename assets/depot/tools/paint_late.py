#!/usr/bin/env python3
"""Paints late_albedo.jpg: every sign, tag and paper of the depot's last lap on one sheet, 2048 pixels wide.

Usage: paint_late.py ASSETS_DIR
The places on the sheet are in pixels of 1024, as in src/zones/depot/late/sheet.rs.
"""

import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

ROOT = Path(sys.argv[1])
FONT = ROOT / "shared/fonts/Inter-SemiBold.ttf"
S = 2
RNG = np.random.default_rng(1988)
sheet = Image.new("RGB", (1024 * S, 1024 * S), (128, 120, 108))


def noise(w, h, cells, seed):
    rng = np.random.default_rng(seed)
    out = np.zeros((h, w), np.float32)
    amp = 1.0
    for k in range(4):
        n = cells * 2**k
        small = rng.random((max(2, n * h // max(w, h) + 2), max(2, n * w // max(w, h) + 2)))
        img = Image.fromarray((small * 255).astype(np.uint8)).resize((w, h), Image.BICUBIC)
        out += amp * (np.asarray(img, np.float32) / 255 - 0.5)
        amp *= 0.55
    return out


def worn(img, by, seed, tint=(150, 128, 96)):
    """Uneven, a little soiled, more towards the edges."""
    a = np.asarray(img, np.float32)
    h, w = a.shape[:2]
    n = noise(w, h, 5, seed)[..., None]
    y, x = np.mgrid[0:h, 0:w]
    edge = np.minimum(np.minimum(x, w - x), np.minimum(y, h - y)) / (0.12 * min(w, h))
    edge = (1 - np.clip(edge, 0, 1))[..., None]
    k = np.clip(by * (0.4 + 1.2 * n + 0.8 * edge), 0, 0.8)
    a = a * (1 - k) + a * np.array(tint, np.float32) / 190 * k
    return Image.fromarray(np.clip(a + RNG.normal(0, 1.6, a.shape), 0, 255).astype(np.uint8))


def font(px):
    return ImageFont.truetype(str(FONT), int(px * S))


def text(d, at, what, px, fill, anchor="mm", wide=1.0, spread=0):
    """Letters `wide` times as wide as they come, `spread` px apart."""
    f = font(px)
    glyphs = []
    total = 0
    for ch in what:
        w = d.textlength(ch, font=f)
        glyphs.append((ch, w))
        total += w * wide + spread * S
    total -= spread * S
    img = Image.new("L", (int(total) + 8, int(px * S * 1.5)), 0)
    x = 0
    for ch, w in glyphs:
        g = Image.new("L", (int(w) + 6, img.height), 0)
        ImageDraw.Draw(g).text((3, img.height / 2), ch, font=f, fill=255, anchor="lm")
        g = g.resize((max(1, int(g.width * wide)), g.height), Image.LANCZOS)
        img.paste(ImageChops.lighter(g, img.crop((int(x), 0, int(x) + g.width, g.height))), (int(x), 0))
        x += w * wide + spread * S
    px0 = at[0] * S - (img.width / 2 if anchor[0] == "m" else 0)
    py0 = at[1] * S - img.height / 2
    d._image.paste(Image.new("RGB", img.size, fill), (int(px0), int(py0)), img)


def new(w, h, fill):
    img = Image.new("RGB", (w * S, h * S), fill)
    return img, ImageDraw.Draw(img)


def put(img, x, y):
    sheet.paste(img, (x * S, y * S))


def box(d, x0, y0, x1, y1, r=0, **kw):
    if "width" in kw:
        kw["width"] = int(kw["width"] * S)
    d.rounded_rectangle([x0 * S, y0 * S, x1 * S, y1 * S], r * S, **kw)


# --- SKY: a route board of 1936, cream letters on black enamel, seen through a grey picture. ------
img, d = new(512, 160, (30, 30, 32))
box(d, 9, 9, 503, 151, 8, outline=(214, 208, 190), width=4)
text(d, (256, 80), "SKY", 118, (226, 220, 202), wide=1.32, spread=26)
for x in (24, 488):
    for y in (24, 136):
        d.ellipse([(x - 5) * S, (y - 5) * S, (x + 5) * S, (y + 5) * S], fill=(120, 116, 106))
put(worn(img, 0.28, 1), 0, 0)

# --- LATE TRAM, hung in the shut gate. -----------------------------------------------------------
img, d = new(512, 160, (236, 226, 200))
box(d, 8, 8, 504, 152, 10, outline=(142, 38, 34), width=5)
text(d, (256, 62), "LATE TRAM", 62, (142, 38, 34), wide=1.06, spread=5)
text(d, (256, 118), "NOBODY  RIDES  INCOMPLETE", 21, (60, 48, 40), spread=2)
put(worn(img, 0.3, 2), 512, 0)

# --- The film poster: this very car in the clouds, SKY on its nose. -------------------------------
W, H = 320, 480
yy, xx = np.mgrid[0 : H * S, 0 : W * S].astype(np.float32) / S
k = np.clip(yy / 380, 0, 1)[..., None]
top, low = np.array([48, 92, 128], np.float32), np.array([246, 190, 116], np.float32)
sky = top * (1 - k**1.3) + low * k**1.3
img = Image.fromarray(np.clip(sky, 0, 255).astype(np.uint8))
d = ImageDraw.Draw(img)
# Rays of the sun behind it, as printers liked them.
rays = Image.new("L", img.size, 0)
rd = ImageDraw.Draw(rays)
cx, cy = 176 * S, 300 * S
for i in range(16):
    a = i / 16 * math.tau + 0.1
    p = [(cx, cy)]
    for da in (-0.09, 0.09):
        p.append((cx + math.cos(a + da) * 900 * S, cy + math.sin(a + da) * 900 * S))
    rd.polygon(p, fill=54)
img.paste(Image.new("RGB", img.size, (255, 226, 160)), (0, 0), rays)
d = ImageDraw.Draw(img)


def cloud(x, y, r, fill):
    for dx, dy, q in [(0, 0, 1), (-0.9, 0.25, 0.7), (0.9, 0.2, 0.75), (1.6, 0.45, 0.5), (-1.6, 0.5, 0.45), (0.3, -0.5, 0.7)]:
        q *= r
        d.ellipse([(x + dx * r - q) * S, (y + dy * r - q * 0.8) * S, (x + dx * r + q) * S, (y + dy * r + q * 0.8) * S], fill=fill)


for x, y, r in [(50, 120, 20), (270, 92, 17), (286, 200, 24)]:
    cloud(x, y, r, (236, 206, 168))
# The rails, bending up out of the clouds.
for off, wide in [(-13, 5), (13, 5)]:
    pts = []
    for i in range(40):
        t = i / 39
        x = 30 + 150 * t + 40 * math.sin(t * 2.4) + off * (0.5 + 0.6 * t)
        y = 455 - 130 * t**1.5
        pts.append((x * S, y * S))
    d.line(pts, fill=(70, 48, 44), width=wide * S, joint="curve")
for i in range(15):
    t = i / 14
    x = 30 + 150 * t + 40 * math.sin(t * 2.4)
    y = 455 - 130 * t**1.5
    q = 17 * (0.5 + 0.6 * t)
    d.line([((x - q) * S, (y + 2) * S), ((x + q) * S, (y - 2) * S)], fill=(96, 64, 50), width=4 * S)
# The car from the front, a little from below.
car = Image.new("RGBA", (190 * S, 230 * S), (0, 0, 0, 0))
c = ImageDraw.Draw(car)


def r4(x0, y0, x1, y1, r, fill):
    c.rounded_rectangle([x0 * S, y0 * S, x1 * S, y1 * S], r * S, fill=fill)


r4(22, 6, 168, 30, 12, (92, 64, 52))
r4(30, 24, 160, 128, 6, (232, 214, 172))
for x0, x1 in [(38, 72), (77, 113), (118, 152)]:
    r4(x0, 38, x1, 104, 5, (255, 222, 142))
    r4(x0, 38, x1, 52, 5, (120, 92, 66))
r4(26, 112, 164, 190, 10, (136, 34, 34))
r4(26, 112, 164, 119, 2, (214, 176, 98))
r4(26, 176, 164, 180, 2, (214, 176, 98))
r4(56, 132, 134, 158, 3, (24, 24, 26))
c.ellipse([84 * S, 160 * S, 106 * S, 182 * S], fill=(255, 244, 206))
r4(20, 188, 170, 200, 4, (60, 42, 38))
c.text((95 * S, 145 * S), "SKY", font=font(23), fill=(240, 232, 208), anchor="mm")
car = car.rotate(-7, expand=True, resample=Image.BICUBIC)
img.paste(car, (92 * S, 138 * S), car)
d = ImageDraw.Draw(img)
for x, y, r in [(70, 372, 28), (176, 392, 25), (270, 378, 30), (128, 408, 24), (222, 408, 25), (20, 402, 24), (312, 408, 24)]:
    cloud(x, y, r, (250, 226, 190))
box(d, 0, 396, 320, 480, fill=(126, 34, 34))
text(d, (160, 418), "THE LATE TRAM", 31, (250, 226, 176), wide=0.98, spread=1)
# The year is as large as the title: it is what somebody without a board has to know.
text(d, (105, 444), "FILMED IN", 15, (244, 206, 150), spread=2)
text(d, (105, 461), "THIS SHED", 15, (244, 206, 150), spread=2)
text(d, (226, 453), "1936", 38, (250, 226, 176), wide=1.0, spread=2)
text(d, (160, 40), "THE GRAND SLIDE COMPANY", 13, (250, 232, 196), spread=2)
box(d, 5, 5, 315, 475, outline=(250, 226, 186), width=3)
poster = worn(img, 0.3, 3, (188, 164, 118))
a = np.asarray(poster, np.float32)
for at in (0.5,):
    line = np.exp(-(((yy / H) - at) * 260) ** 2)[..., None]
    a = a * (1 - 0.28 * line)
line = np.exp(-(((xx / W) - 0.5) * 220) ** 2)[..., None]
a = a * (1 - 0.22 * line)
put(Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)), 0, 160)

# --- The calendar of the office. ------------------------------------------------------------------
img, d = new(192, 256, (240, 234, 216))
box(d, 0, 0, 192, 62, fill=(28, 92, 122))
text(d, (96, 22), "AUGUST", 26, (246, 240, 222), spread=2)
text(d, (96, 47), "1988", 18, (246, 214, 120), spread=2)
for i, day in enumerate("MTWTFSS"):
    text(d, (21 + i * 25, 78), day, 11, (110, 100, 90))
for day in range(1, 32):  # 1 August 1988 was a Monday.
    i, j = (day - 1) % 7, (day - 1) // 7
    x, y = 21 + i * 25, 102 + j * 31
    text(d, (x, y), str(day), 15, (150, 42, 36) if i == 6 else (52, 46, 42))
    if day < 31:
        d.line([((x - 9) * S, (y + 8) * S), ((x + 9) * S, (y - 8) * S)], fill=(96, 104, 140), width=S)
    else:
        d.ellipse([(x - 14) * S, (y - 13) * S, (x + 14) * S, (y + 13) * S], outline=(196, 36, 32), width=2 * S)
        d.arc([(x - 15) * S, (y - 12) * S, (x + 13) * S, (y + 14) * S], 200, 470, fill=(196, 36, 32), width=2 * S)
put(worn(img, 0.22, 4), 320, 160)

# --- Tags on a string: one per lost thing. --------------------------------------------------------
for i in range(2):
    img, d = new(192, 80, (206, 178, 126))
    box(d, 3, 3, 189, 77, 8, outline=(160, 130, 84), width=2)
    d.ellipse([10 * S, 32 * S, 26 * S, 48 * S], fill=(150, 120, 80))
    d.ellipse([14 * S, 36 * S, 22 * S, 44 * S], fill=(40, 34, 28))
    text(d, (112, 28), "LOST", 15, (120, 84, 54), spread=5)
    text(d, (112, 54), "31. 8. 88", 26, (44, 50, 92), spread=1)
    put(worn(img, 0.35, 5 + i, (150, 120, 80)), 320, 416 + i * 80)

# --- The painted sky that hangs in the doorways. --------------------------------------------------
W, H = 416, 480
y, x = np.mgrid[0 : H * S, 0 : W * S].astype(np.float32) / S
rng = np.random.default_rng(36)
# Heaps of summer cloud: each lit from the upper left, flat and dark below, in front of those behind it.
want = 70 + 78 * (y / H)
for cx, cy, wide, high in [(330, 96, 88, 46), (92, 150, 110, 62), (300, 226, 140, 78), (110, 300, 150, 80), (340, 372, 150, 86), (130, 432, 190, 88)]:
    heads = [(cx + wide * (rng.random() - 0.5) * 1.5, cy - high * rng.random() ** 1.6 * 0.8, high * rng.uniform(0.26, 0.55)) for _ in range(26)]
    heads.sort(key=lambda head: head[1])
    for hx, hy, r in heads:
        d = np.hypot(x - hx, (y - hy) * 1.12)
        inside = np.clip((r - d) / 2.4, 0, 1) * np.clip((cy + high * 0.42 - y) / 9, 0, 1)
        lit = np.clip((-(x - hx) * 0.45 - (y - hy) * 0.9) / r, -1, 1)
        tone = 176 + 62 * lit - 40 * np.clip((y - cy) / high, 0, 1)
        want = want * (1 - inside) + tone * inside
# And then somebody painted that, with a brush as broad as a hand.
want_img = np.clip(want, 0, 255)
paint = Image.fromarray(np.clip(want * 0.9 + 8, 0, 255).astype(np.uint8))
b = ImageDraw.Draw(paint)
gy, gx = np.gradient(np.asarray(Image.fromarray(want_img.astype(np.uint8)).filter(ImageFilter.GaussianBlur(7 * S)), np.float32))
for size, count in [(7.0, 2600), (4.0, 7000), (2.2, 15000)]:
    for _ in range(count):
        px, py = rng.random() * W * S, rng.random() * H * S
        ix, iy = int(px), int(py)
        # Along the edge of a cloud, and level where there is none.
        a = math.atan2(gx[iy, ix], -gy[iy, ix] + 1e-3) if abs(gx[iy, ix]) + abs(gy[iy, ix]) > 0.10 else rng.normal(0, 0.25)
        a += rng.normal(0, 0.22)
        long, tone = size * rng.uniform(1.6, 4.2) * S, want_img[iy, ix] + rng.normal(0, 9)
        dx, dy = math.cos(a) * long / 2, math.sin(a) * long / 2
        bend = rng.normal(0, 0.16) * long
        b.line([(px - dx, py - dy), (px - dy / long * bend, py + dx / long * bend), (px + dx, py + dy)], fill=int(np.clip(tone, 0, 255)), width=max(1, int(size * 0.62 * S)), joint="curve")
base = np.asarray(paint.filter(ImageFilter.GaussianBlur(0.35 * S)), np.float32)
base = 0.86 * base + 0.14 * want
# Canvas: a weave, the seams between the widths of it, and the creases it was folded in.
base += 3.0 * np.sin(x * S * 1.5) + 3.0 * np.sin(y * S * 1.5)
for seam in (104, 208, 312):
    base -= 34 * np.exp(-(((x - seam) / 0.7) ** 2)) - 14 * np.exp(-(((x - seam - 2) / 1.0) ** 2))
for fold in (118, 239, 360):
    wander = fold + 1.6 * np.sin(x * 0.03 + fold)
    base += 17 * np.exp(-(((y - wander + 1.6) / 2.2) ** 2)) - 24 * np.exp(-(((y - wander - 1.2) / 1.6) ** 2))
for fold in (70, 262):
    wander = fold + 1.4 * np.sin(y * 0.04)
    base += 12 * np.exp(-(((x - wander + 1.4) / 2.0) ** 2)) - 17 * np.exp(-(((x - wander - 1.0) / 1.5) ** 2))
base += 7 * noise(W * S, H * S, 6, 37)
img = Image.fromarray(np.clip(np.stack([base * 1.0, base * 0.99, base * 0.96], -1), 0, 255).astype(np.uint8))
put(img, 608, 160)

# --- PHOTOS, over the booth. ----------------------------------------------------------------------
img, d = new(320, 96, (244, 232, 206))
box(d, 0, 0, 320, 96, fill=(206, 62, 74))
box(d, 6, 6, 314, 90, 8, outline=(250, 232, 200), width=3)
text(d, (160, 41), "PHOTOS", 46, (252, 238, 208), wide=1.12, spread=6)
text(d, (160, 76), "4 POSES  WHILE YOU WAIT", 13, (255, 214, 130), spread=2)
put(worn(img, 0.14, 11), 0, 640)

# --- Four pictures the booth shows outside: people, as far as there are any. `guests88.png` are four portraits
# of the guests of this game, taken with its own `studio` test and laid on coloured paper. --------------
img, d = new(320, 96, (38, 34, 34))
faces = Image.open(Path(__file__).parent / "guests88.png").convert("RGB")
for i in range(4):
    one = faces.crop((i * 74 * 2, 0, (i + 1) * 74 * 2, 84 * 2)).resize((74 * S, 84 * S), Image.LANCZOS)
    img.paste(one, ((6 + i * 78) * S, 6 * S))
put(worn(img, 0.12, 12), 0, 736)

# --- The towel on the high chair, in stripes. -----------------------------------------------------
W, H = 192, 192
y, x = np.mgrid[0 : H * S, 0 : W * S].astype(np.float32) / S
stripe = (np.floor(x / 24) % 2)[..., None]
a = np.array([52, 120, 134], np.float32) * (1 - stripe) + np.array([238, 226, 198], np.float32) * stripe
weave = 4 * (np.sin(x * S * 1.6) + np.sin(y * S * 1.6))[..., None]
put(worn(Image.fromarray(np.clip(a + weave, 0, 255).astype(np.uint8)), 0.15, 13), 320, 656)

# --- The curtain of the booth: one plain cloth, washed often, with a hem below. ---------------------
W, H = 128, 192
y, x = np.mgrid[0 : H * S, 0 : W * S].astype(np.float32) / S
a = np.zeros((H * S, W * S, 3), np.float32) + np.array([124, 58, 52], np.float32)
a += (13 * noise(W * S, H * S, 5, 21) + 7 * noise(W * S, H * S, 40, 22))[..., None]
a += 3.5 * (np.sin(x * S * 1.5) + np.sin(y * S * 1.5))[..., None]
a *= (1 - 0.30 * np.exp(-(((y - 180) / 0.8) ** 2)) - 0.16 * np.clip((y - 150) / 42, 0, 1))[..., None]
put(Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)), 896, 640)


# --- Enamelled sheet for the booth, in cream and in blue-green: chipped at its edges and round its screws. ---
def enamel(at, colour, seed):
    W, H = 192, 176
    y, x = np.mgrid[0 : H * S, 0 : W * S].astype(np.float32) / S
    a = np.zeros((H * S, W * S, 3), np.float32) + np.array(colour, np.float32)
    a *= (1 + 0.05 * noise(W * S, H * S, 4, seed) - 0.05 * np.clip((y - 120) / 56, 0, 1))[..., None]
    # Dirt that ran down from the upper edge.
    runs = np.clip(noise(W * S, H * S, 30, seed + 1).mean(0) * 5, 0, 1)[None, :] * np.exp(-y / 60)
    a = a * (1 - 0.22 * runs[..., None]) + np.array([92, 74, 56], np.float32) * 0.22 * runs[..., None]
    edge = np.minimum(np.minimum(x, W - x), np.minimum(y, H - y))
    near = edge
    for sx in (9, 96, 183):
        for sy in (9, 88, 167):
            if (sx, sy) != (96, 88):
                near = np.minimum(near, np.hypot(x - sx, y - sy) - 2.0)
    ragged = near - 2.6 * np.clip(noise(W * S, H * S, 24, seed + 2) * 1.6 - 0.35, 0, 1) * 2.2
    halo = np.clip(1.6 - ragged, 0, 1)[..., None]
    chip = np.clip((0.35 - ragged) * 3, 0, 1)[..., None]
    a = a * (1 - 0.45 * halo) + np.array([146, 92, 54], np.float32) * 0.45 * halo
    a = a * (1 - chip) + np.array([52, 40, 34], np.float32) * chip
    put(Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)), *at)


enamel((512, 848), (222, 210, 182), 41)
enamel((704, 848), (46, 112, 118), 51)

# --- The sheet beside the curtain: the same with two bands down it, worn by a summer of thumbs and shoulders. ---
W, H = 96, 300
y, x = np.mgrid[0 : H * S, 0 : W * S].astype(np.float32) / S
cream, teal, red = (np.array(c, np.float32) for c in ((222, 210, 182), (46, 112, 118), (196, 62, 58)))
a = np.zeros((H * S, W * S, 3), np.float32) + cream
for x0, x1, colour in ((62, 78, teal), (81, 85, red)):
    band = np.clip((x - x0) * 2, 0, 1) * np.clip((x1 - x) * 2, 0, 1)
    # Brushed on by hand: thin here and there, down to the cream.
    band *= 0.94 - 0.35 * np.clip(noise(W * S, H * S, 40, 61) * 2 - 0.5, 0, 1)
    a = a * (1 - band[..., None]) + colour * band[..., None]
a *= (1 + 0.07 * noise(W * S, H * S, 5, 62) - 0.10 * np.clip((y - 210) / 90, 0, 1))[..., None]
runs = np.clip(noise(W * S, H * S, 40, 63).mean(0) * 6, 0, 1)[None, :] * np.exp(-y / 110)
# The button and the slot are where everybody reaches; below, where knees and bags go by.
grime = 0.55 * np.exp(-(((x - 46) / 20) ** 2) - ((y - 134) / 26) ** 2) + 0.35 * np.exp(-(((x - 46) / 30) ** 2) - ((y - 190) / 40) ** 2)
grime = np.clip(grime * (0.8 + 1.1 * noise(W * S, H * S, 16, 64)), 0, 0.6) + 0.24 * runs
a = a * (1 - grime[..., None]) + np.array([104, 84, 62], np.float32) * grime[..., None]
# Scratches, most of them level, and rust where they went through.
scratch = Image.new("L", (W * S, H * S), 0)
m = ImageDraw.Draw(scratch)
rng = np.random.default_rng(65)
for _ in range(46):
    sx, sy = rng.random() * W, 120 + rng.normal() * 62
    long, tilt = 3 + rng.random() ** 2 * 26, rng.normal() * 0.35
    m.line([sx * S, sy * S, (sx + long) * S, (sy + long * tilt) * S], fill=int(60 + 150 * rng.random()), width=1)
cut = np.asarray(scratch, np.float32)[..., None] / 255
a = a * (1 - 0.6 * cut) + np.array([120, 84, 58], np.float32) * 0.6 * cut
edge = np.minimum(np.minimum(x, W - x), np.minimum(y, H - y) * 1.3)
for cx, cy, r in ((12, 246, 3.4), (30, 268, 2.0), (88, 176, 2.6), (70, 232, 1.6), (22, 90, 1.5), (58, 286, 3.0)):
    edge = np.minimum(edge, np.hypot(x - cx, (y - cy) * 1.15) - r)
ragged = edge - 5.6 * np.clip(noise(W * S, H * S, 26, 66) * 1.6 - 0.32, 0, 1)
halo, chip = np.clip(1.8 - ragged, 0, 1)[..., None], np.clip((0.4 - ragged) * 3, 0, 1)[..., None]
a = a * (1 - 0.5 * halo) + np.array([146, 92, 54], np.float32) * 0.5 * halo
a = a * (1 - chip) + np.array([52, 40, 34], np.float32) * chip
put(Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)), 512, 160)

# --- The card where the cap lay: where it hangs now, and which way that is from the shelf. ---------
# As brown as the labels, for it stands right under the lamp.
img, d = new(96, 180, (128, 112, 84))
box(d, 3, 3, 93, 177, 4, outline=(104, 18, 14), width=3)
text(d, (48, 31), "CAP", 36, (104, 18, 14), wide=1.02, spread=1)
text(d, (48, 63), "HANGS ON", 14.5, (18, 14, 12))
text(d, (48, 82), "THE LAMP OF", 11.5, (18, 14, 12))
text(d, (48, 104), "TRAM", 21, (18, 14, 12), spread=1)
text(d, (48, 126), "No. 9", 25, (18, 14, 12))
d.line([(22 * S, 155 * S), (78 * S, 155 * S)], fill=(104, 18, 14), width=6 * S)
d.polygon([(12 * S, 155 * S), (32 * S, 143 * S), (32 * S, 167 * S)], fill=(104, 18, 14))
put(worn(img, 0.12, 71), 512, 460)

# --- The boombox from the front. ------------------------------------------------------------------
img, d = new(384, 192, (150, 152, 156))
box(d, 3, 3, 381, 189, 10, outline=(92, 94, 98), width=3)
box(d, 14, 12, 370, 46, 4, fill=(34, 34, 38))
for i in range(30):  # The scale of the tuner.
    x = 26 + i * 11
    d.line([(x * S, 26 * S), (x * S, (33 if i % 5 else 39) * S)], fill=(214, 196, 130), width=S)
d.line([(224 * S, 15 * S), (224 * S, 43 * S)], fill=(230, 70, 50), width=2 * S)
for cx in (74, 310):
    d.ellipse([(cx - 60) * S, 62 * S, (cx + 60) * S, 182 * S], fill=(176, 178, 182))
    d.ellipse([(cx - 55) * S, 67 * S, (cx + 55) * S, 177 * S], fill=(24, 24, 26))
    for ring in (44, 30):
        d.ellipse([(cx - ring) * S, (122 - ring) * S, (cx + ring) * S, (122 + ring) * S], outline=(56, 56, 60), width=3 * S)
    d.ellipse([(cx - 15) * S, 107 * S, (cx + 15) * S, 137 * S], fill=(86, 88, 92))
box(d, 140, 60, 244, 124, 5, fill=(28, 28, 32))
box(d, 152, 68, 232, 116, 4, fill=(226, 214, 184))
box(d, 158, 73, 226, 88, 2, fill=(214, 74, 96))
for cx in (176, 208):
    d.ellipse([(cx - 8) * S, 93 * S, (cx + 8) * S, 109 * S], fill=(40, 38, 40))
    d.ellipse([(cx - 3) * S, 98 * S, (cx + 3) * S, 104 * S], fill=(226, 214, 184))
for i in range(6):
    box(d, 141 + i * 17.4, 134, 156 + i * 17.4, 150, 2, fill=(60, 180, 110) if i == 2 else (212, 212, 208))
for i in range(5):
    x = 150 + i * 21
    d.line([(x * S, 158 * S), (x * S, 180 * S)], fill=(40, 40, 44), width=2 * S)
    box(d, x - 5, 163 + (i * 5) % 11, x + 5, 169 + (i * 5) % 11, 1, fill=(224, 224, 220))
put(worn(img, 0.12, 14), 512, 640)

# --- The shelf today: dust, and three clean places where something lies or lay. --------------------
W, H = 512, 128
base = np.zeros((H * S, W * S, 3), np.float32) + np.array([99, 95, 89], np.float32)
base += (13 * noise(W * S, H * S, 9, 15) + 9 * noise(W * S, H * S, 60, 17))[..., None]
base += RNG.normal(0, 5.5, (H * S, W * S, 1))
mask = Image.new("L", (W * S, H * S), 0)
m = ImageDraw.Draw(mask)
# Under the headphones, the sunglasses and, long gone, a cap with a peak.
for cx in (74, 146):
    m.ellipse([(cx - 27) * S, 34 * S, (cx + 27) * S, 88 * S], fill=235)
m.arc([64 * S, 14 * S, 156 * S, 100 * S], 180, 360, fill=220, width=12 * S)
for cx in (236, 284):
    m.ellipse([(cx - 21) * S, 46 * S, (cx + 21) * S, 78 * S], fill=235)
m.ellipse([366 * S, 14 * S, 474 * S, 92 * S], fill=225)
m.chord([376 * S, 40 * S, 464 * S, 114 * S], 10, 170, fill=225)
soft = np.asarray(mask.filter(ImageFilter.GaussianBlur(0.55 * S)), np.float32)[..., None] / 255
wide = np.asarray(mask.filter(ImageFilter.GaussianBlur(3.0 * S)), np.float32)[..., None] / 255
# A little of it has come down there since, and it lies highest along the edge of what kept it off.
grain = noise(W * S, H * S, 26, 16)
y, x = np.mgrid[0 : H * S, 0 : W * S].astype(np.float32) / S
lines = 9 * np.sin(y * 1.9 + 2.5 * np.sin(x * 0.012) + 5 * noise(W * S, H * S, 3, 18))
wood = np.array([62, 45, 33], np.float32) + (9 * grain + lines)[..., None] + RNG.normal(0, 2.5, (H * S, W * S, 1))
base *= 1 + 0.45 * wide * (1 - soft)
put(Image.fromarray(np.clip(base * (1 - soft) + wood * soft, 0, 255).astype(np.uint8)), 0, 848)

# --- The enamel sign on the shelf. ---------------------------------------------------------------
img, d = new(512, 48, (38, 84, 78))
box(d, 3, 3, 509, 45, 4, outline=(226, 218, 194), width=2)
text(d, (150, 24), "LOST PROPERTY", 29, (236, 228, 204), spread=1)
text(d, (392, 15), "KEPT UNTIL", 14, (236, 228, 204), spread=2)
text(d, (392, 33), "CALLED FOR", 14, (236, 228, 204), spread=2)
for x in (10, 502):
    d.ellipse([(x - 2.5) * S, 21.5 * S, (x + 2.5) * S, 26.5 * S], fill=(150, 146, 134))
put(worn(img, 0.12, 71), 0, 976)

# --- The labels of 1988 on its boards, brown because they lie close under the lamp: what lies there one day, and a line for the date that nobody has filled in. ---
for i, what in enumerate(("HEADPHONES", "SUNGLASSES", "CAP")):
    img, d = new(128, 58, (138, 114, 80))
    box(d, 2, 2, 126, 56, 3, outline=(92, 34, 28), width=1.5)
    text(d, (64, 20), what, 15, (26, 20, 18), spread=0.5)
    text(d, (30, 42), "LOST ON", 8, (58, 38, 30), spread=0.5)
    d.line([(54 * S, 46 * S), (116 * S, 46 * S)], fill=(58, 38, 30), width=S)
    put(worn(img, 0.12, 72 + i), 896, 848 + 58 * i)

sheet.save(ROOT / "depot/late_albedo.jpg", quality=88, optimize=True)
print("late_albedo.jpg", sheet.size)
