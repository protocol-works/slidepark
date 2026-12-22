"""Draws what is on the walls and the roof: lining_*.jpg (limewashed boards for the roof),
fresh_*.jpg (new plaster, with the laths showing through), wall_marks.png (stains and a height
line in pencil) and snow.png (snow that runs out at its edge). Run with python3 -I; needs numpy
and Pillow."""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROOT = os.path.dirname(HERE)
rng = np.random.default_rng(1936)

def noise(h, w, down, across):
    f = np.fft.rfft2(rng.standard_normal((h, w)))
    fy = np.abs(np.fft.fftfreq(h))[:, None] * h / down
    fx = np.fft.rfftfreq(w)[None] * w / across
    x = np.fft.irfft2(f * np.exp(-(fy**2 + fx**2)), s=(h, w))
    return x / x.std()

def step(a, b, x):
    k = np.clip((x - a) / (b - a), 0, 1)
    return k * k * (3 - 2 * k)

def save(x, name, quality=88):
    Image.fromarray((np.clip(x, 0, 1) * 255).astype(np.uint8)).save(os.path.join(HERE, name), quality=quality)

def set3(name, albedo, height, rough):
    save(albedo, name + "_albedo.jpg")
    save(np.repeat(height[..., None], 3, 2), name + "_height.jpg")
    save(np.repeat(rough[..., None], 3, 2), name + "_roughness.jpg", 85)

N = 1024
v, u = np.mgrid[0:N, 0:N] / N

# Limewash on narrow boards: ten of them over a tile, their length along the picture's width.
rows = 10
row = np.floor(v * rows).astype(int)
f = v * rows - row
own = rng.random(rows)[row]
gap = step(0.030, 0.012, np.minimum(f, 1 - f))
bead = np.exp(-((f - 0.075) / 0.016) ** 2)
grain = np.zeros((N, N))
for r in range(rows):
    band = noise(N, N, 90, 3) * 0.6 + noise(N, N, 260, 5) * 0.4
    grain[row == r] = np.roll(band, r * 97, 1)[row == r]
cloud = noise(N, N, 5, 5) * 0.6 + noise(N, N, 14, 10) * 0.4
thin = step(0.6, 2.0, grain * 0.75 + cloud * 0.75 + (own - 0.5) * 0.9)
wood = np.array([0.56, 0.47, 0.36]) * (1 + 0.10 * grain[..., None])
lime = np.array([0.80, 0.785, 0.735]) * (1 + 0.018 * grain + 0.022 * cloud + 0.05 * (own - 0.5))[..., None]
col = lime * (1 - 0.55 * thin[..., None]) + wood * 0.55 * thin[..., None]
# Butt joints, one to a board, each with its nails.
nails = np.zeros((N, N)); butt = np.zeros((N, N))
for r in range(rows):
    at = rng.random()
    d = np.abs((u - at + 0.5) % 1 - 0.5)
    butt = np.where(row == r, np.maximum(butt, step(0.0022, 0.0008, d)), butt)
    for off in (-0.012, 0.012, 0.35, 0.36 + 0.2):
        for y in (0.28, 0.74):
            dd = np.hypot(((u - at - off + 0.5) % 1 - 0.5), (f - y) / rows)
            nails = np.where(row == r, np.maximum(nails, step(0.0032, 0.0016, dd)), nails)
dark = np.clip(gap * 0.80 + butt * 0.65 + bead * 0.16 + nails * 0.45, 0, 1)
col = col * (1 - dark[..., None] * np.array([0.90, 0.94, 1.0]))
turned = lambda a: np.swapaxes(a, 0, 1)
# Laid the way the boards of the floor are: along the picture's height.
set3("lining", turned(col), turned(0.62 + 0.02 * grain - 0.55 * np.maximum(gap, butt) - 0.12 * bead - 0.1 * nails), turned(0.82 + 0.05 * thin))

