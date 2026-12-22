"""Paints the curtain that turns into clouds, the tunnel somebody painted on the wall, and fresh plaster:
python3 cloths.py (needs numpy, PIL)."""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageFilter

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
rng = np.random.default_rng(1936)

def noise(h, w, down, across):
    """Smooth noise about 0 with a spread of 1; `down` and `across` are its waves."""
    f = np.fft.rfft2(rng.standard_normal((h, w)))
    fy = np.abs(np.fft.fftfreq(h))[:, None] * h / down
    fx = np.fft.rfftfreq(w)[None] * w / across
    x = np.fft.irfft2(f * np.exp(-(fy**2 + fx**2)), s=(h, w))
    return x / x.std()

def step(a, b, x):
    k = np.clip((x - a) / (b - a), 0, 1)
    return k * k * (3 - 2 * k)

def save(x, name, quality=90):
    Image.fromarray((np.clip(x, 0, 1) * 255).astype(np.uint8)).save(os.path.join(HERE, name), quality=quality)

# The curtain: its top is the rail, its foot is the sky.
W, H = 1024, 2048
v = np.linspace(0, 1, H)[:, None] * np.ones((1, W))
u = np.linspace(0, 1, W)[None] * np.ones((H, 1))
cloud = step(0.42, 0.74, v + 0.05 * noise(H, W, 9, 4))
weave = 0.5 * noise(H, W, 1000, 60) + 0.5 * noise(H, W, 60, 500)
cloth = np.array([0.86, 0.82, 0.73]) * (1 + 0.035 * weave + 0.035 * noise(H, W, 10, 14))[..., None]
# Two woven lines run down it, and lose themselves in the cloud.
lines = sum(np.exp(-((u - c) / 0.006) ** 2) for c in (0.06, 0.085, 0.915, 0.94))
cloth *= 1 - (lines * 0.34 * (1 - step(0.30, 0.52, v)))[..., None] * np.array([0.35, 0.55, 0.9])
heaps = 0.55 * noise(H, W, 13, 6) + 0.30 * noise(H, W, 30, 14) + 0.15 * noise(H, W, 70, 34)
light = np.clip(0.80 + 0.11 * heaps, 0.45, 1.0)
sky = light[..., None] * np.array([1.0, 0.975, 0.94]) + (1 - light[..., None]) * np.array([0.25, 0.32, 0.42])
save(cloth * (1 - cloud[..., None]) + sky * cloud[..., None], "curtain.jpg")
glow = (0.30 + 0.60 * step(0.50, 0.95, v)) * light
save(np.repeat((glow * (0.15 + 0.85 * cloud))[..., None], 3, 2) * np.array([1, 0.98, 0.95]), "curtain_glow.jpg", 86)

# One ring of the tunnel that is thrown on the wall, in black and white: across it runs once round
# the bore, down it from one joint to the next. It repeats inwards, each ring 0.70 of the last.
RW, RH = 1536, 512
ra = np.linspace(0, 1, RW, endpoint=False)[None] * np.ones((RH, 1))
rv = np.linspace(0, 1, RH, endpoint=False)[:, None] * np.ones((1, RW))
lies = lambda at, wide: np.exp(-((np.abs((ra - at + 0.5) % 1 - 0.5)) / wide) ** 2)
# Light along the upper left, water along the foot, dirt beside it.
ring = 0.50 + 0.30 * lies(0.64, 0.07) + 0.10 * lies(0.70, 0.16) - 0.20 * lies(0.25, 0.20)
ring += 0.42 * lies(0.262, 0.016) + 0.22 * lies(0.225, 0.007)
ring *= 1 + 0.05 * noise(RH, RW, 2, 60) + 0.035 * noise(RH, RW, 6, 220) + 0.03 * noise(RH, RW, 160, 160)
# A ring is lit at its near lip, and falls into shade towards the next joint.
ring *= 1.10 - 0.32 * rv
joint = np.exp(-(((rv + 0.5) % 1 - 0.5) / 0.030) ** 2)
lip = np.exp(-(((rv + 0.42) % 1 - 0.5) / 0.028) ** 2)
ring = ring * (1 - 0.80 * joint) + 0.24 * lip
for k in range(20):
    d2 = ((np.abs((ra - (k + 0.5) / 20 + 0.5) % 1 - 0.5)) * 20 / 0.13) ** 2 + ((rv - 0.09) / 0.022) ** 2
    ring = ring * (1 - 0.55 * np.exp(-d2)) 
save(np.repeat(ring[..., None], 3, 2) * np.array([1.0, 0.99, 0.965]), "tunnel.jpg", 90)

# The dark at its end, by how many rings in a point is.
N = 1024
y, x = np.mgrid[0:N, 0:N] / (N - 1) * 2 - 1
to = np.array([0.16, 0.34]) / 1.035
deep = np.zeros((N, N))
for t in np.linspace(0, 12, 700):
    near = 0.70 ** t
    deep[np.hypot(x - to[0] * (1 - near), y - to[1] * (1 - near)) < near] = t
dark = 1 - np.exp(-0.17 * deep**1.75)
dark = np.maximum(dark, step(0.955, 1.0, np.hypot(x, y)) * 0.55)
out = np.ones((N, N, 4)); out[..., 3] = np.clip(dark, 0, 1)
Image.fromarray((out * 255).astype(np.uint8)).resize((512, 512), Image.LANCZOS).save(os.path.join(HERE, "tunnel_dark.png"), optimize=True)

N = 1024
# Fresh plaster: trowelled smooth, a little cloudy where it dried.
trowel = noise(N, N, 9, 26) * 0.5 + noise(N, N, 30, 12) * 0.35
grain = noise(N, N, 300, 300)
broad = noise(N, N, 2.5, 2.5)
tone = 0.80 * (1 + 0.018 * trowel + 0.012 * grain + 0.022 * broad)
save(tone[..., None] * np.array([1.0, 0.975, 0.925]), "fresh_albedo.jpg")
save(np.repeat((0.5 + 0.05 * trowel + 0.03 * grain)[..., None], 3, 2), "fresh_height.jpg", 88)
save(np.repeat((0.80 + 0.03 * trowel + 0.03 * grain)[..., None], 3, 2), "fresh_roughness.jpg", 86)

# The light on its way to the wall, across it once round and down it from the lens: it thins out,
# and dust hangs in it.
BW, BH = 512, 256
bv = np.linspace(0, 1, BH)[:, None] * np.ones((1, BW))
smoke = 0.55 * noise(BH, BW, 3, 4) + 0.45 * noise(BH, BW, 7, 9)
light = (1 - 0.80 * step(0.0, 0.9, bv)) * step(1.0, 0.86, bv) * np.clip(0.80 + 0.30 * smoke, 0.1, 1.6)
save(np.repeat((0.62 * light)[..., None], 3, 2), "beam_light.jpg", 88)
