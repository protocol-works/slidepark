"""Paints the sixteen swatches of poster paint of the model: python3 paints.py (needs numpy, PIL)."""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CELL = 512
# In the order of `Swatch` in src/zones/miniature/small.rs: colour, how patchy, roughness.
SWATCHES = [
    (0x56616B, 0.16, 0.62), (0x3E403E, 0.14, 0.42), (0x0D0F13, 0.05, 0.25), (0x1C948F, 0.13, 0.34),
    (0xD9674F, 0.13, 0.34), (0xDFAE34, 0.13, 0.34), (0x9C2A26, 0.18, 0.85), (0xE9E4D6, 0.09, 0.55),
    (0xD63A26, 0.12, 0.60), (0xEFAE22, 0.12, 0.60), (0xF2EDE0, 0.08, 0.60), (0x4F8238, 0.18, 0.70),
    (0x5F4830, 0.24, 0.90), (0xD6A27C, 0.06, 0.60), (0x27506E, 0.12, 0.50), (0xF0B614, 0.05, 0.30),
]
rng = np.random.default_rng(1936)

def cloud(n, scale):
    """Smooth noise that wraps, about 0 with a spread of 1; `scale` = waves down and across."""
    f = np.fft.rfft2(rng.standard_normal((n, n)))
    fy = np.abs(np.fft.fftfreq(n))[:, None] * n / scale[0]
    fx = np.fft.rfftfreq(n)[None] * n / scale[1]
    x = np.fft.irfft2(f * np.exp(-(fy**2 + fx**2)), s=(n, n))
    return x / x.std()

albedo = np.zeros((4 * CELL, 4 * CELL, 3)); rough = np.zeros((4 * CELL, 4 * CELL)); high = np.zeros_like(rough)
for k, (hexed, patchy, r) in enumerate(SWATCHES):
    y, x = (k // 4) * CELL, (k % 4) * CELL
    base = np.array([hexed >> 16, hexed >> 8 & 255, hexed & 255]) / 255
    broad = cloud(CELL, (6, 5))
    brush = 0.65 * cloud(CELL, (5, 110)) + 0.35 * cloud(CELL, (18, 220))
    grain = cloud(CELL, (190, 190))
    tooth = cloud(CELL, (40, 240))
    tone = 1 + patchy * (0.40 * broad + 0.48 * brush + 0.24 * grain + 0.12 * tooth)
    chips = np.clip((cloud(CELL, (64, 64)) - 2.9) * 2.6, 0, 1)
    shade = base[None, None] * tone[..., None]
    grey = shade.mean(2, keepdims=True)
    shade = shade + (grey - shade) * 0.10 * np.clip(broad, 0, 2)[..., None]
    shade = shade * (1 - 0.45 * chips[..., None])
    albedo[y:y + CELL, x:x + CELL] = shade
    rough[y:y + CELL, x:x + CELL] = np.clip(r + 0.08 * broad + 0.05 * brush + 0.04 * grain + 0.22 * chips, 0.08, 1)
    high[y:y + CELL, x:x + CELL] = np.clip(0.55 + 0.028 * brush + 0.016 * grain + 0.010 * tooth - 0.14 * chips, 0, 1)

def save(x, name, size=None, **options):
    im = Image.fromarray((np.clip(x, 0, 1) * 255).astype(np.uint8))
    if size is not None:
        im = im.resize(size, Image.LANCZOS)
    im.save(os.path.join(HERE, name), **options)

save(albedo, "paints_albedo.jpg", quality=90)
save(rough, "paints_roughness.jpg", size=(1024, 1024), quality=86)
save(high, "paints_height.jpg", quality=88)
