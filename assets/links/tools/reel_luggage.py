#!/usr/bin/env python3
"""Draws `reel_luggage.jpg`: the lid of a suitcase with the labels of where it has been, and below it
the brass plate of the trolley it lies on. Needs numpy and Pillow; the letters are the project's own
font.

    python3 assets/links/tools/reel_luggage.py
"""

from math import cos, pi, sin
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

LINKS = Path(__file__).resolve().parents[1]
FONT = LINKS.parent / "shared/fonts/Inter-SemiBold.ttf"
WIDE, HIGH, LID = 1536, 1304, 978
# Labels are drawn larger and turned small, so that their edges are smooth.
FINE = 3
CREAM, RED, TEAL, NIGHT, OCHRE, INK = (
    (226, 212, 178), (138, 34, 30), (38, 104, 104), (30, 40, 74), (190, 128, 44), (40, 30, 26),
)
rng = np.random.default_rng(1936)


def cloud(size, cells, seed_scale=1.0):
    """Soft noise from 0 to 1, `cells` spots across."""
    w, h = size
    small = rng.random((max(2, int(cells * h / w)) + 1, int(cells) + 1)) * 255
    image = Image.fromarray(small.astype(np.uint8)).resize(size, Image.BICUBIC)
    return np.asarray(image, float) / 255 * seed_scale


def leather():
    size = (WIDE, LID)
    pores = sum(cloud(size, c) * k for c, k in [(420, 0.5), (190, 0.3), (90, 0.2)])
    worn = sum(cloud(size, c) * k for c, k in [(4, 0.5), (11, 0.3), (31, 0.2)])
    y, x = np.mgrid[0:LID, 0:WIDE]
    edge = np.minimum(np.minimum(x, WIDE - x), np.minimum(y, LID - y)) / 170
    edge = np.clip(edge, 0, 1) ** 0.6
    base = np.array([134, 78, 42], float)
    tone = (0.62 + 0.38 * edge) * (0.80 + 0.34 * worn) * (0.86 + 0.26 * pores)
    image = Image.fromarray(np.clip(base * tone[..., None], 0, 255).astype(np.uint8))
    draw = ImageDraw.Draw(image, "RGBA")
    # Scuffs, most of them the way it is pushed onto racks.
    for _ in range(260):
        cx, cy = rng.random() * WIDE, rng.random() * LID
        a, long = rng.normal(0, 0.35), rng.gamma(2, 26)
        pale = rng.random() < 0.6
        draw.line(
            [cx, cy, cx + cos(a) * long, cy + sin(a) * long],
            fill=(202, 152, 104, 46) if pale else (40, 20, 10, 60),
            width=int(rng.integers(1, 4)),
        )
    # Stitching all round.
    for inset in (26,):
        for k in range(0, WIDE - 2 * inset, 17):
            for y0 in (inset, LID - inset):
                draw.line([inset + k, y0, inset + k + 10, y0], fill=(206, 170, 118, 190), width=3)
        for k in range(0, LID - 2 * inset, 17):
            for x0 in (inset, WIDE - inset):
                draw.line([x0, inset + k, x0, inset + k + 10], fill=(206, 170, 118, 190), width=3)
    return image.filter(ImageFilter.GaussianBlur(0.6))


class Label:
    """A slip of printed paper, `w` by `h` pixels."""

    def __init__(self, w, h, ground):
        self.w, self.h = w * FINE, h * FINE
        self.art = Image.new("RGB", (self.w, self.h), ground)
        self.draw = ImageDraw.Draw(self.art)
        self.mask = Image.new("L", (self.w, self.h), 0)
        self.cut = ImageDraw.Draw(self.mask)

    def words(self, text, y, size, fill, gap=0.10, middle=None):
        """Spaced capitals, centred."""
        font = ImageFont.truetype(str(FONT), int(size * FINE))
        gap = size * gap * FINE
        wide = sum(font.getlength(c) + gap for c in text) - gap
        x = (self.w if middle is None else 2 * middle * FINE) / 2 - wide / 2
        for c in text:
            self.draw.text((x, y * FINE), c, font=font, fill=fill, anchor="lm")
            x += font.getlength(c) + gap

    def shape(self, call, points, **kw):
        getattr(self.draw, call)([v * FINE for v in points], **kw)

    def stick(self, onto, at, turn):
        """Ages it, and pastes it with its middle at `at`, turned by `turn` degrees."""
        w, h = self.w // FINE, self.h // FINE
        art = np.asarray(self.art.resize((w, h), Image.LANCZOS), float)
        mask = np.asarray(self.mask.resize((w, h), Image.LANCZOS), float) / 255
        stain = 0.78 + 0.26 * cloud((w, h), 5) + 0.10 * (cloud((w, h), 60) - 0.5)
        art = art * stain[..., None] * np.array([1.0, 0.97, 0.89])
        # Creases show the paper, and in places it has come off.
        for _ in range(3):
            a, off = rng.random() * pi, (rng.random() - 0.5) * w * 0.7
            y, x = np.mgrid[0:h, 0:w]
            d = (x - w / 2) * cos(a) + (y - h / 2) * sin(a) - off + 5 * cloud((w, h), 9)
            line = np.exp(-(d / 1.3) ** 2) * 0.55
            art = art * (1 - line[..., None]) + np.array([214, 200, 172]) * line[..., None]
        torn = cloud((w, h), 16) * 0.6 + cloud((w, h), 44) * 0.4
        inside = np.asarray(
            self.mask.resize((w, h)).filter(ImageFilter.GaussianBlur(9)), float
        ) / 255
        mask = mask * (torn + inside * 1.5 > 1.02)
        paper = Image.fromarray(np.clip(art, 0, 255).astype(np.uint8)).convert("RGBA")
        paper.putalpha(Image.fromarray((mask * 244).astype(np.uint8)))
        paper = paper.rotate(turn, Image.BICUBIC, expand=True)
        x, y = int(at[0] - paper.width / 2), int(at[1] - paper.height / 2)
        shade = Image.new("RGBA", paper.size, (20, 10, 4, 0))
        shade.putalpha(paper.getchannel("A").filter(ImageFilter.GaussianBlur(3)).point(lambda v: v * 0.6))
        onto.paste(shade, (x + 2, y + 3), shade)
        onto.paste(paper, (x, y), paper)


