"""Makes every picture of the bathhouse out of numbers: python3 make.py (needs numpy, scipy, Pillow)."""

import os

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as nd

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
rng = np.random.default_rng(1936)


def noise(n, cells, seed, octaves=3):
    """Smooth noise about 0.0 that repeats."""
    r = np.random.default_rng(seed)
    out = np.zeros((n, n))
    k = 1.0
    for o in range(octaves):
        c = cells * 2**o
        if c * 2 > n:
            break
        g = r.standard_normal((c, c))
        out += k * nd.zoom(np.pad(g, 3, mode="wrap"), n / c, order=3, mode="nearest", grid_mode=True)[
            round(3 * n / c) : round(3 * n / c) + n, round(3 * n / c) : round(3 * n / c) + n
        ]
        k *= 0.5
    return out / out.std()


def save(name, a, quality=92):
    a = np.clip(a, 0, 1)
    img = Image.fromarray((a * 255 + 0.5).astype(np.uint8))
    img.save(os.path.join(OUT, name), **({"quality": quality} if name.endswith("jpg") else {}))


def smooth(a, b, x):
    k = np.clip((x - a) / (b - a), 0, 1)
    return k * k * (3 - 2 * k)


def tiles(name, n, count, joint, tints, grout, dome, chips, seed, uneven=0.028, gold=False):
    """`count` tiles to a side: colour, height and roughness with kiln-fired glaze & sanded grout."""
    r = np.random.default_rng(seed)
    y, x = np.mgrid[0:n, 0:n] / n * count
    wob = 0.011
    x = x + wob * noise(n, count, seed + 1, 1) * 0.35
    y = y + wob * noise(n, count, seed + 2, 1) * 0.35
    i, j = np.floor(x).astype(int) % count, np.floor(y).astype(int) % count
    u, v = x - np.floor(x), y - np.floor(y)
    # Distance to the nearest edge of the tile, with round corners.
    a, b = np.minimum(u, 1 - u), np.minimum(v, 1 - v)
    c = 0.075
    d = np.where((a < c) & (b < c), c - np.hypot(c - a, c - b), np.minimum(a, b))
    face = smooth(joint, joint + 0.016, d)
    pick = r.integers(0, len(tints), (count, count))
    tone = np.array(tints)[pick]
    shade = 1 + uneven * r.standard_normal((count, count))
    lean = r.standard_normal((2, count, count)) * 0.42 * uneven
    glaze = noise(n, count * 2, seed + 3, 3)
    micro = noise(n, min(n // 4, count * 8), seed + 9, 2)
    pool = smooth(0.0, 0.14, d)
    # Subtle inner-edge bevel darkening and center vitreous lift.
    rim_dip = 1.0 - 0.075 * (1.0 - pool)
    col = tone[j, i] * shade[j, i][..., None]
    if gold:
        # Hammered gold-leaf micro-facets inside each tessera.
        hammer = noise(n, min(n // 4, count * 6), seed + 10, 3)
        col = col * (rim_dip + 0.055 * hammer + 0.025 * glaze)[..., None]
    else:
        col = col * (0.91 + 0.09 * pool + 0.018 * glaze + 0.008 * micro)[..., None]
    # Fine ceramic crazing hairlines on a subset of large tiles.
    craze = np.abs(noise(n, min(n // 4, count * 5), seed + 4, 2))
    fine = smooth(0.042, 0.0, craze) * (r.random((count, count)) < 0.28)[j, i]
    col = col * (1 - (0.04 if gold else 0.11) * fine)[..., None]
    chip = np.zeros((n, n))
    if chips:
        bad = (r.random((count, count)) < chips)[j, i]
        chip = smooth(0.75, 1.05, noise(n, count * 3, seed + 5, 3) + 1.35 * smooth(0.11, 0.0, d)) * bad * face
        col = col * (1 - chip)[..., None] + np.array([0.58, 0.51, 0.42]) * chip[..., None]
    dirt = noise(n, 6, seed + 6, 5)
    # Sanded cement grout with fine mineral grain and damp crevice darkening.
    grout_grain = noise(n, min(n // 2, 220), seed + 7, 2)
    grout_ao = 0.86 + 0.14 * smooth(0.0, joint, d)
    g = np.array(grout) * grout_ao[..., None] * (1 + 0.11 * grout_grain + 0.14 * dirt)[..., None]
    col = col * face[..., None] + g * (1 - face)[..., None]
    col = col * (1 - 0.055 * smooth(0.55, 2.1, dirt))[..., None]
    # Crisp bevel shoulder + pillow dome + per-tile slight tilt + micro glaze ripple.
    bevel = smooth(joint, joint + 0.055, d)
    h = 0.30 + face * (
        0.44
        + 0.06 * bevel
        + dome * smooth(joint, 0.36, d)
        + (lean[0][j, i] * (u - 0.5) + lean[1][j, i] * (v - 0.5)) * 7.5
    )
    h = h + face * (0.012 * glaze + (0.016 * micro if gold else 0.004 * micro))
    h = h - 0.14 * chip + (1 - face) * 0.028 * grout_grain
    base_rough = 0.18 if gold else 0.11
    rough = (0.91 + 0.03 * grout_grain) * (1 - face) + face * (
        base_rough + 0.038 * np.abs(glaze) + 0.09 * smooth(0.35, 1.9, dirt) + 0.06 * fine
    )
    rough = rough * (1 - chip) + 0.82 * chip
    save(f"{name}_albedo.jpg", col)
    save(f"{name}_height.jpg", h, 95)
    save(f"{name}_roughness.jpg", rough)


def s(*c):
    return [k / 255 for k in c]


tiles("tile", 2048, 12, 0.022, [s(242, 241, 234), s(238, 240, 235), s(243, 238, 226), s(230, 236, 232), s(240, 235, 221), s(244, 244, 240)],
      s(146, 146, 139), 0.14, 0.016, 11, 0.042)
tiles("mosaic", 1024, 32, 0.055, [s(28, 118, 122), s(40, 139, 138), s(18, 96, 106), s(66, 160, 152), s(24, 108, 124), s(102, 178, 164),
      s(14, 82, 96), s(48, 146, 150)], s(144, 156, 148), 0.17, 0.0, 23, 0.06)
tiles("stones", 1024, 32, 0.055, [s(232, 230, 224), s(248, 246, 240), s(206, 206, 202), s(240, 236, 228), s(222, 222, 220), s(252, 250, 246),
      s(196, 198, 196), s(236, 234, 230)], s(144, 148, 144), 0.17, 0.0, 23, 0.06)
tiles("band", 1024, 24, 0.05, [s(198, 158, 76), s(176, 134, 56), s(218, 182, 102), s(162, 118, 46)], s(114, 106, 90), 0.17, 0.0, 31, 0.065, gold=True)


def caustics(n):
    """The net of light that water throws: where the rays of a rippled sheet come together."""
    h = noise(n, 7, 51, 3) + 0.45 * noise(n, 15, 52, 2)
    f = 16.0
    gy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * 0.5
    gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * 0.5
    y, x = np.mgrid[0:n, 0:n].astype(float)
    acc = np.zeros((n, n))
    for sy in np.arange(0, 1, 0.25):
        for sx in np.arange(0, 1, 0.25):
            px = (x + sx + gx * f * n / 64) % n
            py = (y + sy + gy * f * n / 64) % n
            np.add.at(acc, (py.astype(int) % n, px.astype(int) % n), 1 / 16)
    acc = nd.gaussian_filter(acc, 1.3, mode="wrap")
    return acc


c = caustics(1024)
c = np.clip((c - 0.8) / 4.2, 0, 1) ** 0.8
save("caustics.jpg", np.repeat(c[..., None], 3, 2), 90)


def falls(n):
    """Water on its way down: strands that part and join, for a sheet that is drawn along V."""
    r = np.random.default_rng(77)
    a = np.zeros((n, n // 2))
    m = n // 2
    for cells, k, stretch in [(14, 1.0, 10), (34, 0.8, 9), (80, 0.6, 7)]:
        g = r.standard_normal((max(2, cells // stretch + 2), cells))
        z = nd.zoom(np.pad(g, 3, mode="wrap"), (n / g.shape[0], m / g.shape[1]), order=3, mode="nearest", grid_mode=True)
        oy, ox = round(3 * n / g.shape[0]), round(3 * m / g.shape[1])
        a += k * np.abs(z[oy : oy + n, ox : ox + m])
    a = a / a.max()
    body = smooth(0.10, 0.55, a)
    alpha = np.clip(0.16 + 0.84 * body**1.4, 0, 1)
    rgb = np.repeat((0.62 + 0.38 * body)[..., None], 3, 2) * np.array([0.93, 0.99, 1.0])
    save("falls_albedo.png", np.dstack([rgb, alpha]))


falls(1024)


def brushed(n, rows, cols, seed):
    """Wrap-safe anisotropic brushed grain."""
    r = np.random.default_rng(seed)
    g = r.standard_normal((rows, cols))
    z = nd.zoom(np.pad(g, 3, mode="wrap"), (n / rows, n / cols), order=3, mode="nearest", grid_mode=True)
    oy, ox = round(3 * n / rows), round(3 * n / cols)
    out = z[oy : oy + n, ox : ox + n]
    return out / (out.std() + 1e-6)


def metal(n):
    """Brushed satin brass that many hands have polished, with crisp bronze tarnish & subtle verdigris."""
    grain = 0.55 * brushed(n, 240, 14, 61) + 0.30 * brushed(n, 120, 28, 64) + 0.15 * brushed(n, 24, 180, 65)
    fine = noise(n, 110, 66, 3)
    wide = noise(n, 5, 62, 4)
    blot = noise(n, 12, 63, 5)
    scratch = smooth(2.2, 3.0, np.abs(brushed(n, 320, 6, 67)))
    # Crisp tarnish & aged patina instead of soft blobs.
    tarnish = smooth(0.85, 1.55, blot + 0.35 * fine)
    verdigris = smooth(1.95, 2.35, blot + 0.45 * fine)
    base = np.array(s(236, 194, 110)) * (1 + 0.032 * grain + 0.045 * wide + 0.025 * scratch)[..., None]
    bronze = np.array(s(146, 112, 62)) * (1 + 0.04 * fine)[..., None]
    patina = np.array(s(86, 124, 98)) * (1 + 0.06 * fine)[..., None]
    col = base * (1 - 0.34 * tarnish)[..., None] + bronze * (0.34 * tarnish)[..., None]
    col = col * (1 - 0.48 * verdigris)[..., None] + patina * (0.48 * verdigris)[..., None]
    rough = 0.17 + 0.045 * np.abs(grain) + 0.04 * wide + 0.14 * tarnish + 0.34 * verdigris - 0.05 * scratch
    height = 0.50 + 0.038 * grain + 0.018 * wide - 0.035 * scratch - 0.04 * verdigris + 0.015 * fine * verdigris
    save("brass_albedo.jpg", col)
    save("brass_roughness.jpg", rough)
    save("brass_height.jpg", height, 95)


metal(1024)


def terry(n):
    """Towelling: loops in rows, none quite like the next."""
    y, x = np.mgrid[0:n, 0:n]
    rows = 64
    r = np.random.default_rng(5)
    jit = r.random((rows, rows, 3))
    u, v = x / n * rows, y / n * rows
    u = u + 0.5 * (np.floor(v) % 2)
    i, j = np.floor(u).astype(int) % rows, np.floor(v).astype(int) % rows
    du = u - np.floor(u) - 0.5 + 0.3 * (jit[j, i, 0] - 0.5)
    dv = v - np.floor(v) - 0.5 + 0.3 * (jit[j, i, 1] - 0.5)
    d = np.hypot(du * 1.15, dv * 0.85)
    h = np.sqrt(np.clip(1 - (d / 0.62) ** 2, 0, 1)) * (0.7 + 0.3 * jit[j, i, 2])
    gy, gx = np.gradient(h)
    nx, ny = -gx * 2.2, -gy * 2.2
    # Packed as the engine wants a detail map: grey, then the two ways it leans.
    grey = 0.502 + 0.30 * (h - h.mean())
    save("terry.png", np.dstack([grey, 0.502 + 0.5 * np.clip(nx, -0.9, 0.9), 0.502 + 0.5 * np.clip(ny, -0.9, 0.9)]))


terry(512)


def enamel(im, name, seed=91):
    """Downsamples to 1024px porcelain enamel with crisp edge chips, steel primer rim and subtle glaze wear."""
    n = 1024
    im = im.resize((n, n), Image.LANCZOS)
    a = np.asarray(im) / 255.0
    yy, xx = np.mgrid[0:n, 0:n]
    edge = np.minimum.reduce([yy, xx, n - 1 - yy, n - 1 - xx])
    # Concentrate enamel chipping along outer rim & corners with crisp fractured edges.
    coarse = noise(n, 10, seed, 4)
    crisp = noise(n, 64, seed + 1, 3)
    field = 0.72 * coarse + 0.42 * crisp + 2.45 * smooth(42, 0, edge)
    chip = smooth(1.88, 2.02, field)
    primer = smooth(1.74, 1.90, field) * (1.0 - chip)
    # Subtle water mineral streak & curved porcelain glaze warmth.
    streak = smooth(0.4, 2.2, brushed(n, 8, 96, seed + 2))
    glaze = 0.985 + 0.018 * noise(n, 6, seed + 3, 2) - 0.028 * streak
    a = a * glaze[..., None]
    rust_tex = 0.88 + 0.24 * noise(n, 90, seed + 4, 3)
    rust_col = np.array(s(126, 62, 32)) * rust_tex[..., None]
    primer_col = np.array(s(42, 36, 34))
    a = a * (1 - 0.85 * primer)[..., None] + primer_col * (0.85 * primer)[..., None]
    a = a * (1 - 0.92 * chip)[..., None] + rust_col * (0.92 * chip)[..., None]
    save(f"{name}_albedo.jpg", a)


def bridge():
    """The same for the bank of the blue one: a bridge on its rope, half way down over the water, and which way it goes."""
    k = 4
    w, h = 512, 512
    im = Image.new("RGB", (w * k, h * k), (238, 236, 226))
    d = ImageDraw.Draw(im)
    R = lambda *b: [v * k for v in b]
    blue, brass, water = (52, 96, 176), (178, 138, 62), (112, 190, 196)
    # Water between two banks, and a post on the far one.
    d.rectangle(R(20, 392, 492, 492), fill=water)
    for y in (412, 440, 468):
        pts = [(x * k, (y + 5 * np.sin(x / 15)) * k) for x in range(20, 492, 2)]
        d.line(pts, fill=(226, 242, 240), width=5 * k)
    d.rectangle(R(20, 372, 118, 492), fill=(206, 200, 186))
    d.rectangle(R(394, 372, 492, 492), fill=(206, 200, 186))
    d.line(R(20, 372, 118, 372), fill=(120, 124, 120), width=7 * k)
    d.line(R(394, 372, 492, 372), fill=(120, 124, 120), width=7 * k)
    d.line(R(396, 372, 396, 96), fill=brass, width=15 * k)
    d.ellipse(R(382, 78, 410, 106), fill=brass)
    # Where it lies in the end, and where it is.
    for x in range(124, 390, 34):
        d.line(R(x, 366, x + 18, 366), fill=blue, width=9 * k)
    end = (396 - 272 * np.cos(0.88), 366 - 272 * np.sin(0.88))
    d.line(R(396, 96, *end), fill=(120, 124, 120), width=6 * k)
    d.line(R(396, 366, *end), fill=blue, width=26 * k)
    arc = [(396 - 215 * np.cos(t), 366 - 215 * np.sin(t)) for t in np.linspace(0.68, 0.20, 24)]
    d.line([(x * k, y * k) for x, y in arc], fill=(216, 68, 44), width=11 * k)
    x, y = arc[-1]
    d.polygon(R(x - 4, y + 34, x - 22, y - 2, x + 18, y + 4), fill=(216, 68, 44))
    d.rounded_rectangle(R(14, 14, 498, 498), 40 * k, outline=blue, width=14 * k)
    enamel(im, "bridge", 93)


def signs():
    """Enamel: a bowl with a ball in it, four times as large as it is needed and then made small."""
    k = 4
    w, h = 512, 512
    im = Image.new("RGB", (w * k, h * k), (238, 236, 226))
    d = ImageDraw.Draw(im)
    R = lambda *b: [v * k for v in b]
    green, brass = (38, 128, 98), (178, 138, 62)
    d.rounded_rectangle(R(14, 14, 498, 498), 40 * k, outline=green, width=14 * k)
    # The bowl on its three chains, and its shadow line.
    for x in (150, 256, 362):
        d.line(R(256, 62, x, 330), fill=(120, 124, 120), width=6 * k)
    ball = R(166, 176, 346, 356)
    cols = [(216, 68, 44), (240, 178, 60), (238, 236, 226)]
    for a in range(6):
        d.pieslice(ball, a * 60 - 90, a * 60 - 30, fill=cols[a % 3])
    d.ellipse(ball, outline=(52, 48, 44), width=6 * k)
    d.ellipse(R(240, 250, 272, 282), fill=(238, 236, 226), outline=(52, 48, 44), width=5 * k)
    d.chord(R(116, 190, 396, 440), 14, 166, fill=brass, outline=(92, 66, 28), width=6 * k)
    d.polygon(R(256, 480, 228, 446, 284, 446), fill=green)
    enamel(im, "sign", 91)


def hurry():
    """The cap of the taps. There is hot, there is cold, and there is this."""
    k = 4
    w, h = 768, 256
    im = Image.new("RGB", (w * k, h * k), (240, 238, 229))
    d = ImageDraw.Draw(im)
    blue = (34, 62, 112)
    d.rounded_rectangle([10 * k, 10 * k, (w - 10) * k, (h - 10) * k], 52 * k, outline=blue, width=12 * k)
    here = os.path.dirname(os.path.abspath(__file__))
    font = ImageFont.truetype(os.path.join(here, "../../shared/fonts/Inter-SemiBold.ttf"), 132 * k)
    word = "HURRY"
    wide = [d.textlength(c, font=font) for c in word]
    gap = 18 * k
    x = (w * k - sum(wide) - gap * (len(word) - 1)) / 2
    for c, step in zip(word, wide):
        d.text((x, h * k / 2), c, font=font, fill=blue, anchor="lm")
        x += step + gap
    a = np.asarray(im.resize((w, h), Image.LANCZOS)) / 255.0
    # Subtle porcelain patina along the outer bevel.
    yy, xx = np.mgrid[0:h, 0:w]
    edge = np.minimum.reduce([yy, xx, h - 1 - yy, w - 1 - xx])
    wear = smooth(18, 0, edge)
    a = a * (1.0 - 0.06 * wear)[..., None]
    save("hurry_albedo.jpg", a)


# What the frieze is laid of. No stone is anything else.
SEA, DEEP, GOLD, MILK, SKY = 0, 1, 2, 3, 4
PINK, GREEN, BLUE, RED, SUN, DARK, PALE = 5, 6, 7, 8, 9, 10, 11
STONES = [(22, 104, 108), (12, 74, 84), (214, 172, 84), (240, 238, 226), (150, 214, 214), (236, 112, 146), (58, 178, 126),
          (70, 128, 220), (218, 70, 46), (244, 184, 66), (18, 40, 48), (206, 236, 232)]
FRIEZE = (384, 96)


def frieze():
    """The rules of the house in five pictures, for whoever reads no signs: three who wear robes, a ball and a bowl."""
    k = 8
    w, h = FRIEZE
    im = Image.new("P", (w * k, h * k), SEA)
    d = ImageDraw.Draw(im)
    L = lambda pts, c, t: d.line([(x * k, y * k) for x, y in pts], fill=c, width=round(t * k), joint="curve")
    P = lambda pts, c: d.polygon([(x * k, y * k) for x, y in pts], fill=c)
    O = lambda x, y, r, c: d.ellipse([(x - r) * k, (y - r) * k, (x + r) * k, (y + r) * k], fill=c)

    def ball(x, y, r):
        for a in range(6):
            d.pieslice([(x - r) * k, (y - r) * k, (x + r) * k, (y + r) * k], a * 60 - 80, a * 60 - 20, fill=[RED, SUN, MILK][a % 3])

    def robe(x, y, c, hands, up=(0, -1), size=1.0):
        """Somebody of colour `c` with their feet at `x`, `y`, whose head would be along `up`; `hands` in their own frame."""
        ux, uy = up
        rx, ry = -uy, ux
        at = lambda a, b: (x + (rx * a + ux * b) * size, y + (ry * a + uy * b) * size)
        P([at(-11, 5), at(11, 5), at(6, 24), at(9, 39), at(-9, 39), at(-6, 24)], c)
        for a in (-5, 5):
            L([at(a, 2), at(a, 6)], MILK, 4.5 * size)
        for side, (a, b) in zip((-1, 1), hands):
            L([at(side * 8, 37), at((side * 11 + a) / 2, (30 + b) / 2 + 1), at(a, b)], c, 5.5 * size)
            O(*at(a, b), 3.2 * size, MILK)
        # A collar with nobody in it, and a belt.
        L([at(-5, 40), at(0, 27)], MILK, 3 * size)
        L([at(5, 40), at(0, 27)], MILK, 3 * size)
        P([at(-4, 40), at(4, 40), at(0, 32)], DARK)
        L([at(-7, 24), at(7, 24)], MILK, 2.6 * size)

    def water(x, y, r):
        O(x, y, r, SKY)
        d.arc([(x - r + 3) * k, (y - r + 3) * k, (x + r - 3) * k, (y + r - 3) * k], 190, 275, fill=MILK, width=2 * k)
        d.arc([(x - r + 1) * k, (y - r + 1) * k, (x + r - 1) * k, (y + r - 1) * k], 20, 120, fill=SEA, width=2 * k)

    def falls(x, a, b):
        for off in (-4, 0, 4):
            L([(x + off, a), (x + off, b)], PALE if off else SKY, 1.6)

    each = (w - 8) / 5
    floor = h - 13
    left = [4 + each * i for i in range(5)]
    for i, x in enumerate(left):
        P([(x + 2, 6), (x + each - 2, 6), (x + each - 2, floor + 5), (x + 2, floor + 5)], DEEP)
        P([(x + 2, floor), (x + each - 2, floor), (x + each - 2, floor + 5), (x + 2, floor + 5)], GOLD)
    mid = [x + each / 2 for x in left]

    # The pink one winds the wheel, and a gate goes up.
    x = mid[0]
    for a in range(6):
        t = a * np.pi / 3
        L([(x + 2, floor - 28), (x + 2 + 14 * np.cos(t), floor - 28 + 14 * np.sin(t))], GOLD, 2)
    d.arc([(x - 13) * k, (floor - 43) * k, (x + 17) * k, (floor - 13) * k], 0, 360, fill=GOLD, width=3 * k)
    robe(x - 20, floor, PINK, [(8, 34), (14, 24)])
    for g in range(5):
        L([(x + 23 + g * 2.6, 12), (x + 23 + g * 2.6, 38)], GREEN, 1.5)
    P([(x + 26, 52), (x + 31, 52), (x + 31, 62), (x + 26, 62)], MILK)
    P([(x + 21, 53), (x + 36, 53), (x + 28.5, 43)], MILK)

    # And throws a ball into the water, from where it falls to the green one, whose floor is the wall.
    x = mid[1]
    water(x, 34, 19)
    ball(x + 3, 35, 8)
    robe(x + 21, floor, PINK, [(-17, 36), (-12, 45)])
    P([(x - 35.6, 6), (x - 32, 6), (x - 32, floor), (x - 35.6, floor)], GOLD)
    robe(x - 32, 62, GREEN, [(-6, 34), (7, 34)], up=(1, 0), size=0.72)

    # The green one lays it in the bowl.
    x = mid[2]
    for a in (-13, 0, 13):
        L([(x + 13, 10), (x + 13 + a, 50)], GOLD, 1.4)
    ball(x + 13, 46, 10)
    d.chord([(x - 4) * k, (28) * k, (x + 30) * k, (66) * k], 8, 172, fill=GOLD)
    robe(x - 17, floor, GREEN, [(14, 34), (17, 28)])

    # Then the bridge comes down for the blue one.
    x = mid[3]
    P([(x - 34, floor), (x + 34, floor), (x + 34, floor + 5), (x - 34, floor + 5)], SKY)
    P([(x - 35.6, floor - 4), (x - 22, floor - 4), (x - 22, floor + 5), (x - 35.6, floor + 5)], GOLD)
    P([(x + 16, floor - 4), (x + 35.6, floor - 4), (x + 35.6, floor + 5), (x + 16, floor + 5)], GOLD)
    L([(x - 22, floor - 4), (x + 17, floor - 4)], MILK, 3)
    L([(x + 18, floor - 4), (x + 18, 20)], GOLD, 2.4)
    L([(x + 18, 21), (x - 21, floor - 5)], MILK, 1.4)
    robe(x - 6, floor - 6, BLUE, [(-15, 26), (15, 26)], size=0.92)

    # All three stand on their plates at once.
    x = mid[4] + 3
    water(x, 45, 12)
    P([(x - 11, floor - 2), (x + 11, floor - 2), (x + 11, floor + 1), (x - 11, floor + 1)], PINK)
    robe(x, floor - 2, PINK, [(-13, 30), (13, 30)], size=0.6)
    P([(x - 38.6, 34), (x - 35, 34), (x - 35, 56), (x - 38.6, 56)], GREEN)
    robe(x - 35, 45, GREEN, [(-13, 30), (13, 30)], up=(1, 0), size=0.56)
    P([(x - 11, 6), (x + 11, 6), (x + 11, 9), (x - 11, 9)], BLUE)
    robe(x, 9, BLUE, [(-13, 30), (13, 30)], up=(0, 1), size=0.56)
    for y, c in [(29, BLUE), (45, GREEN), (61, PINK)]:
        O(x + 25, y, 6.2, GOLD)
        O(x + 25, y, 4.4, c)

    # Two rows of gold round it all, with a wave of milk between them.
    for y in (1.5, h - 2):
        L([(0, y), (w, y)], GOLD, 3)
    for x in left + [w - 4]:
        L([(x, 3), (x, h - 4)], GOLD, 3)
    L([(x, 91 + 1.6 * np.sin(x / 6 * np.pi)) for x in np.arange(0, w, 0.5)], MILK, 1.7)

    at = np.asarray(im)[k // 2 :: k, k // 2 :: k]
    n = 8
    r = np.random.default_rng(404)
    tone = np.array(STONES)[at] / 255 * (1 + 0.085 * r.standard_normal((h, w)))[..., None]
    y, x = np.mgrid[0 : h * n, 0 : w * n] / n
    x = x + 0.10 * nd.gaussian_filter(r.standard_normal(x.shape), 9) * 9
    y = y + 0.10 * nd.gaussian_filter(r.standard_normal(y.shape), 9) * 9
    i, j = np.clip(x.astype(int), 0, w - 1), np.clip(y.astype(int), 0, h - 1)
    u, v = np.abs(x - np.floor(x) - 0.5), np.abs(y - np.floor(y) - 0.5)
    e = 0.5 - np.maximum(u, v)
    face = smooth(0.02, 0.13, e)
    lean = r.standard_normal((2, h, w)) * 0.10
    save("frieze_albedo.jpg", tone[j, i] * face[..., None] + np.array(s(96, 116, 110)) * (1 - face)[..., None])
    save("frieze_height.jpg", 0.3 + 0.5 * face + lean[0][j, i] * (x - i - 0.5) + lean[1][j, i] * (y - j - 0.5), 95)
    save("frieze_roughness.jpg", 0.85 * (1 - face) + face * (0.12 + 0.08 * r.random((h, w)))[j, i])


def planks(n):
    """Boards of a bridge: blue bathhouse paint worn and flaked to weathered timber along the walked centre."""
    y, x = np.mgrid[0:n, 0:n] / n
    count = 5
    board = np.floor(y * count).astype(int)
    v = y * count - board
    edge = np.minimum(v, 1 - v)
    # Multi-scale cathedral wood grain + fine longitudinal fibers.
    warp = noise(n, 8, 17, 3)
    rings = np.sin((v * 5.2 + board * 1.7 + 0.55 * warp) * np.pi * 2.0) * 0.5 + 0.5
    fibers = 0.65 * brushed(n, 180, 12, 21) + 0.35 * brushed(n, 360, 24, 22)
    pores = smooth(1.6, 2.5, np.abs(brushed(n, 420, 18, 23)))
    tone = np.array([1.0, 0.91, 1.05, 0.95, 1.02])[board]
    wood = np.array(s(176, 138, 96)) * ((0.90 + 0.14 * rings + 0.085 * fibers - 0.10 * pores) * tone)[..., None]
    # Damp weathered silver-grey patches from wet feet.
    damp = smooth(-0.3, 1.5, noise(n, 6, 18, 4))
    wood = wood * (1 - 0.32 * damp)[..., None] + np.array(s(138, 132, 120)) * (0.32 * damp)[..., None]
    # Crisp, chipped/flaking paint wear concentrated along the walked centre and board edges.
    walked = np.exp(-(((x - 0.5) / 0.24) ** 2))
    wear_field = (
        0.22 * noise(n, 10, 19, 5)
        + 0.16 * fibers
        + 0.64 * walked
        + 0.56 * smooth(0.065, 0.0, edge)
        + 0.08
    )
    worn = smooth(0.47, 0.57, wear_field)
    flake_rim = smooth(0.42, 0.49, wear_field) * (1.0 - worn)
    # Brushed marine-blue paint with subtle brush strokes & weathered edge lift.
    brush_p = brushed(n, 140, 10, 24)
    paint = np.array(s(58, 114, 202)) * (1 + 0.045 * noise(n, 28, 20, 3) + 0.025 * brush_p)[..., None]
    paint = paint * (1 + 0.08 * flake_rim)[..., None]
    col = paint * (1 - worn)[..., None] + wood * worn[..., None]
    # Subtle water darkening near plank joints.
    joint_ao = 0.78 + 0.22 * smooth(0.015, 0.09, edge)
    gap = smooth(0.010, 0.026, edge)
    col = col * joint_ao[..., None] * (0.20 + 0.80 * gap)[..., None]
    # Paint thickness ridge + wood grain relief + deep plank seams.
    h = 0.32 * gap + 0.34 + 0.11 * (1 - worn) + 0.025 * flake_rim + (0.045 * fibers + 0.025 * rings - 0.03 * pores) * worn + 0.012 * brush_p * (1 - worn)
    rough = (0.30 + 0.05 * np.abs(brush_p)) * (1 - worn) + (0.68 + 0.10 * damp - 0.06 * rings) * worn
    rough = rough * gap + 0.94 * (1 - gap)
    save("plank_albedo.jpg", col)
    save("plank_height.jpg", h, 95)
    save("plank_roughness.jpg", rough)


if __name__ == "__main__":
    signs()
    bridge()
    hurry()
    frieze()
    planks(1024)
