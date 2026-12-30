"""Upgrades sheet_*.jpg (the cotton dust sheet over the model) to 1024x1024 with wrap-safe
woven linen warp/weft thread micro-detail and crisp fabric normal/roughness separation."""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
rng = np.random.default_rng(1936)
N = 1024


def noise(n, dy, dx):
    f = np.fft.rfft2(rng.standard_normal((n, n)))
    fy = np.abs(np.fft.fftfreq(n))[:, None] * n / dy
    fx = np.fft.rfftfreq(n)[None] * n / dx
    x = np.fft.irfft2(f * np.exp(-(fy**2 + fx**2)), s=(n, n))
    return x / x.std()


def load_up(name, mode):
    im = Image.open(os.path.join(HERE, name)).convert(mode).resize((N, N), Image.LANCZOS)
    return np.asarray(im, np.float32) / 255.0


albedo = load_up("sheet_albedo.jpg", "RGB")
height = load_up("sheet_height.jpg", "L")
rough = load_up("sheet_roughness.jpg", "L")

# Fine plain-weave cotton warp & weft (exact integer cycles for seamless tiling).
u = np.arange(N, dtype=np.float32) / N * 2.0 * np.pi
warp = np.sin(u * 128.0)[None, :]
weft = np.sin(u * 128.0)[:, None]
checker = np.sin(u * 64.0)[None, :] * np.sin(u * 64.0)[:, None]
weave = 0.5 * (warp + weft) + 0.35 * checker
slub = 0.5 * noise(N, 6, 180) + 0.5 * noise(N, 180, 6)
crease = noise(N, 12, 12)

albedo_out = np.clip(albedo * (1.0 + 0.032 * weave[..., None] + 0.022 * slub[..., None]), 0.0, 1.0)
height_out = np.clip(height + 0.055 * weave + 0.025 * slub + 0.015 * crease, 0.0, 1.0)
rough_out = np.clip(rough - 0.04 * weave + 0.03 * slub, 0.55, 0.98)

Image.fromarray((albedo_out * 255).astype(np.uint8)).save(os.path.join(HERE, "sheet_albedo.jpg"), quality=90)
Image.fromarray((height_out * 255).astype(np.uint8)).save(os.path.join(HERE, "sheet_height.jpg"), quality=88)
Image.fromarray((rough_out * 255).astype(np.uint8)).save(os.path.join(HERE, "sheet_roughness.jpg"), quality=86)
