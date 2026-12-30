"""Draws the ground of the model, seen from above, and the slates of the roofs (needs numpy, PIL).

The places are those of src/zones/miniature/ground.rs."""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS = os.path.dirname(HERE)
rng = np.random.default_rng(1936)
X0, Z0, X1, Z1 = -1.7, -1.25, 1.7, 0.75
W, H = 2048, 1205
PX = W / (X1 - X0)

def cloud(h, w, waves):
    f = np.fft.rfft2(rng.standard_normal((h, w)))
    fy = np.fft.fftfreq(h)[:, None] * h / waves; fx = np.fft.rfftfreq(w)[None] * w / waves
    x = np.fft.irfft2(f * np.exp(-(fy**2 + fx**2)), s=(h, w))
    return x / x.std()

def tiled(path, metres):
    side = int(metres * PX)
    t = np.asarray(Image.open(path).convert("RGB").resize((side, side), Image.LANCZOS), np.float32) / 255
    return np.tile(t, (H // side + 1, W // side + 1, 1))[:H, :W]

grass = tiled(os.path.join(ASSETS, "greenhouse/grass_albedo.jpg"), 0.42)
moss = tiled(os.path.join(HERE, "sponge_albedo.jpg"), 0.30)
dry = tiled(os.path.join(ASSETS, "links/ground_meadow_albedo.jpg"), 0.47)
k = np.clip(0.5 + 0.5 * cloud(H, W, 9), 0, 1)[..., None]
m = np.clip(cloud(H, W, 14) - 0.7, 0, 1)[..., None]
x = grass * (1 - k) + dry * k
x = x * (1 - 0.7 * m) + moss * 0.7 * m
x *= 1 + 0.10 * cloud(H, W, 5)[..., None]

# Footpaths of sand, worn at their edges, and a round place before the cinema.
def at(p): return ((p[0] - X0) * PX, (p[1] - Z0) * PX)
paths = [
    [(-1.08, -0.62), (-0.98, -0.50), (-0.70, -0.52), (-0.42, -0.60), (-0.30, -0.63)],
    [(-0.70, -0.52), (-0.72, -0.25), (-0.66, 0.10), (-0.52, 0.30), (-0.35, 0.32)],
    [(-0.35, 0.32), (0.00, 0.30), (0.40, 0.30), (0.78, 0.26), (0.92, 0.18)],
    [(-0.52, 0.30), (-0.85, 0.42), (-1.18, 0.44), (-1.45, 0.30)],
    [(0.00, 0.30), (0.10, 0.50), (0.22, 0.74)],
    [(-0.10, -0.64), (0.40, -0.70), (0.80, -0.78), (1.06, -0.76), (1.36, -0.76), (1.70, -0.66)],
]
mask = Image.new("L", (W, H), 0); draw = ImageDraw.Draw(mask)
def smooth(points):
    p = np.array([points[0]] + points + [points[-1]], float); out = []
    for i in range(1, len(p) - 2):
        for t in np.linspace(0, 1, 24, endpoint=False):
            a, b, c, d = p[i - 1:i + 3]
            out.append(tuple(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3)))
    return out + [tuple(points[-1])]
for path in paths:
    for p in smooth(path):
        u, v = at(p); r = 0.017 * PX
        draw.ellipse((u - r, v - r, u + r, v + r), fill=255)
u, v = at((-0.35, 0.30)); r = 0.085 * PX
draw.ellipse((u - 1.7 * r, v - r, u + 1.7 * r, v + r), fill=255)
for (cx, cz, hx, hz) in [(-1.18, -0.80, 0.19, 0.19), (-0.30, -0.80, 0.30, 0.145), (-0.35, -0.06, 0.235, 0.28), (1.06, -0.30, 0.18, 0.37)]:
    u, v = at((cx, cz)); a, b = hx * PX, hz * PX
    (draw.ellipse if cx < -1 else draw.rectangle)((u - a, v - b, u + a, v + b), fill=200)
mask = np.asarray(mask.filter(ImageFilter.GaussianBlur(4)), np.float32) / 255
mask = np.clip((mask + 0.16 * cloud(H, W, 60) * (mask > 0.02) * (mask < 0.98) - 0.42) * 5, 0, 1)[..., None]
sand = np.array([0.66, 0.58, 0.44])[None, None] * (1 + 0.05 * cloud(H, W, 90) + 0.05 * cloud(H, W, 12))[..., None]
x = x * (1 - 0.9 * mask) + sand * 0.9 * mask
Image.fromarray((np.clip(x, 0, 1) * 255).astype(np.uint8)).save(os.path.join(HERE, "ground.jpg"), quality=88)

# Slates: eight courses of six at 1024px, each with cleft grain, chipped course lips, and tonal variation.
S = 1024; rows, cols = 8, 6
tone = np.zeros((S, S, 3)); high = np.zeros((S, S)); rough = np.zeros((S, S))
yy, xx = np.mgrid[0:S, 0:S]
grain, cleft, broad = cloud(S, S, 140), cloud(S, S, 320), cloud(S, S, 10)
fine_v = np.fft.irfft2(
    np.fft.rfft2(rng.standard_normal((S, S)))
    * np.exp(-((np.fft.fftfreq(S)[:, None] * S / 24) ** 2 + (np.fft.rfftfreq(S)[None] * S / 220) ** 2)),
    s=(S, S),
)
fine_v = fine_v / fine_v.std()
for row in range(rows):
    shift = (row % 2) * 0.5 + 0.08 * rng.standard_normal()
    for col in range(cols):
        h0, h1 = row * S // rows, (row + 1) * S // rows
        u = (xx / S * cols - col - shift) % cols
        inside = (yy >= h0) & (yy < h1) & (u < 1)
        dist_side = np.minimum(u, 1 - u) * S / cols
        joint = dist_side < 2.6
        bevel = np.clip(1.0 - dist_side / 6.0, 0, 1)
        lip_dist = (h1 - yy) + 1.4 * grain
        lip = lip_dist < 4.5
        shadow_band = np.exp(-np.maximum(yy - h0, 0) / 5.5)
        base = np.array([0.33, 0.37, 0.42]) * (1 + 0.14 * rng.standard_normal()) + 0.009 * rng.standard_normal(3)
        t = base[None, None] * (1 + 0.08 * grain + 0.05 * cleft + 0.06 * fine_v + 0.06 * broad)[..., None]
        # Slight weathered pale edge along the lower exposed lip, dark shadow directly under overlap.
        edge_hi = np.exp(-((lip_dist - 6.0) / 3.0) ** 2)
        t = t * (1 + 0.10 * edge_hi - 0.36 * shadow_band - 0.14 * bevel)[..., None]
        t = np.where((joint | lip)[..., None], t * 0.38, t)
        tone[inside] = t[inside]
        up = 0.34 + 0.52 * (yy - h0) / (h1 - h0) + 0.035 * grain + 0.025 * fine_v + 0.03 * rng.standard_normal() - 0.10 * bevel
        high[inside] = np.where(joint, 0.08, np.where(lip, 0.18, up))[inside]
        r_tile = 0.52 + 0.07 * grain + 0.05 * cleft + 0.10 * rng.standard_normal() + 0.18 * shadow_band
        rough[inside] = np.clip(r_tile, 0.26, 0.92)[inside]
for name, data, q in [
    ("slates_albedo.jpg", tone, 90),
    ("slates_height.jpg", high, 88),
    ("slates_roughness.jpg", rough, 86),
]:
    Image.fromarray((np.clip(data, 0, 1) * 255).astype(np.uint8)).save(os.path.join(HERE, name), quality=q)
