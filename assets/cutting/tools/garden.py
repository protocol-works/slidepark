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
    made = Image.new("RGB", (size, size), (10, 18, 7))
    w, h = bush.size
    alpha = np.asarray(bush)[:, :, 3]
    # Four depth layers: from deep interior shadow cavities out to golden-hour sunlit leaf tips.
    for layer, count, dark, warm in (
        (0, 480, 0.26, 0.94),
        (1, 560, 0.50, 0.98),
        (2, 580, 0.80, 1.03),
        (3, 360, 1.06, 1.10),
    ):
        done = 0
        while done < count:
            side = pick.randint(72, 142) if layer < 3 else pick.randint(58, 108)
            x, y = pick.randint(0, w - side), pick.randint(40, int(h * 0.75) - side)
            if alpha[y:y + side, x:x + side].mean() < 120:
                continue
            twig = bush.crop((x, y, x + side, y + side))
            hole = Image.new("L", (side, side), 0)
            ImageDraw.Draw(hole).ellipse((6, 6, side - 6, side - 6), fill=255)
            hole = hole.filter(ImageFilter.GaussianBlur(5))
            mask = Image.fromarray((np.asarray(twig)[:, :, 3] / 255.0 * np.asarray(hole)).astype("uint8"))
            twig = twig.convert("RGB")
            shade = dark * pick.uniform(0.78, 1.18)
            r_, g_, b_ = twig.split()
            twig = Image.merge("RGB", (
                r_.point(lambda v: min(255, int(v * shade * warm))),
                g_.point(lambda v: min(255, int(v * shade))),
                b_.point(lambda v: min(255, int(v * shade * (2.0 - warm) * 0.94))),
            ))
            turn = pick.uniform(0, 360)
            twig, mask = twig.rotate(turn), mask.rotate(turn)
            mask = mask.point(lambda v: 255 if v > 118 else int(v * 0.6))
            px, py = pick.randint(0, size), pick.randint(0, size)
            for dx in (0, -size):
                for dy in (0, -size):
                    made.paste(twig, (px + dx, py + dy), mask)
            done += 1
    made = ImageEnhance.Contrast(made).enhance(1.08)
    made = ImageEnhance.Color(made).enhance(0.94)
    made.save(HERE / "hedge.jpg", quality=90)


