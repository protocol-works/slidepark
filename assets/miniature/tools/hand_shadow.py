"""Draws hand_shadow.png: the soft shadow of a gloved hand with one finger out, as it falls into the
loft from the skylight. White, with the shadow in its alpha. Run with python3 -I; needs numpy and Pillow."""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
N = 1024
M = N / 13.0  # one metre
SIZE = 0.92
def limb(draw, points):
    """Rounds of the given radius, joined up; metres from the tip of the finger."""
    for (a, b) in zip(points, points[1:]):
        for t in np.linspace(0, 1, 60):
            x, y, r = (np.array(a) * (1 - t) + np.array(b) * t) * M * SIZE
            x, y = x * 0.80 - y * 0.60, x * 0.60 + y * 0.80
            draw.ellipse([ox + x - r, oy + y - r, ox + x + r, oy + y + r], fill=255)
ox, oy = N * 0.445, N * 0.475
near = Image.new("L", (N, N), 0)
d = ImageDraw.Draw(near)
limb(d, [(0.15, 0, 0.15), (0.85, 0.05, 0.165), (1.75, 0.02, 0.19)])   # the one that points
limb(d, [(1.10, 0.46, 0.17), (1.40, 0.40, 0.19), (2.0, 0.36, 0.22)])  # the others, folded
limb(d, [(1.24, 0.80, 0.16), (2.0, 0.72, 0.21)])
limb(d, [(1.42, 1.08, 0.14), (2.0, 1.00, 0.19)])
limb(d, [(1.10, -0.66, 0.155), (1.45, -0.52, 0.18), (2.05, -0.12, 0.27)])  # the thumb
limb(d, [(2.0, 0.22, 0.34), (2.0, 0.74, 0.36), (2.45, 0.62, 0.38), (2.45, 0.28, 0.38)])
limb(d, [(2.4, 0.45, 0.42), (3.0, 0.45, 0.34)])
limb(d, [(3.02, 0.16, 0.10), (3.02, 0.76, 0.10)])  # the roll of the glove
limb(d, [(3.0, 0.45, 0.35), (3.3, 0.46, 0.36)])
limb(d, [(3.55, 0.47, 0.50), (5.6, 0.5, 0.72), (9.0, 0.6, 0.9)])
soft = np.asarray(near.filter(ImageFilter.GaussianBlur(0.045 * M)), float) / 255
wide = np.asarray(near.filter(ImageFilter.GaussianBlur(0.60 * M)), float) / 255
y, x = np.mgrid[0:N, 0:N] / (N - 1) * 2 - 1
edge = np.clip((1 - np.maximum(np.abs(x), np.abs(y))) / 0.06, 0, 1)
a = np.clip(0.88 * soft + 0.22 * wide, 0, 0.94) * edge
out = np.full((N, N, 4), 255, np.uint8); out[..., 3] = (a * 255).astype(np.uint8)
Image.fromarray(out).save(os.path.join(HERE, "hand_shadow.png"), optimize=True)
