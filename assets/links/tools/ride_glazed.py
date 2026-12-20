"""ride_glazed.py   the white glazed tiles the ride to the Deep End is lined with.

Writes ride_glazed_{albedo,height,roughness}.jpg next to this folder: eight by nine tiles of
about 15 cm, seamless both ways, each a little out of true and of its own white, with crazing,
chips and dirt in the joints. Nothing but numpy and Pillow; the same picture every time.
"""

import os
import site
import sys

sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image

SIZE = 1024
TILES = (8, 9)
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
random = np.random.default_rng(1988)


def blur(x, r):
    f = np.fft.rfft2(x)
    fy = np.fft.fftfreq(x.shape[0])[:, None]
    fx = np.fft.rfftfreq(x.shape[1])[None]
    return np.fft.irfft2(f * np.exp(-2 * (np.pi * r) ** 2 * (fx**2 + fy**2)), s=x.shape)


def cloud(r):
    x = blur(random.standard_normal((SIZE, SIZE)), r)
    return (x - x.mean()) / x.std()


v, u = np.mgrid[0:SIZE, 0:SIZE] / SIZE
x, y = u * TILES[0], v * TILES[1]
column, row = np.floor(x).astype(int), np.floor(y).astype(int)
fx, fy = x - column - 0.5, y - row - 0.5
number = row * TILES[0] + column
own = random.random((TILES[0] * TILES[1], 5))[number]

edge = 0.5 - np.maximum(np.abs(fx), np.abs(fy)) + 0.0012 * cloud(6)
joint = np.clip((0.019 - edge) / 0.007, 0, 1)
pillow = np.clip(edge / 0.075, 0, 1)

# Crazing: the borders of cells, drawn fine, in some of the tiles.
cells = 46
points = (np.stack(np.meshgrid(np.arange(cells), np.arange(cells)), -1) + random.random((cells, cells, 2)))
gx, gy = u * cells, v * cells
near = np.full((SIZE, SIZE), 9.0)
second = np.full((SIZE, SIZE), 9.0)
ix, iy = np.floor(gx).astype(int), np.floor(gy).astype(int)
for dy in range(-1, 2):
    for dx in range(-1, 2):
        p = points[(iy + dy) % cells, (ix + dx) % cells]
        px = p[..., 0] + np.floor((ix + dx) / cells) * cells
        py = p[..., 1] + np.floor((iy + dy) / cells) * cells
        d = np.hypot(px - gx, py - gy)
        second = np.where(d < near, near, np.minimum(second, d))
        near = np.minimum(near, d)
craze = np.exp(-(second - near) / 0.035) * (own[..., 3] > 0.45)

dirt = np.clip(cloud(60) * 0.5 + cloud(14) * 0.35 + 0.1, 0, 1.6)
white = np.array([0.80, 0.82, 0.76])
tile = white * (0.95 + 0.05 * own[..., :1]) * (1 + (own[..., 1:2] - 0.5) * np.array([0.022, 0.0, -0.030]))
tile = tile * (1 - 0.16 * craze[..., None]) * (1 - 0.06 * dirt[..., None] * np.array([0.8, 0.9, 1.3]))
tile *= (1 - 0.10 * np.clip(1 - pillow, 0, 1))[..., None]
mortar = np.array([0.47, 0.46, 0.40]) * (0.92 + 0.08 * cloud(2)[..., None])
# A chip here and there at a corner, down to the biscuit.
chip = np.clip((cloud(5) + 3.4 * np.exp(-edge / 0.05) - 5.3) / 0.35, 0, 1) * (1 - joint)
albedo = tile * (1 - chip[..., None]) + np.array([0.52, 0.42, 0.32]) * chip[..., None]
albedo = albedo * (1 - joint[..., None]) + mortar * joint[..., None]

lean = ((own[..., 2] - 0.5) * fx + (own[..., 4] - 0.5) * fy) * 0.10
height = 0.62 + 0.16 * np.sqrt(np.clip(pillow * (2 - pillow), 0, 1)) + lean + 0.004 * cloud(9)
height = height * (1 - joint) + 0.45 * joint - 0.10 * chip
rough = 0.16 + 0.10 * np.clip(dirt, 0, 1) + 0.05 * craze
rough = rough * (1 - joint) + 0.92 * joint + 0.6 * chip


def save(name, x):
    x = np.clip(x, 0, 1)
    image = Image.fromarray((x * 255 + 0.5).astype(np.uint8))
    image.save(os.path.join(OUT, f"ride_glazed_{name}.jpg"), quality=90)


save("albedo", albedo)
save("height", height)
save("roughness", rough)
