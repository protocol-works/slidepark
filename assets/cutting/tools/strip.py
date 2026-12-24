"""Makes `strip.jpg` and `strip_fades.png`, the back of the gate as one sees it from inside the picture: a film as wide as the
wall, of which the gate is one frame. Above it are two more, of the same afternoon at other moments,
and higher up it fades away.

    python3 assets/cutting/tools/strip.py LOWER.png UPPER.png

Both are pictures that the game made of this room (`--playthrough`).
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageEnhance, ImageFilter

HERE = Path(__file__).resolve().parents[1]
# As in `src/zones/cutting/outside.rs`: metres across and up, and where the pictures are.
WIDE, TALL = 19.2, 26.0
EDGE = 2.6
FRAMES = [(8.75, 16.15), (17.35, 24.75)]
FADES = (12.0, 23.0)
SCALE = 1152 / WIDE


def main() -> None:
    size = (int(WIDE * SCALE), int(TALL * SCALE))
    made = Image.new("RGB", size, (20, 11, 6))
    draw = ImageDraw.Draw(made)
    y = lambda up: (TALL - up) * SCALE
    for path, (low, high) in zip(sys.argv[1:3], FRAMES):
        wide, tall = int((WIDE - 2 * EDGE) * SCALE), int((high - low) * SCALE)
        picture = Image.open(path).convert("RGB")
        w, h = picture.size
        # As much of its lower part goes as there is too much of it.
        high_ = min(h, int(w * tall / wide))
        cut = int(high_ * wide / tall)
        picture = picture.crop(((w - cut) // 2, 0, (w + cut) // 2, high_)).resize((wide, tall), Image.LANCZOS)
        r, g, b = ImageEnhance.Color(picture).enhance(1.15).split()
        picture = Image.merge("RGB", (r.point(lambda v: min(255, int(v * 1.05 + 6))), g,
                                      b.point(lambda v: int(v * 0.86))))
        mask = Image.new("L", (wide, tall), 0)
        ImageDraw.Draw(mask).rounded_rectangle((0, 0, wide - 1, tall - 1), 22, fill=255)
        made.paste(picture, (int(EDGE * SCALE), int(y(high))), mask.filter(ImageFilter.GaussianBlur(1)))
    # What the holes let through is lamplight, brighter in the middle, with a dark rim cut into the film.
    pitch = 8.6 / 6
    for side in (0.52, WIDE - 0.52 - 1.15):
        for k in range(18):
            low = 0.42 + k * pitch
            box = [side * SCALE, y(low + 0.86), (side + 1.15) * SCALE, y(low)]
            draw.rounded_rectangle([box[0] - 3, box[1] - 3, box[2] + 3, box[3] + 3], 16, fill=(62, 34, 16))
            for ring in range(14):
                k_ = ring / 13
                fill = tuple(int(a + (b - a) * k_) for a, b in zip((205, 118, 44), (255, 214, 142)))
                draw.rounded_rectangle([box[0] + ring, box[1] + ring, box[2] - ring, box[3] - ring],
                                       max(3, 13 - ring), fill=fill)
    # Numbers and lines along the edge, as the maker of a film exposes them, without a word.
    for side in (0.24, WIDE - 0.30):
        for k in range(120):
            low = 0.2 + k * 0.215
            draw.rectangle([side * SCALE, y(low + (0.12 if k % 4 else 0.17)), (side + 0.06) * SCALE, y(low)],
                           fill=(186, 104, 40))
    up = TALL - (np.arange(size[1]) + 0.5) / SCALE
    k = np.clip((up - FADES[0]) / (FADES[1] - FADES[0]), 0, 1)
    made.save(HERE / "strip.jpg", quality=90)
    # It is black where no light comes through, and lets more and more through on its way up.
    alpha = np.repeat(((1 - k * k * (3 - 2 * k)) * 255).astype("uint8")[:, None], 8, axis=1)
    fades = Image.new("RGB", (8, size[1]), (8, 5, 3))
    fades.putalpha(Image.fromarray(alpha))
    fades.save(HERE / "strip_fades.png", optimize=True)


if __name__ == "__main__":
    main()
