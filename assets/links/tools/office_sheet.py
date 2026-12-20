"""Draws what has ink, print or colour of its own in the office on the way round:
assets/links/office_sheet.webp, and the dirt on its floor: assets/links/office_wear.webp.

Run from the root of the repository: python3 assets/links/tools/office_sheet.py
The places on the sheet are known to src/links/under/returns/office/stock.rs.
"""

import math
import random

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

random.seed(1988)
rng = np.random.default_rng(1988)
SIDE = 2048
FONT = "assets/hud/InterVariable.ttf"
INK = (38, 42, 52)
sheet = Image.new("RGB", (SIDE, SIDE), (120, 120, 112))


def font(size, weight=600):
    f = ImageFont.truetype(FONT, size)
    f.set_variation_by_axes([min(32, max(14, size)), weight])
    return f


def soft(shape, radius, seed=0):
    """Smooth noise from 0 to 1."""
    x = np.random.default_rng(seed).random(shape)
    v, u = np.fft.fftfreq(shape[0])[:, None], np.fft.rfftfreq(shape[1])[None]
    x = np.fft.irfft2(np.fft.rfft2(x) * np.exp(-2 * (np.pi * radius) ** 2 * (u * u + v * v)), s=shape)
    lo, hi = np.percentile(x, [1, 99])
    return np.clip((x - lo) / max(hi - lo, 1e-12), 0, 1).astype(np.float32)


def aged(im, seed, stain=0.35, tint=(150, 118, 70), fade=0.1):
    """Old paper: foxed, browned towards its edges, unevenly faded."""
    x = np.asarray(im, np.float32)
    h, w = x.shape[:2]
    v, u = np.mgrid[0:h, 0:w]
    edge = np.minimum(np.minimum(u, w - 1 - u), np.minimum(v, h - 1 - v)) / (min(h, w) * 0.16)
    blot = soft((h, w), min(h, w) * 0.07, seed)
    k = np.clip(0.55 * np.exp(-edge * 1.6) + np.clip(blot - 0.55, 0, 1) * 1.3, 0, 1) * stain
    k = k[..., None]
    x = x * (1 - k) + x * np.array(tint, np.float32) / 205 * k
    x = x * (1 - fade) + 205 * fade
    x *= 0.95 + 0.07 * soft((h, w), 0.8, seed + 1)[..., None]
    return Image.fromarray(np.clip(x, 0, 255).astype(np.uint8))


def put(im, x, y):
    sheet.paste(im, (x, y))


# The wall planner: one row to a month, and the stickers stop in August.
def planner(w, h):
    im = Image.new("RGB", (w, h), (236, 232, 214))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, w, 104], fill=(26, 104, 104))
    d.text((34, 52), "1988", font=font(92, 800), fill=(246, 240, 220), anchor="lm")
    d.text((290, 36), "YEAR PLANNER", font=font(40, 700), fill=(246, 240, 220), anchor="lm")
    d.text((290, 78), "BATHS & PARKS DEPARTMENT", font=font(24, 600), fill=(190, 222, 210), anchor="lm")
    d.ellipse([w - 108, 12, w - 28, 92], fill=(236, 104, 72))
    months = "JAN FEB MAR APR MAY JUN JUL AUG SEP OCT NOV DEC".split()
    top, left, right = 124, 112, w - 22
    row = (h - top - 22) / 12
    step = (right - left) / 31
    for m, name in enumerate(months):
        y = top + m * row
        d.rectangle([left, y, right, y + row], fill=(244, 240, 226) if m % 2 else (222, 228, 212))
        d.text((left - 14, y + row / 2), name, font=font(28, 700), fill=INK, anchor="rm")
    for m in range(13):
        d.line([left, top + m * row, right, top + m * row], fill=(120, 130, 122), width=2)
    for k in range(32):
        d.line([left + k * step, top, left + k * step, top + 12 * row], fill=(160, 168, 156), width=1)
        if k % 7 in (5, 6) and k < 31:
            for m in range(12):
                d.rectangle([left + k * step + 1, top + m * row + 2, left + (k + 1) * step - 1, top + (m + 1) * row - 2], fill=(206, 210, 196))
    colours = [(222, 74, 52), (242, 184, 48), (38, 132, 120), (52, 84, 150)]

    def dot(m, k, c, r=0.40):
        x, y = left + (k + 0.5) * step, top + (m + 0.5) * row
        r *= row
        d.ellipse([x - r, y - r, x + r, y + r], fill=c)
        d.arc([x - r, y - r, x + r, y + r], 120, 260, fill=tuple(int(v * 0.8) for v in c), width=2)

    for m in range(8):
        for k in range(31):
            if random.random() < (0.10 if m < 4 else 0.24) and not (m == 7 and k > 19):
                dot(m, k, random.choice(colours))
    for m, a, b, c in [(3, 2, 12, colours[3]), (5, 14, 27, colours[1]), (6, 4, 22, colours[0]), (7, 0, 19, colours[2])]:
        y = top + (m + 0.5) * row
        d.rounded_rectangle([left + a * step + 3, y - 7, left + b * step - 3, y + 7], 7, fill=c)
    x, y = left + 19.5 * step, top + 7.5 * row
    for k in range(3):
        d.ellipse([x - 26 - k, y - 24 + k, x + 25 + k, y + 24 - k], outline=(200, 40, 34), width=3)
    return aged(im, 11, 0.5)


