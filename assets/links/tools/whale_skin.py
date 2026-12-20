"""Paints the skin of the living whale: first_whale_albedo.jpg, laid out as src/links/whale/shape.rs
maps it (body above, along it in x and round it from the back in y; flippers, flukes and back fin
below), and first_skin_height.jpg, which holds three grey pictures: red the pores, which tile;
green the relief of the whole skin in the same layout as the colours; blue where old skin flakes
off, which tiles.

  python3 assets/links/tools/whale_skin.py <height map of a close-up of whale skin, which tiles>
"""
import os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
W = H = 2048
BODY = int(H * 0.75)
STUMP, LENGTH, CORNER = 0.965, 16.0, 0.218
GROWN = 16.0 / 9.0
PROFILE = np.array([
    (0.000, 0.015, -0.085, 0.060), (0.012, 0.075, -0.190, 0.200), (0.030, 0.125, -0.300, 0.325),
    (0.060, 0.180, -0.440, 0.455), (0.100, 0.245, -0.610, 0.585), (0.150, 0.345, -0.790, 0.705),
    (0.200, 0.475, -0.930, 0.800), (0.280, 0.640, -1.050, 0.905), (0.360, 0.735, -1.070, 0.950),
    (0.450, 0.755, -0.990, 0.920), (0.550, 0.700, -0.820, 0.800), (0.650, 0.590, -0.610, 0.620),
    (0.750, 0.445, -0.410, 0.420), (0.840, 0.315, -0.265, 0.245), (0.900, 0.225, -0.180, 0.165),
    (0.940, 0.130, -0.105, 0.205), (0.965, 0.050, -0.040, 0.290)])
rng = np.random.default_rng(1988)
table = rng.random((64, 64, 64)).astype(np.float32)


def noise(p, f):
    """Smooth noise in -1..1 with `f` cells per metre along each axis."""
    q = [np.asarray(v, np.float32) * k + o for v, k, o in zip(p, f, (11.3, 27.1, 41.7))]
    i = [np.floor(v).astype(np.int32) for v in q]
    t = [v - k for v, k in zip(q, i)]
    t = [k * k * (3 - 2 * k) for k in t]
    out = 0
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1):
                w = (t[0] if a else 1 - t[0]) * (t[1] if b else 1 - t[1]) * (t[2] if c else 1 - t[2])
                out = out + w * table[(i[0] + a) & 63, (i[1] + b) & 63, (i[2] + c) & 63]
    return out * 2 - 1


def fbm(p, f, n=4, stretch=1.0):
    """Octaves of it, drawn out along the body by `stretch`."""
    total = 0
    for k in range(n):
        g = f * 2.03 ** k
        total = total + noise((p[0] + 7 * k, p[1], p[2]), (g, g, g / stretch)) * 0.55 ** k
    return total / sum(0.55 ** k for k in range(n))


def ss(a, b, x):
    k = np.clip((x - a) / (b - a), 0, 1)
    return k * k * (3 - 2 * k)


def rgb(h):
    return np.array([(h >> 16) & 255, (h >> 8) & 255, h & 255], np.float32) / 255


def lay(c, colour, mask):
    m = np.clip(mask, 0, 1)[..., None]
    return c * (1 - m) + colour * m


# Where every texel lies on her, metres.
v, u = np.mgrid[0:H, 0:W].astype(np.float32)
u = (u + 0.5) / W
v = (v + 0.5) / H
S = u * STUMP
A = v / 0.75 * 2 * np.pi
side = np.where(A > np.pi, 2 * np.pi - A, A)
top, bot, wide = (np.interp(S, PROFILE[:, 0], PROFILE[:, k]) * GROWN for k in (1, 2, 3))
X = wide * np.sin(side) * np.where(A > np.pi, -1, 1)
Y = np.where(np.cos(side) >= 0, top, -bot) * np.cos(side)
Z = S * LENGTH
body = v < 0.75
fins = ~body
# On a fin `t` runs from its root to its tip and `k` from its leading to its trailing edge.
RECTS = {"flipper_top": (0.0, 0.755, 0.5, 0.87), "flipper_under": (0.0, 0.88, 0.5, 0.995),
         "fluke_top": (0.51, 0.755, 0.80, 0.87), "fluke_under": (0.51, 0.88, 0.80, 0.995),
         "back_fin": (0.81, 0.755, 0.995, 0.87)}
