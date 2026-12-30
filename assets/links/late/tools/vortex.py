"""Lays pictures of the game out as the three sheets of film of the vortex and the projector: thirty on each,
five across and six down.

    python3 assets/links/late/tools/vortex.py NOW THEN HERE

NOW and THEN hold pictures that the game made of itself at final light (`--shots`, and `--shots --then`
for the day in August 1988), HERE those of the vortex itself, with somebody on the slide. LAYOUTS names
them two by two: a slide has the one on its face and the other on its back. The three sheets show the same
places, each from somewhere else. What there was not yet in 1988 has some other place on its back, on that day.

    python3 assets/links/late/tools/vortex.py large PICTURE NAME [X,Y,SHARE]

makes `NAME.jpg`, one picture large: `room`, that one slides into, of `cutting-arrival` at 2740x1540, and
`terminus`, that the projector throws, of `terminus-arches` at 2960x1665.

    python3 assets/links/late/tools/vortex.py colours

prints the colour of each picture on the sheets, for `COLOURS` in `src/links/lucid/film/stock.rs`.
"""

import sys
from pathlib import Path

from PIL import Image, ImageEnhance

SIDE = 2048
ACROSS, DOWN = 5, 6
PICTURE = (400, 300)
HERE = Path(__file__).resolve().parent.parent
LAYOUTS = {
    "vortex.jpg": [
        ("now/observatory-telescope", "then/observatory-telescope-then"),
        ("now/greenhouse-nave", "then/greenhouse-nave-then"),
        ("now/cinema-from-stage", "then/cinema-from-stage-then"),
        ("now/depot-tram", "then/depot-tram-then"),
        ("now/hall-one-to-three", "then/hall-one-to-three-then"),
        ("now/whale-hall", "then/whale-hall-then"),
        ("now/cistern-arrive", "then/cistern-arrive-then"),
        ("now/deep-end-hall", "then/deep-end-hall-then"),
        ("now/house-front", "then/cinema-sun-shaft-then"),
        ("now/hotel-gallery", "then/hall-basin-then"),
        ("now/miniature-tiny-loft", "then/observatory-wide-then"),
        ("now/terminus-arches@427,310,0.893", "then/depot-doors-then"),
        ("now/deep-sky-arrival", "then/whale-site-then"),
        ("here/1@488,236,0.56", "here/2@486,226,0.56"),
        ("now/cutting-arrival", "here/3@456,190,0.62"),
    ],
    "vortex-2.jpg": [
        ("now/observatory-wide", "then/observatory-wide-then"),
        ("now/greenhouse-arrival-pool", "then/greenhouse-arrival-pool-then"),
        ("now/cinema-stalls-wide", "then/cinema-stalls-wide-then"),
        ("now/depot-back", "then/depot-back-then"),
        ("now/hall-four-to-six", "then/hall-four-to-six-then"),
        ("now/whale-on-deck", "then/whale-on-deck-then"),
        ("now/cistern-boat", "then/cistern-boat-then"),
        ("now/deep-end-vault", "then/deep-end-vault-then"),
        ("now/house-guests", "then/greenhouse-reflection-then"),
        ("now/hotel-well", "then/hall-along-then"),
        ("now/miniature-room", "then/observatory-room-then"),
        ("now/terminus-from-the-tram", "then/depot-shed-then"),
        ("now/deep-sky-she-wakes", "then/whale-roof-then"),
        ("here/2@486,226,0.56", "here/3@456,190,0.62"),
        ("now/cutting-arrival", "here/1@488,236,0.56"),
    ],
    "vortex-3.jpg": [
        ("now/observatory-room", "then/observatory-room-then"),
        ("now/greenhouse-reflection", "then/greenhouse-reflection-then"),
        ("now/cinema-proscenium", "then/cinema-proscenium-then"),
        ("now/depot-wreck", "then/depot-wreck-then"),
        ("now/hall-seven-to-nine", "then/hall-seven-to-nine-then"),
        ("now/whale-tools", "then/whale-tools-then"),
        ("now/cistern-east", "then/cistern-east-then"),
        ("now/deep-end-deep-end", "then/deep-end-deep-end-then"),
        ("now/pier-tank", "then/deep-end-wall-pool-then"),
        ("now/pier-hall", "then/hall-nine-then"),
        ("now/hotel-up", "then/greenhouse-ironwork-then"),
        ("now/terminus-shelter", "then/whale-way-out-then"),
        ("now/deep-sky-the-six", "then/greenhouse-back-then"),
        ("here/3@456,190,0.62", "here/1@488,236,0.56"),
        ("now/cutting-arrival", "here/2@486,226,0.56"),
    ],
}


