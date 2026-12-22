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

# The tunnel, ring behind ring, by somebody who had more yellow than time.
N = 1024
y, x = np.mgrid[0:N, 0:N] / (N - 1) * 2 - 1
wobble = 0.006 * noise(N, N, 5, 5)
bristle = noise(N, N, 220, 220)
tunnel = np.ones((N, N, 3)) * np.array([0.82, 0.62, 0.13])
STEPS = 420
for k in range(STEPS):
    near = 1 - k / STEPS
    middle = np.array([-0.34, -0.20]) * (1 - near) ** 1.7
    r = 1.0 * near**1.35 + 0.02
    dx, dy = x - middle[0], y - middle[1]
    inside = np.hypot(dx, dy) + wobble * (0.4 + near) < r
    turn = np.arctan2(dy, dx)
    # Light falls in from this end, and lies along the upper left of the bore.
    bright = 0.06 + 0.86 * near**1.15
    sheen = np.exp(-((np.angle(np.exp(1j * (turn + 2.2)))) / 0.28) ** 2)
    foot = np.exp(-((np.angle(np.exp(1j * (turn - 1.5)))) / 0.9) ** 2)
    tone = bright * (1 + 0.30 * sheen - 0.20 * foot)
    # A joint every so often, closer together the farther away.
    depth = 1 / (near + 0.10)
    at = (depth * 1.55 + 0.35) % 1.0
    joint = np.exp(-((at - 0.5) / 0.045) ** 2)
    lip = np.exp(-((at - 0.60) / 0.035) ** 2)
    tone = tone * (1 - 0.62 * joint) * (1 + 0.22 * lip)
    streak = 0.05 * np.sin(turn * 90 + 3 * np.sin(turn * 7)) + 0.05 * np.sin(turn * 37 + near * 5)
    tone = tone * (1 + streak + 0.05 * bristle)
    yellow = np.array([0.90, 0.68, 0.14]) * tone[..., None] + np.array([0.02, 0.025, 0.05]) * (1 - near)
    tunnel[inside] = yellow[inside]
# The brush left the plaster bare in places, and there is a pencilled outline.
edge = np.hypot(x, y)
bare = np.clip(noise(N, N, 60, 60) - 3.4 + 2.6 * step(0.86, 0.99, edge), 0, 1)[..., None]
tunnel = tunnel * (1 - bare) + np.array([0.70, 0.69, 0.64]) * bare
img = Image.fromarray((np.clip(tunnel, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.7))
img.save(os.path.join(HERE, "tunnel.jpg"), quality=90)

# Fresh plaster: trowelled smooth, a little cloudy where it dried.
trowel = noise(N, N, 9, 26) * 0.5 + noise(N, N, 30, 12) * 0.35
grain = noise(N, N, 300, 300)
broad = noise(N, N, 2.5, 2.5)
tone = 0.80 * (1 + 0.018 * trowel + 0.012 * grain + 0.022 * broad)
save(tone[..., None] * np.array([1.0, 0.975, 0.925]), "fresh_albedo.jpg")
save(np.repeat((0.5 + 0.05 * trowel + 0.03 * grain)[..., None], 3, 2), "fresh_height.jpg", 88)
save(np.repeat((0.80 + 0.03 * trowel + 0.03 * grain)[..., None], 3, 2), "fresh_roughness.jpg", 86)