GROUND = {"flipper_top": (0, 0.8761), "flipper_under": (0.8761, 1.0), "fluke_top": (0, 0.8761),
          "fluke_under": (0.8761, 1.0), "back_fin": (0, 0.8761)}
SPAN = {"flipper_top": (4.4, 0.95), "flipper_under": (4.4, 0.95), "fluke_top": (2.7, 1.2),
        "fluke_under": (2.7, 1.2), "back_fin": (0.7, 1.1)}
XS = {"flipper_top": (0, 0.505), "flipper_under": (0, 0.505), "fluke_top": (0.505, 0.805),
      "fluke_under": (0.505, 0.805), "back_fin": (0.805, 1.0)}
T = np.zeros_like(u)
K = np.zeros_like(u)
where = {}
for n, (name, (x0, y0, x1, y1)) in enumerate(RECTS.items()):
    m = fins & (u >= XS[name][0]) & (u < XS[name][1]) & (v >= GROUND[name][0]) & (v < GROUND[name][1])
    where[name] = m
    T = np.where(m, np.clip((u - x0) / (x1 - x0), 0, 1), T)
    K = np.where(m, np.clip((v - y0) / (y1 - y0), 0, 1), K)
    long, broad = SPAN[name]
    X = np.where(m, 40 + 9 * n + (u - x0) / (x1 - x0) * long, X)
    Y = np.where(m, 3.0, Y)
    Z = np.where(m, 60 + (v - y0) / (y1 - y0) * broad, Z)
P = (X, Y, Z)


def mouth(s):
    t = np.clip(s / CORNER, 0, 1)
    return 1.62 - 0.30 * np.sin(t * np.pi * 0.80) + 0.50 * ss(0.62, 1.0, t)


broad, mid, fine = fbm(P, 0.45), fbm(P, 1.7, stretch=2.2), fbm(P, 7.0, stretch=2.6)
grit = fbm(P, 34.0, 2)
streak = fbm(P, 2.4, stretch=7.0)

# --- Countershading: a slate back, a pale throat and belly, and between them not a line but a
# fringe of streaks and flecks that lie the way the water runs.
back, flank, pale = rgb(0x28343B), rgb(0x4C5C64), rgb(0xC7C6BA)
line = 2.06 - 0.26 * ss(0.0, 0.2, S) + 0.22 * ss(0.36, 0.56, S) + 0.20 * ss(0.62, 0.80, S)
edge = side + 0.34 * broad + 0.30 * mid + 0.30 * streak + 0.07 * fine - line
light = ss(-0.10, 0.22, edge) * body
shade = ss(0.15, 1.75, side + 0.30 * broad)
col = back * (1 - shade[..., None]) + flank * shade[..., None]
col = col * (1 + 0.16 * mid + 0.10 * streak + 0.07 * fine)[..., None]
belly = pale * (1 + 0.05 * mid + 0.05 * streak)[..., None]
belly = lay(belly, rgb(0x7F8078), 0.75 * ss(-0.10, 0.45, broad + 0.5 * mid + 0.3 * streak))
# Marbled with the dark of the back, more and more so towards the tail.
marble = fbm(P, 1.15, 5, 2.4) + 0.5 * streak
blot = ss(0.16, 0.24, marble + 0.46 * ss(0.30, 0.66, S) - 0.10 * ss(0.20, 0.0, S) - 0.08)
belly = lay(belly, flank * 0.78 * (1 + 0.2 * fine)[..., None], 0.90 * blot)
speck = ss(0.34, 0.42, fbm(P, 6.5, 3, 1.8))
belly = lay(belly, flank * 0.85, 0.55 * speck)
col = lay(col, belly, light)
fleck = ss(0.42, 0.50, fbm(P, 9.0, 3, 2.0) + 0.22 * ss(-0.75, 0.0, edge)) * ss(-1.0, -0.05, edge) * (1 - light) * body
col = lay(col, pale * 0.86, 0.62 * fleck)

