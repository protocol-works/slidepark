"""Makes the foil_*.jpg set (insulation boards, two by four of them, 2.4 m each way) from a picture that
already repeats: evens out its light and takes the relief from its fine detail.

  python3 -I assets/whale/tools/paint_foil.py <picture of taped foil boards>
"""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageFilter
here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
N = 640
pic = np.asarray(Image.open(sys.argv[1]).convert("RGB").resize((N, N), Image.LANCZOS), np.float32) / 255
def blur(a, r):
    big = np.tile(a, (3, 3) + (1,) * (a.ndim - 2))
    out = Image.fromarray((np.clip(big, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(r))
    return np.asarray(out, np.float32)[N:2 * N, N:2 * N] / 255
k = np.arange(-60, 61); g = np.exp(-(k / 34.0) ** 2); g /= g.sum()
rows = np.stack([np.convolve(np.pad(pic[..., c].mean(1), 60, mode="edge"), g, "valid") for c in range(3)], -1)[:, None]
flat = np.clip(pic / rows * pic.mean(), 0, 1)
lum = flat.mean(-1)
fine = lum - blur(lum, 14)
save = lambda a, name, q: Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8)).save(os.path.join(here, name), quality=q)
save(flat, "foil_albedo.jpg", 84)
save(0.5 + 1.4 * fine, "foil_height.jpg", 78)
save(0.46 + 0.5 * blur(np.clip(0.5 - 2.0 * fine, 0, 1), 1) * 0.4, "foil_roughness.jpg", 70)
