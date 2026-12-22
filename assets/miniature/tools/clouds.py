"""Cuts the clouds out of the painted sky (sky.jpg): clouds.png, two of them side by side, and
curtain_far.png, the end of the curtain where it is the same paint and comes apart.
Run with python3 -I; needs numpy and Pillow."""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageFilter

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
rng = np.random.default_rng(36)

def step(a, b, x):
    k = np.clip((x - a) / (b - a), 0, 1)
    return k * k * (3 - 2 * k)

def noise(h, w, down, across):
    f = np.fft.rfft2(rng.standard_normal((h, w)))
    fy = np.abs(np.fft.fftfreq(h))[:, None] * h / down
    fx = np.fft.rfftfreq(w)[None] * w / across
    x = np.fft.irfft2(f * np.exp(-(fy**2 + fx**2)), s=(h, w))
    return x / x.std()

sky = Image.open(os.path.join(HERE, "sky.jpg")).convert("RGB")
W, H = sky.size

def piece(box, size):
    """A part of the painting, by fractions of it, and how much of it is cloud."""
    crop = sky.crop([round(k * n) for k, n in zip(box, (W, H, W, H))]).resize(size, Image.LANCZOS)
    x = np.asarray(crop, float) / 255
    warm = np.asarray(crop.filter(ImageFilter.GaussianBlur(3)), float) / 255
    # The sky behind them is a cool grey; every cloud is warmer or brighter than that.
    # In the painting as it hangs they are far off: paler, and nearer to its grey.
    grey = x.mean(2, keepdims=True)
    x = (grey + (x - grey) * 0.36) * np.array([0.985, 0.955, 0.965])
    return x, step(0.02, 0.16, warm[..., 0] - warm[..., 2] + 0.35 * (warm.mean(2) - 0.52))

def rim(h, w, soft):
    """One in the middle, nothing at the edges, ragged between them."""
    y, x = np.mgrid[0:h, 0:w]
    y, x = y / (h - 1) * 2 - 1, x / (w - 1) * 2 - 1
    r = (np.abs(x) ** 2.6 + np.abs(y) ** 2.6) ** (1 / 2.6)
    return step(1.0, 1.0 - soft, r + 0.07 * noise(h, w, 5, 5) + 0.035 * noise(h, w, 16, 16))

halves = []
for box in [(0.36, 0.07, 0.80, 0.62), (0.0, 0.38, 0.40, 0.76)]:
    x, a = piece(box, (512, 512))
    halves.append(np.dstack([x, a * rim(512, 512, 0.38)]))
out = np.concatenate(halves, 1)
Image.fromarray((np.clip(out, 0, 1) * 255).astype(np.uint8)).save(os.path.join(HERE, "clouds.png"), optimize=True)

# The end of the curtain: cloth at its top, then cloud, then holes, then nothing.
N = 640
v, u = np.mgrid[0:N, 0:N] / (N - 1)
# It begins over the last of the cloth, and comes up out of it.
q = 1.3 * v - 0.3
cloth = np.asarray(Image.open(os.path.join(HERE, "curtain.jpg")).convert("RGB").crop((0, 1024, 1024, 1064)).resize((N, 1), Image.BOX), float) / 255
# It ends high up, so the painting stands on its head in the picture.
x, a = (k[::-1] for k in piece((0.36, 0.08, 0.80, 0.60), (N, N)))
turned = step(0.02, 0.45, q + 0.05 * noise(N, N, 7, 5))
paint = cloth * (1 - turned[..., None]) + x * turned[..., None]
ragged = 0.6 * noise(N, N, 6, 5) + 0.3 * noise(N, N, 15, 12) + 0.15 * noise(N, N, 40, 34)
thin = step(-0.30, -0.02, q) * step(1.02, 0.62, q + 0.10 * ragged)
sides = step(-0.001, 0.001 + 0.24 * np.clip(q[:, :1], 0, 1), np.minimum(u, 1 - u) + 0.03 * ragged * np.clip(q, 0, 1))
alpha = thin * sides * (1 - turned * (1 - a) * 0.8)
out = np.dstack([paint, alpha])
Image.fromarray((np.clip(out, 0, 1) * 255).astype(np.uint8)).save(os.path.join(HERE, "curtain_far.png"), optimize=True)