# --- Fins: one animal. Dark above and dark at their roots, where they grow out of the flank; the
# long flippers go pale in streaks towards their knuckles, and the flukes are pale below in a
# dark border.
deep = back * 1.08 * (1 + 0.16 * mid + 0.08 * fine)[..., None]
grey = flank * (1 + 0.14 * mid + 0.08 * fine)[..., None]
chalk = pale * (1 + 0.06 * mid + 0.05 * fine)[..., None]
root = ss(0.02, 0.34, T + 0.10 * mid + 0.05 * fine)
m = where["flipper_top"]
w = ss(0.02, 0.40, 0.75 * broad + 0.5 * streak + 0.5 * mid + 0.55 * T + 0.35 * ss(0.22, 0.0, K) - 0.52) * root
col = np.where(m[..., None], lay(lay(grey, deep, ss(0.0, 0.5, T)), chalk * 0.92, 0.72 * w), col)
m = where["flipper_under"]
w = ss(0.42, -0.10, 0.9 * broad + 0.7 * mid + 0.4 * streak - 0.02) * (0.25 + 0.75 * root)
w = w * (1 - 0.65 * ss(0.80, 0.98, K + 0.05 * mid))
col = np.where(m[..., None], lay(grey * 1.05, chalk * 0.95, 0.92 * w), col)
for name in ("fluke_top", "back_fin"):
    col = np.where(where[name][..., None], lay(deep, grey, 0.45 * ss(0.0, 0.5, mid + 0.4 * broad)), col)
m = where["fluke_under"]
blob = 1.0 - np.hypot((T - 0.50) / 0.46, (K - 0.47) / 0.47) + 0.62 * fbm(P, 1.5, 4) + 0.35 * fbm(P, 5.0, 3) + 0.2 * streak
rim = 1 - ss(0.10, 0.24, blob)
w = (1 - rim) * (1 - 0.8 * ss(0.22, 0.30, fbm(P, 4.2, 4, 0.5)))
col = np.where(m[..., None], lay(deep, chalk * 0.97, 0.94 * w), col)

# --- Relief, 0.5 level, and what lies on her -------------------------------------------------------
relief = 0.5 + 0.030 * fine + 0.014 * grit
algae = ss(0.05, 0.55, broad + 0.35 * mid + 0.15 * fine) * ss(1.5, 0.5, side) * body
col = lay(col, rgb(0x5A5A36), 0.34 * algae)

# The throat's grooves, in the same places as in the model: rosy and dark inside.
start = mouth(S) + 0.17 + 0.28 * ss(0.2, 0.5, S)
run = ss(0.018, 0.07, S) * (1 - ss(0.50, 0.585, S + 0.028 * np.sin(side * 11)))
fold = (0.5 + 0.5 * np.cos(side * 33.0)) ** 4 * ss(start, start + 0.12, side) * run * ss(0.0, 0.06, np.pi - side) * body
col = lay(col, rgb(0x5B4A48), 0.62 * fold)
# Each fold between two grooves has finer pleats of its own.
pleat = (0.5 + 0.5 * np.cos(side * 165.0 + 2.2 * noise(P, (1.2, 1.2, 0.5)))) * ss(start, start + 0.2, side) * run * body
relief -= 0.030 * pleat

# The line of the mouth, the skin of the lips beside it rubbed pale.
lipline = np.exp(-((side - mouth(S)) / 0.030) ** 2) * (1 - ss(0.206, 0.224, S)) * ss(0.0, 0.01, S) * body
lips = np.exp(-((side - mouth(S) - 0.10) / 0.07) ** 2) * (1 - ss(0.19, 0.225, S)) * ss(0.0, 0.02, S) * body
col = lay(col, pale * 0.85, 0.40 * lips * np.clip(0.6 + 0.9 * mid + 0.6 * fine, 0, 1))
col = lay(col, rgb(0x161C1F), 0.80 * lipline)