put(planner(1100, 720), 0, 0)


# The two faces of the sign over the counter.
def sign(text, colour):
    im = Image.new("RGB", (1024, 240), (9, 9, 10))
    glow = Image.new("RGB", (1024, 240))
    for target in (glow, im):
        ImageDraw.Draw(target).text((512, 118), text, font=font(136, 800), fill=colour, anchor="mm")
    halo = np.asarray(glow.filter(ImageFilter.GaussianBlur(16)), np.float32) * 0.35
    x = np.clip(np.asarray(im, np.float32) + halo, 0, 255)
    # Tubes behind the letters: never quite even.
    x *= (0.86 + 0.14 * np.cos(np.linspace(0, math.tau * 3, 1024)))[None, :, None]
    return Image.fromarray(x.astype(np.uint8))


put(sign("PLEASE WAIT", (255, 66, 30)), 0, 720)
put(sign("NEXT PLEASE", (84, 255, 138)), 0, 960)


# The towel, in the park's colours, still heavy with water at one end.
def towel(w, h):
    stripes = [(0.10, (236, 232, 218)), (0.07, (232, 98, 68)), (0.05, (236, 232, 218)), (0.16, (38, 140, 132)),
               (0.05, (236, 232, 218)), (0.07, (232, 98, 68)), (0.12, (236, 232, 218))]
    im = Image.new("RGB", (w, h))
    d = ImageDraw.Draw(im)
    x, k = 0.0, 0
    while x < w:
        share, c = stripes[k % len(stripes)]
        d.rectangle([x, 0, x + share * w, h], fill=c)
        x += share * w
        k += 1
    a = np.asarray(im.filter(ImageFilter.GaussianBlur(1.2)), np.float32)
    v, u = np.mgrid[0:h, 0:w]
    loops = 0.80 + 0.14 * (np.sin(u * 1.9 + 1.5 * np.sin(v * 0.9)) * np.sin(v * 1.6)) + 0.16 * rng.random((h, w))
    wet = np.clip((soft((h, w), 40, 5) - 0.45) * 2.2 + (v / h - 0.45), 0, 1)
    a *= loops[..., None] * (1 - 0.38 * wet[..., None])
    return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8))


put(towel(512, 384), 1100, 0)


# The key board: nine hooks, nine shadows of keys, all alike.
def board(w, h):
    im = Image.new("RGB", (w, h), (92, 60, 34))
    d = ImageDraw.Draw(im)
    for k in range(0, w, 3):
        c = random.randint(-9, 9)
        d.line([k, 0, k + random.randint(-14, 14), h], fill=(92 + c, 60 + c, 34 + c), width=3)
    d.rectangle([22, 18, w - 22, 78], fill=(230, 224, 200))
    d.text((w / 2, 48), "KEYS  ·  SIGN FOR THEM", font=font(32, 700), fill=INK, anchor="mm")
    for j in range(3):
        for i in range(3):
            x, y = 90 + i * 166, 112 + j * 76
            d.rounded_rectangle([x - 46, y - 12, x + 46, y + 10], 4, fill=(214, 208, 184))
            d.line([x - 34, y - 1, x + 34, y - 1], fill=(120, 116, 110), width=2)
    return aged(im, 21, 0.3)


