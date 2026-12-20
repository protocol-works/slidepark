#!/usr/bin/env python3
"""paint_loose.py   draws assets/cistern/loose.webp: the paint, canvas, cork and rope of the things
that lie about in the cistern. Run from the repository's root.

The picture is 1024 by 896. From the top: the belt's canvas with its name (256 high), the decoy from
the side (320 high, left 576 wide), cork (320 square), rope (128 wide), and below them enamel with
its chips, its blue rim, and bare wood.
"""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "loose.webp")
FONT = os.path.join(HERE, "..", "..", "shared", "fonts", "Inter-SemiBold.ttf")
S = 1024
rng = np.random.default_rng(1891)

def noise(h, w, *cells, seed=0):
    """Smooth noise 0..1 that repeats over the edge, the sum of some sizes of `cells`."""
    r = np.random.default_rng(seed); out = np.zeros((h, w)); total = 0
    for k, (cy, cx) in enumerate(cells):
        g = r.random((cy, cx))
        y = np.arange(h) / h * cy; x = np.arange(w) / w * cx
        i, j = y.astype(int), x.astype(int); fy, fx = y - i, x - j
        fy, fx = fy * fy * (3 - 2 * fy), fx * fx * (3 - 2 * fx)
        a = g[i % cy][:, j % cx]; b = g[i % cy][:, (j + 1) % cx]
        c = g[(i + 1) % cy][:, j % cx]; d = g[(i + 1) % cy][:, (j + 1) % cx]
        v = (a * (1 - fx) + b * fx) * (1 - fy[:, None]) + (c * (1 - fx) + d * fx) * fy[:, None]
        out += v / 2 ** k; total += 1 / 2 ** k
    return out / total

def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)

def mix(a, b, t):
    return a + (b - a) * np.clip(t, 0, 1)[..., None]

def rgb(*c): return np.array(c, float)

page = np.zeros((896, S, 3))