# Round the eye: dark skin, folds that lie round it, a pale streak drawn back from its corner.
ex, ey = (S - 0.213) * LENGTH, (side - 1.62) * 1.42
er = np.hypot(ex, ey * 1.25) * body + 9 * fins
col = lay(col, rgb(0x141B1F), 0.80 * np.exp(-(er / 0.30) ** 2))
# They are long and lie along her, deep under the eye and behind it, and break off.
fold_r = np.hypot(ex * 0.62, ey * 1.15 - 0.12 * ex) * body + 9 * fins
crow = np.sin(fold_r * 52.0 + 3.4 * noise(P, (2.1, 2.1, 1.4)) + 1.2 * fine)
crow = crow * ss(0.20, 0.30, fold_r) * ss(0.62, 0.34, fold_r) * ss(-0.35, 0.35, noise(P, (3.1, 3.1, 1.5)) + 0.9 * ey + 0.5 * ex)
relief += 0.060 * crow
col = col * (1 + 0.08 * crow)[..., None]
brow = np.exp(-((er - 0.36) / 0.055) ** 2) * ss(0.35, -0.2, ey)
col = lay(col, pale * 0.80, 0.34 * brow * np.clip(0.7 + fine, 0, 1))
tail = np.exp(-((ey - 0.10 - 0.16 * (ex - 0.3)) / 0.085) ** 2) * ss(0.22, 0.45, ex) * ss(1.9, 0.6, ex) * body
col = lay(col, pale * 0.88, 0.50 * tail * np.clip(0.6 + 0.9 * streak + 0.6 * fine, 0, 1))

# Creases behind the flipper, where it folds back, and round the tail stock.
fx, fy = (S - 0.340) * LENGTH, (side - 2.10) * 1.55
crease = np.sin(fx * 19.0 + 0.9 * fy * fy + 1.4 * mid) * np.exp(-(fx / 0.55) ** 2 - (fy / 0.75) ** 2) * body
relief += 0.075 * crease
col = col * (1 + 0.08 * crease)[..., None]
stock = np.sin(S * LENGTH * 23.0 + 1.6 * mid) * ss(0.86, 0.90, S) * ss(0.95, 0.92, S) * body
relief += 0.045 * stock

# Callosities: crusts on the snout, the chin and over the eye, yellowish and rough as bark.
crust = np.zeros_like(u)
for s0, a0, ws, wa in [(0.018, 0.0, 0.016, 0.50), (0.072, 0.02, 0.026, 0.16), (0.128, 0.0, 0.018, 0.13),
                       (0.171, 0.10, 0.010, 0.13), (0.200, 1.24, 0.013, 0.10), (0.034, 2.72, 0.022, 0.34),
                       (0.085, 2.05, 0.012, 0.07), (0.130, 1.98, 0.010, 0.06)]:
    d = np.hypot((S - s0) / ws, (side - a0) / wa) * body + 9 * fins
    crust = np.maximum(crust, ss(1.15, 0.75, d + 0.45 * fine + 0.30 * mid))
bark = fbm(P, 17.0, 3)
col = lay(col, rgb(0xA79F80) * (0.72 + 0.55 * np.clip(bark + 0.35, 0, 1))[..., None], 0.86 * crust)
relief += crust * (0.12 + 0.26 * bark)


# --- What fifty years have done ----------------------------------------------------------------------
def draw(lines, blur=0.6):
    """Lines of `(points in texels, width, strength)` as a picture from 0 to 1."""
    big = Image.new("L", (W * 2, H * 2), 0)
    ink = ImageDraw.Draw(big)
    for pts, width, how in lines:
        ink.line([(x * 2, y * 2) for x, y in pts], fill=int(255 * how), width=max(1, int(width * 2)), joint="curve")
    return np.asarray(big.resize((W, H), Image.LANCZOS).filter(ImageFilter.GaussianBlur(blur)), np.float32) / 255


def at(s, a):
    return s / STUMP * W, a / (2 * np.pi) * BODY


def stroke(x, y, long, ang, bow):
    """A line of `long` texels that starts and ends thin."""
    t = np.linspace(0, 1, 18)
    off = bow * long * 4 * t * (1 - t)
    return [(x + long * k * np.cos(ang) - o * np.sin(ang), y + long * k * np.sin(ang) + o * np.cos(ang)) for k, o in zip(t, off)]


