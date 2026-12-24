"""Lays thirty pictures out as the sheet of the film vortex: five across and six down.

    python3 assets/links/late/tools/vortex.py NOW THEN HERE

NOW and THEN hold pictures that the game made of itself at final light (`--shots`, and `--shots --then`
for the day in August 1988), HERE those of the vortex itself, with somebody on the slide. LAYOUT names
them two by two: a slide has the one on its face and the other on its back.

    python3 assets/links/late/tools/vortex.py room PICTURE

makes `room.jpg`, the picture that one slides into, large, of `cutting-arrival` rendered at 2740x1540.

    python3 assets/links/late/tools/vortex.py colours

prints the colour of each picture on the sheet, for `COLOURS` in `src/links/lucid/film.rs`.
"""

import sys
from pathlib import Path

from PIL import Image, ImageEnhance

SIDE = 2048
ACROSS, DOWN = 5, 6
PICTURE = (400, 300)
HERE = Path(__file__).resolve().parent.parent
LAYOUT = [
    ("now/observatory-telescope", "then/observatory-telescope-then"),
    ("now/greenhouse-nave", "then/greenhouse-nave-then"),
    ("now/cinema-from-stage", "then/cinema-from-stage-then"),
    ("now/depot-tram", "then/depot-tram-then"),
    ("now/hall-one-to-three", "then/hall-one-to-three-then"),
    ("now/whale-hall", "then/whale-hall-then"),
    ("now/cistern-arrive", "then/cistern-arrive-then"),
    ("now/deep-end-hall", "then/deep-end-hall-then"),
    ("now/house-front", "now/house-guests"),
    ("now/hotel-gallery", "now/pier-tank"),
    ("now/miniature-tiny-loft", "now/tram-depot-terminus-the-dome-from-the-line"),
    ("now/terminus-arches@427,310,0.925", "now/deep-sky-she-wakes"),
    ("now/deep-sky-arrival", "now/deep-sky-the-six"),
    ("here/1@488,236,0.56", "here/2@486,226,0.56"),
    ("now/cutting-arrival", "here/3@456,190,0.62"),
]


def picture(path: Path, mouth: str) -> Image.Image:
    """The middle of a picture, four by three, a little brighter, as a lamp behind it shows it.

    `mouth` says at what pixel of a picture 960 wide something is that belongs in the middle, and how much of
    the picture to take. With 0.925 it comes to where one rides through the projector's screen: see
    `projector/beam.rs`."""
    image = Image.open(path).convert("RGB")
    w, h = image.size
    # Inside of the rim that the goggles have.
    wide = min(w, h * 4 // 3) * (100 if mouth else 91) // 100
    high = wide * 3 // 4
    left, top = (w - wide) // 2, (h - high) // 2
    if mouth:
        x, y, share = (float(v) for v in mouth.split(","))
        x, y, wide, high = x * w / 960, y * w / 960, wide * share, high * share
        left, top = x - wide / 2, y - high * (0.5 + 0.55 / 12.6)
    box = tuple(round(v) for v in (left, top, left + wide, top + high))
    image = image.crop(box).resize(PICTURE, Image.LANCZOS)
    return lifted(image)


def lifted(image: Image.Image) -> Image.Image:
    """As a lamp behind it shows it."""
    grey = image.convert("L").histogram()
    mean = sum(k * many for k, many in enumerate(grey)) / (image.width * image.height)
    lift = min(1.55, max(1.0, 104.0 / max(mean, 1.0)))
    image = image.point(lambda v: int(255 * (1 - (1 - v / 255) ** lift)))
    return ImageEnhance.Color(image).enhance(1.10)


def room(path: Path) -> None:
    image = Image.open(path).convert("RGB")
    wide = image.height * 4 // 3
    left = (image.width - wide) // 2
    image = image.crop((left, 0, left + wide, image.height)).resize((2048, 1536), Image.LANCZOS)
    lifted(image).save(HERE / "room.jpg", quality=90)


def colours() -> None:
    """The colour that the light behind each picture has on the whole: how it differs from all the others,
    and more so, or they would all be the same amber. All are equally bright."""
    sheet = Image.open(HERE / "vortex.jpg").convert("RGB")
    means = []
    for k in range(ACROSS * DOWN):
        x, y = round((k % ACROSS + 0.5) * SIDE / ACROSS), round((k // ACROSS + 0.5) * SIDE / DOWN)
        cell = sheet.crop((x - 200, y - 150, x + 200, y + 150)).resize((80, 60), Image.BOX)
        total = [0.0, 0.0, 0.0]
        for pixel in cell.getdata():
            linear = [(v / 255) ** 2.2 for v in pixel]
            counts = 0.02 + max(linear) - min(linear)
            total = [t + counts * v for t, v in zip(total, linear)]
        means.append([t / sum(total) for t in total])
    whole = [sum(mean[c] for mean in means) / len(means) for c in range(3)]
    for mean in means:
        own = [(m / w) ** 2.4 * w**0.35 for m, w in zip(mean, whole)]
        light = 0.2126 * own[0] + 0.7152 * own[1] + 0.0722 * own[2]
        # No lamp is brighter than this in one colour.
        print("    [{:.2f}, {:.2f}, {:.2f}],".format(*(min(1.3, 0.5 * v / light) for v in own)))


def main() -> None:
    if sys.argv[1] == "room":
        return room(Path(sys.argv[2]))
    if sys.argv[1] == "colours":
        return colours()
    folders = dict(zip(("now", "then", "here"), map(Path, sys.argv[1:4])))
    sheet = Image.new("RGB", (SIDE, SIDE), (6, 4, 3))
    for k, name in enumerate(name for pair in LAYOUT for name in pair):
        folder, file = name.split("/")
        file, _, mouth = file.partition("@")
        image = picture(folders[folder] / f"{file}.png", mouth)
        middle = ((k % ACROSS + 0.5) * SIDE / ACROSS, (k // ACROSS + 0.5) * SIDE / DOWN)
        x, y = round(middle[0] - PICTURE[0] / 2), round(middle[1] - PICTURE[1] / 2)
        # Its own edge goes on round it, so that nothing of its neighbour gets into it from afar.
        for grown in (10, 5):
            sheet.paste(
                image.resize((PICTURE[0] + 2 * grown, PICTURE[1] + 2 * grown)), (x - grown, y - grown)
            )
        sheet.paste(image, (x, y))
    sheet.save(HERE / "vortex.jpg", quality=90)


if __name__ == "__main__":
    main()
