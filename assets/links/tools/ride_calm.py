"""ride_calm.py RAW_DIR   the drowned gelcoat and the iron of the second lap's tubes.

RAW_DIR holds the two generated pictures, ride_drowned.jpg and ride_iron.jpg, already seamless.
What lives on them is kept to clusters, and between those the surface is calm: gelcoat that has
gone chalky, and iron under what is left of the waterworks' green paint. Writes the albedo, height and roughness
of both next to this folder.
"""

import os
import site
import sys

sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")


def blur(x, r):
    f = np.fft.rfft2(x)
    fy = np.fft.fftfreq(x.shape[0])[:, None]
    fx = np.fft.rfftfreq(x.shape[1])[None]
    return np.fft.irfft2(f * np.exp(-2 * (np.pi * r) ** 2 * (fx**2 + fy**2)), s=x.shape)


def soft(x, r):
    return np.stack([blur(x[..., k], r) for k in range(3)], -1)


def grey(x):
    return 0.3 * x[..., 0] + 0.59 * x[..., 1] + 0.11 * x[..., 2]


def ramp(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def save(name, x):
    x = np.clip(x, 0, 1)
    Image.fromarray((x * 255 + 0.5).astype(np.uint8)).save(os.path.join(OUT, name), quality=88)


def load(raw, name):
    image = Image.open(os.path.join(raw, name)).convert("RGB").resize((1024, 1024), Image.LANCZOS)
    return np.asarray(image, np.float64) / 255


def cloud(shape, seed, r):
    x = blur(np.random.default_rng(seed).standard_normal(shape), r)
    return (x - x.mean()) / x.std()


def clusters(shape, seed, r, share):
    """A cloud with wrapped edges, one where there is growth, for `share` of the area."""
    x = np.random.default_rng(seed).standard_normal(shape)
    x = blur(x, r) / blur(x, r).std() + 0.35 * blur(x, r / 4) / blur(x, r / 4).std()
    edge = np.quantile(x, 1 - share)
    return ramp(x, edge - 0.35, edge + 0.25)


def drowned(raw):
    x = load(raw, "ride_drowned.jpg")
    grown = clusters(x.shape[:2], 5, 46, 0.24)
    stain = cloud(x.shape[:2], 6, 90) * 0.5 + cloud(x.shape[:2], 7, 20) * 0.5
    fine = x - soft(x, 9)
    broad = soft(x, 110)
    gel = np.array([0.70, 0.73, 0.60]) + 0.55 * (broad - broad.mean((0, 1))) + 0.22 * fine
    gel = gel * (1 - 0.07 * np.clip(stain, -1, 2)[..., None] * np.array([1.0, 0.75, 1.15]))
    albedo = gel + (x - gel) * grown[..., None]
    lum = grey(x)
    bumps = lum - blur(lum, 14)
    height = 0.5 + bumps * (0.10 + 0.9 * grown) + 0.10 * grown
    save("ride_drowned_albedo.jpg", albedo)
    save("ride_drowned_height.jpg", height)
    save("ride_drowned_roughness.jpg", 0.42 + 0.40 * grown + 0.2 * bumps)


def iron(raw):
    x = load(raw, "ride_iron.jpg")
    bare = clusters(x.shape[:2], 11, 30, 0.30)
    tone = cloud(x.shape[:2], 12, 80) * 0.6 + cloud(x.shape[:2], 13, 16) * 0.4
    lum = grey(x)
    flat = soft(x, 60)
    paint = np.array([0.270, 0.330, 0.285]) * (1 + 1.1 * (lum - blur(lum, 5))[..., None] + 0.5 * (grey(flat) - grey(flat).mean())[..., None])
    paint = paint * (1 + 0.16 * tone[..., None]) + 0.05 * np.clip(tone, 0, 2)[..., None] * np.array([0.8, 1.0, 0.85])
    metal = x.mean((0, 1)) * 0.9 + 0.75 * (x - x.mean((0, 1)))
    # Iron under the paint is more brown than red.
    metal = 0.35 * metal + 0.65 * grey(metal)[..., None] * np.array([1.10, 0.95, 0.80])
    # Rust has run out from under the edges of what is left.
    torn = ramp(bare + 1.6 * (blur(lum, 3) - blur(lum, 30)), 0.38, 0.56)
    ran = np.clip(blur(torn, 7) * 1.5 - torn, 0, 1)
    paint = paint + (np.array([0.36, 0.20, 0.10]) - paint) * 0.55 * ran[..., None]
    albedo = paint + (metal - paint) * torn[..., None]
    bumps = lum - blur(lum, 10)
    height = 0.55 - 0.10 * torn + bumps * (0.10 + 0.55 * torn)
    save("ride_iron_albedo.jpg", albedo)
    save("ride_iron_height.jpg", height)
    save("ride_iron_roughness.jpg", 0.46 + 0.34 * torn + 0.25 * bumps)


if __name__ == "__main__":
    drowned(sys.argv[1])
    iron(sys.argv[1])
