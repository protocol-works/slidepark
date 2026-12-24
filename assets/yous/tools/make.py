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


def tiles(name, n, count, joint, tints, grout, dome, chips, seed):
    """`count` tiles to a side: colour, height and roughness."""
    r = np.random.default_rng(seed)
    y, x = np.mgrid[0:n, 0:n] / n * count
    wob = 0.012
    x = x + wob * noise(n, count, seed + 1, 1) * 0.35
    y = y + wob * noise(n, count, seed + 2, 1) * 0.35
    i, j = np.floor(x).astype(int) % count, np.floor(y).astype(int) % count
    u, v = x - np.floor(x), y - np.floor(y)
    # Distance to the nearest edge of the tile, with round corners.
    a, b = np.minimum(u, 1 - u), np.minimum(v, 1 - v)
    c = 0.07
    d = np.where((a < c) & (b < c), c - np.hypot(c - a, c - b), np.minimum(a, b))
    face = smooth(joint, joint + 0.02, d)
    pick = r.integers(0, len(tints), (count, count))
    tone = np.array(tints)[pick]
    shade = 1 + 0.028 * r.standard_normal((count, count))
    lean = r.standard_normal((2, count, count)) * 0.012
    glaze = noise(n, count * 2, seed + 3, 3)
    pool = smooth(0.0, 0.16, d)
    col = tone[j, i] * shade[j, i][..., None]
    # The glaze is thin along the edge and thick where it ran.
    col = col * (0.90 + 0.10 * pool + 0.016 * glaze)[..., None]
    craze = np.abs(noise(n, count * 5, seed + 4, 2))
    fine = smooth(0.05, 0.0, craze) * (r.random((count, count)) < 0.24)[j, i]
    col = col * (1 - 0.10 * fine)[..., None]
    chip = np.zeros((n, n))
    if chips:
        bad = (r.random((count, count)) < chips)[j, i]
        chip = smooth(0.7, 1.1, noise(n, count * 3, seed + 5, 3) + 1.3 * smooth(0.12, 0.0, d)) * bad * face
        col = col * (1 - chip)[..., None] + np.array([0.60, 0.53, 0.44]) * chip[..., None]
    dirt = noise(n, 6, seed + 6, 5)
    g = np.array(grout) * (1 + 0.10 * noise(n, 200, seed + 7, 1) + 0.13 * dirt)[..., None]
    col = col * face[..., None] + g * (1 - face)[..., None]
    col = col * (1 - 0.05 * smooth(0.6, 2.2, dirt))[..., None]
    h = 0.35 + face * (0.45 + dome * smooth(0, 0.35, d) + (lean[0][j, i] * (u - 0.5) + lean[1][j, i] * (v - 0.5)) * 8)
    h = h + face * 0.010 * glaze - 0.12 * chip + (1 - face) * 0.02 * noise(n, 180, seed + 8, 1)
    rough = 0.90 * (1 - face) + face * (0.13 + 0.035 * np.abs(glaze) + 0.10 * smooth(0.4, 2.0, dirt))
    rough = rough * (1 - chip) + 0.8 * chip
    save(f"{name}_albedo.jpg", col)
    save(f"{name}_height.jpg", h, 95)
    save(f"{name}_roughness.jpg", rough)


def s(*c):
    return [k / 255 for k in c]


tiles("tile", 2048, 12, 0.022, [s(233, 233, 226), s(230, 232, 226), s(234, 232, 223), s(227, 230, 226), s(231, 229, 219)],
      s(146, 147, 142), 0.05, 0.022, 11)
tiles("mosaic", 1024, 32, 0.055, [s(28, 118, 122), s(40, 139, 138), s(18, 96, 106), s(66, 160, 152), s(24, 108, 124), s(102, 178, 164),
      s(14, 82, 96), s(48, 146, 150)], s(176, 182, 172), 0.10, 0.0, 23)
tiles("band", 1024, 24, 0.05, [s(196, 156, 74), s(176, 134, 56), s(214, 178, 98), s(160, 116, 44)], s(120, 112, 96), 0.10, 0.0, 31)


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


def metal(n):
    """Brass that many hands have polished, with green where none gets to."""
    fine, wide, blot = noise(n, 90, 61, 3), noise(n, 4, 62, 4), noise(n, 9, 63, 5)
    col = np.array(s(206, 164, 88)) * (1 + 0.05 * fine + 0.07 * wide)[..., None]
    old = 0.7 * smooth(1.3, 2.4, blot)
    col = col * (1 - 0.55 * old)[..., None] + np.array(s(92, 128, 104)) * (0.45 * old)[..., None]
    save("brass_albedo.jpg", col)
    save("brass_roughness.jpg", 0.24 + 0.05 * np.abs(fine) + 0.06 * wide + 0.38 * old)
    save("brass_height.jpg", 0.5 + 0.03 * fine - 0.05 * old + 0.02 * wide, 95)


metal(512)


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
    im = im.resize((w, h), Image.LANCZOS)
    a = np.asarray(im) / 255.0
    n = noise(512, 8, 91, 4)
    edge = np.minimum.reduce([*np.mgrid[0:512, 0:512], *(511 - np.mgrid[0:512, 0:512])])
    rust = smooth(1.7, 2.6, n + 2.2 * smooth(22, 0, edge))
    a = a * (1 - 0.8 * rust)[..., None] + np.array(s(118, 64, 34)) * (0.8 * rust)[..., None]
    save("sign_albedo.jpg", a)


def later():
    """The cap of the taps. There is hot, there is cold, and there is this."""
    k = 4
    w, h = 384, 128
    im = Image.new("RGB", (w * k, h * k), (240, 238, 229))
    d = ImageDraw.Draw(im)
    blue = (34, 62, 112)
    d.rounded_rectangle([5 * k, 5 * k, (w - 5) * k, (h - 5) * k], 26 * k, outline=blue, width=6 * k)
    here = os.path.dirname(os.path.abspath(__file__))
    font = ImageFont.truetype(os.path.join(here, "../../shared/fonts/Inter-SemiBold.ttf"), 66 * k)
    word = "LATER"
    wide = [d.textlength(c, font=font) for c in word]
    gap = 9 * k
    x = (w * k - sum(wide) - gap * (len(word) - 1)) / 2
    for c, step in zip(word, wide):
        d.text((x, h * k / 2), c, font=font, fill=blue, anchor="lm")
        x += step + gap
    a = np.asarray(im.resize((w, h), Image.LANCZOS)) / 255.0
    save("later_albedo.jpg", a)


if __name__ == "__main__":
    signs()
    later()