# Gloss paint on wood, seen from as near as a window bar: brush marks along it, the grain sunk in
# under two coats, runs that were not wiped off, and a few chips.
brush = noise(N, N, 210, 2.2) * 0.6 + noise(N, N, 420, 3.5) * 0.4
sunk = noise(N, N, 26, 1.6)
broad = noise(N, N, 4, 2)
chip = step(3.35, 3.55, np.abs(noise(N, N, 46, 26) * 0.8 + noise(N, N, 120, 70) * 0.6))
tone = 0.80 * (1 + 0.016 * brush + 0.016 * sunk + 0.022 * broad)
col = tone[..., None] * np.array([1.0, 0.982, 0.935])
col = col * (1 - chip[..., None]) + chip[..., None] * np.array([0.44, 0.36, 0.26])
set3("gloss", col, 0.6 + 0.05 * brush + 0.05 * sunk - 0.30 * chip, 0.36 + 0.03 * brush + 0.35 * chip)

# New plaster: trowelled smooth, a little cloudy where it dried, with the laths showing through.
trowel = noise(N, N, 9, 26) * 0.5 + noise(N, N, 30, 12) * 0.35
fine = noise(N, N, 300, 300)
broad = noise(N, N, 2.5, 2.5)
laths = 0.5 + 0.5 * np.cos((v * 40 + 0.10 * noise(N, N, 3, 3)) * 2 * np.pi)
laths = step(0.25, 0.95, laths) * step(-0.6, 1.4, noise(N, N, 3, 4))
studs = np.exp(-(((u * 4 + 0.02 * broad) % 1 - 0.5) / 0.055) ** 2) * step(-0.8, 1.0, noise(N, N, 3, 2))
tone = 0.86 * (1 + 0.020 * trowel + 0.012 * fine + 0.026 * broad - 0.050 * laths - 0.032 * studs)
hair = step(2.6, 3.3, np.abs(noise(N, N, 200, 22) * 0.75 + noise(N, N, 22, 200) * 0.75))
tone = tone * (1 - 0.10 * hair)
warm = np.array([1.0, 0.972, 0.905])[None, None] * (1 - 0.018 * np.clip(broad, -2, 2)[..., None] * np.array([0, 0.5, 1.6]))
set3("fresh", tone[..., None] * warm, 0.5 + 0.05 * trowel + 0.02 * fine - 0.03 * laths, 0.80 + 0.03 * trowel)

# What is on the plaster. Left half: the height line. Right half: two stains, one over the other.
W, H = 1024, 1024
ink = Image.new("L", (512, H), 0)
draw = ImageDraw.Draw(ink)
# 512 pixels are 0.62 m across and 1024 are 2.48 m up: two scales, so the pencil is drawn wide.
sx, sy = 512 / 0.62, H / 2.48
def line(x0, y0, x1, y1, w=2.0, shade=200):
    n = int(max(abs(x1 - x0) * sx, abs(y1 - y0) * sy) / 1.2) + 2
    for t in np.linspace(0, 1, n):
        x = (x0 + (x1 - x0) * t) * sx + rng.normal(0, 0.5)
        y = H - (y0 + (y1 - y0) * t) * sy + rng.normal(0, 0.3)
        s = int(shade * (0.65 + 0.35 * rng.random()))
        draw.ellipse([x - w, y - w * sy / sx, x + w, y + w * sy / sx], fill=s)
line(0.10, 0.02, 0.105, 2.42, 1.6)
for k in range(1, 25):
    y = k / 10
    line(0.10, y, 0.10 + (0.10 if k % 5 == 0 else 0.045), y, 1.5, 180)
def digits(text, x, y, tall):
    """Strokes for the few signs needed: seven-segment figures by an unsteady hand."""
    seg = {"a": (0, 1, 1, 1), "b": (1, 1, 1, .5), "c": (1, .5, 1, 0), "d": (0, 0, 1, 0), "e": (0, 0, 0, .5), "f": (0, .5, 0, 1), "g": (0, .5, 1, .5)}
    of = {"0": "abcdef", "1": "bc", "2": "abged", "3": "abgcd", "4": "fgbc", "5": "afgcd", "6": "afgedc", "7": "abc", "8": "abcdefg", "9": "abcdfg"}
    for ch in text:
        if ch in of:
            for s in of[ch]:
                a, b, c, d = seg[s]
                j = lambda: rng.normal(0, 0.03)
                line(x + (a + j()) * tall * 0.5, y + (b + j()) * tall, x + (c + j()) * tall * 0.5, y + (d + j()) * tall, 1.7, 215)
            x += tall * 0.72
        elif ch == ".":
            line(x, y, x + 0.003, y, 2.2, 220); x += tall * 0.3
        elif ch == "m":
            for q in range(3):
                line(x + q * tall * 0.24, y, x + q * tall * 0.24, y + tall * 0.42, 1.6, 205)
            line(x, y + tall * 0.42, x + tall * 0.5, y + tall * 0.42, 1.6, 205); x += tall * 0.7
        else:
            x += tall * 0.4