# Teeth of something that let go again: sets of parallel lines, on the tail above all.
rakes = []
for _ in range(64):
    s0 = rng.choice([rng.uniform(0.60, 0.92), rng.uniform(0.25, 0.60), rng.uniform(0.05, 0.2)], p=[0.5, 0.35, 0.15])
    x, y = at(s0, rng.uniform(0, 2 * np.pi))
    ang, long, bow = rng.normal(0.5, 0.5) * rng.choice([-1, 1]), rng.uniform(30, 110), rng.normal(0, 0.10)
    gap = rng.uniform(4.0, 7.0)
    for k in range(rng.integers(3, 7)):
        shift = rng.normal(0, 5)
        rakes.append((stroke(x - k * gap * np.sin(ang) + shift, y + k * gap * np.cos(ang), long * rng.uniform(0.6, 1.0), ang, bow), 1.1, rng.uniform(0.45, 0.95)))
# Long scratches that lie the way she swims, on body and fins.
for _ in range(330):
    x, y = rng.uniform(0, W), rng.uniform(0, H)
    rakes.append((stroke(x, y, rng.uniform(25, 260), rng.normal(0, 0.16), rng.normal(0, 0.05)), 0.7, rng.uniform(0.2, 0.7)))
rake = draw(rakes, 0.5) * np.clip(0.85 + 0.6 * fine, 0, 1)
tone = np.where(light > 0.5, 0.0, 1.0) * body + fins * ss(0.55, 0.35, col.mean(-1))
col = lay(col, pale * 0.95, 0.55 * rake * tone)
col = lay(col, rgb(0x5A5F60), 0.50 * rake * (1 - tone))
relief -= 0.10 * rake

# Five strokes of a propeller behind the shoulder, healed white, and two long old cuts.
cuts = []
for mirror in (0, 1):
    for k in range(6):
        s0, a0 = 0.452 + 0.0155 * k, 1.02 + 0.020 * k * k
        a1 = a0 + 0.34 - 0.035 * abs(k - 2.5)
        (x0, y0), (x1, y1) = at(s0, a0), at(s0 + 0.012, a1)
        if mirror:
            s0 -= 0.09
            (x0, y0), (x1, y1) = at(s0, 2 * np.pi - a0 - 0.25), at(s0 + 0.012, 2 * np.pi - a1 - 0.25)
        mx, my = (x0 + x1) / 2 + 9, (y0 + y1) / 2
        curve = [((1 - t) ** 2 * x0 + 2 * t * (1 - t) * mx + t * t * x1, (1 - t) ** 2 * y0 + 2 * t * (1 - t) * my + t * t * y1) for t in np.linspace(0, 1, 16)]
        cuts += [(curve[i:i + 2], 1.5 + 4.2 * np.sin(np.pi * (i + 0.5) / 15), 1.0) for i in range(15)]
for s0, a0, s1, a1, bow in [(0.272, 1.00, 0.345, 1.26, 0.09), (0.352, 1.21, 0.385, 1.38, -0.08), (0.05, 5.02, 0.16, 4.62, -0.07),
                            (0.245, 5.0, 0.40, 5.22, 0.05), (0.60, 4.9, 0.72, 5.25, 0.04), (0.06, 1.12, 0.13, 1.33, 0.05)]:
    (x0, y0), (x1, y1) = at(s0, a0), at(s1, a1)
    # No edge runs true over anything alive: each wanders, and thins out at its ends.
    curve = stroke(x0, y0, np.hypot(x1 - x0, y1 - y0), np.arctan2(y1 - y0, x1 - x0), bow)
    curve = [(x + rng.normal(0, 1.3), y + rng.normal(0, 1.6)) for x, y in curve]
    cuts += [(curve[i:i + 2], 0.8 + 3.0 * np.sin(np.pi * (i + 0.5) / 17), 0.9) for i in range(17)]
cut = draw(cuts, 1.0) * np.clip(0.95 + 0.5 * fine, 0, 1)
lip = np.clip(draw(cuts, 4.5) * 1.9 - cut, 0, 1)
col = lay(col, rgb(0x6F5F5A), 0.40 * lip)
col = lay(col, rgb(0xD2CBBC) * (0.92 + 0.2 * fine)[..., None], 0.90 * cut)
relief += 0.10 * lip - 0.26 * cut

