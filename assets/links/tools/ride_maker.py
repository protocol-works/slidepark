"""Draws `ride_maker.webp`: the maker's plate of the iron lengths as a height map. Black is where
there is no plate, dark grey its ground, and white whatever is cast standing up on it.

    python3 assets/links/tools/ride_maker.py
"""
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[3]
SIZE = (1020, 600)
GROUND, RAISED = 90, 225


def font(size: int, weight: int) -> ImageFont.FreeTypeFont:
    face = ImageFont.truetype(str(ROOT / "assets/hud/InterVariable.ttf"), size)
    face.set_variation_by_axes([32, weight])
    return face


def line(draw: ImageDraw.ImageDraw, text: str, y: int, size: int, weight: int, wide: int) -> None:
    """One line about the middle of the plate, spaced out to `wide` pixels."""
    face = font(size, weight)
    widths = [draw.textlength(char, font=face) for char in text]
    gap = (wide - sum(widths)) / (len(text) - 1)
    x = (SIZE[0] - wide) / 2
    for char, width in zip(text, widths):
        draw.text((x, y), char, font=face, fill=RAISED, anchor="lm")
        x += width + gap


def main() -> None:
    plate = Image.new("L", SIZE)
    ImageDraw.Draw(plate).rounded_rectangle((8, 8, SIZE[0] - 9, SIZE[1] - 9), 46, fill=GROUND)
    cast = Image.new("L", SIZE)
    draw = ImageDraw.Draw(cast)
    draw.rounded_rectangle((20, 20, SIZE[0] - 21, SIZE[1] - 21), 36, outline=RAISED, width=12)
    line(draw, "OSTLER & VANE", 108, 78, 700, 640)
    line(draw, "TUBE FOUNDERS", 178, 34, 600, 430)
    line(draw, "THIS SIDE", 292, 128, 900, 700)
    line(draw, "DOWN", 414, 128, 900, 430)
    line(draw, "No 9", 520, 46, 700, 110)
    for x in (70, SIZE[0] - 70):
        for y in (70, SIZE[1] - 70):
            draw.ellipse((x - 24, y - 24, x + 24, y + 24), fill=RAISED)
            draw.line((x - 17, y - 9, x + 17, y + 9), fill=GROUND, width=7)
    # Which side, it leaves open.
    draw.polygon([(270, 520), (330, 494), (330, 510), (420, 510), (420, 530), (330, 530), (330, 546)], fill=RAISED)
    draw.polygon([(750, 520), (690, 494), (690, 510), (600, 510), (600, 530), (690, 530), (690, 546)], fill=RAISED)
    # Sand casting leaves no sharp edge.
    soft = ImageChops.lighter(plate, cast).filter(ImageFilter.GaussianBlur(2.2))
    soft.save(ROOT / "assets/links/ride_maker.webp", quality=90)


main()