# The same person three times: as tall as a thumb, as tall as one is, and as tall as a house.
line(0.07, 0.085, 0.34, 0.085, 2.4, 240); digits("0.08 m", 0.24, 0.105, 0.040)
line(0.05, 1.70, 0.42, 1.70, 2.6, 250); digits("1.70 m", 0.22, 1.725, 0.055)
line(0.30, 2.08, 0.30, 2.36, 2.4, 240); line(0.30, 2.37, 0.265, 2.30, 2.4, 240); line(0.30, 2.37, 0.335, 2.30, 2.4, 240)
digits("34 m", 0.36, 2.15, 0.070)
def body(x, y, tall, w):
    """A hat over a coat, in a few strokes."""
    p = lambda a, b, c, d: line(x + a * tall, y + b * tall, x + c * tall, y + d * tall, w, 210)
    p(-.09, .93, .09, .93); p(-.05, .93, -.045, 1); p(-.045, 1, .045, 1); p(.045, 1, .05, .93)
    p(-.09, .80, .09, .80); p(-.09, .80, -.13, .42); p(.09, .80, .13, .42); p(-.13, .42, .13, .42)
    p(-.05, .42, -.055, 0); p(.05, .42, .055, 0); p(-.10, .78, -.17, .50); p(.10, .78, .17, .50)
body(0.40, 0.0, 0.085, 1.0)
pencil = np.asarray(ink, float) / 255 * 0.72

def stain(h, w, seed, long):
    """Damp that dried: a brown line where it stopped, and runs below it."""
    y, x = np.mgrid[0:h, 0:w]
    y, x = y / h * 2 - 1, x / w * 2 - 1
    r = np.hypot(x * 1.12, (y + long * np.clip(y, 0, 1) * -0.35) * 1.12) + 0.10 * noise(h, w, 3, 3) + 0.045 * noise(h, w, 9, 9) + 0.02 * noise(h, w, 30, 30)
    inside = step(0.80, 0.70, r)
    rim = np.exp(-((r - 0.74) / 0.030) ** 2) + 0.55 * np.exp(-((r - 0.52) / 0.045) ** 2) * step(-0.5, 0.8, noise(h, w, 3, 3))
    return np.clip(0.13 * inside * (1 + 0.4 * noise(h, w, 6, 6)) + 0.34 * rim, 0, 1) * step(1.0, 0.86, np.maximum(np.abs(x), np.abs(y)))
out = np.zeros((H, W, 4))
out[:, :512, :3] = np.array([0.16, 0.16, 0.18]); out[:, :512, 3] = pencil
for k in range(2):
    out[k * 512:(k + 1) * 512, 512:, :3] = np.array([0.42, 0.29, 0.15])
    out[k * 512:(k + 1) * 512, 512:, 3] = stain(512, 512, k, k)
Image.fromarray((np.clip(out, 0, 1) * 255).astype(np.uint8)).save(os.path.join(HERE, "wall_marks.png"), optimize=True)

# Snow seen from above: whole in the middle, in patches towards its edge.
S = 512
y, x = np.mgrid[0:S, 0:S] / (S - 1) * 2 - 1
r = np.hypot(x, y)
patch = 0.6 * noise(S, S, 14, 14) + 0.3 * noise(S, S, 36, 36) + 0.2 * noise(S, S, 90, 90)
lies = step(0.98, 0.60, r + 0.11 * patch) * step(1.0, 0.93, r)
white = 0.94 + 0.022 * noise(S, S, 40, 40) + 0.018 * noise(S, S, 9, 9) - 0.10 * (1 - lies)
out = np.dstack([white * 0.965, white * 0.985, white * 1.02, lies])
Image.fromarray((np.clip(out, 0, 1) * 255).astype(np.uint8)).save(os.path.join(HERE, "snow.png"), optimize=True)
