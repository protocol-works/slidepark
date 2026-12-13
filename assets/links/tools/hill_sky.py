"""Grades the photographed evening panorama into the golden-hour sky all round.

    python3 assets/links/tools/hill_sky.py assets/links

Reads sky.jpg (sun at the middle of the bottom row) and writes hill_sky.jpg: the side away from
the sun is split-toned so its clouds are lit pink over deeper blue gaps, the zenith is a
deeper blue, and a warm glow runs round the whole horizon.
"""
import sys

import numpy as np
from scipy.ndimage import gaussian_filter
from PIL import Image


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def main(folder):
    src = np.asarray(Image.open(f"{folder}/sky.jpg").convert("RGB")).astype(np.float32) / 255.0
    lin = src ** 2.2
    h, w, _ = lin.shape
    u = (np.arange(w) + 0.5) / w
    v = (np.arange(h) + 0.5) / h  # 0 zenith, 1 horizon
    away = smooth(0.1, 0.36, np.abs(u - 0.5))[None, :, None]
    up = (1.0 - v)[:, None, None]
    lum = (lin * np.array([0.25, 0.6, 0.15])).sum(axis=2, keepdims=True)
    # The photograph's grain must not be amplified by the toning.
    lum = gaussian_filter(lum[..., 0], 2.2)[..., None] * 0.75 + lum * 0.25
    # Local contrast: how much brighter than the neighbourhood (cloud highlights).
    blur = np.asarray(
        Image.fromarray((np.clip(lum[..., 0], 0, 1) * 255).astype(np.uint8)).resize((w // 32, h // 32), Image.BOX).resize((w, h), Image.BICUBIC)
    ).astype(np.float32)[..., None] / 255.0
    bright = smooth(-0.03, 0.08, lum - blur * 0.9) * smooth(0.02, 0.2, lum)

    blue = np.array([0.16, 0.27, 0.56])
    pink = np.array([1.0, 0.56, 0.46])
    # Clouds away from the sun: shadowed bases go blue-violet, lit parts go salmon pink.
    toned = lum * 2.3 * (blue * 1.25 + (pink * 1.9 - blue * 1.25) * bright)
    out = lin + (toned - lin) * away * 0.78
    # Richer near the sun too: more saturation, a touch more contrast.
    grey = (out * np.array([0.25, 0.6, 0.15])).sum(axis=2, keepdims=True)
    out = grey + (out - grey) * 1.3
    # The zenith: a deeper, cleaner blue.
    zen = smooth(0.45, 1.0, up)
    out = out * (1.0 - 0.55 * zen) + np.array([0.07, 0.15, 0.36]) * zen * (0.5 + 1.6 * grey)
    # Horizon glow all the way round: peach under the sun, rose opposite.
    glow = smooth(0.8, 1.0, v)[:, None, None] ** 1.5
    warm = np.array([1.0, 0.62, 0.34]) * (1.0 - away) + np.array([0.86, 0.5, 0.47]) * away
    out = out + (warm * (0.55 + 0.3 * (1.0 - away)) - out) * glow * (0.3 + 0.5 * away)
    out = np.clip(out, 0.0, 1.0) ** (1.0 / 2.2)
    Image.fromarray((out * 255.0 + 0.5).astype(np.uint8)).save(f"{folder}/hill_sky.jpg", quality=93)


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "assets/links")