def wood(h, w, seed, base=(150, 118, 82)):
    """Old dry wood, its grain along x."""
    n = noise(h, w, (h // 5, 3), (h // 3, 7), seed=seed)
    fine = noise(h, w, (h // 2, 12), seed=seed + 1)
    c = rgb(*base) * (0.62 + 0.55 * n)[..., None]
    c *= (0.86 + 0.28 * fine)[..., None]
    cracks = step(0.70, 0.76, noise(h, w, (h // 4, 2), (h // 2, 5), seed=seed + 2))
    return c * (1 - 0.55 * cracks)[..., None]

# The belt: round it along x, across its section along y, the side one sees in the middle.
H = 256
weave = np.sin(np.arange(S) * np.pi / 2)[None] * np.sin(np.arange(H) * np.pi / 2)[:, None]
dirt = noise(H, S, (4, 12), (9, 34), (30, 120), seed=3)
belt = rgb(212, 202, 176) * (0.80 + 0.26 * dirt)[..., None] * (1 + 0.035 * weave)[..., None]
mask = Image.new("L", (S, H), 0); d = ImageDraw.Draw(mask)
for x in (0, S // 2, S):
    d.rectangle([x - 46, 0, x + 46, H], fill=255)
band = np.asarray(mask, float) / 255
name = Image.new("L", (S * 2, H * 2), 0); d = ImageDraw.Draw(name)
f = ImageFont.truetype(FONT, 118)
def spaced(text, cx):
    wide = sum(f.getlength(c) + 22 for c in text) - 22; x = cx - wide / 2
    for c in text:
        d.text((x, 256), c, font=f, fill=255, anchor="lm"); x += f.getlength(c) + 22
spaced("DABCHICK", 512); spaced("No. 2", 1536)
name = np.asarray(name.resize((S, H), Image.LANCZOS), float) / 255
worn = step(0.42, 0.60, noise(H, S, (10, 40), (36, 150), (90, 360), seed=8))
belt = mix(belt, rgb(146, 46, 34) * (0.75 + 0.4 * dirt)[..., None], band * (0.95 - 0.55 * worn))
belt = mix(belt, rgb(34, 38, 46), name * (0.92 - 0.62 * worn))
# Where the canvas has gone there is cork under it.
hole = step(0.735, 0.75, noise(H, S, (5, 18), (16, 60), (60, 200), seed=12))
belt = mix(belt, rgb(124, 84, 50) * (0.7 + 0.6 * noise(H, S, (50, 200), seed=13))[..., None], hole)
belt *= (1 - 0.35 * step(0.70, 0.735, noise(H, S, (5, 18), (16, 60), (60, 200), seed=12)) * (1 - hole))[..., None]
# Rust has run from the eyes of the grab rope.
for k in range(4):
    x = int((k + 0.5) * S / 4)
    for s in (-6, 6):
        xs = np.abs(np.arange(S) - x - s)
        belt *= (1 - 0.30 * np.exp(-(xs / 5.0) ** 2))[None, :, None]
page[:H] = belt

# The decoy seen from its left side, bill to the left: 576 by 320, its water line low down.
DW, DH = 576, 320
y, x = np.mgrid[0:DH, 0:DW].astype(float); u, v = x / DW, y / DH
duck = rgb(134, 128, 118) * np.ones((DH, DW, 1))
fine = noise(DH, DW, (40, 60), (90, 140), seed=21)
duck *= (0.85 + 0.30 * fine)[..., None]
rows = 0.5 + 0.5 * np.sin((v + 0.05 * np.sin(u * 30)) * 190)
duck = mix(duck, rgb(96, 88, 78), step(0.55, 0.9, rows) * 0.45 * step(0.36, 0.5, u) * step(0.82, 0.6, u))
breast = step(0.43, 0.36, u + 0.10 * (v - 0.6)); duck = mix(duck, rgb(92, 52, 36), breast)
tail = step(0.84, 0.88, u); duck = mix(duck, rgb(40, 38, 38), tail)
wing = step(0.02, 0.0, np.abs(v - 0.60 - 0.1 * (u - 0.6)) - 0.028) * step(0.56, 0.58, u) * step(0.74, 0.72, u)
duck = mix(duck, rgb(44, 70, 120), wing)
ring = step(0.018, 0.010, np.abs(v - 0.455)) * step(0.40, 0.38, u); head = step(0.44, 0.43, v) * step(0.42, 0.40, u)
duck = mix(duck, rgb(24, 62, 46), head); duck = mix(duck, rgb(206, 200, 184), ring)
bill = step(0.115, 0.105, u) * head; duck = mix(duck, rgb(170, 132, 46), bill)
eye = step(0.022, 0.016, np.hypot((u - 0.185) * 1.8, v - 0.205)); duck = mix(duck, rgb(214, 170, 60), eye)
eye = step(0.011, 0.007, np.hypot((u - 0.185) * 1.8, v - 0.205)); duck = mix(duck, rgb(8, 8, 8), eye)
gone = step(0.665, 0.685, noise(DH, DW, (9, 14), (26, 44), (80, 130), seed=31) + 0.10 * step(0.72, 0.95, v) + 0.03 * tail)
edge = step(0.645, 0.665, noise(DH, DW, (9, 14), (26, 44), (80, 130), seed=31) + 0.10 * step(0.72, 0.95, v) + 0.03 * tail) * (1 - gone)
duck *= (1 - 0.45 * edge)[..., None]
duck = mix(duck, wood(DH, DW, 33, (146, 120, 90)), gone * (1 - eye))
page[H:H + DH, :DW] = duck

# Cork: grains in every brown, with dark pits between them.
C = 320
pts = rng.random((900, 2)) * C; tone = rng.random(900)
yy, xx = np.mgrid[0:C, 0:C].astype(float)
best = np.full((C, C), 1e9); second = best.copy(); who = np.zeros((C, C), int)
for k, (px, py) in enumerate(pts):
    dx = np.abs(xx - px); dx = np.minimum(dx, C - dx); dy = np.abs(yy - py); dy = np.minimum(dy, C - dy)
    dd = np.hypot(dx, dy); closer = dd < best
    second = np.where(closer, best, np.minimum(second, dd)); best = np.where(closer, dd, best); who = np.where(closer, k, who)
gap = step(2.2, 0.4, second - best)
cork = rgb(156, 108, 66) * (0.66 + 0.55 * tone[who])[..., None] * (0.86 + 0.28 * noise(C, C, (40, 40), (110, 110), seed=41))[..., None]
cork = mix(cork, rgb(58, 36, 22), gap * 0.75)
cork = mix(cork, rgb(44, 28, 18), step(0.80, 0.84, noise(C, C, (26, 12), (60, 30), seed=43)))
page[H:H + C, DW:DW + C] = cork

# Rope: three strands laid up, across it along x and along it along y, which repeats.
RW, RH = 128, 320
y, x = np.mgrid[0:RH, 0:RW].astype(float); a = x / RW * 2 * np.pi; t = y / RH * 2 * np.pi
lay = np.mod(3 * a / (2 * np.pi) + 8 * t / (2 * np.pi), 1.0); bulge = np.sin(lay * np.pi)
fibre = noise(RH, RW, (60, 40), (130, 90), seed=51)
rope = rgb(142, 116, 78) * (0.26 + 0.80 * bulge ** 0.6)[..., None] * (0.74 + 0.5 * fibre)[..., None]
rope = mix(rope, rgb(74, 84, 46), 0.45 * step(0.5, 0.75, noise(RH, RW, (5, 3), (14, 6), seed=52)))
page[H:H + RH, DW + C:DW + C + RW] = rope

# Enamel: 512 by 320, the inside and the outside of a mug.
top = H + C
EW, EH = 512, 320
y, x = np.mgrid[0:EH, 0:EW].astype(float)
pool = noise(EH, EW, (5, 8), (20, 32), seed=61)
enamel = rgb(216, 212, 198) * (0.90 + 0.14 * pool)[..., None]
speck = step(0.83, 0.87, noise(EH, EW, (110, 170), seed=62)); enamel = mix(enamel, rgb(120, 112, 100), speck * 0.45)
chip = noise(EH, EW, (7, 11), (24, 38), (70, 110), seed=63)
low = step(0.80, 1.0, y / EH) * 0.10 + step(0.12, 0.0, y / EH) * 0.07
iron = step(0.71, 0.725, chip + low); rim = step(0.685, 0.71, chip + low) * (1 - iron)
enamel = mix(enamel, rgb(150, 96, 52), step(0.63, 0.70, chip + low) * 0.35)
enamel = mix(enamel, rgb(70, 66, 64), rim * 0.8)
enamel = mix(enamel, rgb(44, 30, 24) * (0.7 + 0.6 * noise(EH, EW, (60, 90), seed=64))[..., None], iron)
page[top:top + EH, :EW] = enamel
blue = rgb(26, 44, 92) * (0.8 + 0.4 * noise(EH, 128, (20, 10), seed=65))[..., None]
gone = step(0.66, 0.69, noise(EH, 128, (16, 6), (40, 18), seed=66)); blue = mix(blue, rgb(48, 34, 28), gone)
page[top:top + EH, EW:EW + 128] = blue
page[top:top + EH, EW + 128:] = wood(EH, S - EW - 128, 71)

im = Image.fromarray(np.clip(page, 0, 255).astype(np.uint8))
im.save(OUT, quality=80, method=6)
print(OUT, os.path.getsize(OUT))
if len(sys.argv) > 1: im.save(sys.argv[1])