def hotel():
    d = 400
    label = Label(d, d, RED)
    label.cut.ellipse([0, 0, label.w - 1, label.h - 1], fill=255)
    label.shape("ellipse", [12, 12, d - 12, d - 12], outline=CREAM, width=5 * FINE)
    label.shape("ellipse", [24, 24, d - 24, d - 24], outline=OCHRE, width=2 * FINE)
    # Rays, and a palace with a dome before them.
    for k in range(13):
        a = pi + pi * (k + 0.5) / 13
        label.shape(
            "polygon",
            [d / 2, 196, d / 2 + 158 * cos(a - 0.055), 196 + 158 * sin(a - 0.055),
             d / 2 + 158 * cos(a + 0.055), 196 + 158 * sin(a + 0.055)],
            fill=(168, 62, 40),
        )
    label.shape("pieslice", [150, 92, 250, 192], start=180, end=360, fill=CREAM)
    label.shape("rectangle", [196, 66, 204, 96], fill=CREAM)
    label.shape("rectangle", [92, 142, 308, 196], fill=CREAM)
    for k in range(9):
        x = 103 + k * 23
        for y in (150, 172):
            label.shape("rectangle", [x, y, x + 10, y + 13], fill=RED)
    label.shape("rectangle", [34, 206, d - 34, 276], fill=NIGHT)
    label.words("SPLENDID", 242, 56, CREAM, 0.07)
    label.words("HOTEL", 306, 40, OCHRE, 0.22)
    label.words("1936", 346, 24, CREAM, 0.16)
    return label


def pier():
    d = 300
    label = Label(d, d, TEAL)
    label.cut.polygon([v * FINE for v in (d / 2, 0, d, d / 2, d / 2, d, 0, d / 2)], fill=255)
    label.shape("polygon", [d / 2, 16, d - 16, d / 2, d / 2, d - 16, 16, d / 2], outline=CREAM, width=4 * FINE)
    label.shape("ellipse", [124, 52, 176, 104], fill=OCHRE)
    label.words("PIER", 142, 54, CREAM, 0.12)
    for row in range(3):
        points = []
        half = 88 - row * 26
        for k in range(61):
            t = k / 60 * 2 - 1
            points += [150 + t * half, 190 + row * 17 + 5 * sin(t * half / 9)]
        label.draw.line([v * FINE for v in points], fill=CREAM, width=5 * FINE, joint="curve")
    return label


def tram():
    w, h = 330, 214
    label = Label(w, h, CREAM)
    label.cut.rounded_rectangle([0, 0, label.w - 1, label.h - 1], 10 * FINE, fill=255)
    label.shape("rectangle", [10, 10, w - 10, h - 10], outline=RED, width=4 * FINE)
    label.shape("polygon", [16, 146, w - 16, 74, w - 16, 156, 16, 156], fill=(92, 112, 62))
    slope = -(146 - 74) / (w - 32)
    def on(x, up):
        return [x, 146 + (x - 16) * slope - up]
    label.shape("polygon", on(104, 6) + on(226, 6) + on(226, 52) + on(104, 52), fill=RED)
    for k in range(4):
        x = 113 + k * 28
        label.shape("polygon", on(x, 24) + on(x + 20, 24) + on(x + 20, 44) + on(x, 44), fill=CREAM)
    for x in (126, 204):
        px, py = on(x, 4)
        label.shape("ellipse", [px - 9, py - 9, px + 9, py + 9], fill=INK)
    label.shape("line", on(165, 52) + on(196, 78), fill=INK, width=3 * FINE)
    label.words("HILL TRAM", 180, 33, INK, 0.10)
    return label