# Rings that barnacles have left, and round bites healed to pale hollows.
rings = np.zeros_like(u)
dots = np.zeros_like(u)
for k in range(430):
    x, y = rng.uniform(0, W), rng.uniform(0, H)
    r = rng.uniform(2.2, 6.5) if k % 7 else rng.uniform(7, 12)
    x0, x1, y0, y1 = int(max(x - 20, 0)), int(min(x + 20, W)), int(max(y - 20, 0)), int(min(y + 20, H))
    yy, xx = np.mgrid[y0:y1, x0:x1]
    d = np.hypot(xx - x, (yy - y) * (1.0 if y > BODY else 1.15)) + 1.2 * fine[y0:y1, x0:x1]
    how = rng.uniform(0.35, 1.0)
    if k % 7:
        rings[y0:y1, x0:x1] = np.maximum(rings[y0:y1, x0:x1], how * np.exp(-((d - r) / 1.0) ** 2))
    else:
        dots[y0:y1, x0:x1] = np.maximum(dots[y0:y1, x0:x1], how * ss(r, r * 0.6, d))
col = lay(col, pale, 0.48 * rings)
col = lay(col, pale * 0.9, 0.42 * dots)
relief += 0.10 * rings - 0.14 * dots

# Old skin that comes off in sheets leaves a paler map of edges on the back.
peel = fbm(P, 1.3, 5, 1.7)
shed = ss(0.17, 0.19, peel) - ss(0.19, 0.34, peel)
col = lay(col, flank * 1.35, 0.32 * shed * (1 - light) * body)
relief += 0.05 * shed

# What the model keeps in the corner for shells, and the black of their mouths.
shell = fins & (u >= 0.805) & (v >= 0.8761)
col = np.where(shell[..., None], rgb(0xB9B09C) * (1 + 0.22 * fine + 0.16 * mid)[..., None], col)
hole = fins & (u >= 0.983) & (v >= 0.988)
col[hole] = rgb(0x17191A)

out = Image.fromarray((np.clip(col, 0, 1) * 255 + 0.5).astype(np.uint8))
out.save(os.path.join(here, "first_whale_albedo.jpg"), quality=84, subsampling=0)

# --- The three grey pictures -----------------------------------------------------------------------
N = 1024
pores = np.asarray(Image.open(sys.argv[1]).convert("L").resize((N, N), Image.LANCZOS), np.float32) / 255


def soft(a, r):
    f = np.fft.rfft2(a)
    fy, fx = np.fft.fftfreq(a.shape[0])[:, None], np.fft.rfftfreq(a.shape[1])[None]
    return np.fft.irfft2(f * np.exp(-2 * (np.pi * r) ** 2 * (fx**2 + fy**2)), s=a.shape).astype(np.float32)


# Anything bright enough to be told again in the next repeat is taken down.
flat = pores - soft(pores, 24)
limit = 2.2 * flat.std()
flat = np.where(flat > limit, limit + 0.15 * (flat - limit), flat)
pores = np.clip(0.5 + flat * 1.5, 0, 1)
low = np.asarray(Image.fromarray((np.clip(relief, 0, 1) * 255 + 0.5).astype(np.uint8)).resize((N, N), Image.LANCZOS), np.float32) / 255
# Flakes: the borders and the steps of a noise that tiles.
f = np.fft.rfftfreq(N)[None] ** 2 + np.fft.fftfreq(N)[:, None] ** 2
cloud = np.fft.irfft2(np.fft.rfft2(rng.standard_normal((N, N))) / (1e-4 + f) ** 0.85, s=(N, N))
cloud = (cloud - cloud.mean()) / cloud.std()
flakes = 0.45 * ss(0.55, 0.62, cloud) + 0.35 * ss(1.15, 1.22, cloud) + 0.25 * np.exp(-((cloud - 0.55) / 0.05) ** 2)
grey3 = np.dstack([pores, low, np.clip(flakes, 0, 1)])
Image.fromarray((grey3 * 255 + 0.5).astype(np.uint8)).save(os.path.join(here, "first_skin_height.jpg"), quality=82, subsampling=0)
