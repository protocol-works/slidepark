"""Draws `reel_brush.jpg`: thick paint put on with a flat brush, as a height map that tiles. The
strokes run along `u`.

    python3 assets/links/tools/reel_brush.py
"""
import site
import sys
from pathlib import Path

sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
SIZE = 1024


def smooth_noise(rng, along: float, across: float) -> np.ndarray:
    """Noise that wraps round, blurred by so many pixels each way, from 0 to 1."""
    f = np.fft.rfft2(rng.standard_normal((SIZE, SIZE)))
    fy = np.fft.fftfreq(SIZE)[:, None]
    fx = np.fft.rfftfreq(SIZE)[None]
    n = np.fft.irfft2(f * np.exp(-2 * np.pi**2 * ((fx * along) ** 2 + (fy * across) ** 2)), s=(SIZE, SIZE))
    lo, hi = np.percentile(n, [1, 99])
    return np.clip((n - lo) / (hi - lo), 0, 1)


def main() -> None:
    rng = np.random.default_rng(1936)
    paint = np.full((SIZE, SIZE), 0.45)
    bristles = [smooth_noise(rng, 160, 1.1) for _ in range(5)]
    yy, xx = np.mgrid[0:SIZE, 0:SIZE].astype(float)
    for i in range(420):
        x0, y0 = rng.uniform(0, SIZE, 2)
        long, wide = rng.uniform(150, 420), rng.uniform(26, 60)
        lean = rng.uniform(-0.12, 0.12)
        dx = (xx - x0 + SIZE / 2) % SIZE - SIZE / 2
        dy = (yy - y0 - lean * dx + SIZE / 2) % SIZE - SIZE / 2
        a, b = np.abs(dx) / (long / 2), dy / (wide / 2)
        hair = np.roll(bristles[i % 5], (rng.integers(SIZE), rng.integers(SIZE)), (0, 1))
        # Ragged where the brush runs dry; a ridge of paint along both sides.
        edge = np.clip((1.0 - a - 0.45 * hair) * 6, 0, 1) * np.clip((1.0 - np.abs(b)) * 7, 0, 1)
        body = rng.uniform(0.32, 0.62) + 0.34 * (hair - 0.5) + 0.16 * np.exp(-(((np.abs(b) - 0.86) / 0.09) ** 2))
        paint = paint * (1 - edge) + body * edge
    paint = np.clip(paint + 0.06 * (smooth_noise(rng, 3, 1.2) - 0.5), 0, 1)
    Image.fromarray((paint * 255).astype("uint8")).save(ROOT / "assets/links/reel_brush.jpg", quality=88, optimize=True)


main()