def stars():
    w, h = 236, 318
    label = Label(w, h, NIGHT)
    label.cut.rectangle([0, 0, label.w - 1, label.h - 1], fill=255)
    label.shape("rectangle", [9, 9, w - 9, h - 9], outline=OCHRE, width=3 * FINE)
    places = [(48, 60), (92, 40), (120, 84), (166, 70), (188, 118), (150, 146), (196, 38), (60, 126)]
    label.draw.line([v * FINE for p in places[:6] for v in p], fill=(120, 130, 160), width=FINE)
    for i, (x, y) in enumerate(places):
        r = 9 if i % 3 else 14
        points = []
        for k in range(8):
            q = r if k % 2 == 0 else r * 0.28
            points += [x + q * cos(k * pi / 4), y + q * sin(k * pi / 4)]
        label.shape("polygon", points, fill=CREAM)
    label.shape("pieslice", [58, 178, 178, 298], start=180, end=360, fill=CREAM)
    label.shape("polygon", [112, 208, 176, 150, 186, 161, 126, 220], fill=OCHRE)
    label.words("OBSERVATORY", 272, 23, CREAM, 0.06)
    return label


def cinema():
    w, h = 372, 170
    label = Label(w, h, OCHRE)
    label.cut.rounded_rectangle([0, 0, label.w - 1, label.h - 1], 80 * FINE, fill=255)
    label.shape("polygon", [58, 66, w - 20, 8, w - 20, 124], fill=(232, 190, 104))
    label.shape("ellipse", [34, 44, 78, 88], fill=INK)
    label.shape("ellipse", [47, 57, 65, 75], fill=CREAM)
    label.words("PICTURE HOUSE", 122, 30, INK, 0.05)
    label.words("SEAT 7", 66, 40, RED, 0.10, middle=232)
    return label


def plate(size):
    w, h = size
    long = sum(cloud(size, c) * k for c, k in [(3, 0.5), (9, 0.5)])
    brushed = np.asarray(
        Image.fromarray((rng.random((h, w // 40 + 2)) * 255).astype(np.uint8)).resize(size, Image.BICUBIC), float
    ) / 255
    tone = 0.74 + 0.22 * long + 0.10 * brushed
    image = Image.fromarray(np.clip(np.array([206, 164, 88]) * tone[..., None], 0, 255).astype(np.uint8))
    big = image.resize((w * FINE, h * FINE), Image.BICUBIC)
    draw = ImageDraw.Draw(big)
    def cut(points, call, **kw):
        """Engraved: its lower edge catches the light."""
        for off, fill in ((3, (250, 222, 156)), (0, (44, 28, 14))):
            getattr(draw, call)([v * FINE + off for v in points], **{**kw, "outline": fill})
    cut([26, 26, w - 26, h - 26], "rounded_rectangle", radius=20 * FINE, width=4 * FINE)
    def words(text, x, y, size_, gap=0.08):
        font = ImageFont.truetype(str(FONT), int(size_ * FINE))
        step = size_ * gap * FINE
        wide = sum(font.getlength(c) + step for c in text) - step
        x = x * FINE - wide / 2
        for c in text:
            for off, fill in ((3, (250, 222, 156)), (0, (44, 28, 14))):
                draw.text((x + off, y * FINE + off), c, font=font, fill=fill, anchor="lm")
            x += font.getlength(c) + step
    words("LUGGAGE", w / 2, 78, 58, 0.20)
    words("No. 36", w / 2, 198, 150, 0.03)
    for x in (62, w - 62):
        y = h / 2
        draw.ellipse([(x - 17) * FINE, (y - 17) * FINE, (x + 17) * FINE, (y + 17) * FINE], fill=(108, 78, 34))
        draw.ellipse([(x - 14) * FINE, (y - 16) * FINE, (x + 13) * FINE, (y + 11) * FINE], fill=(226, 188, 112))
    return big.resize(size, Image.LANCZOS)


def main():
    atlas = Image.new("RGB", (WIDE, HIGH), (150, 116, 60))
    lid = leather()
    # The straps go over it at a sixth from either side: what is to be read is between them.
    tram().stick(lid, (1082, 214), 7)
    stars().stick(lid, (424, 296), -8)
    hotel().stick(lid, (772, 452), 5)
    cinema().stick(lid, (1052, 772), -10)
    pier().stick(lid, (452, 730), 12)
    atlas.paste(lid, (0, 0))
    atlas.paste(plate((732, HIGH - LID - 4)), (0, LID + 4))
    atlas.save(LINKS / "reel_luggage.jpg", quality=90, optimize=True)


if __name__ == "__main__":
    main()
