"""Draws `ride_numbers.png`: the digits 1 to 9 as stencils, three to a row, each as the distance
to its edge: 0.5 is the edge, and 0 and 1 are REACH pixels outside and inside it.

    python3 assets/links/tools/ride_numbers.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[3]
CELL, OVER, REACH = 192, 4, 14


def digit(char: str) -> Image.Image:
    """The digit, as large as its cell takes, cut through by the bridges of a stencil."""
    size = CELL * OVER
    font = ImageFont.truetype(str(ROOT / "assets/hud/InterVariable.ttf"), size)
    font.set_variation_by_axes([32, 800])
    big = Image.new("L", (size * 2, size * 2))
    ImageDraw.Draw(big).text((size // 2, size // 4), char, font=font, fill=255)
    ink = big.crop(big.getbbox())
    tall = round(size * 0.80)
    # A road marking's proportions: it is read along the wall, not square on.
    wide = round(ink.width * tall / ink.height * 1.18)
    ink = ink.resize((wide, tall), Image.LANCZOS)
    cell = Image.new("L", (size, size))
    cell.paste(ink, ((size - wide) // 2, (size - tall) // 2))
    draw, middle, half = ImageDraw.Draw(cell), size // 2, round(size * 0.021)
    if char in "46890":
        draw.rectangle((middle - half, 0, middle + half, size), fill=0)
    else:
        y = {"1": 0.62, "2": 0.56, "3": 0.34, "5": 0.28, "7": 0.46}[char]
        draw.rectangle((0, size * y - half, size, size * y + half), fill=0)
    return cell


def distance(shape: Image.Image) -> Image.Image:
    """The distance to the edge, counted by growing and shrinking the shape pixel by pixel."""
    small = shape.resize((CELL, CELL), Image.BOX)
    width = small.width
    ink = [(x, y) for y in range(CELL) for x in range(CELL) if small.getpixel((x, y)) >= 128]
    inside = set(ink)
    near = [(dx * dx + dy * dy, dx, dy) for dy in range(-REACH, REACH + 1) for dx in range(-REACH, REACH + 1)]
    near.sort()
    out = Image.new("L", (width, CELL))
    for y in range(CELL):
        for x in range(CELL):
            here = (x, y) in inside
            far = next((d for d, dx, dy in near if ((x + dx, y + dy) in inside) != here), REACH * REACH)
            signed = min(far**0.5 - 0.5, REACH) / REACH
            out.putpixel((x, y), round(127.5 + (127.5 if here else -127.5) * signed))
    return out


def main() -> None:
    sheet = Image.new("L", (3 * CELL, 3 * CELL))
    for k in range(9):
        sheet.paste(distance(digit(str(k + 1))), (k % 3 * CELL, k // 3 * CELL))
    sheet.save(ROOT / "assets/links/ride_numbers.png", optimize=True)


main()
