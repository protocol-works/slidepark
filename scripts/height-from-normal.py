#!/usr/bin/env python3
"""Integrates a tangent-space normal map into a tiling height map for parallax occlusion.

usage: scripts/height-from-normal.py NORMAL.jpg OUT_height.jpg [--half] [--highpass F]

The normal map follows the game's convention (`_normal`: green points down the image, see
src/assets.rs). Its slopes are integrated over the whole tile in the frequency domain
(Frankot-Chellappa), which tiles exactly; the broad swell the integration leaves is removed by
subtracting a Gaussian blur `F` of the tile wide (default 1/24), so only local relief stays:
joints, chips and the faces of stones. The result is stretched from its 1st to its 99th
percentile, brighter is higher, and written as a greyscale JPEG (quality 90), halved with
`--half` (the game resamples it to the normal map's size when it loads).

Needs numpy and Pillow.
"""

import argparse

import numpy as np
from PIL import Image


def integrate(normal, highpass):
    n = normal.astype(np.float64) / 127.5 - 1.0
    nz = np.clip(n[..., 2], 0.15, None)
    # Height rises where the normal leans back: dh/dx = -nx/nz, dh/dy = -ny/nz (y down).
    p, q = -n[..., 0] / nz, -n[..., 1] / nz
    h, w = p.shape
    wx = 2.0 * np.pi * np.fft.fftfreq(w)[None, :]
    wy = 2.0 * np.pi * np.fft.fftfreq(h)[:, None]
    # Central-difference spectra, matching how the slopes were measured.
    dx, dy = 1j * np.sin(wx), 1j * np.sin(wy)
    denom = np.abs(dx) ** 2 + np.abs(dy) ** 2
    denom[0, 0] = 1.0
    spectrum = (np.conj(dx) * np.fft.fft2(p) + np.conj(dy) * np.fft.fft2(q)) / denom
    spectrum[0, 0] = 0.0
    # High-pass: drop a Gaussian of sigma `highpass` tile widths.
    sigma = highpass * max(w, h)
    spectrum *= 1.0 - np.exp(-0.5 * sigma ** 2 * (wx ** 2 + wy ** 2))
    return np.real(np.fft.ifft2(spectrum))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("normal")
    parser.add_argument("out")
    parser.add_argument("--half", action="store_true")
    parser.add_argument("--highpass", type=float, default=1.0 / 24.0)
    args = parser.parse_args()

    normal = np.asarray(Image.open(args.normal).convert("RGB"))
    height = integrate(normal, args.highpass)
    low, high = np.percentile(height, [1.0, 99.0])
    grey = np.clip((height - low) / max(high - low, 1e-9), 0.0, 1.0) * 255.0
    image = Image.fromarray(np.round(grey).astype(np.uint8)).convert("L")
    if args.half:
        image = image.resize((image.width // 2, image.height // 2), Image.Resampling.BOX)
    image.save(args.out, quality=90, optimize=True)


if __name__ == "__main__":
    main()
