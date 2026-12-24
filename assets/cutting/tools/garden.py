"""Makes what grows and what one treads on in the picture, out of the project's own textures:
`hedge.jpg` (clipped leaves), `planks.jpg` (sun-bleached boards, one in each of eight rows),
`ground.jpg` (all of the lawn from above), `turf.jpg` (its blades, as a detail map) and `trees.png`
(three poplars and two limes) and `sprigs.png` (what has grown out of the hedge since).

    python3 assets/cutting/tools/garden.py
"""

import math
import random
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageEnhance, ImageFilter

ASSETS = Path(__file__).resolve().parents[2]
HERE = ASSETS / "cutting"




def hedge() -> None:
    size = 1024
    bush = Image.open(ASSETS / "greenhouse/bush.png").convert("RGBA")
    pick = random.Random(7)
    made = Image.new("RGB", (size, size), (15, 24, 10))
    w, h = bush.size
    alpha = np.asarray(bush)[:, :, 3]
    # From the dark inside out to the leaves that the shears have just missed.
    for layer, count, dark in ((0, 520, 0.36), (1, 620, 0.62), (2, 620, 0.95)):
        done = 0
        while done < count:
            side = pick.randint(80, 150)
            x, y = pick.randint(0, w - side), pick.randint(40, int(h * 0.75) - side)
            if alpha[y:y + side, x:x + side].mean() < 120:
                continue
            twig = bush.crop((x, y, x + side, y + side))
            hole = Image.new("L", (side, side), 0)
            ImageDraw.Draw(hole).ellipse((6, 6, side - 6, side - 6), fill=255)
            hole = hole.filter(ImageFilter.GaussianBlur(5))
            mask = Image.fromarray((np.asarray(twig)[:, :, 3] / 255.0 * np.asarray(hole)).astype("uint8"))
            twig = twig.convert("RGB")
            shade = dark * pick.uniform(0.75, 1.2)
            twig = twig.point(lambda v: min(255, int(v * shade)))
            turn = pick.uniform(0, 360)
            twig, mask = twig.rotate(turn), mask.rotate(turn)
            mask = mask.point(lambda v: 255 if v > 118 else int(v * 0.6))
            px, py = pick.randint(0, size), pick.randint(0, size)
            for dx in (0, -size):
                for dy in (0, -size):
                    made.paste(twig, (px + dx, py + dy), mask)
            done += 1
    made = ImageEnhance.Color(made).enhance(0.92)
    made.save(HERE / "hedge.jpg", quality=88)


def planks() -> None:
    wood = Image.open(ASSETS / "cinema/newboards_albedo.jpg").convert("RGB")
    w, h = wood.size
    a = np.asarray(wood).astype("float32") / 255.0
    # Where one board ends and the next begins there is a dark line.
    rows = a.mean(axis=(1, 2))
    step = h / 8
    pick = random.Random(5)
    made = Image.new("RGB", (2048, 1024))
    grey = np.array([0.76, 0.69, 0.59], "float32")
    order = list(range(8))
    pick.shuffle(order)
    for row, k in enumerate(order):
        top = int(k * step)
        near = range(max(0, top - 12), min(h - 2, top + 12))
        line = min(near, key=lambda y: rows[y])
        low, high = line + 10, min(h, line + int(step) - 10)
        board = a[low:high]
        light = board.mean(axis=2, keepdims=True)
        light = light / light.mean()
        # Sun and water have taken the colour, and left the grain.
        hue = board / np.maximum(board.mean(axis=2, keepdims=True), 1e-3)
        out = light ** 1.25 * grey * (0.93 + 0.07 * hue) * pick.uniform(0.93, 1.05)
        strip = Image.fromarray((np.clip(out, 0, 1) * 255).astype("uint8")).resize((2048, 128), Image.LANCZOS)
        if row % 2:
            strip = strip.transpose(Image.FLIP_LEFT_RIGHT)
        made.paste(strip, (0, row * 128))
    made.save(HERE / "planks.jpg", quality=90)


