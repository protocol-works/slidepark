"""Draws `reel_diver.jpg`, sixteen frames of film from left to right and top to bottom: somebody
dives from the tower of a lido; and `reel_numbers.png`, the numbers of the hotel's doors, 1 to 9
and 0 in one row, white on black.

    python3 assets/links/tools/reels.py LIDO.jpg

LIDO.jpg is the empty lido, one picture made with an image model.
"""
import math
import random
import site
import sys
from pathlib import Path

sys.path.append(site.getusersitepackages())
from PIL import Image, ImageChops, ImageDraw, ImageEnhance, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parents[3]
CELL, OVER = (480, 360), 3
# Where the diver's feet leave the tower and where the hands meet the water, as shares of a frame.
LEAVE, WATER = (0.385, 0.466), (0.735, 0.87)


def limb(draw, start, angle, length, wide, bend=0.0):
    """A limb in two halves from `start`, `angle` from straight down; returns its end."""
    at = start
    for k in range(2):
        a = angle + bend * k
        to = (at[0] + math.sin(a) * length / 2, at[1] + math.cos(a) * length / 2)
        w = wide * (1.0 - 0.3 * k)
        draw.line((*at, *to), fill=255, width=max(1, round(w)))
        for p in (at, to):
            draw.ellipse((p[0] - w / 2, p[1] - w / 2, p[0] + w / 2, p[1] + w / 2), fill=255)
        at = to
    return at


def diver(draw, hips, turn, fold, arms, tall):
    """A figure in a bathing suit: `turn` of the trunk from upright, `fold` of the hips."""
    up = turn + math.pi
    shoulders = (hips[0] + math.sin(up) * tall * 0.30, hips[1] + math.cos(up) * tall * 0.30)
    draw.line((*hips, *shoulders), fill=255, width=round(tall * 0.105))
    for p, r in ((hips, 0.055), (shoulders, 0.068)):
        draw.ellipse((p[0] - r * tall, p[1] - r * tall, p[0] + r * tall, p[1] + r * tall), fill=255)
    head = (shoulders[0] + math.sin(up) * tall * 0.155, shoulders[1] + math.cos(up) * tall * 0.155)
    r = tall * 0.066
    draw.ellipse((head[0] - r, head[1] - r * 1.12, head[0] + r, head[1] + r * 1.12), fill=255)
    limb(draw, shoulders, turn + arms, tall * 0.40, tall * 0.055)
    limb(draw, shoulders, turn + arms + 0.16, tall * 0.40, tall * 0.055)
    limb(draw, hips, turn + fold, tall * 0.50, tall * 0.088)
    limb(draw, hips, turn + fold + 0.10, tall * 0.50, tall * 0.088)


def frame(lido: Image.Image, k: int) -> Image.Image:
    size = (CELL[0] * OVER, CELL[1] * OVER)
    tall = size[1] * 0.215
    mask, splash = Image.new("L", size), Image.new("L", size)
    draw = ImageDraw.Draw(mask)
    feet = (LEAVE[0] * size[0], LEAVE[1] * size[1])
    dice = random.Random(k)
    if k < 4:
        # Waits, lifts the arms, bends the knees.
        arms, fold = [(0.05, 0.0), (1.3, 0.0), (2.6, 0.12), (3.0, 0.45)][k]
        hips = (feet[0] - fold * tall * 0.1, feet[1] - tall * (0.50 - 0.12 * fold))
        diver(draw, hips, 0.0 + fold * 0.3, -fold * 0.4, arms, tall)
    elif k < 12:
        t = (k - 3) / 8.6
        x = feet[0] + (WATER[0] * size[0] - feet[0]) * t
        y = feet[1] - tall * 0.5 - tall * 2.2 * t + (size[1] * (WATER[1] - LEAVE[1]) + tall * 2.5) * t * t
        turn = -math.pi * 0.42 - math.pi * 2.55 * max(0.0, min(1.0, (t - 0.06) / 0.86))
        fold = 1.75 * math.sin(math.pi * max(0.0, min(1.0, (t - 0.08) / 0.74))) ** 0.6
        diver(draw, (x, y), turn, fold, 3.05 - fold * 0.75, tall)
    else:
        age = k - 11
        x, y = WATER[0] * size[0], WATER[1] * size[1] + tall * 0.1
        s = ImageDraw.Draw(splash)
        if age == 1:
            limb(draw, (x, y - tall * 0.15), math.pi, tall * 0.42, tall * 0.09)
        high = [0.0, 0.7, 1.05, 0.7, 0.2][age] * tall
        for _ in range(150):
            a = dice.uniform(-0.75, 0.75)
            r = high * dice.random() ** 0.6
            p = (x + math.sin(a) * r * 1.1, y - math.cos(a) * r)
            w = tall * dice.uniform(0.01, 0.05) * (1.15 - r / (high + 1))
            s.ellipse((p[0] - w, p[1] - w, p[0] + w, p[1] + w), fill=dice.randint(150, 255))
        for ring in range(age):
            w = tall * (0.45 + 0.75 * ring)
            s.ellipse((x - w, y - w * 0.12, x + w, y + w * 0.12), outline=190, width=OVER * 2)
    draw = ImageDraw.Draw(mask)
    if k >= 12:
        # Whatever is under water is not seen.
        draw.rectangle((0, WATER[1] * size[1] + tall * 0.12, *size), fill=0)
    mask = mask.resize(CELL, Image.LANCZOS).filter(ImageFilter.GaussianBlur(0.5))
    splash = splash.resize(CELL, Image.LANCZOS).filter(ImageFilter.GaussianBlur(0.8))
    # A gate never holds the film quite still.
    shake = (dice.randint(-1, 1), dice.randint(-1, 1))
    out = ImageChops.offset(lido, *shake)
    out = Image.composite(Image.new("L", CELL, 26), out, mask)
    out = Image.composite(Image.new("L", CELL, 244), out, splash)
    draw = ImageDraw.Draw(out)
    for _ in range(3):
        x, y = dice.randint(0, CELL[0]), dice.randint(0, CELL[1])
        draw.line((x, y, x + dice.randint(-5, 5), y + dice.randint(-7, 7)), fill=dice.choice((60, 235)))
    return out


def numbers() -> Image.Image:
    cell = (128, 160)
    sheet = Image.new("L", (cell[0] * 10, cell[1]))
    draw = ImageDraw.Draw(sheet)
    font = ImageFont.truetype(str(ROOT / "assets/hud/InterVariable.ttf"), 150)
    font.set_variation_by_axes([32, 560])
    for i, digit in enumerate("1234567890"):
        draw.text(((i + 0.5) * cell[0], cell[1] / 2), digit, font=font, fill=255, anchor="mm")
    return sheet.filter(ImageFilter.GaussianBlur(1.2))


def main() -> None:
    lido = Image.open(sys.argv[1]).convert("L").resize(CELL, Image.LANCZOS)
    lido = ImageEnhance.Contrast(lido).enhance(1.12)
    sheet = Image.new("L", (CELL[0] * 4, CELL[1] * 4))
    for k in range(16):
        sheet.paste(frame(lido, k), (k % 4 * CELL[0], k // 4 * CELL[1]))
    sheet.save(ROOT / "assets/links/reel_diver.jpg", quality=86, optimize=True)
    numbers().save(ROOT / "assets/links/reel_numbers.png", optimize=True)


main()