put(board(512, 336), 1100, 384)


# What is behind a pane of wired glass: a corridor with its lights on.
def corridor(w, h):
    v, u = np.mgrid[0:h, 0:w].astype(np.float32)
    u, v = u / w - 0.5, v / h
    x = np.zeros((h, w, 3), np.float32) + np.array([150, 112, 62], np.float32)
    x += np.exp(-(((u + 0.05) / 0.22) ** 2 + ((v - 0.22) / 0.10) ** 2))[..., None] * np.array([120, 130, 110])
    x += np.exp(-(((u + 0.02) / 0.10) ** 2 + ((v - 0.44) / 0.06) ** 2))[..., None] * np.array([80, 90, 74])
    x *= (1.0 - 0.45 * np.clip(v - 0.5, 0, 1) * 1.6)[..., None]
    x *= (0.82 + 0.18 * np.cos(u * 5))[..., None]
    wave = soft((h, w), 2.2, 31)
    x *= (0.86 + 0.24 * wave)[..., None]
    im = Image.fromarray(np.clip(x, 0, 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.5))
    d = ImageDraw.Draw(im)
    for k in range(0, w, 16):
        d.line([k, 0, k, h], fill=(70, 56, 38), width=1)
    for k in range(0, h, 16):
        d.line([0, k, w, k], fill=(70, 56, 38), width=1)
    return im


put(corridor(256, 512), 1612, 0)


# Leaves of the spider plant: green with a pale stripe, and dead.
def leaf(w, h, edge, heart, seed):
    u = np.abs(np.linspace(-1, 1, w))[None, :, None]
    base = np.array(heart, np.float32) * (u < 0.34) + np.array(edge, np.float32) * (u >= 0.34)
    x = np.repeat(base, h, 0)
    fibre = np.repeat(np.random.default_rng(seed).random((1, w, 1)), h, 0)
    x = x * (0.84 + 0.26 * fibre) * (0.82 + 0.3 * soft((h, w), 14, seed)[..., None])
    tip = np.clip((np.linspace(0, 1, h) - 0.86) / 0.1, 0, 1)[:, None, None]
    x = x * (1 - tip) + np.array([134, 96, 52], np.float32) * tip
    return Image.fromarray(np.clip(x, 0, 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.8))


put(leaf(90, 512, (62, 108, 44), (186, 200, 134), 41), 1868, 0)
put(leaf(90, 512, (150, 116, 66), (176, 146, 92), 42), 1958, 0)


