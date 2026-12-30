#!/usr/bin/env python3
"""Paints photos88_albedo.png, the strips that come out of the photo booth in 1988, and office88_albedo.jpg,
the ledgers on the shelf of the foreman and the face of a clock.

Usage: paint_photos.py ASSETS_DIR
Eight strips side by side, 128 by 512 pixels each: what was held up before the lens, by nobody, with two of
those who queue behind. The last column is empty: a strip that is somewhere else. The second row is the
first with a hole in it, where the conductor has punched it.
"""

import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(sys.argv[1])
S = 3
W, H = 128, 512
FRAME = (112, 118)
RNG = np.random.default_rng(88)


def curtain(w, h, k):
    """The pleats of the striped curtain behind, out of the light of the flash."""
    y, x = np.mgrid[0:h, 0:w].astype(np.float32) / S
    fold = 0.5 + 0.5 * np.sin(x * 0.42 + 0.5 * np.sin(y * 0.03 + k) + k)
    stripe = (np.sin(x * 0.21 + 0.25 * np.sin(y * 0.03 + k)) > 0).astype(np.float32)
    stripe = np.asarray(Image.fromarray((stripe * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(S * 0.6)), np.float32) / 255
    a = np.array([44, 104, 118], np.float32) * (1 - stripe[..., None]) + np.array([214, 200, 170], np.float32) * stripe[..., None]
    a *= (0.42 + 0.50 * fold)[..., None]
    away = np.hypot(x - FRAME[0] / 2, y - FRAME[1] * 0.45) / 90
    return a * np.clip(1.12 - 0.62 * away**1.5, 0.2, 1.2)[..., None]


def shaded(size, mask, colour, seed, round_=0.42):
    """Cloth in the shape of `mask`: it is round, creased, and lit from before it."""
    m = np.asarray(mask, np.float32) / 255
    deep = np.asarray(mask.filter(ImageFilter.GaussianBlur(7 * S)), np.float32) / 255
    rng = np.random.default_rng(seed)
    small = Image.fromarray((rng.random((size[1] // (10 * S) + 2, size[0] // (5 * S) + 2)) * 255).astype(np.uint8))
    crease = np.asarray(small.resize(size, Image.BICUBIC), np.float32) / 255 - 0.5
    light = (0.50 + round_ * 1.4 * np.clip(deep, 0, 1)) * (1 + 0.32 * crease)
    return np.array(colour, np.float32) * light[..., None], m[..., None]


def lay(base, what):
    a, m = what
    return base * (1 - m) + a * m


def shape(size, draw):
    mask = Image.new("L", size, 0)
    draw(ImageDraw.Draw(mask))
    return mask.filter(ImageFilter.GaussianBlur(0.5 * S))


def guest(base, cx, top, wide, colour, trim, seed, arm=None):
    """Somebody in a blouson from the chest up: the collar stands open, and there is nobody in it."""
    size = (base.shape[1], base.shape[0])
    s = wide * S / 60
    X, Y = cx * S, top * S
    p = lambda pts: [(X + x * s, Y + y * s) for x, y in pts]

    if arm:
        ax, ay = arm

        def sleeve(d):
            d.line([(X + ax * 24 * s, Y + 22 * s), (X + ax * 40 * s, Y - 2 * s), (X + ax * 30 * s, Y + ay * s)], fill=255, width=int(15 * s), joint="curve")

        base = lay(base, shaded(size, shape(size, sleeve), colour, seed + 9))

    def body(d):
        d.polygon(p([(-11, 2), (-26, 9), (-37, 24), (-41, 60), (-43, 140), (43, 140), (41, 60), (37, 24), (26, 9), (11, 2)]), fill=255)

    base = lay(base, shaded(size, shape(size, body), colour, seed))

    def yoke(d):
        d.polygon(p([(-11, 2), (-26, 9), (-37, 24), (-38, 38), (0, 56), (38, 38), (37, 24), (26, 9), (11, 2)]), fill=255)

    base = lay(base, shaded(size, shape(size, yoke), trim, seed + 1))

    def collar(d):
        d.polygon(p([(-12, -7), (-14, 8), (0, 15), (14, 8), (12, -7)]), fill=255)

    base = lay(base, shaded(size, shape(size, collar), trim, seed + 2, 0.55))

    def hole(d):
        x0, y0 = p([(-11, -11)])[0]
        x1, y1 = p([(11, -2)])[0]
        d.ellipse([x0, y0, x1, y1], fill=255)

    m = np.asarray(shape(size, hole), np.float32)[..., None] / 255
    return base * (1 - m) + np.array([16, 12, 12], np.float32) * m


def over(base, pic, cx, cy, tilt=0.0):
    pic = pic.rotate(tilt, expand=True, resample=Image.BICUBIC)
    a = np.asarray(pic, np.float32)
    full = np.zeros((base.shape[0], base.shape[1], 4), np.float32)
    x0, y0 = int(cx * S - pic.width / 2), int(cy * S - pic.height / 2)
    gx0, gy0 = max(0, x0), max(0, y0)
    gx1, gy1 = min(base.shape[1], x0 + pic.width), min(base.shape[0], y0 + pic.height)
    if gx1 > gx0 and gy1 > gy0:
        full[gy0:gy1, gx0:gx1] = a[gy0 - y0 : gy1 - y0, gx0 - x0 : gx1 - x0]
    m = full[..., 3:] / 255
    # It throws a soft shadow on what is behind.
    dark = np.asarray(Image.fromarray(full[..., 3].astype(np.uint8)).filter(ImageFilter.GaussianBlur(3 * S)), np.float32)[..., None] / 255
    dark = np.roll(dark, (3 * S, 2 * S), (0, 1))
    base = base * (1 - 0.55 * dark)
    return base * (1 - m) + full[..., :3] * m


def new(w, h):
    img = Image.new("RGBA", (int(w * S), int(h * S)), (0, 0, 0, 0))
    return img, ImageDraw.Draw(img)


def e(d, x0, y0, x1, y1, fill):
    d.ellipse([x0 * S, y0 * S, x1 * S, y1 * S], fill=fill)


def r(d, x0, y0, x1, y1, k, fill):
    d.rounded_rectangle([x0 * S, y0 * S, x1 * S, y1 * S], k * S, fill=fill)


def goggles():
    img, d = new(76, 44)
    d.line([(0, 21 * S), (14 * S, 19 * S)], fill=(52, 38, 28, 255), width=6 * S)
    d.line([(62 * S, 19 * S), (76 * S, 21 * S)], fill=(52, 38, 28, 255), width=6 * S)
    r(d, 9, 6, 67, 37, 13, (60, 44, 34, 255))
    for cx in (25, 51):
        e(d, cx - 14, 8, cx + 14, 36, (150, 112, 62, 255))
        e(d, cx - 11, 11, cx + 11, 33, (96, 48, 18, 255))
        e(d, cx - 10, 13, cx + 10, 33, (206, 122, 40, 255))
        e(d, cx - 6, 19, cx + 8, 32, (232, 160, 72, 255))
        e(d, cx - 7, 14, cx + 0, 20, (255, 240, 206, 255))
    return img


def phones():
    img, d = new(64, 60)
    d.arc([9 * S, 5 * S, 55 * S, 74 * S], 180, 360, fill=(42, 42, 46, 255), width=4 * S)
    for cx in (11, 53):
        e(d, cx - 10, 32, cx + 10, 58, (28, 28, 30, 255))
        e(d, cx - 8, 34, cx + 7, 56, (228, 108, 44, 255))
        e(d, cx - 5, 37, cx + 0, 44, (252, 172, 112, 255))
    return img


def shades():
    img, d = new(66, 34)
    for cx in (18, 48):
        r(d, cx - 16, 4, cx + 16, 30, 11, (244, 240, 230, 255))
        r(d, cx - 12, 8, cx + 12, 26, 9, (30, 28, 34, 255))
        e(d, cx - 9, 9, cx - 1, 15, (150, 158, 178, 255))
    r(d, 30, 9, 36, 14, 2, (244, 240, 230, 255))
    return img


def cap():
    img, d = new(72, 46)
    e(d, 3, 2, 69, 24, (30, 40, 72, 255))
    r(d, 11, 13, 61, 32, 4, (24, 32, 60, 255))
    r(d, 11, 20, 61, 28, 2, (176, 40, 40, 255))
    e(d, 13, 25, 59, 41, (14, 16, 26, 255))
    e(d, 20, 27, 44, 33, (72, 84, 116, 255))
    e(d, 32, 16, 41, 25, (222, 186, 96, 255))
    return img


def board():
    img, d = new(92, 34)
    r(d, 2, 3, 90, 31, 3, (30, 30, 32, 255))
    d.rounded_rectangle([5 * S, 6 * S, 87 * S, 28 * S], 2 * S, outline=(214, 208, 190, 255), width=S)
    face = ImageFont.truetype(str(ROOT / "shared/fonts/Inter-SemiBold.ttf"), 20 * S)
    d.text((46 * S, 17 * S), "S K Y", font=face, fill=(232, 226, 208, 255), anchor="mm")
    return img


def ball():
    n = 62 * S
    y, x = np.mgrid[0:n, 0:n].astype(np.float32) / n * 2 - 1
    rr = np.hypot(x, y)
    z = np.sqrt(np.clip(1 - rr**2, 0, 1))
    turn = np.arctan2(x * 0.9 + 0.2 * y, z)
    band = np.floor((turn / math.pi + 1) * 3 + 0.3).astype(int) % 3
    col = np.array([(240, 236, 224), (226, 88, 138), (52, 162, 176)], np.float32)[band]
    lit = np.clip(0.42 + 0.62 * z, 0, 1)
    glint = np.exp(-(((x + 0.35) ** 2 + (y + 0.4) ** 2) / 0.02))
    a = col * lit[..., None] * (1 - glint[..., None]) + 255 * glint[..., None]
    alpha = np.clip((1 - rr) * n / 3, 0, 1) * 255
    return Image.fromarray(np.dstack([a, alpha]).clip(0, 255).astype(np.uint8))


THINGS = [None, phones, shades, cap, board, ball]
MINT, PINK = ((236, 172, 186), (150, 208, 190)), ((60, 172, 178), (214, 82, 150))


def picture(which, k):
    """Picture `k` of the four, with thing `which` in it."""
    w, h = FRAME[0] * S, FRAME[1] * S
    a = curtain(w, h, k * 1.7)
    thing = THINGS[which]
    # Alone; with company; what they have brought; and all of them at once.
    if k == 1:
        a = guest(a, 96, 58, 62, *PINK, 5)
    if k == 2:
        a = guest(a, 20, 52, 60, *MINT, 21)
        a = guest(a, 92, 66, 60, *PINK, 33)
    if k == 3:
        a = guest(a, 24, 60, 62, *MINT, 41, (1, -40))
        a = guest(a, 90, 50, 64, *PINK, 53, (-1, -42))
    at, tilt = [((56, 50), 0), ((44, 46), 11), ((56, 34), -5), ((57, 30), 8)][k]
    a = over(a, goggles(), *at, tilt)
    if thing and k > 0:
        at, tilt = [((56, 90), 0), ((42, 90), -9), ((58, 78), 5), ((57, 70), -12)][k]
        a = over(a, thing(), *at, tilt)
    # The flash, from a little above the lens; and the colours of that paper after it has lain about.
    y, x = np.mgrid[0:h, 0:w].astype(np.float32) / S
    a = a * (0.80 + 0.42 * np.exp(-(((x - 56) / 46) ** 2 + ((y - 44) / 50) ** 2)))[..., None]
    a = 18 + a * np.array([0.98, 0.93, 0.84], np.float32)
    return a


def strip(which):
    a = np.zeros((H * S, W * S, 3), np.float32) + np.array([240, 235, 224], np.float32)
    for k in range(4):
        x0, y0 = 8 * S, (8 + k * 126) * S
        a[y0 : y0 + FRAME[1] * S, x0 : x0 + FRAME[0] * S] = picture(which, k)
    img = Image.fromarray(np.clip(a, 0, 255).astype(np.uint8)).resize((W, H), Image.LANCZOS)
    a = np.asarray(img, np.float32) + RNG.normal(0, 3.0, (H, W, 1))
    return np.clip(a, 0, 255).astype(np.uint8)


sheet = np.zeros((2 * H, 8 * W, 4), np.uint8)
sheet[..., :3] = 200
for which in range(6):
    one = strip(which)
    for row in range(2):
        sheet[row * H : (row + 1) * H, which * W : (which + 1) * W, :3] = one
        sheet[row * H : (row + 1) * H, which * W : (which + 1) * W, 3] = 255
    # A heart, as conductors had them: nobody else could punch a ticket like that.
    y, x = np.mgrid[0:H, 0:W].astype(np.float32)
    u, v = (x - 64) / 9.5, -(y - 130) / 9.5
    heart = (u**2 + v**2 - 1) ** 3 - u**2 * v**3 < 0
    sheet[H : 2 * H, which * W : (which + 1) * W, 3][heart] = 0
Image.fromarray(sheet).save(ROOT / "depot/photos88_albedo.png", optimize=True)


# --- Twenty-four spines, each 64 by 512 pixels, above two clocks of 512. ------------------------------------
def face(px):
    return ImageFont.truetype(str(ROOT / "shared/fonts/Inter-SemiBold.ttf"), px)


def cloth(w, h, colour, seed):
    rng = np.random.default_rng(seed)
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    round_ = np.sqrt(np.clip(1 - ((x + 0.5) / w * 2 - 1) ** 2 * 0.86, 0, 1))
    weave = 1 + 0.05 * np.sin(x * 2.1) * np.sin(y * 2.1) + rng.normal(0, 0.035, (h, w))
    small = Image.fromarray((rng.random((12, 4)) * 255).astype(np.uint8)).resize((w, h), Image.BICUBIC)
    worn = 1 + 0.30 * (np.asarray(small, np.float32) / 255 - 0.5)
    ends = 1 - 0.35 * np.exp(-np.minimum(y, h - y) / 7)
    return np.array(colour, np.float32) * (round_ * weave * worn * ends)[..., None]


office = Image.new("RGB", (1536, 1024), (110, 100, 86))
CLOTHS = [(122, 38, 34), (40, 62, 52), (38, 48, 78), (112, 84, 52), (76, 34, 44), (64, 62, 58), (148, 118, 74), (32, 72, 84)]
WORDS = ["FARES", "CARS", "TRACK", "STORES", "WAGES", "RAIL", "FUSES", "LOST"]
for i in range(24):
    img = Image.fromarray(np.clip(cloth(64, 512, CLOTHS[(i * 5 + i // 7) % 8], i), 0, 255).astype(np.uint8))
    d = ImageDraw.Draw(img)
    gold, paper = (196, 160, 88), (222, 208, 176)
    for y in (26, 32, 400, 480, 486) if i % 3 else (22, 90, 160, 410, 478):
        d.line([(0, y), (64, y)], fill=gold, width=2)
    if i % 4 == 3:
        # A paper label that somebody wrote on.
        d.rounded_rectangle([8, 300, 56, 380], 4, fill=paper)
        d.text((32, 326), str(1949 + i), font=face(17), fill=(48, 50, 84), anchor="mm")
        d.text((32, 354), "No. " + str(1 + i * 5 % 13), font=face(14), fill=(48, 50, 84), anchor="mm")
    else:
        word = Image.new("L", (240, 48), 0)
        ImageDraw.Draw(word).text((120, 24), WORDS[i % 8], font=face(32), fill=235, anchor="mm")
        word = word.rotate(90, expand=True)
        img.paste(Image.new("RGB", word.size, gold), (8, 130), word)
        d.text((32, 440), str(60 + i), font=face(24), fill=gold, anchor="mm")
    office.paste(img, (i * 64, 0))
n = 512
y, x = np.mgrid[0:n, 0:n].astype(np.float32)
away = np.hypot(x - n / 2, y - n / 2) / (n / 2)
dial = np.array([240, 234, 216], np.float32) * (1 - 0.16 * np.clip(away, 0, 1) ** 3)[..., None] + RNG.normal(0, 1.5, (n, n, 1))
dial = Image.fromarray(np.clip(dial, 0, 255).astype(np.uint8))
d = ImageDraw.Draw(dial)
for k in range(60):
    a = k / 60 * math.tau
    long, wide = (34, 9) if k % 5 == 0 else (14, 3)
    p0, p1 = [(256 + math.sin(a) * q, 256 - math.cos(a) * q) for q in (236 - long, 236)]
    d.line([p0, p1], fill=(26, 24, 26), width=wide)
for k in range(1, 13):
    a = k / 12 * math.tau
    d.text((256 + math.sin(a) * 172, 256 - math.cos(a) * 172), str(k), font=face(46), fill=(26, 24, 26), anchor="mm")
d.text((256, 340), "HOLLOWBROOK", font=face(18), fill=(110, 40, 36), anchor="mm")
office.paste(dial, (0, 512))
# Cork, for a board with papers on it.
cork = np.array([150, 108, 66], np.float32) * (1 + 0.25 * (RNG.random((128, 256, 1)) - 0.5))
cork = Image.fromarray(np.clip(cork, 0, 255).astype(np.uint8)).resize((1024, 512), Image.BICUBIC)
d = ImageDraw.Draw(cork)
for px, py, w, h, tilt, tone in [(60, 50, 190, 250, 0, 236), (300, 70, 260, 170, 1, 226), (330, 280, 180, 190, 0, 232), (620, 40, 170, 230, 1, 240), (820, 90, 150, 150, 0, 214), (600, 310, 330, 150, 0, 234), (90, 340, 170, 120, 1, 220)]:
    d.rectangle([px + 5, py + 7, px + w + 5, py + h + 7], fill=(92, 64, 38))
    d.rectangle([px, py, px + w, py + h], fill=(tone, tone - 8, tone - 30))
    for line in range(int(h / 17) - 2):
        long = (0.35 + 0.5 * RNG.random()) * w
        d.line([(px + 14, py + 26 + line * 17), (px + 14 + long, py + 26 + line * 17)], fill=(96, 92, 96), width=3)
    d.line([(px + 14, py + 13), (px + w * 0.6, py + 13)], fill=(150, 44, 40) if tilt else (40, 60, 110), width=6)
    d.ellipse([px + w / 2 - 7, py - 3, px + w / 2 + 7, py + 11], fill=(206, 60, 48))
office.paste(cork, (512, 512))
office.save(ROOT / "depot/office88_albedo.jpg", quality=90, optimize=True)
