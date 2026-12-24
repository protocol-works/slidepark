"""Paints the sky of the last afternoon, `sky.jpg`: the painted clouds of `assets/links/reel_backdrop.jpg`
with the blue of a late hour in the gaps between them, and gold low down.

    python3 assets/cutting/tools/sky.py
"""

from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent.parent
BLUE = np.array([58, 108, 164], dtype=np.float32) / 255
PALE = np.array([186, 196, 190], dtype=np.float32) / 255

GOLD = np.array([255, 176, 122], dtype=np.float32) / 255


def main() -> None:
    source = Image.open(HERE.parent / "links" / "reel_backdrop.jpg").convert("RGB")
    sky = np.asarray(source, dtype=np.float32) / 255
    high = np.linspace(1.0, 0.0, sky.shape[0], dtype=np.float32)[:, None, None]
    light = sky.mean(axis=2, keepdims=True)
    # The clouds are what is bright; the rest is open sky, but for the hills and the glow over them.
    soft = np.asarray(
        Image.fromarray((light[..., 0] * 255).astype(np.uint8)).resize((256, 128)).resize(source.size),
        dtype=np.float32)[..., None] / 255
    open_ = np.clip((0.84 - (0.6 * light + 0.4 * soft)) / 0.14, 0, 1)
    open_ *= np.clip((high - 0.12) / 0.22, 0, 1)
    blue = PALE + (BLUE - PALE) * np.clip((high - 0.2) / 0.7, 0, 1)
    blue = blue * (0.75 + 0.45 * light)
    made = sky * (1 - 0.92 * open_) + blue * 0.92 * open_
    # Towards the horizon all of it is in the light of the sun.
    low = np.clip((0.54 - high) / 0.40, 0, 1) ** 1.2
    made = made * (1 - 0.84 * low) + GOLD * (0.62 + 0.46 * light) * 0.84 * low
    made *= 1 - (1 - np.array([1.04, 0.95, 0.80], dtype=np.float32)) * np.clip(light * 1.4 - 0.7, 0, 1)
    # The lit sides of the clouds stay warm and come forward.
    made = made + 0.10 * np.clip(light - 0.78, 0, 1) * np.array([1.0, 0.8, 0.5], dtype=np.float32)
    Image.fromarray((np.clip(made, 0, 1) * 255).astype(np.uint8)).save(HERE / "sky.jpg", quality=90)


if __name__ == "__main__":
    main()