# A clock that has lost its figures as well as the time.
def clock(w):
    over = 3
    im = Image.new("RGB", (w * over, w * over), (228, 226, 210))
    d = ImageDraw.Draw(im)
    mid, r = w * over / 2, w * over / 2
    for k in range(60):
        a = k / 60 * math.tau
        near, wide = (0.74, 12) if k % 5 == 0 else (0.83, 4)
        d.line([mid + r * near * math.sin(a), mid - r * near * math.cos(a),
                mid + r * 0.9 * math.sin(a), mid - r * 0.9 * math.cos(a)], fill=(30, 30, 32), width=wide * over // 2)
    return aged(im.resize((w, w), Image.LANCZOS), 51, 0.4)


put(clock(256), 1612, 512)


def notice(w, h, ground, lines, seed, stain=0.4):
    im = Image.new("RGB", (w, h), ground)
    d = ImageDraw.Draw(im)
    for text, y, size, colour, weight in lines:
        d.text((w / 2, y * h), text, font=font(size, weight), fill=colour, anchor="mm")
    return aged(im, seed, stain)


put(notice(180, 256, (238, 226, 150), [("TEA", 0.2, 58, (150, 40, 30), 800), ("MONEY", 0.42, 42, (150, 40, 30), 800),
                                       ("PLEASE", 0.64, 26, INK, 600), ("BE HONEST", 0.77, 26, INK, 600)], 61), 1868, 512)
put(notice(200, 260, (236, 232, 218), [("WET FEET?", 0.18, 34, INK, 800), ("USE", 0.40, 34, INK, 700), ("THE", 0.56, 34, INK, 700),
                                       ("MAT", 0.78, 64, (34, 112, 108), 800)], 62), 1612, 930)
put(notice(220, 260, (206, 70, 52), [("QUEUE", 0.22, 52, (248, 240, 220), 800), ("HERE", 0.44, 52, (248, 240, 220), 800),
                                     ("ONE AT A TIME", 0.74, 24, (248, 240, 220), 600)], 63), 1820, 930)


# Typed, ruled and printed paper.
def typed(w, h, seed, ruled=False):
    im = Image.new("RGB", (w, h), (238, 234, 218))
    d = ImageDraw.Draw(im)
    r = random.Random(seed)
    if ruled:
        for k in range(22):
            y = 46 + k * (h - 70) / 22
            d.line([14, y, w - 14, y], fill=(150, 176, 190), width=1)
            x = 22
            while x < w * 0.6 and k:
                n = r.randint(8, 34)
                d.line([x, y - 6 + r.randint(-2, 2), x + n, y - 6 + r.randint(-2, 2)], fill=(44, 60, 120), width=2)
                x += n + 8
        for x in (w * 0.64, w * 0.82):
            d.line([x, 20, x, h - 20], fill=(206, 110, 100), width=2)
    else:
        d.text((24, 34), "MEMORANDUM", font=font(22, 800), fill=INK, anchor="lm")
        d.line([24, 54, w - 24, 54], fill=INK, width=2)
        y = 78
        while y < h * 0.8:
            x, end = 24, w - 24 - r.randint(0, 60)
            while x < end:
                n = r.randint(6, 30)
                d.rectangle([x, y, min(x + n, end), y + 5], fill=(70, 70, 78))
                x += n + 6
            y += 14 if r.random() < 0.86 else 30
    return aged(im, seed, 0.5)


put(typed(280, 400, 71), 1040, 730)
put(typed(270, 400, 72, True), 1330, 730)


def postcard(w, h, sky, sea, sand, sun):
    im = Image.new("RGB", (w, h), (240, 234, 216))
    d = ImageDraw.Draw(im)
    d.rectangle([8, 8, w - 8, h - 8], fill=sky)
    d.ellipse([w * 0.62, h * 0.14, w * 0.62 + h * 0.3, h * 0.44], fill=sun)
    d.rectangle([8, h * 0.52, w - 8, h * 0.74], fill=sea)
    d.polygon([(8, h - 8), (8, h * 0.80), (w * 0.5, h * 0.68), (w - 8, h * 0.74), (w - 8, h - 8)], fill=sand)
    d.text((18, h * 0.24), "wish you", font=font(22, 700), fill=(250, 244, 226), anchor="lm")
    d.text((18, h * 0.40), "were here", font=font(22, 700), fill=(250, 244, 226), anchor="lm")
    return aged(im, int(w + h), 0.4)


put(postcard(200, 140, (72, 150, 176), (34, 104, 130), (224, 188, 120), (250, 220, 120)), 1612, 780)
put(postcard(220, 140, (236, 138, 92), (150, 84, 96), (110, 74, 60), (252, 220, 150)), 1820, 780)


# Keys of the typewriter and of the adding machine, and the dial of the telephone.
def keys(w, h, rows, across, body, colours, letters=""):
    over = 2
    im = Image.new("RGB", (w * over, h * over), body)
    d = ImageDraw.Draw(im)
    step, n = w * over / (across + 0.7), 0
    for j in range(rows):
        for i in range(across):
            x = step * (i + 0.55 + 0.28 * (j % 3) * bool(letters))
            y = h * over * (j + 0.5) / rows
            r = step * 0.40
            c = colours[(i * 7 + j * 3) % len(colours)] if not letters else colours[0]
            d.ellipse([x - r, y - r + 4, x + r, y + r + 5], fill=(14, 14, 14))
            d.ellipse([x - r, y - r, x + r, y + r], fill=c)
            d.ellipse([x - r * 0.74, y - r * 0.78, x + r * 0.74, y + r * 0.66], fill=tuple(min(255, int(v * 1.16) + 5) for v in c))
            if letters:
                d.text((x, y - 2), letters[n % len(letters)], font=font(int(r * 0.95), 700), fill=(226, 222, 206), anchor="mm")
                n += 1
    return im.resize((w, h), Image.LANCZOS)


put(keys(512, 200, 4, 11, (58, 66, 62), [(30, 31, 32)], "QWERTYUIOPBASDFGHJKLPNZXCVBNMTSROLEAKWMDIVUHEC"), 0, 1200)
put(keys(200, 200, 5, 5, (96, 98, 90), [(214, 206, 182), (214, 206, 182), (60, 64, 66), (190, 72, 50)]), 512, 1200)


def dial(w):
    over = 3
    im = Image.new("RGB", (w * over, w * over), (196, 188, 162))
    d = ImageDraw.Draw(im)
    mid = w * over / 2
    d.ellipse([mid * 0.06, mid * 0.06, mid * 1.94, mid * 1.94], fill=(58, 58, 56))
    d.ellipse([mid * 0.12, mid * 0.12, mid * 1.88, mid * 1.88], fill=(168, 162, 142))
    for k in range(10):
        a = math.radians(60 + k * 28)
        x, y, r = mid + mid * 0.62 * math.sin(a), mid - mid * 0.62 * math.cos(a), mid * 0.135
        d.ellipse([x - r, y - r, x + r, y + r], fill=(52, 50, 46))
        d.ellipse([x - r * 0.5, y - r * 0.5, x + r * 0.5, y + r * 0.5], fill=(206, 200, 180))
    d.ellipse([mid * 0.66, mid * 0.66, mid * 1.34, mid * 1.34], fill=(226, 220, 198))
    return im.resize((w, w), Image.LANCZOS)


put(dial(200), 712, 1200)


# Spines of box files.
def spines(w, h):
    im = Image.new("RGB", (w, h), (30, 30, 30))
    d = ImageDraw.Draw(im)
    names = [("INVOICES", (52, 60, 74)), ("LOST", (128, 44, 36)), ("WATER", (34, 92, 94)), ("SLIDES", (52, 60, 74)), ("KEYS", (66, 78, 52)), ("MISC", (128, 44, 36))]
    each = w / len(names)
    for k, (name, c) in enumerate(names):
        x = k * each
        for s in range(int(each)):
            j = random.randint(-6, 6)
            d.line([x + s, 0, x + s, h], fill=tuple(v + j for v in c))
        d.line([x, 0, x, h], fill=(14, 14, 14), width=3)
        d.rectangle([x + 14, 40, x + each - 14, 190], fill=(232, 226, 204))
        text = Image.new("L", (150, 40), 0)
        ImageDraw.Draw(text).text((75, 20), name, font=font(26, 700), fill=255, anchor="mm")
        text = text.rotate(90, expand=True)
        im.paste(INK, (int(x + each / 2 - 20), 40), text)
        d.ellipse([x + each / 2 - 17, h - 92, x + each / 2 + 17, h - 58], outline=(176, 172, 160), width=5, fill=(12, 12, 12))
    return aged(im, 81, 0.3)


put(spines(600, 336), 912, 1200)


# A ceiling light behind its prisms: two tubes, and the dust and flies of years.
def lamp(w, h):
    v, u = np.mgrid[0:h, 0:w].astype(np.float32)
    y = v / h
    tubes = np.exp(-(((y - 0.3) / 0.12) ** 2)) + np.exp(-(((y - 0.7) / 0.12) ** 2))
    ends = np.clip(np.minimum(u, w - u) / (w * 0.06), 0, 1)
    prism = 0.90 + 0.10 * np.cos(u * math.tau / 8) * np.cos(v * math.tau / 8)
    k = (0.52 + 0.48 * tubes) * (0.55 + 0.45 * ends) * prism * (0.86 + 0.14 * soft((h, w), 20, 91))
    x = k[..., None] * np.array([244, 255, 240], np.float32)
    im = Image.fromarray(np.clip(x, 0, 255).astype(np.uint8))
    d = ImageDraw.Draw(im)
    for _ in range(26):
        a, b, r = random.uniform(0, w), h * (1 - abs(random.gauss(0, 0.2))), random.uniform(0.8, 2.6)
        d.ellipse([a - r, b - r, a + r * 1.8, b + r], fill=(96, 92, 74))
    return im


put(lamp(512, 256), 1530, 1200)

# Plain stuffs, each a square of mottled colour thirty-five centimetres across.
SWATCHES = [
    (206, 196, 164), (116, 126, 110), (26, 26, 27), (66, 66, 66), (150, 48, 36), (40, 54, 82), (34, 104, 102), (172, 134, 88),
    (214, 190, 134), (226, 222, 206), (150, 150, 144), (166, 126, 56), (158, 84, 54), (198, 156, 78), (84, 56, 34), (44, 46, 42),
]
for k, c in enumerate(SWATCHES):
    blot, grain = soft((256, 256), 22, 100 + k), soft((256, 256), 1.1, 200 + k)
    scuff = soft((256, 256), 3.0, 300 + k)
    x = np.array(c, np.float32) * (0.80 + 0.24 * blot + 0.12 * grain)[..., None]
    x += np.clip(scuff - 0.80, 0, 1)[..., None] * 90
    put(Image.fromarray(np.clip(x, 0, 255).astype(np.uint8)), k % 8 * 256, 1536 + k // 8 * 256)

sheet.save("assets/links/office_sheet.webp", quality=82, method=6)

# The floor, 12.6 m by 9 m, seen from above with the slide along its lower edge: colour is the
# dirt, alpha how much of the tiles it hides.
W, H = 1000, 720
PX = W / 12.6
v, u = np.mgrid[0:H, 0:W].astype(np.float32)
x, z = u / PX - 5.1, v * 9.0 / H - 1.4


def far(ax, az, bx, bz):
    """Metres from the line between two places."""
    dx, dz = bx - ax, bz - az
    k = np.clip(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz), 0, 1)
    return np.hypot(x - ax - dx * k, z - az - dz * k)


big, mid, fine = soft((H, W), 34, 1), soft((H, W), 9, 2), soft((H, W), 1.6, 3)
# Where people walked it is bare and dull, and everywhere else the years have settled.
paths = [(5.44, 7.6, 4.5, 5.5), (4.5, 5.5, 3.2, 4.3), (3.2, 4.3, 2.4, 2.4), (2.4, 2.4, 3.5, 0.2), (3.2, 4.3, -0.4, 5.0), (-0.4, 5.0, -1.0, 6.7)]
walked = np.min([far(*p) for p in paths], 0) + (mid - 0.5) * 0.35
walked = np.clip(1 - walked / 0.75, 0, 1)
wall = np.minimum(np.minimum(x + 5.1, 7.5 - x), np.minimum(z + 1.4, 7.6 - z))
dirt = 0.16 + 0.38 * big * mid + 0.55 * np.exp(-np.clip(wall, 0, 9) / 0.34)
dirt = dirt * (1 - 0.82 * walked)
# The tide that stood by the slide, and the line it left.
shore = z - (0.95 + 0.75 * np.sin(x * 0.7 + 0.6) * 0.5 + (big - 0.5) * 1.5 + (mid - 0.5) * 0.09)
line = np.exp(-((shore / 0.055) ** 2)) * 0.6 + np.exp(-(((shore + 0.22) / 0.05) ** 2)) * 0.4 + np.exp(-(((shore + 0.5) / 0.07) ** 2)) * 0.25
silt = np.clip(-shore * 1.4, 0, 1) * (0.14 + 0.42 * mid * big)
colour = np.zeros((H, W, 3), np.float32) + np.array([72, 64, 46], np.float32)
colour += (np.array([112, 88, 54], np.float32) - colour) * np.clip(silt + line, 0, 1)[..., None]
alpha = np.clip(dirt + silt + line * (0.6 + 0.4 * fine), 0, 0.86) * (0.72 + 0.4 * fine)
rubs = Image.new("L", (W, H), 0)
pen = ImageDraw.Draw(rubs)
for _ in range(150):
    a, b = random.uniform(0, W), random.uniform(0, H)
    t, n = random.uniform(0, math.tau), random.uniform(6, 34)
    pen.line([a, b, a + n * math.cos(t), b + n * math.sin(t)], fill=random.randint(60, 170), width=random.choice([1, 1, 2]))
rubs = np.asarray(rubs.filter(ImageFilter.GaussianBlur(0.7)), np.float32) / 255 * (0.3 + 0.7 * walked)
colour *= (1 - 0.7 * rubs)[..., None]
alpha = np.maximum(alpha, rubs * 0.8)
out = np.dstack([colour, np.clip(alpha, 0, 1) * 255]).astype(np.uint8)
Image.fromarray(out, "RGBA").save("assets/links/office_wear.webp", quality=62, alpha_quality=60, method=6)