def planks() -> None:
    wood = Image.open(ASSETS / "cinema/newboards_albedo.jpg").convert("RGB")
    w, h = wood.size
    a = np.asarray(wood).astype("float32") / 255.0
    # Where one board ends and the next begins there is a dark line.
    rows = a.mean(axis=(1, 2))
    step = h / 8
    pick = random.Random(5)
    rng = np.random.default_rng(17)
    made = Image.new("RGB", (2048, 1024))
    # Sun-bleached teak / coastal driftwood palette with subtle warm-to-silver plank variation.
    tones = [
        np.array([0.78, 0.70, 0.59], "float32"),
        np.array([0.74, 0.67, 0.58], "float32"),
        np.array([0.76, 0.68, 0.57], "float32"),
        np.array([0.71, 0.65, 0.57], "float32"),
    ]
    order = list(range(8))
    pick.shuffle(order)
    for row, k in enumerate(order):
        top = int(k * step)
        near = range(max(0, top - 12), min(h - 2, top + 12))
        line = min(near, key=lambda y: rows[y])
        low, high = line + 10, min(h, line + int(step) - 10)
        board = a[low:high]
        # Shift horizontally so knots never mirror or stack vertically.
        board = np.roll(board, pick.randint(0, w - 1), axis=1)
        light = board.mean(axis=2, keepdims=True)
        light = light / np.maximum(light.mean(), 1e-3)
        hue = board / np.maximum(board.mean(axis=2, keepdims=True), 1e-3)
        base_tone = tones[row % len(tones)] * pick.uniform(0.94, 1.05)
        out = (light ** 1.32) * base_tone * (0.91 + 0.09 * hue)
        strip = Image.fromarray((np.clip(out, 0, 1) * 255).astype("uint8")).resize((2048, 128), Image.LANCZOS)
        if row % 2:
            strip = strip.transpose(Image.FLIP_LEFT_RIGHT)
        arr = np.asarray(strip).astype("float32") / 255.0
        # Fine longitudinal weathering fibers & subtle water-stain patina.
        fiber = np.asarray(
            Image.fromarray(rng.integers(108, 148, (128, 64), dtype="uint8")).resize((2048, 128), Image.BICUBIC)
        ).astype("float32") / 128.0
        stain = np.asarray(
            Image.fromarray(rng.integers(114, 142, (8, 16), dtype="uint8")).resize((2048, 128), Image.BICUBIC)
        ).astype("float32") / 128.0
        arr *= (0.86 + 0.14 * fiber)[..., None] * (0.92 + 0.08 * stain)[..., None]
        # Subtle bevel shadow along top/bottom edges of each plank.
        ys = np.linspace(0.0, 1.0, 128, dtype="float32")
        bevel = np.clip(np.minimum(ys, 1.0 - ys) / 0.06, 0.0, 1.0)
        arr *= (0.84 + 0.16 * bevel)[:, None, None]
        strip = Image.fromarray((np.clip(arr, 0, 1) * 255).astype("uint8"))
        # Subtle countersunk galvanized deck nails at joist intervals with faint iron-tannin halo.
        draw = ImageDraw.Draw(strip, "RGBA")
        offset = pick.randint(90, 220)
        for nx in range(offset, 2048, 512):
            for ny in (26, 102):
                draw.ellipse((nx - 14, ny - 5, nx + 14, ny + 5), fill=(72, 62, 50, 38))
                draw.ellipse((nx - 4, ny - 4, nx + 4, ny + 4), fill=(64, 58, 52, 165))
                draw.ellipse((nx - 2, ny - 2, nx + 2, ny + 2), fill=(138, 132, 124, 185))
        made.paste(strip, (0, row * 128))
    made.save(HERE / "planks.jpg", quality=92)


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
    base = np.stack([np.full((h, w), v, "float32") for v in (0.245, 0.338, 0.102)], axis=2)
    # Soft, organic park mowing bands modulated by natural turf growth so they never read as rigid stripes.
    lane = (x * 0.86 + z * 0.5) / 1.35 + 0.18 * (noise((h, w), 96, 13) - 0.5)
    stripe = np.sin(lane * math.pi)
    stripe_fade = 0.45 + 0.55 * noise((h, w), 64, 14)
    base *= (1.0 + 0.068 * stripe * stripe_fade)[..., None]
    # Rich multi-scale sunlit meadow / clover / sun-baked dry grass variation.
    lush = noise((h, w), 90, 15)
    base = base * (1.0 - 0.28 * lush[..., None]) + np.array([0.19, 0.31, 0.08], "float32") * (0.28 * lush[..., None])
    patchy = 0.55 * noise((h, w), 66, 1) + 0.30 * noise((h, w), 22, 2) + 0.15 * noise((h, w), 9, 16)
    dry = np.clip((patchy - 0.48) * 2.8, 0, 1)[..., None]
    base = base * (1.0 - 0.58 * dry) + np.array([0.48, 0.41, 0.17], "float32") * (0.58 * dry)
    # Fine grass-tuft micro-texture & subtle sunlit speckle.
    micro = 0.88 + 0.24 * noise((h, w), 6, 3)
    base *= micro[..., None]
    # Worn along the footpaths with slightly irregular dusty edges.
    mask = Image.new("L", (w, h), 0)
    draw = ImageDraw.Draw(mask)
    for way in WAYS:
        points = [((px + 63.0) * scale, -pz * scale) for px, pz in way]
        draw.line(points, fill=195, width=int(2.4 * scale), joint="curve")
    pick = random.Random(11)
    for _ in range(56):
        px, pz = pick.gauss(1, 13), -10 - abs(pick.gauss(6, 9))
        r = pick.uniform(0.35, 1.35) * scale
        cx, cy = (px + 63.0) * scale, -pz * scale
        draw.ellipse((cx - r, cy - r * 0.72, cx + r, cy + r * 0.72), fill=105)
    worn_raw = np.asarray(mask.filter(ImageFilter.GaussianBlur(7))).astype("float32") / 255.0
    worn_edge = np.clip(worn_raw + 0.16 * (noise((h, w), 14, 18) - 0.5) * (worn_raw > 0.05), 0.0, 1.0)[..., None]
    gravel_tone = np.array([0.52, 0.44, 0.27], "float32") * (0.90 + 0.20 * noise((h, w), 5, 19))[..., None]
    base = base * (1.0 - 0.72 * worn_edge) + gravel_tone * (0.72 * worn_edge)
    # Far away it softens into the golden afternoon haze.
    far = np.sqrt((x - 1.0) ** 2 + (z + 2.0) ** 2)
    air = np.clip((far - 24.0) / 36.0, 0, 1)[..., None] ** 1.2 * 0.72
    base = base * (1 - air) + np.array([0.60, 0.62, 0.50], "float32") * air
    Image.fromarray((np.clip(base, 0, 1) * 255).astype("uint8")).save(HERE / "ground.jpg", quality=91)


