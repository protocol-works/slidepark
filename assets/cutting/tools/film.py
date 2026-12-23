"""Lays pictures out as film: two sheets of four by four, each picture between two rows of holes.

    python3 assets/cutting/tools/film.py DIRECTORY

DIRECTORY holds pictures that the game made of itself (`--shots`, `--playthrough`). LAYOUT names the
one for every place. The pictures of a row pass each other as the film runs, so they are of different
rooms; the rows show the same rooms at other moments.
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageEnhance, ImageFilter

CELL = 512
EDGE = 64
LAYOUT = {
    "a": [
        ["observatory-telescope", "greenhouse-reflection", "cinema-stalls-wide", "tram-depot-observatory-car"],
        ["observatory-slide-mouth", "greenhouse-nave", "cinema-from-stage", "depot-tram"],
        ["observatory-room", "greenhouse-arrival-pool", "house-front", "depot-back"],
        ["tram-depot-observatory-observatory", "slide-observatory-greenhouse-mast",
         "tram-depot-observatory-cinema", "slide-greenhouse-cinema-trestles"],
    ],
    "b": [
        ["hall-seven-to-nine", "whale-hall", "cistern-boat", "deep-end-hall"],
        ["hall-one-to-three", "whale-roof", "cistern-bucket", "deep-end-vault"],
        ["hall-tenth", "whale-site", "cistern-arrive", "deep-end-deep-end"],
        ["hotel-gallery", "pier-tank", "miniature-tiny-loft", "yous-dome"],
    ],
}


def frame(picture: Image.Image) -> Image.Image:
    """One picture with its rounded corners on black film, and the holes above and below."""
    cell = Image.new("RGB", (CELL, CELL), (5, 3, 2))
    high = CELL - 2 * EDGE
    wide = CELL - 14
    share = wide / high
    w, h = picture.size
    if w / h > share:
        cut = int(h * share)
        picture = picture.crop(((w - cut) // 2, 0, (w + cut) // 2, h))
    else:
        cut = int(w / share)
        picture = picture.crop((0, (h - cut) // 2, w, (h + cut) // 2))
    picture = picture.resize((wide, high), Image.LANCZOS)
    # As a projector's lamp shows it: warm, a little faded, darker towards the edge.
    picture = ImageEnhance.Color(picture).enhance(1.12)
    r, g, b = picture.split()
    r = r.point(lambda v: min(255, int(12 + v * 1.10)))
    g = g.point(lambda v: min(255, int(6 + v * 0.98)))
    b = b.point(lambda v: int(v * 0.78))
    picture = Image.merge("RGB", (r, g, b))
    shade = Image.new("L", (wide, high), 150)
    ImageDraw.Draw(shade).ellipse((-90, -70, wide + 90, high + 70), fill=255)
    shade = shade.filter(ImageFilter.GaussianBlur(50))
    picture = Image.composite(picture, Image.new("RGB", (wide, high)), shade)
    corners = Image.new("L", (wide, high), 0)
    ImageDraw.Draw(corners).rounded_rectangle((0, 0, wide - 1, high - 1), 20, fill=255)
    cell.paste(picture, (7, EDGE), corners)
    # Through the holes one sees the light behind.
    draw = ImageDraw.Draw(cell)
    for k in range(8):
        x = k * 64 + 18
        for y in (14, CELL - 14 - 32):
            draw.rounded_rectangle((x, y, x + 27, y + 32), 7, fill=(210, 128, 52))
    return cell


def main() -> None:
    source = Path(sys.argv[1])
    out = Path(__file__).resolve().parent.parent
    for sheet, rows in LAYOUT.items():
        atlas = Image.new("RGB", (CELL * 4, CELL * 4))
        for y, row in enumerate(rows):
            for x, name in enumerate(row):
                picture = Image.open(source / f"{name}.png").convert("RGB")
                atlas.paste(frame(picture), (x * CELL, y * CELL))
        atlas.save(out / f"film_{sheet}.jpg", quality=88)


if __name__ == "__main__":
    main()
