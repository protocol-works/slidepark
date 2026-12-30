"""Paints the two enamel boards of the kiosk, `boards.jpg`: what there is, and what happens when.

    python3 assets/cutting/tools/boards.py
"""

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[3]
CREAM, RED, BLUE = (242, 231, 203), (192, 54, 34), (29, 78, 104)


def face(size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(ROOT / "assets/shared/fonts/Inter-SemiBold.ttf"), size)


def enamel_ground(base: tuple[int, int, int], seed: int) -> Image.Image:
    """Kiln-fired vitreous enamel base with subtle sun-fade, sheen vignette, and micro-speckle."""
    rng = np.random.default_rng(seed)
    h, w = 1024, 512
    ys, xs = np.mgrid[0:h, 0:w].astype("float32")
    nx, ny = (xs / w - 0.5) * 2.0, (ys / h - 0.5) * 2.0
    # Slight warm top-to-bottom weathering gradient and gentle edge darkening.
    vert = 1.025 - 0.065 * (ys / h)
    edge = 1.0 - 0.055 * (nx * nx * 0.65 + ny * ny * 0.35)
    # Subtle vertical rain/mist streaks.
    streaks_small = rng.normal(0.0, 1.0, (16, 128)).astype("float32")
    streaks = np.asarray(
        Image.fromarray(np.clip((streaks_small * 28 + 128), 0, 255).astype("uint8")).resize(
            (w, h), Image.BICUBIC
        )
    ).astype("float32")
    streaks = (streaks - 128.0) / 128.0 * 0.028
    # Fine porcelain grain.
    speckle = rng.normal(0.0, 0.012, (h, w)).astype("float32")
    mod = (vert * edge + streaks + speckle)[..., None]
    arr = np.array(base, dtype="float32")[None, None, :] * mod
    # Subtle warm sun-yellowing along the bottom edge.
    warm = np.clip((ys / h - 0.55) / 0.45, 0.0, 1.0)[..., None]
    arr = arr * (1.0 - 0.05 * warm) + np.array([218.0, 196.0, 152.0]) * (0.05 * warm)
    return Image.fromarray(np.clip(arr, 0, 255).astype("uint8"))


def jagged_chip(draw: ImageDraw.ImageDraw, cx: float, cy: float, r: float, pick: random.Random) -> None:
    """Draws a realistic chipped enamel flake: rust halo, dark iron core, and fine porcelain rim."""
    pts_outer, pts_inner = [], []
    n = pick.randint(7, 11)
    elong = pick.uniform(1.1, 1.8)
    for k in range(n):
        a = k * math.tau / n + pick.uniform(-0.18, 0.18)
        rad = r * pick.uniform(0.65, 1.25)
        pts_outer.append((cx + math.cos(a) * rad * 1.28, cy + math.sin(a) * rad * elong * 1.28))
        pts_inner.append((cx + math.cos(a) * rad * 0.82, cy + math.sin(a) * rad * elong * 0.82))
    draw.polygon(pts_outer, fill=(138, 66, 32))
    draw.polygon(pts_inner, fill=(48, 34, 28))


def eyelets(img: Image.Image, pick: random.Random) -> None:
    """Four corner mounting screw eyelets with subtle downward rust patina."""
    draw = ImageDraw.Draw(img, "RGBA")
    for cx, cy in [(38, 38), (474, 38), (38, 986), (474, 986)]:
        # Subtle downward rust drip below upper eyelets.
        if cy < 500:
            drip_len = pick.randint(24, 52)
            for dy in range(6, drip_len):
                alpha = int(42 * (1.0 - dy / drip_len) ** 1.4)
                w = max(1, int(3.5 * (1.0 - dy / drip_len)))
                draw.ellipse((cx - w, cy + dy, cx + w, cy + dy + 2), fill=(122, 58, 28, alpha))
        draw.ellipse((cx - 11, cy - 11, cx + 11, cy + 11), fill=(96, 52, 30, 175))
        draw.ellipse((cx - 8, cy - 8, cx + 8, cy + 8), fill=(52, 42, 36, 255))
        draw.ellipse((cx - 6, cy - 6, cx + 6, cy + 6), fill=(128, 114, 94, 255))
        draw.line((cx - 4, cy - 2, cx + 4, cy + 2), fill=(46, 38, 32, 255), width=2)


def board(
    title: str,
    lines: list[tuple[str, str]],
    foot: str,
    ground: tuple[int, int, int],
    ink: tuple[int, int, int],
    seed: int,
    sizes: tuple[int, int] = (50, 32),
) -> Image.Image:
    made = enamel_ground(ground, seed)
    draw = ImageDraw.Draw(made)
    # Subtle bevel highlight behind border.
    hi = tuple(min(255, int(c * 1.12 + 12)) for c in ground)
    draw.rounded_rectangle((20, 20, 495, 1007), 34, outline=hi, width=6)
    draw.rounded_rectangle((18, 18, 493, 1005), 34, outline=ink, width=7)
    draw.rounded_rectangle((34, 34, 477, 989), 24, outline=ink, width=2)

    def centred(y: int, text: str, size: int) -> None:
        font = face(size)
        while draw.textlength(text, font=font) > 410:
            size -= 2
            font = face(size)
        x = 256 - draw.textlength(text, font=font) / 2
        draw.text((x, y), text, font=font, fill=ink)

    centred(70, title, 84)
    draw.line((90, 186, 422, 186), fill=ink, width=5)
    # Small vintage enamel diamond ornament at the centre of the rule.
    draw.polygon([(256, 179), (264, 186), (256, 193), (248, 186)], fill=ink)
    step = 640 // len(lines)
    for k, (what, more) in enumerate(lines):
        centred(222 + k * step, what, sizes[0])
        centred(222 + round(1.24 * sizes[0]) + k * step, more, sizes[1])
    draw.line((130, 882, 382, 882), fill=ink, width=2)
    centred(900, foot, 32)
    eyelets(made, random.Random(seed + 19))
    return made


def main() -> None:
    sheet = Image.new("RGB", (1024, 1024))
    sheet.paste(board("ICES", [
        ("Vanilla", "40p"), ("Strawberry", "40p"), ("Both", "80p, or 40p"), ("Dropped", "wait a little"),
        ("Tea", "hot again, later"),
    ], "No refunds before", CREAM, RED, seed=11), (0, 0))
    sheet.paste(board("TODAY", [
        ("A dive", "pool, left wheel"), ("A gust", "sun deck, middle wheel"),
        ("Lifeguard's key", "thrown, right wheel"),
    ], "and as often as you like", BLUE, CREAM, seed=23, sizes=(62, 40)), (512, 0))
    # Jagged chips at the edges and corners, where the iron and rust show.
    pick = random.Random(4)
    draw = ImageDraw.Draw(sheet)
    for _ in range(44):
        side = pick.randrange(2) * 512
        if pick.random() < 0.25:
            x = side + pick.uniform(12, 500)
            y = pick.choice([pick.uniform(0, 12), pick.uniform(1012, 1024)])
        else:
            x = side + pick.choice([pick.uniform(0, 12), pick.uniform(500, 512)])
            y = pick.uniform(0, 1024)
        jagged_chip(draw, x, y, pick.uniform(2.5, 8.5), pick)
    sheet.filter(ImageFilter.GaussianBlur(0.35)).save(
        Path(__file__).resolve().parent.parent / "boards.jpg", quality=92)


if __name__ == "__main__":
    main()
