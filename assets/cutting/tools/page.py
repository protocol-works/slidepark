"""Prints the page of a newspaper that a gust takes along: `page.jpg`.

    python3 assets/cutting/tools/page.py DIRECTORY

DIRECTORY holds the pictures that the game made of itself (`--shots`).
"""

import random
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageOps

ROOT = Path(__file__).resolve().parents[3]
WIDE, HIGH = 1024, 1472
INK = (44, 38, 34)
PAPER = (240, 232, 212)
WORDS = (
    "the water of the long slide was warm on the last day and nobody wanted to be the first to go home "
    "a gust took hats towels and this page with it and set all of it down again a little further on "
    "the lifeguard locked the chain at six threw down the key and went to look for his other shoe "
    "somebody dived somebody clapped and a ball got away as one does every summer at about this time "
).split()


def face(size: int, bold: bool = False) -> ImageFont.FreeTypeFont:
    """The project's own copy of an open font."""
    fonts = sorted((ROOT / "assets").glob("**/*.ttf"))
    names = [f for f in fonts if ("Bold" in f.name) == bold] or fonts
    return ImageFont.truetype(str(names[0]), size)


def column(draw: ImageDraw.ImageDraw, x: int, y: int, wide: int, end: int, seed: int) -> None:
    """Fills a column with small print, both edges straight."""
    pick = random.Random(seed)
    font = face(17)
    at = pick.randrange(len(WORDS))
    while y < end:
        line = []
        while draw.textlength(" ".join(line + [WORDS[at % len(WORDS)]]), font=font) < wide:
            line.append(WORDS[at % len(WORDS)])
            at += 1
        gap = (wide - sum(draw.textlength(w, font=font) for w in line)) / max(1, len(line) - 1)
        across = float(x)
        for word in line:
            draw.text((across, y), word, font=font, fill=INK)
            across += draw.textlength(word, font=font) + gap
        y += 23


def centred(draw: ImageDraw.ImageDraw, y: int, text: str, font: ImageFont.FreeTypeFont) -> None:
    draw.text(((WIDE - draw.textlength(text, font=font)) / 2, y), text, font=font, fill=INK)


def main() -> None:
    shots = Path(sys.argv[1])
    page = Image.new("RGB", (WIDE, HIGH), PAPER)
    draw = ImageDraw.Draw(page)
    centred(draw, 38, "THE LONG AFTERNOON", face(78, True))
    for y in (142, 148, 186):
        draw.line((44, y, WIDE - 44, y), fill=INK, width=2)
    centred(draw, 154, "AUGUST 1988          EVENING EDITION          TOMORROW: NOTHING", face(20))
    centred(draw, 204, "KEY THROWN, KEY CAUGHT", face(66, True))
    centred(draw, 286, "Chain locked for good at six. Nobody saw it hang in the air", face(25))
    photo = ImageOps.autocontrast(Image.open(shots / "greenhouse-reflection.png").convert("L"), cutoff=2).resize((608, 342))
    page.paste(Image.merge("RGB", [photo.point(lambda v, k=k: int(k[0] + v * (k[1] - k[0]) / 255))
                                   for k in zip(INK, PAPER)]), (44, 344))
    wide = 296
    for k in range(3):
        x = 44 + k * (wide + 24)
        column(draw, x, 344 if k == 2 else 708, wide, 1400, k)
    draw.rectangle((360, 1120, 664, 1428), fill=PAPER, outline=INK, width=3)
    for k, line in enumerate(["LOST", "one straw hat", "FOUND", "three straw hats"]):
        font = face(34 if k % 2 == 0 else 26, k % 2 == 0)
        draw.text((512 - draw.textlength(line, font=font) / 2, 1150 + k * 58), line, font=font, fill=INK)
    page.filter(ImageFilter.GaussianBlur(0.4)).save(
        Path(__file__).resolve().parent.parent / "page.jpg", quality=88)


if __name__ == "__main__":
    main()
