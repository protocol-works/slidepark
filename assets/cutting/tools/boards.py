"""Paints the two enamel boards of the kiosk, `boards.jpg`: what there is, and what happens when.

    python3 assets/cutting/tools/boards.py
"""

import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[3]
CREAM, RED, BLUE = (244, 234, 208), (196, 58, 36), (32, 84, 110)


def face(size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(ROOT / "assets/shared/fonts/Inter-SemiBold.ttf"), size)


def board(title: str, lines: list[tuple[str, str]], foot: str, ground, ink) -> Image.Image:
    made = Image.new("RGB", (512, 1024), ground)
    draw = ImageDraw.Draw(made)
    draw.rounded_rectangle((18, 18, 493, 1005), 34, outline=ink, width=7)
    draw.rounded_rectangle((34, 34, 477, 989), 24, outline=ink, width=2)

    def centred(y: int, text: str, size: int) -> None:
        font = face(size)
        while draw.textlength(text, font=font) > 410:
            size -= 2
            font = face(size)
        draw.text((256 - draw.textlength(text, font=font) / 2, y), text, font=font, fill=ink)

    centred(70, title, 84)
    draw.line((90, 186, 422, 186), fill=ink, width=5)
    step = 640 // len(lines)
    for k, (what, more) in enumerate(lines):
        centred(222 + k * step, what, 50)
        centred(222 + 62 + k * step, more, 32)
    centred(900, foot, 32)
    return made


def main() -> None:
    sheet = Image.new("RGB", (1024, 1024))
    sheet.paste(board("ICES", [
        ("Vanilla", "40p"), ("Strawberry", "40p"), ("Both", "80p, or 40p"), ("Dropped", "wait a little"),
        ("Tea", "hot again, later"),
    ], "No refunds before", CREAM, RED), (0, 0))
    sheet.paste(board("TODAY", [
        ("A dive", "pool, left wheel"), ("A gust", "sun deck, middle"), ("The water", "slide, right wheel"),
        ("A key is thrown", "a little later"), ("Going up", "stand on the water, look back"),
    ], "and as often as you like", BLUE, CREAM), (512, 0))
    # Chips at the edges, where the iron shows.
    pick = random.Random(4)
    draw = ImageDraw.Draw(sheet)
    for _ in range(46):
        side = pick.randrange(2) * 512
        x = side + (pick.choice([pick.uniform(0, 14), pick.uniform(498, 512)]))
        y = pick.uniform(0, 1024)
        r = pick.uniform(2, 9)
        draw.ellipse((x - r, y - r * 1.4, x + r, y + r * 1.4), fill=(70, 44, 32))
    sheet.filter(ImageFilter.GaussianBlur(0.6)).save(
        Path(__file__).resolve().parent.parent / "boards.jpg", quality=90)


if __name__ == "__main__":
    main()
