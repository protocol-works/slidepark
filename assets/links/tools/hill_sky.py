"""Paints the golden-hour sky all round, with the cloud shapes of the photographed panorama.

    python3 assets/links/tools/hill_sky.py assets/links

Reads sky.jpg (an evening panorama: zenith on the top row, horizon on the bottom row, its sun
in the middle column) and writes hill_sky.jpg in the same layout. Only the photograph's cloud
shapes are kept. The air and the light are painted for a sun SUN_ELEVATION above the horizon in
the middle column: amber to peach round the sun, a pink band over blue opposite it, deep blue
overhead; clouds lit gold on the sun's side and salmon away from it, with soft blue shade.
The sun's disc is not painted: `hill/sky.rs` draws it, far brighter than a JPEG can hold.
"""
import sys

import numpy as np
from scipy.ndimage import gaussian_filter
from PIL import Image

# Radians; keep equal to `SUN_ELEVATION` in src/links/hill/sky.rs.
SUN_ELEVATION = 0.2


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def rgb(r, g, b, gain=1.0):
    return np.array([r, g, b], dtype=np.float32) * gain


def mix(a, b, t):
    return a + (b - a) * t


def main(folder):
    src = np.asarray(Image.open(f"{folder}/sky.jpg").convert("RGB")).astype(np.float32) / 255.0
    h, w, _ = src.shape
    u = ((np.arange(w, dtype=np.float32) + 0.5) / w)[None, :]
    v = ((np.arange(h, dtype=np.float32) + 0.5) / h)[:, None]
    elevation = (1.0 - v) * (np.pi / 2)
    azimuth = (u - 0.5) * 2 * np.pi
    cos_sun = np.sin(elevation) * np.sin(SUN_ELEVATION) + np.cos(elevation) * np.cos(
        SUN_ELEVATION
    ) * np.cos(azimuth)
    gamma = np.arccos(np.clip(cos_sun, -1.0, 1.0))[..., None]
    sunward = smooth(2.2, 0.5, gamma)  # 1 round the sun, 0 opposite
    low = np.exp(-elevation[..., None] / mix(0.16, 0.34, sunward))  # horizon weight
    mid = np.exp(-elevation / 0.62)[..., None]

    # --- the clear air -------------------------------------------------------------------
    zenith = rgb(0.02, 0.09, 0.30)
    # 20 to 40 degrees up: blue, paling to a warm grey before it turns orange. Mixed straight
    # from blue to orange the sky between would be mauve.
    turn = sunward**1.5
    band = mix(rgb(0.035, 0.19, 0.50), rgb(0.36, 0.33, 0.33), smooth(0.0, 0.55, turn))
    band = mix(band, rgb(0.46, 0.21, 0.13), smooth(0.45, 1.0, turn))
    horizon = mix(rgb(0.62, 0.30, 0.34, 0.75), rgb(1.0, 0.40, 0.13, 0.9), sunward)
    air = mix(zenith, band, mid)
    air = mix(air, horizon, low)
    # The belt of pink opposite the sun, over the blue shadow of the earth on the horizon.
    opposite = 1.0 - smooth(0.3, 1.6, np.abs(np.abs(azimuth) - np.pi))[..., None]
    belt = np.exp(-(((elevation - 0.16) / 0.1) ** 2))[..., None]
    air = mix(air, rgb(0.74, 0.40, 0.44, 0.8), belt * opposite * 0.55)
    shadow = np.exp(-elevation / 0.05)[..., None]
    air = mix(air, rgb(0.28, 0.30, 0.46, 0.75), shadow * opposite * 0.7)
    # The glow of the sun in the haze.
    amber = rgb(1.0, 0.42, 0.12)
    peach = rgb(1.0, 0.62, 0.32)
    air = air + amber * 0.42 * np.exp(-gamma / 0.5) + peach * 0.5 * np.exp(-gamma / 0.11)

    # --- the photograph's clouds ---------------------------------------------------------
    lum = (src**2.2 * rgb(0.25, 0.6, 0.15)).sum(axis=2)
    lum = gaussian_filter(lum, 1.6)  # the photograph's grain must not come through
    small = np.asarray(Image.fromarray(lum).resize((w // 8, h // 8), Image.BOX))
    small = gaussian_filter(small, (5, 11), mode=("nearest", "wrap"))
    around = np.asarray(Image.fromarray(small).resize((w, h), Image.BICUBIC))
    relief = lum / np.maximum(around, 1e-3)
    red, blue = gaussian_filter(src[..., 0], 5.0), gaussian_filter(src[..., 2], 5.0)
    warmth = (red - blue) / (red + blue + 1e-3)
    # Away from the sun a cloud is whatever is not blue; towards it, whatever stands dark
    # against the glow.
    cover_away = smooth(-0.22, 0.1, warmth)
    cover_sun = smooth(1.05, 0.6, relief) * 0.85
    side = sunward[..., 0] * smooth(0.0, 0.5, v)  # overhead the photograph is all blue gaps
    cover = mix(cover_away, cover_sun, smooth(0.55, 0.9, side))
    # None in the haze on the horizon, and opposite the sun none in the belt of pink either.
    cover = (cover * smooth(0.0, mix(0.26, 0.1, sunward[..., 0]), 1.0 - v))[..., None]
    cover = cover * mix(0.86, 1.0, sunward)
    cover = gaussian_filter(cover[..., 0], 2.5, mode=("nearest", "wrap"))[..., None]
    lit = smooth(0.7, 1.45, relief) * smooth(0.02, 0.25, lum)
    lit = gaussian_filter(lit, 1.5, mode=("nearest", "wrap"))[..., None]

    gold = mix(rgb(1.0, 0.50, 0.20, 0.8), rgb(1.0, 0.48, 0.13, 0.95), sunward)
    body = mix(rgb(0.80, 0.36, 0.22, 0.5), rgb(0.92, 0.38, 0.14, 0.7), sunward)
    shade = mix(rgb(0.20, 0.27, 0.46, 0.6), rgb(0.58, 0.23, 0.14, 0.55), sunward)
    # A cloud's shaded side is lit by the sky round it, so it stays close to the sky's colour.
    shade = mix(shade, air, mix(0.45, 0.12, sunward))
    cloud = mix(shade, body, smooth(0.0, 0.3, lit))
    cloud = mix(cloud, gold, smooth(0.25, 1.0, lit))
    # Clouds low in the sky stand in the same haze as everything else.
    cloud = mix(cloud, air, low * 0.55)
    # Thin cloud right in front of the sun glows through.
    cloud = cloud + peach * 0.55 * np.exp(-gamma / 0.2)

    out = mix(air, cloud, cover)
    # A slide film's saturation: the tone curve of the renderer takes some of it back.
    grey = (out * rgb(0.25, 0.6, 0.15)).sum(axis=2, keepdims=True)
    out = grey + (out - grey) * 1.25
    out = np.clip(out, 0.0, 1.0) ** (1.0 / 2.2)
    Image.fromarray((out * 255.0 + 0.5).astype(np.uint8)).save(f"{folder}/hill_sky.jpg", quality=93)


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "assets/links")