def cut(image: Image.Image, mouth: str, size: tuple[int, int]) -> Image.Image:
    """The middle of a picture, four by three.

    `mouth` says at what pixel of a picture 960 wide something is that belongs in the middle, and how much of
    the picture to take. With 0.893 it comes to where one rides through the projector's screen: see
    `projector/beam.rs`."""
    w, h = image.size
    # Inside of the rim that the goggles have.
    wide = min(w, h * 4 // 3) * (100 if mouth else 91) // 100
    high = wide * 3 // 4
    left, top = (w - wide) // 2, (h - high) // 2
    if mouth:
        x, y, share = (float(v) for v in mouth.split(","))
        x, y, wide, high = x * w / 960, y * w / 960, wide * share, high * share
        left, top = x - wide / 2, y - high * (0.5 + 0.55 / 22.2)
    box = tuple(round(v) for v in (left, top, left + wide, top + high))
    return image.crop(box).resize(size, Image.LANCZOS)


def picture(path: Path, mouth: str) -> Image.Image:
    return lifted(cut(Image.open(path).convert("RGB"), mouth, PICTURE))


def lifted(image: Image.Image) -> Image.Image:
    """As a lamp behind it shows it."""
    grey = image.convert("L").histogram()
    mean = sum(k * many for k, many in enumerate(grey)) / (image.width * image.height)
    lift = min(1.55, max(1.0, 104.0 / max(mean, 1.0)))
    image = image.point(lambda v: int(255 * (1 - (1 - v / 255) ** lift)))
    return ImageEnhance.Color(image).enhance(1.10)


def large(path: Path, name: str, mouth: str) -> None:
    lifted(cut(Image.open(path).convert("RGB"), mouth, (2048, 1536))).save(HERE / f"{name}.jpg", quality=90)


def colours() -> None:
    """The colour that the light behind each picture has on the whole: how it differs from all the others,
    and more so, or they would all be the same amber. All are equally bright."""
    means = []
    for k in range(ACROSS * DOWN * len(LAYOUTS)):
        if k % (ACROSS * DOWN) == 0:
            sheet = Image.open(HERE / list(LAYOUTS)[k // (ACROSS * DOWN)]).convert("RGB")
        k %= ACROSS * DOWN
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
    if sys.argv[1] == "large":
        return large(Path(sys.argv[2]), sys.argv[3], "".join(sys.argv[4:5]))
    if sys.argv[1] == "colours":
        return colours()
    folders = dict(zip(("now", "then", "here"), map(Path, sys.argv[1:4])))
    for out, layout in LAYOUTS.items():
        sheet = Image.new("RGB", (SIDE, SIDE), (6, 4, 3))
        for k, name in enumerate(name for pair in layout for name in pair):
            folder, file = name.split("/")
            file, _, mouth = file.partition("@")
            image = picture(folders[folder] / f"{file}.png", mouth)
            middle = ((k % ACROSS + 0.5) * SIDE / ACROSS, (k // ACROSS + 0.5) * SIDE / DOWN)
            x, y = round(middle[0] - PICTURE[0] / 2), round(middle[1] - PICTURE[1] / 2)
            # Its own edge goes on round it, so that nothing of its neighbour gets into it from afar.
            for grown in (10, 5):
                size = (PICTURE[0] + 2 * grown, PICTURE[1] + 2 * grown)
                sheet.paste(image.resize(size), (x - grown, y - grown))
            sheet.paste(image, (x, y))
        sheet.save(HERE / out, quality=90)


if __name__ == "__main__":
    main()