def noise(shape, cell, seed):
    pick = np.random.default_rng(seed)
    h, w = shape
    small = pick.random((max(2, h // cell + 2), max(2, w // cell + 2))).astype("float32")
    big = Image.fromarray((small * 255).astype("uint8")).resize((w, h), Image.BICUBIC)
    return np.asarray(big).astype("float32") / 255.0


# As in `src/zones/cutting/lawn.rs`: the ground from 63 m left of the pool to 65 m right of it and from
# its front edge 64 m back.
WIDE, DEEP = 128.0, 64.0
WAYS = [
    [(-22, -16), (-14, -13.4), (-6, -13), (1, -15.5), (8, -20), (22, -21)],
    [(1, -15.5), (-0.5, -20), (1.5, -26), (-2, -33), (-1, -40), (3, -50)],
]


def ground() -> None:
    w, h = 2048, 1024
    scale = w / WIDE
    ys, xs = np.mgrid[0:h, 0:w].astype("float32")
    x, z = xs / scale - 63.0, -ys / scale
    base = np.stack([np.full((h, w), v, "float32") for v in (0.235, 0.330, 0.095)], axis=2)
    # The mower goes to and fro, a lane and a quarter of a metre at a time.
    lane = (x * 0.86 + z * 0.5) / 1.25
    stripe = np.tanh(np.sin(lane * math.pi) * 3.0)
    base *= (1.0 + 0.085 * stripe)[..., None]
    patchy = 0.6 * noise((h, w), 70, 1) + 0.4 * noise((h, w), 22, 2)
    dry = np.clip((patchy - 0.52) * 3.2, 0, 1)[..., None]
    base = base * (1 - 0.55 * dry) + np.array([0.46, 0.40, 0.16], "float32") * 0.55 * dry
    base *= (0.90 + 0.22 * noise((h, w), 8, 3))[..., None]
    # Worn along the paths.
    mask = Image.new("L", (w, h), 0)
    draw = ImageDraw.Draw(mask)
    for way in WAYS:
        points = [((px + 63.0) * scale, -pz * scale) for px, pz in way]
        draw.line(points, fill=190, width=int(2.6 * scale), joint="curve")
    pick = random.Random(11)
    for _ in range(46):
        px, pz = pick.gauss(1, 13), -10 - abs(pick.gauss(6, 9))
        r = pick.uniform(0.4, 1.3) * scale
        cx, cy = (px + 63.0) * scale, -pz * scale
        draw.ellipse((cx - r, cy - r * 0.7, cx + r, cy + r * 0.7), fill=110)
    worn = np.asarray(mask.filter(ImageFilter.GaussianBlur(9))).astype("float32")[..., None] / 255.0
    base = base * (1 - 0.7 * worn) + np.array([0.50, 0.42, 0.25], "float32") * 0.7 * worn
    # Far away it is as light as the air is.
    far = np.sqrt((x - 1.0) ** 2 + (z + 2.0) ** 2)
    air = np.clip((far - 24.0) / 36.0, 0, 1)[..., None] ** 1.2 * 0.72
    base = base * (1 - air) + np.array([0.60, 0.62, 0.50], "float32") * air
    Image.fromarray((np.clip(base, 0, 1) * 255).astype("uint8")).save(HERE / "ground.jpg", quality=90)


def turf() -> None:
    grass = Image.open(ASSETS / "greenhouse/grass_albedo.jpg").convert("L").resize((1024, 1024), Image.LANCZOS)
    a = np.asarray(grass).astype("float32")
    calm = np.asarray(grass.filter(ImageFilter.GaussianBlur(90))).astype("float32")
    light = np.clip(a / np.maximum(calm, 1) * 128, 0, 255)
    bend = np.asarray(Image.open(ASSETS / "greenhouse/grass_normal.jpg").convert("RGB").resize((1024, 1024)))
    out = np.dstack([light.astype("uint8"), bend[:, :, 0], bend[:, :, 1]])
    Image.fromarray(out).save(HERE / "turf.jpg", quality=90, subsampling=0)


def trees() -> None:
    bush = Image.open(ASSETS / "greenhouse/bush.png").convert("RGBA")
    bush = bush.resize((bush.width * 2 // 5, bush.height * 2 // 5), Image.LANCZOS)
    alpha = np.asarray(bush)[:, :, 3]
    w, h = bush.size
    pick = random.Random(23)
    made = Image.new("RGBA", (2048, 1024), (40, 58, 22, 0))

    def poplar(v):
        return min(1.0, (v / 0.22) ** 0.8) * (1.0 - 0.35 * max(0.0, v - 0.7) / 0.3)

    def lime(v):
        return math.sin(math.pi * min(1.0, 0.03 + v * 0.93)) ** 0.62

    def twig(side):
        """A few leaves with a ragged edge."""
        while True:
            sx, sy = pick.randint(0, w - side), pick.randint(8, int(h * 0.75) - side)
            if alpha[sy:sy + side, sx:sx + side].mean() < 120:
                continue
            leaf = bush.crop((sx, sy, sx + side, sy + side)).rotate(pick.uniform(0, 360))
            wave = [pick.uniform(0, 6.3) for _ in range(3)]
            ys, xs = np.mgrid[0:side, 0:side] - side / 2 + 0.5
            round_ = np.arctan2(ys, xs)
            edge = 0.72 + sum(0.13 * np.sin(round_ * (3 + 2 * k) + wave[k]) for k in range(3))
            inside = np.hypot(xs, ys) < side / 2 * edge
            mask = np.where((np.asarray(leaf)[:, :, 3] > 110) & inside, 255, 0).astype("uint8")
            return leaf.convert("RGB"), Image.fromarray(mask)

    kinds = [(150, 112, 0.93, poplar, 70), (470, 100, 0.95, poplar, 70), (780, 120, 0.92, poplar, 74),
             (1190, 215, 0.80, lime, 84), (1730, 275, 0.84, lime, 100)]
    for middle, wide, foot, shape, boughs in kinds:
        draw = ImageDraw.Draw(made)
        draw.polygon([(middle - 11, 1022), (middle + 11, 1022), (middle + 4, 420), (middle - 4, 420)],
                     fill=(62, 48, 34, 255))
        slim = shape is poplar
        for k in range(boughs):
            # From the back to the front, each bough a heap of leaves with a light and a dark side.
            depth = k / boughs
            v = pick.random() ** 0.9
            reach = wide * shape(v)
            x = pick.uniform(-1.0, 1.0) * reach * (0.95 - 0.25 * depth)
            cx, cy = middle + x, 26 + v * (foot * 1010 - 30)
            size = (pick.uniform(26, 40) if slim else pick.uniform(44, 74)) * (0.55 + 0.45 * shape(v))
            tall = 1.9 if slim else 0.72
            for n in range(int(size * (2.1 if slim else 2.4))):
                a, r = pick.uniform(0, 6.283), math.sqrt(pick.random()) * (1.0 + 0.25 * pick.random())
                ox, oy = r * math.cos(a) * size, r * math.sin(a) * size * tall
                leaf, mask = twig(pick.randint(18, 34))
                # The sun comes over the left shoulder of whoever looks.
                lit = 0.62 - 0.30 * ox / size - 0.36 * oy / (size * tall)
                lit = (0.30 + 0.70 * depth) * max(0.16, lit) * (1.0 - 0.18 * x / max(reach, 1.0))
                shade = lit * pick.uniform(0.8, 1.25) * 1.55
                r_, g_, b_ = leaf.split()
                leaf = Image.merge("RGB", (r_.point(lambda c: min(255, int(c * shade * 1.10))),
                                           g_.point(lambda c: min(255, int(c * shade))),
                                           b_.point(lambda c: min(255, int(c * (0.10 + 0.95 * shade))))))
                at = (int(cx + ox - mask.width / 2), int(cy + oy - mask.height / 2))
                made.paste(leaf.convert("RGBA"), at, mask)
    # What nobody sees has the colour of the leaves next to it, or there is a rim round them from afar.
    a = np.asarray(made).copy()
    near = np.asarray(Image.fromarray(a[:, :, :3]).filter(ImageFilter.GaussianBlur(6)))
    a[a[:, :, 3] == 0, :3] = near[a[:, :, 3] == 0]
    Image.fromarray(a).save(HERE / "trees.png", optimize=True)


def sprigs() -> None:
    """Four sprigs that the shears have missed, side by side, each up from the middle of its foot."""
    bush = Image.open(ASSETS / "greenhouse/bush.png").convert("RGBA")
    bush = bush.resize((bush.width * 3 // 5, bush.height * 3 // 5), Image.LANCZOS)
    alpha = np.asarray(bush)[:, :, 3]
    pick = random.Random(41)
    made = Image.new("RGBA", (1024, 256), (46, 66, 24, 0))
    for k in range(4):
        for _ in range(26):
            v = pick.random()
            side = pick.randint(34, 60)
            while True:
                sx, sy = pick.randint(0, bush.width - side), pick.randint(8, int(bush.height * 0.7) - side)
                if alpha[sy:sy + side, sx:sx + side].mean() > 130:
                    break
            leaf = bush.crop((sx, sy, sx + side, sy + side)).rotate(pick.uniform(0, 360))
            ys, xs = np.mgrid[0:side, 0:side] - side / 2 + 0.5
            edge = 0.70 + 0.22 * np.sin(np.arctan2(ys, xs) * 5 + pick.uniform(0, 6.3))
            mask = (np.asarray(leaf)[:, :, 3] > 110) & (np.hypot(xs, ys) < side / 2 * edge)
            x = k * 256 + 128 + pick.gauss(0, 1) * (14 + 40 * math.sin(math.pi * min(1, v * 0.9 + 0.1)))
            x = min(k * 256 + 220, max(k * 256 + 36, x))
            shade = (0.75 + 0.5 * v) * pick.uniform(0.85, 1.2)
            leaf = leaf.convert("RGB").point(lambda c: min(255, int(c * shade)))
            made.paste(leaf.convert("RGBA"), (int(x - side / 2), int(256 - 36 - v * 180 - side / 2)),
                       Image.fromarray((mask * 255).astype("uint8")))
    a = np.asarray(made).copy()
    near = np.asarray(Image.fromarray(a[:, :, :3]).filter(ImageFilter.GaussianBlur(6)))
    a[a[:, :, 3] == 0, :3] = near[a[:, :, 3] == 0]
    Image.fromarray(a).save(HERE / "sprigs.png", optimize=True)


if __name__ == "__main__":
    hedge()
    planks()
    ground()
    turf()
    trees()
    sprigs()