def turf() -> None:
    grass = Image.open(ASSETS / "greenhouse/grass_albedo.jpg").convert("L").resize((1024, 1024), Image.LANCZOS)
    a = np.asarray(grass).astype("float32")
    calm = np.asarray(grass.filter(ImageFilter.GaussianBlur(90))).astype("float32")
    light = np.clip(a / np.maximum(calm, 1) * 128, 0, 255)
    bend = np.asarray(Image.open(ASSETS / "greenhouse/grass_normal.jpg").convert("RGB").resize((1024, 1024)))
    out = np.dstack([light.astype("uint8"), bend[:, :, 0], bend[:, :, 1]])
    Image.fromarray(out).save(HERE / "turf.jpg", quality=90, subsampling=0)


def paint_trunk(made: Image.Image, middle: int, slim: bool, pick: random.Random) -> None:
    """Paints a shaded, bark-textured cylindrical trunk with subtle root flare and lower branches."""
    w_bot = 13 if slim else 17
    w_top = 4 if slim else 7
    y_top = 380 if slim else 460
    draw = ImageDraw.Draw(made)
    # Subtle lower branches reaching into the crown.
    for _ in range(3 if slim else 5):
        by = pick.randint(y_top + 60, 760)
        side = pick.choice([-1, 1])
        reach = pick.randint(24, 52) if slim else pick.randint(48, 105)
        draw.line(
            [(middle, by), (middle + side * reach, by - pick.randint(35, 85))],
            fill=(56, 44, 32, 255),
            width=pick.randint(4, 7),
        )
    # Cylindrical trunk lit from the left (golden hour) with bark vertical fissures.
    for y in range(y_top, 1023):
        t = (y - y_top) / max(1, 1023 - y_top)
        flare = 1.0 + 0.35 * max(0.0, (t - 0.88) / 0.12) ** 2
        half = (w_top + (w_bot - w_top) * t) * flare
        x0, x1 = int(middle - half), int(middle + half)
        for x in range(x0, x1 + 1):
            u = (x - middle) / max(half, 1.0)  # -1 left (sunlit) to +1 right (shaded)
            cyl = 0.62 - 0.34 * u
            bark = 0.86 + 0.28 * math.sin(x * 0.9 + math.sin(y * 0.04) * 1.6) * math.sin(y * 0.11 + x * 0.2)
            lit = max(0.24, cyl * bark)
            r = min(255, int(92 * lit * 1.08))
            g = min(255, int(72 * lit))
            b = min(255, int(52 * lit * 0.92))
            made.putpixel((x, y), (r, g, b, 255))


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
        return math.sin(math.pi * min(1.0, 0.03 + v * 0.93)) ** 0.58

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

    kinds = [(150, 112, 0.93, poplar, 74), (470, 100, 0.95, poplar, 74), (780, 120, 0.92, poplar, 78),
             (1190, 215, 0.80, lime, 104), (1730, 275, 0.84, lime, 122)]
    for middle, wide, foot, shape, boughs in kinds:
        slim = shape is poplar
        paint_trunk(made, middle, slim, pick)
        for k in range(boughs):
            # From the back to the front, each bough a heap of leaves with a light and a dark side.
            depth = k / boughs
            v = pick.random() ** 0.92
            reach = wide * shape(v)
            x = pick.uniform(-1.0, 1.0) * reach * (0.94 - 0.22 * depth)
            cx, cy = middle + x, 26 + v * (foot * 1010 - 30)
            size = (pick.uniform(26, 40) if slim else pick.uniform(38, 66)) * (0.55 + 0.45 * shape(v))
            tall = 1.9 if slim else pick.uniform(0.76, 1.02)
            for n in range(int(size * (2.1 if slim else 2.2))):
                a, r = pick.uniform(0, 6.283), math.sqrt(pick.random()) * (1.0 + 0.25 * pick.random())
                ox, oy = r * math.cos(a) * size, r * math.sin(a) * size * tall
                leaf, mask = twig(pick.randint(18, 34))
                # The sun comes over the left shoulder of whoever looks.
                lit = 0.62 - 0.30 * ox / size - 0.36 * oy / (size * tall)
                lit = (0.28 + 0.72 * depth) * max(0.16, lit) * (1.0 - 0.18 * x / max(reach, 1.0))
                shade = lit * pick.uniform(0.8, 1.25) * 1.56
                r_, g_, b_ = leaf.split()
                leaf = Image.merge("RGB", (r_.point(lambda c: min(255, int(c * shade * 1.12))),
                                           g_.point(lambda c: min(255, int(c * shade))),
                                           b_.point(lambda c: min(255, int(c * (0.09 + 0.94 * shade))))))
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
