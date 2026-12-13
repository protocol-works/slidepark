"""Draws the hillside's vegetation: leaf sprays and boughs, meadow plants, whole distant trees
and the tree line of the far ridges.

    python3 assets/links/tools/veg_textures.py assets/links [leaf meadow far treeline forest bark gravel]

Everything is drawn leaf by leaf and blade by blade from seeded random numbers; nothing is
downloaded. Colour is spread under the transparent parts of every image so that filtering never
pulls a dark fringe into an edge. Needs Pillow, numpy and scipy.
"""
import colorsys
import math
import os
import sys

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt, gaussian_filter

OUT = sys.argv[1] if len(sys.argv) > 1 else "assets/links"
ARGS = sys.argv[2:]
SS = 3  # supersampling of every drawing


def want(name):
    return not ARGS or name in ARGS


def hsv(h, s, v):
    r, g, b = colorsys.hsv_to_rgb(h % 1.0, min(max(s, 0), 1), min(max(v, 0), 1))
    return (int(r * 255), int(g * 255), int(b * 255))


def shade(c, k):
    return tuple(int(min(max(v * k, 0), 255)) for v in c)


def blend(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


class Canvas:
    """An RGBA drawing `w` by `h` pixels, drawn `SS` times larger and reduced on `image()`."""

    def __init__(self, w, h):
        self.w, self.h = w, h
        self.im = Image.new("RGBA", (w * SS, h * SS), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.im)

    def poly(self, pts, colour, alpha=255):
        self.d.polygon([(x * SS, y * SS) for x, y in pts], fill=colour + (alpha,))

    def line(self, pts, colour, width):
        self.d.line([(x * SS, y * SS) for x, y in pts], fill=colour + (255,), width=max(1, int(round(width * SS))), joint="curve")

    def dot(self, x, y, r, colour):
        self.d.ellipse([(x - r) * SS, (y - r) * SS, (x + r) * SS, (y + r) * SS], fill=colour + (255,))

    def image(self):
        return self.im.resize((self.w, self.h), Image.BOX)


def bleed(im):
    """Spreads the colour of the nearest drawn pixel under everything transparent."""
    a = np.asarray(im).copy()
    solid = a[..., 3] > 24
    if not solid.any():
        return im
    _, (iy, ix) = distance_transform_edt(~solid, return_indices=True)
    a[..., :3] = a[iy, ix, :3]
    return Image.fromarray(a)


def grain(im, seed, amount=0.1, scale=1.2):
    """Mottles the colour a little so no leaf is a flat fill."""
    a = np.asarray(im).astype(np.float32)
    rng = np.random.default_rng(seed)
    n = gaussian_filter(rng.normal(0, 1, a.shape[:2]), scale)
    n = n / (np.abs(n).max() + 1e-6)
    a[..., :3] = np.clip(a[..., :3] * (1 + amount * n[..., None] * 3), 0, 255)
    return Image.fromarray(a.astype(np.uint8))


# ---------------------------------------------------------------- leaves


def outline(kind, n=26):
    """Half-widths of a leaf along its length: `[(t, w)]`, `t` from stalk to tip."""
    pts = []
    for i in range(n + 1):
        t = i / n
        if kind == "oak":
            env = math.sin(math.pi * t ** 0.8) ** 0.6 * (0.55 + 0.6 * t) * (1.0 if t < 0.93 else (1 - t) / 0.07)
            lobes = 0.58 + 0.42 * abs(math.sin(math.pi * 4.5 * t)) ** 0.8
            w = 0.36 * env * lobes
        elif kind == "birch":
            # Rhombic, widest a third of the way up, drawn out to a point, finely toothed.
            w = 0.4 * (t / 0.32 if t < 0.32 else ((1 - t) / 0.68) ** 0.85) ** 0.9
            w *= 1 + 0.07 * math.sin(t * 60)
        elif kind == "hawthorn":
            env = math.sin(math.pi * t ** 0.7) ** 0.7
            w = 0.42 * env * (0.5 + 0.5 * abs(math.sin(math.pi * 3.5 * t + 0.4)) ** 0.6)
        elif kind == "bramble":
            w = 0.34 * math.sin(math.pi * t ** 0.75) ** 0.75 * (1 + 0.1 * math.sin(t * 46))
        else:  # plain ovate
            w = 0.3 * math.sin(math.pi * t ** 0.8) ** 0.8
        pts.append((t, max(w, 0.0)))
    return pts


OUTLINES = {k: outline(k) for k in ("oak", "birch", "hawthorn", "bramble", "ovate")}


def leaf(cv, x, y, angle, length, kind, colour, curl=0.0):
    """One leaf from its stalk at `(x, y)` pointing along `angle` (radians, 0 is up)."""
    ax, ay = math.sin(angle), -math.cos(angle)
    px, py = ay, -ax

    def at(t, w):
        bend = curl * (t * t) * length
        return (x + ax * t * length + px * (w * length + bend), y + ay * t * length + py * (w * length + bend))

    o = OUTLINES[kind]
    left = [at(t, w) for t, w in o]
    right = [at(t, -w) for t, w in o]
    mid = [at(t, 0) for t, _ in o]
    cv.poly(left + right[::-1], colour)
    # One half lies in its own shade: the leaf is folded along the midrib.
    cv.poly(mid + right[::-1], shade(colour, 0.8))
    vein = shade(colour, 1.28)
    cv.line(mid, vein, max(0.35, length * 0.022))
    if length > 16:
        for k in range(2, len(o) - 3, 4 if kind == "oak" else 3):
            t, w = o[k]
            for s in (1, -1):
                cv.line([at(t, 0), at(min(t + 0.13, 1), s * w * 0.85)], shade(colour, 1.13), max(0.3, length * 0.01))


def leaf_colour(rng, palette, depth):
    """A leaf's colour: `depth` 0 is deep inside the spray, 1 on top of it."""
    h, s, v = palette["hsv"]
    turn = rng.random() < palette.get("turn", 0.0)
    if turn:
        h, s, v = palette["turned"]
    h += rng.normal(0, palette.get("dh", 0.012))
    s += rng.normal(0, 0.06)
    v *= (0.5 + 0.62 * depth) * (1 + rng.normal(0, 0.07))
    # Leaves on top are thinner to the light: yellower.
    h -= 0.015 * depth
    return hsv(h, s, v)


def twig_path(rng, x0, y0, angle, length, steps, wobble, droop=0.0):
    pts = [(x0, y0)]
    a = angle
    for i in range(steps):
        a += rng.normal(0, wobble) + droop * (1 if math.sin(a) >= 0 else -1) * (i / steps)
        x0 += math.sin(a) * length / steps
        y0 -= math.cos(a) * length / steps
        pts.append((x0, y0))
    return pts


def along(pts, t):
    f = t * (len(pts) - 1)
    i = min(int(f), len(pts) - 2)
    u = f - i
    (ax, ay), (bx, by) = pts[i], pts[i + 1]
    return ax + (bx - ax) * u, ay + (by - ay) * u, math.atan2(bx - ax, -(by - ay))


def spray(cell, seed, kind, palette, leaf_len, density=1.0, droop=0.0, berries=None, bare=0.0):
    """A leafy branch end growing up from the bottom centre of a `cell`-pixel square."""
    rng = np.random.default_rng(seed)
    cv = Canvas(cell, cell)
    wood = palette.get("wood", (58, 46, 34))
    main = twig_path(rng, cell * 0.5, cell * 0.99, rng.normal(0, 0.06), cell * 0.8, 9, 0.09)
    twigs = [(main, 3.6)]
    for i in range(int(9 * density)):
        t = 0.06 + 0.9 * (i + rng.random() * 0.6) / (9 * density)
        x, y, a = along(main, t)
        side = 1 if i % 2 == 0 else -1
        ang = a + side * (0.6 + 0.55 * rng.random())
        ln = min(cell * (0.5 - 0.26 * t) * (0.75 + 0.5 * rng.random()), (cell * 0.47 - abs(x - cell * 0.5)) / max(abs(math.sin(ang)), 0.3))
        sub = twig_path(rng, x, y, ang, ln, 6, 0.13, droop)
        twigs.append((sub, 2.2))
        if rng.random() < 0.75:
            x2, y2, a2 = along(sub, 0.35 + 0.4 * rng.random())
            twigs.append((twig_path(rng, x2, y2, a2 - side * (0.5 + 0.4 * rng.random()), ln * 0.55, 4, 0.15, droop), 1.5))
    for pts, width in twigs:
        for i in range(len(pts) - 1):
            cv.line(pts[i:i + 2], shade(wood, 0.8 + 0.3 * rng.random()), width * (1 - 0.6 * i / len(pts)))
    leaves = []
    for pts, width in twigs:
        nodes = int((6 + 5 * rng.random()) * density * (1.6 if width < 3 else 1.0))
        for j in range(nodes):
            t = (0.3 if width > 3 else 0.12) + 0.8 * (j + rng.random()) / nodes
            t = min(t, 1.0)
            if rng.random() < bare:
                continue
            x, y, a = along(pts, t)
            side = 1 if j % 2 == 0 else -1
            ang = a + side * (0.5 + 0.7 * rng.random()) + rng.normal(0, 0.15)
            ln = leaf_len * (0.7 + 0.5 * rng.random())
            leaves.append((rng.random(), x, y, ang, ln))
        # A cluster at the tip.
        x, y, a = pts[-1][0], pts[-1][1], along(pts, 1.0)[2]
        for j in range(int(4 * density)):
            if rng.random() < bare:
                continue
            leaves.append((0.5 + 0.5 * rng.random(), x, y, a + rng.normal(0, 0.8), leaf_len * (0.8 + 0.4 * rng.random())))
    leaves.sort(key=lambda l: l[0])
    for depth, x, y, ang, ln in leaves:
        tx, ty = x + math.sin(ang) * ln, y - math.cos(ang) * ln
        m = ln * 0.3 + 3
        if not (m < tx < cell - m and m < ty < cell - m and m < x < cell - m):
            continue
        leaf(cv, x, y, ang, ln, kind, leaf_colour(rng, palette, depth), rng.normal(0, 0.05))
    if berries:
        for pts, _ in twigs[1:]:
            if rng.random() < 0.6:
                x, y, _ = along(pts, 0.5 + 0.5 * rng.random())
                for _ in range(rng.integers(3, 8)):
                    cv.dot(x + rng.normal(0, 5), y + rng.normal(0, 5) + 4, 2.1, shade(berries, 0.8 + 0.4 * rng.random()))
    return cv.image()


def needles(cv, rng, pts, length, colour, density):
    """Needles along a twig, swept forward, longer and denser towards the tip."""
    n = int(len(pts) * 16 * density)
    for i in range(n):
        t = (i + rng.random()) / n
        x, y, a = along(pts, t)
        for side in (1, -1):
            ang = a + side * (0.35 + 0.75 * rng.random())
            ln = length * (0.55 + 0.6 * t) * (0.7 + 0.5 * rng.random())
            c = shade(colour, 0.5 + 0.75 * rng.random() ** 1.4)
            cv.line([(x, y), (x + math.sin(ang) * ln, y - math.cos(ang) * ln)], c, 0.62)


def bough(cell, seed, palette, density=1.0):
    """A pine bough: tufts of long needles on the last year or two of growth."""
    rng = np.random.default_rng(seed)
    cv = Canvas(cell, cell)
    wood = (74, 50, 36)
    green = hsv(*palette["hsv"])
    main = twig_path(rng, cell * 0.5, cell * 0.99, rng.normal(0, 0.06), cell * 0.72, 8, 0.08)
    twigs = [main]
    for i in range(int(8 * density)):
        t = 0.18 + 0.78 * (i + 0.5 * rng.random()) / (8 * density)
        x, y, a = along(main, t)
        side = 1 if i % 2 == 0 else -1
        ln = cell * (0.4 - 0.2 * t) * (0.8 + 0.4 * rng.random())
        sub = twig_path(rng, x, y, a + side * (0.6 + 0.35 * rng.random()), ln, 5, 0.1)
        twigs.append(sub)
        if rng.random() < 0.8:
            x2, y2, a2 = along(sub, 0.4 + 0.3 * rng.random())
            twigs.append(twig_path(rng, x2, y2, a2 + side * (0.4 + 0.4 * rng.random()), ln * 0.5, 4, 0.1))
            twigs.append(twig_path(rng, x2, y2, a2 - side * (0.4 + 0.4 * rng.random()), ln * 0.45, 4, 0.1))
    for pts in twigs:
        cv.line(pts, shade(wood, 0.8 + 0.3 * rng.random()), 2.6)
    order = list(range(len(twigs)))
    rng.shuffle(order)
    for k, i in enumerate(order):
        c = shade(green, 0.72 + 0.4 * k / len(order))
        needles(cv, rng, twigs[i], cell * 0.075, c, density)
        # The candle at the tip: a paler tuft.
        x, y, a = along(twigs[i], 1.0)
        for _ in range(26):
            ang = a + rng.normal(0, 0.55)
            ln = cell * 0.085 * (0.6 + 0.5 * rng.random())
            cv.line([(x, y), (x + math.sin(ang) * ln, y - math.cos(ang) * ln)], shade(c, 0.9 + 0.5 * rng.random()), 0.62)
    return cv.image()


def clump(cell, seed, kind, palette, leaf_len, count):
    """A whole bough of the crown seen from outside: hundreds of leaves, dark within and
    towards the bottom, bright on top, with a ragged edge."""
    rng = np.random.default_rng(seed)
    cv = Canvas(cell, cell)
    c = cell * 0.5
    lobes = []
    for k in range(11):
        a = k / 11 * math.tau + rng.normal(0, 0.3)
        r = cell * (0.17 + 0.13 * rng.random())
        lr = cell * (0.11 + 0.08 * rng.random())
        lobes.append((c + math.cos(a) * r * 1.05, c + math.sin(a) * r * 0.9, min(lr, cell * 0.47 - r)))
    lobes.append((c, c * 1.03, cell * 0.24))
    heart = hsv(palette["hsv"][0] + 0.02, palette["hsv"][1], palette["hsv"][2] * 0.3)
    for lx, ly, lr in lobes:
        for _ in range(40):
            a, r = rng.random() * math.tau, lr * 0.78 * math.sqrt(rng.random())
            cv.dot(lx + r * math.cos(a), ly + r * math.sin(a), lr * (0.1 + 0.12 * rng.random()), shade(heart, 0.7 + 0.6 * rng.random()))
    leaves = []
    for _ in range(count):
        lx, ly, lr = lobes[rng.integers(len(lobes))]
        r = lr * math.sqrt(rng.random())
        a = rng.random() * math.tau
        x, y = lx + r * math.cos(a), ly + r * math.sin(a)
        if not (leaf_len < x < cell - leaf_len and leaf_len < y < cell - leaf_len):
            continue
        # Deep leaves first; height in the lobe and in the cell both lift a leaf to the light.
        depth = 0.55 * (1 - (ly - y + lr) / (2 * lr)) + 0.45 * rng.random()
        depth = 1 - depth
        top = 0.75 + 0.5 * (1 - y / cell)
        leaves.append((depth, x, y, rng.normal(0, 1.3) + (x - lx) / lr * 0.9, top))
    leaves.sort(key=lambda l: l[0])
    for depth, x, y, ang, top in leaves:
        col = shade(leaf_colour(rng, palette, depth ** 1.5), top)
        if kind == "needle":
            for _ in range(22):
                a2 = ang + rng.normal(0, 0.7)
                ln = leaf_len * (0.7 + 0.6 * rng.random())
                cv.line([(x, y), (x + math.sin(a2) * ln, y - math.cos(a2) * ln)], shade(col, 0.8 + 0.4 * rng.random()), 0.6)
        else:
            leaf(cv, x, y, ang, leaf_len * (0.7 + 0.6 * rng.random()), kind, col)
    return cv.image()


def bark(w, h, seed, kind):
    """A strip of bark that repeats down its length."""
    rng = np.random.default_rng(seed)
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    if kind == "birch":
        base = np.full((h, w), 0.86, np.float32)
        base += 0.05 * gaussian_filter(rng.normal(0, 1, (h, w)), (2, 14), mode="wrap")
        col = np.stack([base * 236, base * 232, base * 220], -1)
        # Lenticels: short dark dashes across the stem, and black scars where boughs were.
        dashes = gaussian_filter((rng.random((h, w)) > 0.9965).astype(np.float32), (0.7, 7), mode="wrap")
        scars = gaussian_filter((rng.random((h, w)) > 0.99994).astype(np.float32), (9, 16), mode="wrap")
        dark = np.clip(dashes * 26 + scars * 420, 0, 1)[..., None]
        col = col * (1 - dark) + np.array([34, 30, 28]) * dark
    else:
        # Ridges running up the stem, broken into plates.
        n = gaussian_filter(rng.normal(0, 1, (h, w)), (26, 2.2), mode="wrap")
        n += 0.5 * gaussian_filter(rng.normal(0, 1, (h, w)), (5, 1.2), mode="wrap")
        n = (n - n.min()) / (n.max() - n.min())
        ridge = np.clip((n - 0.38) * 3.2, 0, 1)
        lo, hi = ((44, 32, 26), (128, 104, 84)) if kind == "oak" else ((66, 36, 26), (168, 108, 76))
        col = np.array(lo) + (np.array(hi) - np.array(lo)) * ridge[..., None]
        moss = np.clip(gaussian_filter(rng.normal(0, 1, (h, w)), 18, mode="wrap") * 22 - 0.5, 0, 1) * (0.7 if kind == "oak" else 0.15)
        col = col * (1 - moss[..., None]) + np.array([70, 92, 40]) * moss[..., None] * (0.6 + 0.4 * ridge[..., None])
    out = np.dstack([np.clip(col, 0, 255), np.full((h, w), 255.0)]).astype(np.uint8)
    return Image.fromarray(out)


OAK = {"hsv": (0.235, 0.62, 0.50), "turn": 0.07, "turned": (0.13, 0.7, 0.62), "wood": (60, 48, 36)}
BIRCH = {"hsv": (0.225, 0.60, 0.58), "turn": 0.07, "turned": (0.145, 0.78, 0.8), "wood": (52, 38, 32), "dh": 0.016}
PINE = {"hsv": (0.30, 0.5, 0.36)}
HAW = {"hsv": (0.25, 0.6, 0.44), "turn": 0.05, "turned": (0.07, 0.7, 0.5), "wood": (50, 40, 34)}
BRAMBLE = {"hsv": (0.27, 0.55, 0.40), "turn": 0.16, "turned": (0.02, 0.6, 0.42), "wood": (86, 44, 50)}
DEAD = {"hsv": (0.09, 0.5, 0.42), "turn": 0.3, "turned": (0.12, 0.45, 0.55), "wood": (70, 62, 54), "dh": 0.02}

CELL = 512


def leaf_atlas():
    """Five columns by four rows of 512 px cells. Rows: oak, birch, pine, thorn. Columns: three
    branch ends, a section of the crown, and a strip of that tree's bark (the last row: dead
    wood)."""
    atlas = Image.new("RGBA", (CELL * 5, CELL * 4), (0, 0, 0, 0))
    rows = [
        [spray(CELL, 11, "oak", OAK, 62), spray(CELL, 12, "oak", OAK, 58, 1.15), spray(CELL, 13, "oak", OAK, 66, 0.8, bare=0.15),
         None, bark(CELL, CELL, 15, "oak")],
        [spray(CELL, 21, "birch", BIRCH, 30, 1.5, droop=0.05), spray(CELL, 22, "birch", BIRCH, 28, 1.7, droop=0.08),
         spray(CELL, 23, "birch", BIRCH, 32, 1.2, droop=0.03, bare=0.1), None, bark(CELL, CELL, 25, "birch")],
        [bough(CELL, 31, PINE), bough(CELL, 32, PINE, 1.2), bough(CELL, 33, PINE, 0.8),
         None, bark(CELL, CELL, 35, "pine")],
        [spray(CELL, 41, "hawthorn", HAW, 26, 1.7, berries=(150, 26, 22)), spray(CELL, 42, "hawthorn", HAW, 24, 1.9, berries=(140, 30, 24)),
         spray(CELL, 43, "bramble", BRAMBLE, 44, 1.0, berries=(40, 20, 44)), None,
         spray(CELL, 45, "ovate", DEAD, 30, 0.8, bare=0.8)],
    ]
    for r, row in enumerate(rows):
        row[3] = canopy(CELL, 14 + 10 * r, row[:2] if r == 3 else row[:3])
        for c, im in enumerate(row):
            atlas.paste(bleed(grain(im, 100 + r * 10 + c)), (c * CELL, r * CELL))
    atlas.save(os.path.join(OUT, "veg_leaf_atlas.png"), optimize=True)



# ---------------------------------------------------------------- meadow


def blade(cv, rng, x, base_y, height, lean, width, c0, c1):
    """One grass blade: a tapering curve from the ground, darker at the foot."""
    tipx = x + lean * height
    cx = x + lean * height * 0.25
    n = 9
    left, right = [], []
    for i in range(n + 1):
        t = i / n
        bx = (1 - t) ** 2 * x + 2 * (1 - t) * t * cx + t * t * tipx
        by = base_y - height * (t - 0.18 * abs(lean) * t * t)
        w = width * (1 - t) ** 0.7 * 0.5
        left.append((bx - w, by))
        right.append((bx + w, by))
    # Two tones along the blade.
    half = n // 2
    cv.poly(left[:half + 2] + right[:half + 2][::-1], c0)
    cv.poly(left[half:] + right[half:][::-1], c1)
    return tipx, base_y - height * (1 - 0.18 * abs(lean))


def panicle(cv, rng, x, y, size, colour):
    """A grass seed head: spikelets on short side branches."""
    for i in range(int(7 + 6 * rng.random())):
        t = i / 12
        yy = y + size * t
        for s in (-1, 1):
            if rng.random() < 0.8:
                ln = size * (0.12 + 0.3 * t) * (0.6 + 0.6 * rng.random())
                ex, ey = x + s * ln, yy - ln * 0.5
                cv.line([(x, yy), (ex, ey)], shade(colour, 0.85), 0.5)
                cv.dot(ex, ey, 1.0 + 0.7 * rng.random(), shade(colour, 0.95 + 0.25 * rng.random()))
    cv.line([(x, y), (x, y + size)], colour, 0.7)


def flower(cv, rng, x, y, kind):
    if kind == "daisy":
        r = 6 + 2 * rng.random()
        for k in range(11):
            a = k / 11 * math.tau
            cv.dot(x + math.cos(a) * r * 0.62, y + math.sin(a) * r * 0.4, r * 0.3, shade((236, 234, 222), 0.9 + 0.1 * rng.random()))
        cv.dot(x, y, r * 0.3, (214, 170, 40))
    elif kind == "buttercup":
        r = 4 + 1.5 * rng.random()
        for k in range(5):
            a = k / 5 * math.tau + 0.3
            cv.dot(x + math.cos(a) * r * 0.5, y + math.sin(a) * r * 0.35, r * 0.45, shade((228, 190, 30), 0.9 + 0.15 * rng.random()))
    elif kind == "knapweed":
        for k in range(16):
            a = -math.pi * rng.random()
            cv.line([(x, y), (x + math.cos(a) * 7, y + math.sin(a) * 6)], shade((150, 74, 150), 0.8 + 0.4 * rng.random()), 0.9)
        cv.dot(x, y + 2, 3, (70, 60, 40))
    else:  # clover
        for _ in range(12):
            cv.dot(x + rng.normal(0, 2.2), y + rng.normal(0, 2.0), 1.6, shade((196, 120, 150), 0.85 + 0.3 * rng.random()))


def grass(cell, seed, height, count, hue, dry, heads=0.0, flowers=(), spread=0.42, flower_rate=0.16):
    """A clump of many thin blades. `height` is the tallest blade as a fraction of the cell;
    `dry` is how much of it has bleached to straw."""
    rng = np.random.default_rng(seed)
    cv = Canvas(cell, cell)
    blades = []
    for _ in range(count):
        # Blades crowd the middle of the clump and lean out of it.
        off = rng.normal(0, 0.5)
        x = cell * (0.5 + spread * math.tanh(off))
        h = cell * height * (0.35 + 0.65 * rng.random() ** 0.8) * (1 - 0.25 * abs(math.tanh(off)))
        lean = 0.22 * off + rng.normal(0, 0.12)
        blades.append((rng.random(), x, h, lean))
    blades.sort(key=lambda b: b[0])
    tops = []
    for depth, x, h, lean in blades:
        straw = rng.random() < dry
        if straw:
            c1 = hsv(0.122 + rng.normal(0, 0.012), 0.5 + rng.normal(0, 0.05), (0.4 + 0.26 * depth))
        else:
            c1 = hsv(hue + rng.normal(0, 0.014), 0.6 + rng.normal(0, 0.06), (0.3 + 0.34 * depth))
        c0 = shade(blend(c1, hsv(hue, 0.6, 0.3), 0.5), 0.62)
        w = 2.4 + 2.2 * rng.random() + (0.8 if not straw else 0)
        top = blade(cv, rng, x, cell + 2, h, lean, w, c0, c1)
        if h > cell * height * 0.55:
            tops.append((top, c1, straw))
    for (tx, ty), c1, straw in tops:
        r = rng.random()
        if r < heads:
            col = hsv(0.115 + rng.normal(0, 0.01), 0.42, 0.6 + 0.14 * rng.random())
            panicle(cv, rng, tx, max(ty, 6), cell * (0.1 + 0.07 * rng.random()), col)
        elif flowers and r < heads + flower_rate:
            flower(cv, rng, tx, max(ty + 2, 8), flowers[rng.integers(len(flowers))])
    return cv.image()


def bracken(cell, seed):
    """Bracken: two or three arching fronds, each a triangle of toothed pinnae."""
    rng = np.random.default_rng(seed)
    cv = Canvas(cell, cell)
    for f in range(3):
        base = (cell * (0.5 + 0.1 * (f - 1)), cell * 1.0)
        lean = (f - 1) * 0.55 + rng.normal(0, 0.1)
        stalk = twig_path(rng, base[0], base[1], lean * 0.5, cell * (0.92 - 0.1 * abs(f - 1)), 12, 0.03, 0.06 * (1 if lean >= 0 else -1) if False else 0.0)
        # Arch the stalk over.
        stalk = [(x + lean * cell * 0.3 * (i / 12) ** 2, y + cell * 0.12 * (i / 12) ** 3) for i, (x, y) in enumerate(stalk)]
        bronze = rng.random() < 0.3
        green = hsv(0.26 + rng.normal(0, 0.012), 0.62, 0.42 + 0.14 * f / 2) if not bronze else hsv(0.09, 0.6, 0.5)
        cv.line(stalk, shade(green, 0.7), 2.4)
        n = 15
        for i in range(n):
            t = 0.3 + 0.7 * i / n
            x, y, a = along(stalk, t)
            for s in (1, -1):
                ln = cell * 0.3 * (1 - (t - 0.3) / 0.72) ** 0.8 * (0.85 + 0.3 * rng.random())
                ang = a + s * (1.2 + 0.2 * rng.random())
                ex, ey = x + math.sin(ang) * ln, y - math.cos(ang) * ln + ln * 0.18
                col = shade(green, 0.75 + 0.5 * rng.random())
                # Pinnules along the pinna.
                m = max(4, int(ln / 6))
                for k in range(m):
                    u = (k + 0.5) / m
                    px, py = x + (ex - x) * u, y + (ey - y) * u
                    pl = ln * 0.2 * (1 - u) + 3
                    for s2 in (1, -1):
                        a2 = ang + s2 * 1.25
                        leaf(cv, px, py, a2, pl, "ovate", shade(col, 0.85 + 0.3 * rng.random()))
                cv.line([(x, y), (ex, ey)], shade(col, 0.7), 0.8)
    return cv.image()


def herb(cell, seed, kind):
    """Nettles and docks: upright stems with opposite pairs of drooping leaves."""
    rng = np.random.default_rng(seed)
    cv = Canvas(cell, cell)
    stems = 9 if kind == "nettle" else 6
    order = []
    for i in range(stems):
        x = cell * (0.16 + 0.68 * (i + rng.random() * 0.8) / stems)
        h = cell * (0.55 + 0.4 * rng.random())
        order.append((rng.random(), x, h))
    order.sort()
    for depth, x, h in order:
        pts = twig_path(rng, x, cell + 2, rng.normal(0, 0.1), h, 8, 0.05)
        green = hsv(0.27 + rng.normal(0, 0.012), 0.6, 0.26 + 0.2 * depth)
        cv.line(pts, shade(green, 0.9), 2.0)
        pairs = 13 if kind == "nettle" else 7
        for j in range(pairs):
            t = 0.12 + 0.86 * j / pairs
            px, py, a = along(pts, t)
            ln = cell * (0.085 if kind == "nettle" else 0.17) * (1.1 - 0.5 * t) * (0.8 + 0.4 * rng.random())
            for s in (1, -1):
                col = shade(green, 0.8 + 0.5 * rng.random())
                if kind == "dock" and rng.random() < 0.25:
                    col = hsv(0.05, 0.6, 0.4)
                leaf(cv, px, py, a + s * (1.25 + 0.35 * rng.random()), ln, "bramble" if kind == "nettle" else "ovate", col, s * 0.12)
        if kind == "dock" and rng.random() < 0.7:
            # A rusty seed spike.
            tx, ty, _ = along(pts, 1.0)
            for _ in range(80):
                cv.dot(tx + rng.normal(0, 4), ty + abs(rng.normal(0, 26)), 1.5, shade((120, 58, 34), 0.7 + 0.6 * rng.random()))
    return cv.image()


def umbels(cell, seed):
    """Cow parsley gone over and a thistle or two: thin stems, flat heads of tiny flowers."""
    rng = np.random.default_rng(seed)
    cv = Canvas(cell, cell)
    for i in range(5):
        x = cell * (0.2 + 0.6 * (i + rng.random() * 0.7) / 5)
        h = cell * (0.6 + 0.36 * rng.random())
        pts = twig_path(rng, x, cell + 2, rng.normal(0, 0.08), h, 8, 0.05)
        green = hsv(0.2 + rng.normal(0, 0.02), 0.45, 0.4 + 0.15 * rng.random())
        cv.line(pts, green, 1.8)
        tips = [along(pts, 1.0)[:2]]
        for j in range(3):
            px, py, a = along(pts, 0.45 + 0.15 * j)
            side = 1 if (i + j) % 2 else -1
            sub = twig_path(rng, px, py, a + side * 0.6, h * (0.32 - 0.05 * j), 5, 0.06)
            cv.line(sub, green, 1.2)
            tips.append(sub[-1])
            for s in (1, -1):
                leaf(cv, px, py, a + s * 1.3, cell * 0.07, "hawthorn", shade(green, 0.8))
        for tx, ty in tips:
            thistle = rng.random() < 0.18
            if thistle:
                cv.dot(tx, ty + 4, 5, (84, 104, 60))
                for _ in range(22):
                    a = -math.pi * rng.random()
                    cv.line([(tx, ty), (tx + math.cos(a) * 8, ty + math.sin(a) * 9)], shade((166, 92, 170), 0.8 + 0.4 * rng.random()), 0.9)
                continue
            r = cell * (0.045 + 0.03 * rng.random())
            pale = (232, 228, 206) if rng.random() < 0.7 else (176, 160, 118)
            for k in range(12):
                a = -math.pi * (k + 0.5) / 12
                ex, ey = tx + math.cos(a) * r, ty + math.sin(a) * r * 0.45
                cv.line([(tx, ty + r * 0.5), (ex, ey)], green, 0.5)
                for _ in range(7):
                    cv.dot(ex + rng.normal(0, 2.2), ey + rng.normal(0, 1.2), 1.1, shade(pale, 0.85 + 0.2 * rng.random()))
    return cv.image()


def litter(cell, seed):
    """Seen from above: fallen leaves, twigs and a little clover, to lie flat on the ground."""
    rng = np.random.default_rng(seed)
    cv = Canvas(cell, cell)
    c = cell * 0.5
    for _ in range(9):
        a, r = rng.random() * math.tau, cell * 0.3 * rng.random()
        x, y = c + r * math.cos(a), c + r * math.sin(a)
        ang = rng.random() * math.tau
        ln = cell * (0.1 + 0.22 * rng.random())
        pts = twig_path(rng, x - math.sin(ang) * ln / 2, y + math.cos(ang) * ln / 2, ang, ln, 5, 0.12)
        cv.line(pts, shade((74, 60, 48), 0.7 + 0.5 * rng.random()), 1.6 + 2 * rng.random())
    for _ in range(170):
        a, r = rng.random() * math.tau, cell * 0.44 * rng.random() ** 0.7
        x, y = c + r * math.cos(a), c + r * math.sin(a)
        kind = ("oak", "birch", "ovate", "hawthorn")[rng.integers(4)]
        col = hsv(0.07 + 0.07 * rng.random(), 0.5 + 0.25 * rng.random(), 0.3 + 0.4 * rng.random())
        if rng.random() < 0.12:
            col = hsv(0.14, 0.7, 0.7)
        leaf(cv, x, y, rng.random() * math.tau, cell * (0.035 + 0.045 * rng.random()), kind, col, rng.normal(0, 0.1))
    return cv.image()


def meadow_atlas():
    """Four columns by two rows of 512 px cells: short grass, long grass in seed, bleached
    grass, grass with flowers; bracken, nettles, umbellifers, litter (seen from above)."""
    cells = [
        grass(CELL, 51, 0.5, 150, 0.25, 0.08, spread=0.44),
        grass(CELL, 52, 0.92, 130, 0.235, 0.3, heads=0.5),
        grass(CELL, 53, 0.96, 110, 0.2, 0.85, heads=0.65, spread=0.38),
        grass(CELL, 54, 0.7, 140, 0.25, 0.15, heads=0.1, flowers=("daisy", "buttercup", "knapweed", "clover", "daisy"), flower_rate=0.5),
        bracken(CELL, 55),
        herb(CELL, 56, "nettle"),
        umbels(CELL, 57),
        litter(CELL, 58),
    ]
    atlas = Image.new("RGBA", (CELL * 4, CELL * 2), (0, 0, 0, 0))
    for i, im in enumerate(cells):
        atlas.paste(bleed(grain(im, 200 + i, 0.06)), (i % 4 * CELL, i // 4 * CELL))
    atlas.save(os.path.join(OUT, "veg_meadow_atlas.png"), optimize=True)


# ---------------------------------------------------------------- whole trees


def tinted(im, k, seed=0):
    a = np.asarray(im).astype(np.float32)
    a[..., :3] = np.clip(a[..., :3] * k, 0, 255)
    return Image.fromarray(a.astype(np.uint8))


def whole_tree(w, h, seed, kind):
    """A whole tree for the far distance: a trunk, limbs reaching into a crown of the
    species' shape, and boughs of leaves hung on them, the far side darker than the near."""
    rng = np.random.default_rng(seed)
    cv = Canvas(w, h)
    # Crown: centre and radii as fractions of the image, how lumpy its edge is, trunk height.
    spec = {
        "oak": dict(stamp=("oak", OAK, 17, 900), size=0.2, bark=(70, 56, 44), c=(0.5, 0.4), r=(0.44, 0.34), lumps=0.22, base=0.36, n=120, flat=0.55),
        "birch": dict(stamp=("birch", BIRCH, 9, 2000), size=0.26, bark=(214, 210, 198), c=(0.5, 0.36), r=(0.3, 0.33), lumps=0.3, base=0.62, n=110, flat=0.9),
        "pine": dict(stamp=("needle", PINE, 14, 1200), size=0.34, bark=(150, 92, 62), c=(0.5, 0.2), r=(0.4, 0.15), lumps=0.35, base=0.74, n=46, flat=0.6),
        "thorn": dict(stamp=("hawthorn", HAW, 9, 2200), size=0.2, bark=(64, 54, 46), c=(0.5, 0.46), r=(0.42, 0.4), lumps=0.25, base=0.3, n=230, flat=0.6),
    }[kind]
    stamp_im = clump(256, seed + 1, *spec["stamp"])
    cx, cy = spec["c"][0] * w, spec["c"][1] * h
    rx, ry = spec["r"][0] * w, spec["r"][1] * h
    phases = rng.random(4) * math.tau

    def edge(a):
        # The crown's radius towards `a`, lumpy, and flatter underneath than on top.
        lump = 1 + spec["lumps"] * (0.5 * math.sin(3 * a + phases[0]) + 0.3 * math.sin(5 * a + phases[1]) + 0.2 * math.sin(9 * a + phases[2]))
        return lump * (spec["flat"] if math.sin(a) > 0 else 1.0) ** abs(math.sin(a))

    points = []
    while len(points) < spec["n"]:
        a = rng.random() * math.tau
        r = rng.random() ** 0.45
        e = edge(a)
        x, y = cx + math.cos(a) * rx * r * e, cy + math.sin(a) * ry * r * e
        points.append((rng.random() * 0.6 + 0.4 * r, x, y))
    if kind == "pine":
        for _ in range(5):
            points.append((rng.random(), cx + rng.normal(0, w * 0.2), h * (0.36 + 0.2 * rng.random())))
    if kind == "birch":
        for _ in range(16):
            points.append((rng.random(), cx + rng.normal(0, w * 0.2), cy + ry * (0.9 + 0.5 * rng.random())))
    points.sort()
    trunk = twig_path(rng, w * 0.5, h * 0.995, rng.normal(0, 0.03), h * spec["base"] if kind != "pine" else h * 0.8, 7, 0.03)
    tw = w * (0.04 if kind == "oak" else 0.05 if kind == "pine" else 0.032)
    limbs = [(trunk, tw)]
    tx, ty = trunk[-1]
    for _, x, y in points[:: 4 if kind != "pine" else 3]:
        fx, fy, _ = along(trunk, 0.6 + 0.4 * rng.random())
        mid = ((fx + x) / 2 + rng.normal(0, w * 0.03), (fy + y) / 2 + h * 0.03)
        limbs.append(([(fx, fy), mid, (x, y)], tw * 0.3))
    size = int(w * spec["size"])
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))

    def stamp(depth, x, y):
        s = int(size * (0.7 + 0.6 * rng.random()))
        x = min(max(x, s * 0.5 + 1), w - s * 0.5 - 1)
        y = min(max(y, s * 0.5 + 1), h - s * 0.5 - 1)
        im = stamp_im.resize((s, s), Image.LANCZOS).rotate(rng.normal(0, 25), Image.BICUBIC)
        k = (0.4 + 0.66 * depth) * (0.7 + 0.55 * (1 - (y - (cy - ry)) / (2.2 * ry)))
        out.alpha_composite(tinted(im, k), (int(x - s / 2), int(y - s / 2)))

    cut = len(points) // 3
    for depth, x, y in points[:cut]:
        stamp(depth, x, y)
    for pts, width in limbs:
        for i in range(len(pts) - 1):
            cv.line(pts[i:i + 2], shade(spec["bark"], 0.85 + 0.1 * rng.random()), max(width * (1 - 0.3 * i / len(pts)), 1.2))
    out.alpha_composite(cv.image())
    for depth, x, y in points[cut:]:
        stamp(depth, x, y)
    return out



def canopy(cell, seed, sprays):
    """A bough a few metres across, seen from outside: several masses of leaves, each a
    rosette of branch ends, some in front and lit, some behind and dark, with sky between
    them and nothing round about its outline."""
    rng = np.random.default_rng(seed)
    out = Image.new("RGBA", (cell, cell), (0, 0, 0, 0))
    size = int(cell * 0.25)
    small = [im.resize((size, size), Image.LANCZOS) for im in sprays]
    masses = []
    while len(masses) < 8:
        x, y = cell * (0.5 + 0.56 * (rng.random(2) - 0.5))
        if all((x - mx) ** 2 + (y - my) ** 2 > (cell * 0.15) ** 2 for _, mx, my in masses):
            masses.append((rng.random(), x, y))
    masses.sort()
    for depth, mx, my in masses:
        reach = cell * (0.045 + 0.04 * rng.random())
        for k in range(11):
            a = k / 11 * math.tau + rng.normal(0, 0.5)
            r = rng.random() * reach
            im = small[rng.integers(len(small))]
            if rng.random() < 0.5:
                im = im.transpose(Image.FLIP_LEFT_RIGHT)
            half = size / 2
            turn = math.degrees(math.atan2(-math.cos(a), -math.sin(a)))
            im = im.rotate(turn, Image.BICUBIC)
            x = mx + math.cos(a) * (r + half * 0.8)
            y = my + math.sin(a) * (r + half * 0.8)
            x = min(max(x, half + 2), cell - half - 2)
            y = min(max(y, half + 2), cell - half - 2)
            light = (0.42 + 0.62 * depth) * (0.75 + 0.35 * rng.random()) * (0.85 + 0.25 * (1 - y / cell))
            out.alpha_composite(tinted(im, light), (int(x - half), int(y - half)))
    return out


def forest():
    """Closed woodland from above, repeating both ways: 32 m of crowns side by side, each lit
    from the low sun's side and dark where it meets its neighbours."""
    rng = np.random.default_rng(55)
    n = 1024
    yy, xx = np.mgrid[0:n, 0:n].astype(np.float32)
    height = np.zeros((n, n), np.float32)
    colour = np.zeros((n, n, 3), np.float32)
    tones = [hsv(0.24, 0.55, 0.36), hsv(0.22, 0.6, 0.4), hsv(0.31, 0.5, 0.24), hsv(0.19, 0.6, 0.42), hsv(0.27, 0.5, 0.3)]
    for _ in range(150):
        cx, cy = rng.random(2) * n
        r = n * (0.045 + 0.05 * rng.random())
        top = 0.55 + 0.45 * rng.random()
        tone = np.array(tones[rng.choice(5, p=[0.3, 0.2, 0.3, 0.08, 0.12])], np.float32) * (0.85 + 0.3 * rng.random())
        dx = (xx - cx + n / 2) % n - n / 2
        dy = (yy - cy + n / 2) % n - n / 2
        d2 = (dx * dx + dy * dy) / (r * r)
        dome = top * np.sqrt(np.clip(1 - d2, 0, 1)) + 0.0001 * (d2 < 1)
        over = dome > height
        height = np.where(over, dome, height)
        colour[over] = tone
    def wrap_noise(sigma, seed):
        g = gaussian_filter(np.random.default_rng(seed).normal(0, 1, (n, n)), sigma, mode="wrap")
        return g / np.abs(g).max()
    # Boughs break every crown into lumps, and leaves roughen the lumps.
    height = height * (1 + 0.3 * wrap_noise(9, 56)) + 0.05 * wrap_noise(2.5, 57)
    gx = np.roll(height, -1, 1) - np.roll(height, 1, 1)
    gy = np.roll(height, -1, 0) - np.roll(height, 1, 0)
    lit = np.clip(0.62 + 20 * (0.66 * gx - 0.751 * gy), 0.36, 1.5)
    gap = np.clip(gaussian_filter(height, 6, mode="wrap") * 2.0 + 0.1, 0.42, 1)
    filled = colour.sum(2) > 0
    colour[~filled] = (30, 40, 24)
    colour = gaussian_filter(colour, (1.2, 1.2, 0), mode="wrap")
    out = colour * (lit * gap * (1 + 0.25 * wrap_noise(1.0, 58)))[..., None]
    out[..., 0] += 26 * np.clip(lit - 0.75, 0, 1)
    out[..., 1] += 16 * np.clip(lit - 0.75, 0, 1)
    Image.fromarray(np.clip(out, 0, 255).astype(np.uint8)).save(os.path.join(OUT, "veg_canopy.jpg"), quality=90)


FAR_CELLS = (("oak", 0, 768), ("birch", 768, 448), ("pine", 1216, 384), ("thorn", 1600, 448))


def far_atlas():
    """Four whole trees side by side, 1024 px tall: oak, birch, pine, thorn."""
    atlas = Image.new("RGBA", (2048, 1024), (0, 0, 0, 0))
    for i, (kind, x, w) in enumerate(FAR_CELLS):
        atlas.paste(bleed(whole_tree(w, 1024, 300 + i * 7, kind)), (x, 0))
    atlas.save(os.path.join(OUT, "veg_far_atlas.png"), optimize=True)
    return atlas


def treeline():
    """The edge of a wood seen from far off, repeating sideways: crowns against the sky above
    a closed wall of leaves."""
    rng = np.random.default_rng(77)
    w, h = 2048, 256
    far = Image.open(os.path.join(OUT, "veg_far_atlas.png"))
    strip = Image.new("RGBA", (w * 2, h), (0, 0, 0, 0))
    trees = []
    for i in range(64):
        kind = rng.choice(4, p=[0.34, 0.14, 0.4, 0.12])
        trees.append((rng.random(), (i + rng.random()) / 64 * w, kind))
    trees.sort()
    for depth, x, kind in trees:
        _, cx, cw = FAR_CELLS[kind]
        th = int(h * (0.62 + 0.36 * rng.random()) * (1.0 if kind != 3 else 0.6))
        tw = int(th * cw / 1024 * 1.2)
        im = far.crop((cx, 0, cx + cw, 1024)).resize((tw, th), Image.LANCZOS)
        im = tinted(im, 0.55 + 0.5 * depth)
        for off in (0, w):
            strip.alpha_composite(im, (int(x - tw / 2) % w + off - (w if int(x - tw / 2) % w + tw > w and off == w else 0) * 0, h - th + 4))
    # Wrap what ran off the right edge back onto the left.
    a = np.asarray(strip).astype(np.float32)
    left, right = a[:, :w], a[:, w:]
    al = right[..., 3:4] / 255
    left[..., :3] = right[..., :3] * al + left[..., :3] * (1 - al)
    left[..., 3] = np.maximum(left[..., 3], right[..., 3])
    # Below the crowns the wood is closed.
    yy = np.linspace(0, 1, h)[:, None]
    wall = np.clip((yy - 0.52) * 5, 0, 1)
    dark = np.array([34, 48, 30], np.float32)
    n = gaussian_filter(rng.normal(0, 1, (h, w)), 3, mode="wrap")
    fill = dark[None, None] * (1 + 0.5 * n[..., None] / (np.abs(n).max()))
    a0 = left[..., 3:4] / 255
    left[..., :3] = left[..., :3] * a0 + fill * (1 - a0)
    left[..., 3] = np.maximum(left[..., 3], wall * 255)
    # From this far the haze has taken the contrast out of it: one dark mass of leaves.
    mean = np.array([52, 66, 40], np.float32)
    left[..., :3] = mean + 0.4 * (left[..., :3] * 0.62 - mean)
    Image.fromarray(np.clip(left, 0, 255).astype(np.uint8)).save(os.path.join(OUT, "veg_treeline.png"), optimize=True)



def bark_atlas():
    """Three kinds of bark side by side (oak, birch, pine), each repeating down its length,
    with a height map for the relief."""
    cols = [bark(512, 1024, 15, "oak"), bark(512, 1024, 25, "birch"), bark(512, 1024, 35, "pine")]
    atlas = Image.new("RGB", (1536, 1024))
    for i, im in enumerate(cols):
        atlas.paste(im.convert("RGB"), (i * 512, 0))
    atlas.save(os.path.join(OUT, "veg_bark_albedo.jpg"), quality=90)
    lum = np.asarray(atlas.convert("L")).astype(np.float32)
    # Birch is smooth: its dark marks are not hollows.
    lum[:, 512:1024] = 128 + (lum[:, 512:1024] - 128) * 0.15
    Image.fromarray(np.clip(gaussian_filter(lum, 0.8), 0, 255).astype(np.uint8)).save(os.path.join(OUT, "veg_bark_height.jpg"), quality=90)


def gravel():
    """An old gravel path, two metres square and repeating: rounded stones trodden into
    earth, moss and a little grass coming through."""
    from scipy.spatial import cKDTree
    rng = np.random.default_rng(91)
    s = 1024
    n = 7000
    pts = rng.random((n, 2)) * s
    tones = rng.random(n)
    hues = rng.random(n)
    tiled = np.concatenate([pts + (dx * s, dy * s) for dx in (-1, 0, 1) for dy in (-1, 0, 1)])
    tree = cKDTree(tiled)
    yy, xx = np.mgrid[0:s, 0:s]
    d, idx = tree.query(np.stack([xx.ravel() + 0.5, yy.ravel() + 0.5], -1), k=2)
    d1, d2 = d[:, 0].reshape(s, s), d[:, 1].reshape(s, s)
    who = (idx[:, 0] % n).reshape(s, s)
    # A stone is the middle of its cell; the rest is the earth it sits in.
    size = 3.2 + 5.5 * tones[who] ** 2
    stone = np.clip((size - d1) / 2.0, 0, 1) * np.clip((d2 - d1) / 3.0, 0, 1) ** 0.5
    dome = np.clip(1 - (d1 / size) ** 2, 0, 1) ** 0.5
    grey = 96 + 90 * tones[who]
    col = np.stack([grey * (1.0 + 0.1 * hues[who]), grey * (0.97 + 0.04 * hues[who]), grey * (0.88 + 0.06 * hues[who])], -1)
    col *= (0.75 + 0.3 * dome)[..., None]

    def wrap_noise(sigma, seed):
        m = gaussian_filter(np.random.default_rng(seed).normal(0, 1, (s, s)), sigma, mode="wrap")
        return m / np.abs(m).max()

    earth = np.array([92, 74, 56], np.float32)[None, None] * (1 + 0.25 * wrap_noise(2, 92)[..., None])
    out = earth * (1 - stone[..., None]) + col * stone[..., None]
    # Silted patches where the stones have sunk, and moss and grass along them.
    silt = np.clip(wrap_noise(46, 93) * 2.2 + 0.1, 0, 1)
    out = out * (1 - 0.75 * silt[..., None]) + earth * 0.9 * 0.75 * silt[..., None]
    green = np.clip(wrap_noise(30, 94) * 2.6 - 0.25, 0, 1) * (0.5 + 0.5 * np.clip(wrap_noise(1.5, 95) * 3, 0, 1))
    moss = np.array([70, 92, 44], np.float32)[None, None] * (1 + 0.3 * wrap_noise(1.2, 96)[..., None])
    out = out * (1 - green[..., None]) + moss * green[..., None]
    Image.fromarray(np.clip(out, 0, 255).astype(np.uint8)).save(os.path.join(OUT, "hill_gravel_albedo.jpg"), quality=90)
    height = 110 + 120 * stone * dome * (1 - 0.7 * silt) + 30 * green
    Image.fromarray(np.clip(gaussian_filter(height, 0.7, mode="wrap"), 0, 255).astype(np.uint8)).save(os.path.join(OUT, "hill_gravel_height.jpg"), quality=90)

if __name__ == "__main__":
    if want("leaf"):
        leaf_atlas()
    if want("meadow"):
        meadow_atlas()
    if want("far"):
        far_atlas()
    if want("treeline"):
        treeline()
    if want("forest"):
        forest()
    if want("bark"):
        bark_atlas()
    if want("gravel"):
        gravel()
