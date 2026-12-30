"""Paints what is left of the 9 on the car that is a wreck today, where its sheet had the number of the other one.
The figure is that of its fresh coat, so run it after paint_1988.py, and once: it paints over what is there.

    python3 assets/depot/tools/paint_nine.py assets
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageFilter

HERE = Path(sys.argv[1]) / "depot"
rng = np.random.default_rng(9)
old = np.asarray(Image.open(HERE / "liverywreck_albedo.jpg").convert("RGB"), np.float32).copy()
new = np.asarray(Image.open(HERE / "liverywreck88_albedo.jpg").convert("RGB"), np.float32)
relief = Image.open(HERE / "liverywreck_height.jpg").convert("L").resize((2048, 1024), Image.LANCZOS)
# Where the paint is off, and that with the pale rim round it.
soft = relief.filter(ImageFilter.GaussianBlur(1.0))
rust = np.asarray(soft, np.float32) < 118
rim = np.asarray(soft.filter(ImageFilter.MinFilter(9)), np.float32) < 128

# The figure, out of its fresh coat: what is much redder than the green round it.
cut = new[326:384, 550:602]
figure = np.clip((cut[..., 0] - 90) / 70, 0, 1)

# Where the old number is. What is under it is the streaks that run down the panel: above and below it they still show.
for x0, x1, y0, y1 in [(536, 610, 328, 382), (1444, 1512, 328, 382), (234, 284, 826, 866)]:
    high, wide = y1 - y0, x1 - x0
    rows = np.r_[y0 - 7:y0, y1:y1 + 40]
    sound = np.where(rim[rows, x0:x1, None], np.nan, old[rows, x0:x1])
    seen = ~np.isnan(sound[..., 0]).all(axis=0)
    under = np.zeros((wide, 3), np.float32)
    for c in range(3):
        under[seen, c] = np.nanmedian(sound[:, seen, c], axis=0)
        under[:, c] = np.interp(np.arange(wide), np.flatnonzero(seen), under[seen, c])
    grain = Image.fromarray(np.uint8(rng.random((high, wide)) * 255)).filter(ImageFilter.GaussianBlur(0.8))
    grain = (np.asarray(grain, np.float32) - 127.5) * 0.10
    whole = under + grain[..., None]
    edge = np.minimum.outer(np.minimum(np.arange(high), high - 1 - np.arange(high)), np.full(wide, 99))
    edge = np.minimum(edge, np.minimum(np.arange(wide), wide - 1 - np.arange(wide)))
    keep = np.where(rust[y0:y1, x0:x1], 0.0, np.clip((edge + 1) / 5, 0, 1))[..., None]
    old[y0:y1, x0:x1] = old[y0:y1, x0:x1] * (1 - keep) + whole * keep
    # Gold leaf goes first; the size it lay on stays dark in the paint.
    size = (round(wide * 0.62), round(wide * 0.62 * 58 / 52))
    mark = np.asarray(Image.fromarray(np.uint8(figure * 255)).resize(size, Image.LANCZOS), np.float32) / 255
    top, left = (y0 + y1 - size[1]) // 2, (x0 + x1 - size[0]) // 2
    part = old[top:top + size[1], left:left + size[0]]
    fleck = np.asarray(
        Image.fromarray(np.uint8(rng.random((size[1] // 3 + 1, size[0] // 3 + 1)) * 255)).resize(size, Image.BICUBIC), np.float32
    ) / 255
    gold = np.clip((fleck - 0.52) * 7, 0, 1)[..., None]
    paint = part * 0.42 * (1 - gold) + np.array([176, 134, 62], np.float32) * gold
    here = (mark * ~rust[top:top + size[1], left:left + size[0]])[..., None]
    old[top:top + size[1], left:left + size[0]] = part * (1 - here) + paint * here
Image.fromarray(np.uint8(np.clip(old, 0, 255))).save(HERE / "liverywreck_albedo.jpg", quality=93, subsampling=0)
