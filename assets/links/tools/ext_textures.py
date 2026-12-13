"""Draws the textures of the four building exteriors on the hillside (`ext_*`).

    python3 assets/links/tools/ext_textures.py assets/links [glazing stains dome atlas]

- `ext_glazing_albedo.png`: 24 by 24 lapped greenhouse panes with their glazing bars. Alpha is
  how much a pane hides: nothing where one has fallen out, most where it is whitewashed or
  green with algae; bars are solid.
- `ext_stains_albedo.png`: the weather laid over a wall, top of the wall at the top: soot
  under the eaves, rust and dirt runs, damp and moss rising from the foot.
- `ext_dome_*`: the observatory dome unwrapped, round the dome along `u`, zenith at the top:
  riveted gores, lap joints, verdigris, runs and droppings.
- `ext_atlas_albedo.png`: an 8 by 8 sheet of signs, doors, windows, posters and decals; the
  layout is mirrored in `src/links/hill/atlas.rs`.

Everything is drawn here except the blade sign and the enamel notice, which are copied from
`hill_sign_albedo.jpg` and `assets/depot/sign_albedo.jpg` (both drawn for this project).
Needs Pillow, numpy and scipy; the lettering uses the Futura and DIN faces that ship with macOS
and falls back to Pillow's own.
"""
import math
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont
from scipy.ndimage import gaussian_filter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from tram_textures import OUT, fbm, gray3, maps, mix, rgb, save, smooth  # noqa: E402

ARGS = sys.argv[2:]
CELL = 256


def want(name):
    return not ARGS or name in ARGS


def font(size, names=("Futura.ttc", "Supplemental/Futura.ttc", "Supplemental/DIN Condensed Bold.ttf")):
    for name in names:
        for root in ("/System/Library/Fonts", "/Library/Fonts"):
            path = os.path.join(root, name)
            if os.path.exists(path):
                try:
                    return ImageFont.truetype(path, size)
                except OSError:
                    pass
    return ImageFont.load_default()


def condensed(size):
    return font(size, ("Supplemental/DIN Condensed Bold.ttf", "Supplemental/Arial Narrow Bold.ttf"))


def to_image(arr):
    return Image.fromarray(np.clip(arr * 255.0 + 0.5, 0, 255).astype(np.uint8))


def to_array(im):
    return np.asarray(im).astype(np.float32) / 255.0


def glazing():
    s, n = 2048, 24
    size = (s, s)
    y, x = np.mgrid[0:s, 0:s]
    cell = s / n
    ci, ri = (x // cell).astype(int), (y // cell).astype(int)
    u, v = (x % cell) / cell, (y % cell) / cell
    rng = np.random.default_rng(101)
    kind = rng.uniform(0, 1, (n, n))[ri, ci]
    shade = rng.uniform(0, 1, (n, n))[ri, ci]
    big = fbm(size, 2.8, 102)
    patch = fbm(size, 3.2, 103)
    # A film of dirt, thicker towards the lap at the foot of each pane and where damp sits.
    creep = np.exp(-(1 - v) / (0.08 + 0.3 * shade)) * (0.4 + 1.0 * fbm(size, 2.2, 104))
    alpha = 0.24 + 0.2 * big + 0.16 * shade + 0.4 * np.clip(creep, 0, 1)
    colour = mix(rgb(82, 96, 80), rgb(128, 140, 120), fbm(size, 2.0, 105))
    colour = mix(colour, rgb(52, 74, 40), np.clip(creep, 0, 1) * 0.7)
    # Algae: whole regions gone green.
    green = smooth(0.6, 0.78, patch) * (0.6 + 0.4 * shade)
    colour = mix(colour, mix(rgb(46, 70, 34), rgb(84, 104, 52), fbm(size, 1.8, 106)), green)
    alpha = np.maximum(alpha, green * 0.8)
    # Whitewash left on some panes from the last summer the house was shaded.
    white = (kind > 0.955) & (patch < 0.6)
    wash = mix(rgb(112, 120, 104), rgb(156, 158, 140), fbm(size, 1.6, 107, (8, 1)))
    colour = np.where(white[..., None], wash, colour)
    alpha = np.where(white, 0.55 + 0.25 * fbm(size, 1.5, 108, (10, 1)), alpha)
    # Missing panes come in clusters; a few keep shards in the putty.
    hole = fbm(size, 3.4, 109)
    lost = rng.uniform(0, 1, (n, n))
    hole_cell = np.zeros((n, n), bool)
    for r in range(n):
        for c in range(n):
            h = hole[int((r + 0.5) * cell), int((c + 0.5) * cell)]
            hole_cell[r, c] = lost[r, c] < 0.04 + 0.5 * smooth(0.62, 0.82, h)
    gone = hole_cell[ri, ci]
    edge = np.maximum(np.abs(u - 0.5), np.abs(v - 0.5)) * 2
    shard = gone & (fbm(size, 1.6, 110) * 0.9 + edge * 0.75 > 1.12)
    alpha = np.where(gone & ~shard, 0.0, alpha)
    colour = np.where((gone & ~shard)[..., None], rgb(60, 70, 58), colour)
    # Cracks across some of the rest.
    im = Image.new("L", (s, s), 0)
    d = ImageDraw.Draw(im)
    for r in range(n):
        for c in range(n):
            if hole_cell[r, c] or rng.uniform() > 0.12:
                continue
            x0, y0 = c * cell, r * cell
            p = (x0 + rng.uniform(0.2, 0.8) * cell, y0 + rng.uniform(0.2, 0.8) * cell)
            for _ in range(rng.integers(2, 5)):
                a = rng.uniform(0, 2 * math.pi)
                q = (p[0] + math.cos(a) * cell, p[1] + math.sin(a) * cell)
                q = (min(max(q[0], x0 + 3), x0 + cell - 3), min(max(q[1], y0 + 3), y0 + cell - 3))
                d.line([p, q], fill=255, width=1)
    crack = to_array(im)
    colour = mix(colour, rgb(190, 196, 184), crack * 0.8)
    alpha = np.maximum(alpha, crack * 0.8)
    alpha = np.minimum(alpha, 0.84)
    # Bars between the panes, a stouter one every fourth; laps show as a line of dirt.
    bx = np.minimum(x % cell, cell - x % cell)
    b4 = np.minimum(x % (cell * 4), cell * 4 - x % (cell * 4))
    bar = (bx < 2.4) | (b4 < 4.2)
    lap = (np.minimum(y % cell, cell - y % cell) < 1.6) & ~gone
    paint = mix(rgb(150, 164, 146), rgb(196, 204, 186), fbm(size, 1.4, 111))
    rust = mix(rgb(88, 48, 26), rgb(142, 80, 40), fbm(size, 1.2, 112))
    iron = mix(paint, rust, smooth(0.42, 0.6, fbm(size, 1.6, 113, (6, 1))))
    colour = np.where(bar[..., None], iron, colour)
    alpha = np.where(bar, 1.0, np.where(lap, np.maximum(alpha, 0.6), alpha))
    save(np.dstack([colour, alpha]), "ext_glazing_albedo.png")


def stains():
    h, w = 1024, 2048
    size = (h, w)
    v = (np.arange(h) / h)[:, None] + np.zeros((1, w))
    runs = fbm(size, 1.7, 201, (40, 1))
    fine = fbm(size, 1.2, 202, (90, 1))
    cloud = fbm(size, 2.8, 203)
    # Dirt washed down from the top, fading as it goes; longer under some lengths of eave.
    reach = 0.25 + 0.6 * fbm(size, 3.0, 204, (200, 1))
    wash = smooth(0.52, 0.8, runs * 0.7 + fine * 0.3) * np.clip(1.0 - v / reach, 0, 1) ** 0.7
    soot = np.exp(-v / 0.045) * (0.5 + 0.5 * cloud)
    colour = np.broadcast_to(rgb(38, 33, 28), (h, w, 3)).copy()
    alpha = 0.75 * wash + 0.7 * soot
    # Rust runs below iron fixings.
    rng = np.random.default_rng(205)
    rust = np.zeros(size, np.float32)
    x = np.arange(w)[None, :]
    for _ in range(46):
        cx, top, length = rng.uniform(0, w), rng.uniform(0, 0.35), rng.uniform(0.15, 0.6)
        width = rng.uniform(3, 14)
        dx = np.minimum(np.abs(x - cx), w - np.abs(x - cx))
        t = (v - top) / length
        body = np.exp(-(dx / (width * (1 + 1.5 * np.clip(t, 0, 1)))) ** 2) * np.clip(1 - t, 0, 1) * (t > 0)
        rust = np.maximum(rust, body * rng.uniform(0.5, 1.0))
    rust *= 0.6 + 0.6 * fine
    colour = mix(colour, mix(rgb(120, 62, 26), rgb(160, 92, 40), cloud), np.clip(rust * 1.4, 0, 1))
    alpha = np.maximum(alpha, rust * 0.85)
    # Damp and moss rising from the foot, and green under ledges that drip.
    rise = 0.1 + 0.2 * fbm(size, 2.6, 206, (1, 3))
    damp = smooth(0.0, 1.0, (v - (1 - rise)) / rise)
    moss = damp * smooth(0.35, 0.7, fbm(size, 1.9, 207))
    drip = smooth(0.6, 0.85, fbm(size, 2.2, 208, (30, 1))) * smooth(0.35, 0.6, cloud) * (v > 0.08)
    green = np.clip(moss + 0.6 * drip, 0, 1)
    colour = mix(colour, mix(rgb(52, 66, 30), rgb(96, 108, 50), fbm(size, 1.5, 209)), green)
    alpha = np.maximum(alpha, np.maximum(damp * 0.5, green * 0.8))
    # Pale lime bloom where water has come through.
    bloom = smooth(0.7, 0.9, fbm(size, 2.4, 210)) * (1 - green)
    colour = mix(colour, rgb(196, 190, 174), bloom * 0.8)
    alpha = np.maximum(alpha, bloom * 0.45)
    save(np.dstack([colour, np.clip(alpha, 0, 0.84)]), "ext_stains_albedo.png")


def dome():
    h, w = 1024, 2048
    size = (h, w)
    gores, rings = 28, 11
    y, x = np.mgrid[0:h, 0:w]
    gw, rh = w / gores, h / rings
    gi, ri = (x // gw).astype(int), (y // rh).astype(int)
    gu, rv = (x % gw) / gw, (y % rh) / rh
    rng = np.random.default_rng(301)
    plate = rng.uniform(0, 1, (rings, gores))[ri, gi]
    cloud = fbm(size, 2.6, 302)
    fine = fbm(size, 1.4, 303)
    runs = fbm(size, 1.6, 304, (50, 1))
    # Green copper carbonate over brown metal; the newer-looking plates are replacements.
    green = mix(rgb(92, 138, 122), rgb(150, 186, 164), 0.8 * cloud + 0.2 * plate)
    brown = mix(rgb(70, 52, 40), rgb(112, 84, 58), fine)
    bare = smooth(0.66, 0.84, fbm(size, 2.2, 305) * 0.9 + plate * 0.12)
    colour = mix(green, brown, bare * 0.8)
    # Seams and laps: a dark line with a pale edge where water sits, rivets along both.
    seam = np.minimum(gu, 1 - gu) * gw
    lap = (1 - rv) * rh
    line = np.maximum(np.exp(-(seam / 2.2) ** 2), np.exp(-(lap / 2.2) ** 2))
    colour = mix(colour, rgb(40, 44, 40), line * 0.75)
    step = 13.0
    rivet_seam = np.exp(-(((seam - 7) / 2.0) ** 2)) * np.exp(-((((y % step) - step / 2) / 2.0) ** 2))
    rivet_lap = np.exp(-(((lap - 7) / 2.0) ** 2)) * np.exp(-((((x % step) - step / 2) / 2.0) ** 2))
    rivet = np.clip(rivet_seam + rivet_lap, 0, 1)
    colour = mix(colour, rgb(58, 66, 58), rivet * 0.8)
    # Runs: dark below every lap, white droppings from the crown, rust from the rivets.
    below = np.exp(-rv / 0.35) * smooth(0.45, 0.75, runs)
    colour = mix(colour, rgb(44, 58, 52), below * 0.6)
    crown = np.clip(1 - y / (h * 0.5), 0, 1)
    lime = smooth(0.66, 0.86, runs * 0.6 + fbm(size, 1.8, 306, (30, 1)) * 0.5) * crown
    colour = mix(colour, rgb(214, 214, 200), lime * 0.7)
    rust = smooth(0.6, 0.85, fbm(size, 1.7, 307, (24, 1))) * smooth(0.5, 1.0, y / h)
    colour = mix(colour, rgb(128, 74, 38), rust * 0.55)
    colour *= (0.86 + 0.28 * fine)[..., None]
    height = 0.5 + 0.2 * rv - 0.3 * line + 0.5 * rivet + 0.06 * fine
    rough = 0.62 + 0.2 * bare - 0.1 * rivet + 0.2 * lime + 0.1 * (fine - 0.5)
    maps("ext_dome", colour, height, rough)


# ---------------------------------------------------------------------------------------
# The atlas.


def grime(im, seed, amount=0.5, streak=0.5):
    """Dirt over a swatch: blotches, vertical runs and darker edges."""
    a = to_array(im.convert("RGBA"))
    h, w = a.shape[:2]
    cloud = fbm((h, w), 2.4, seed)
    runs = fbm((h, w), 1.6, seed + 1, (30, 1))
    dark = 1.0 - amount * (0.6 * cloud + streak * smooth(0.5, 0.85, runs))
    a[..., :3] *= dark[..., None]
    a[..., :3] = mix(a[..., :3], rgb(70, 62, 50), 0.25 * amount * cloud)
    return to_image(a)


def flat(w, h, colour, alpha=255):
    return Image.new("RGBA", (w, h), tuple(colour) + (alpha,))


def text_centre(d, box, text, fnt, fill, spacing=0):
    x0, y0, x1, y1 = box
    l, t, r, b = d.textbbox((0, 0), text, font=fnt)
    d.text(((x0 + x1 - (r - l)) / 2 - l, (y0 + y1 - (b - t)) / 2 - t), text, font=fnt, fill=fill)


def planks(w, h, seed, base=(96, 84, 66), count=6, vertical=True):
    n = fbm((h, w), 1.5, seed, (30, 1) if vertical else (1, 30))
    c = mix(np.array(base, np.float32) / 255 * 0.7, np.array(base, np.float32) / 255 * 1.25, n)
    im = to_image(np.dstack([c, np.ones((h, w))]))
    d = ImageDraw.Draw(im)
    for i in range(1, count):
        p = int(i * (w if vertical else h) / count)
        d.line([(p, 0), (p, h)] if vertical else [(0, p), (w, p)], fill=(22, 18, 14, 255), width=2)
    return im


def sw_sign(w, h):
    path = os.path.join(OUT, "hill_sign_albedo.jpg")
    return Image.open(path).convert("RGBA").resize((w, h), Image.LANCZOS)


def sw_marquee(w, h):
    im = flat(w, h, (196, 188, 160))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, w - 1, h - 1], outline=(70, 44, 30), width=10)
    # Three letter tracks; letters hang crooked and some have gone.
    lines = ["NOW  SH WING", "THE L ST  PICTURE", "CL SED  UNTIL  FURTH R  N TICE"]
    track = (h - 36) / 3
    rng = np.random.default_rng(401)
    for i, line in enumerate(lines):
        y0 = 18 + i * track
        d.line([(12, y0 + track - 3), (w - 12, y0 + track - 3)], fill=(120, 112, 92), width=3)
        fnt = condensed(int(track * 0.95))
        total = d.textlength(line, font=fnt)
        x = (w - total) / 2
        for ch in line:
            cw = d.textlength(ch, font=fnt)
            if ch != " ":
                glyph = Image.new("RGBA", (int(cw) + 12, int(track) + 12), (0, 0, 0, 0))
                gd = ImageDraw.Draw(glyph)
                shade = int(rng.uniform(22, 60))
                gd.text((6, 2), ch, font=fnt, fill=(shade, shade - 6, shade - 10, 255))
                glyph = glyph.rotate(rng.normal(0, 2.5), resample=Image.BICUBIC)
                im.alpha_composite(glyph, (int(x) - 6, int(y0 + rng.normal(0, 1.5))))
            x += cw
    # Two broken panels show the dead tubes behind.
    for x0, x1 in ((int(w * 0.68), int(w * 0.8)), (int(w * 0.05), int(w * 0.11))):
        d.rectangle([x0, 14, x1, h - 14], fill=(26, 24, 22))
        for k in range(3):
            yy = 30 + k * (h - 60) / 2
            d.line([(x0 + 4, yy), (x1 - 4, yy)], fill=(150, 150, 140), width=5)
    return grime(im, 402, 0.55, 0.7)


def sw_poster(w, h, seed, title, tint):
    im = flat(w, h, (52, 44, 34))
    d = ImageDraw.Draw(im)
    m = 18
    paper = Image.new("RGBA", (w - 2 * m, h - 2 * m), tint + (255,))
    pd = ImageDraw.Draw(paper)
    pw, ph = paper.size
    rng = np.random.default_rng(seed)
    # A sunburst, a horizon and a figure of plain shapes: a poster of the thirties.
    cx, cy = pw / 2, ph * 0.42
    for k in range(18):
        a0, a1 = k * math.pi / 9, k * math.pi / 9 + math.pi / 18
        pts = [(cx, cy), (cx + math.cos(a0) * pw, cy + math.sin(a0) * pw), (cx + math.cos(a1) * pw, cy + math.sin(a1) * pw)]
        pd.polygon(pts, fill=tuple(int(c * 0.82) for c in tint) + (255,))
    dark = tuple(int(c * 0.3) for c in tint)
    pd.ellipse([cx - pw * 0.2, cy - pw * 0.2, cx + pw * 0.2, cy + pw * 0.2], fill=(226, 208, 150, 255))
    pd.rectangle([0, ph * 0.56, pw, ph], fill=dark + (255,))
    pd.polygon([(pw * 0.2, ph * 0.56), (pw * 0.4, ph * 0.3), (pw * 0.55, ph * 0.56)], fill=dark + (255,))
    f1 = font(int(pw * 0.19))
    text_centre(pd, (0, ph * 0.6, pw, ph * 0.78), title[0], f1, (232, 220, 190, 255))
    text_centre(pd, (0, ph * 0.76, pw, ph * 0.92), title[1], f1, (232, 220, 190, 255))
    text_centre(pd, (0, ph * 0.02, pw, ph * 0.12), "ORRERY PICTURE HOUSE", condensed(int(pw * 0.1)), dark + (255,))
    # Sun-bleached, water-stained, a corner torn away.
    a = to_array(paper)
    fade = 0.55 + 0.45 * fbm((ph, pw), 2.6, seed + 1)
    a[..., :3] = mix(rgb(206, 198, 176), a[..., :3], fade[..., None] * 0.75)
    paper = to_image(a)
    pd = ImageDraw.Draw(paper)
    corner = rng.integers(0, 2)
    tear = [(0, 0), (pw * rng.uniform(0.3, 0.5), 0), (0, ph * rng.uniform(0.15, 0.3))]
    if corner:
        tear = [(pw - p[0], ph - p[1]) for p in tear]
    pd.polygon(tear, fill=(70, 60, 48, 255))
    im.alpha_composite(paper, (m, m))
    d.rectangle([0, 0, w - 1, h - 1], outline=(92, 70, 40), width=9)
    return grime(im, seed + 2, 0.5, 0.6)


def deco_door(d, x0, y0, x1, y1, colour):
    d.rectangle([x0, y0, x1, y1], fill=colour, outline=(30, 26, 22), width=3)
    w = x1 - x0
    # A round light over three stepped bars.
    cx, cy, r = (x0 + x1) / 2, y0 + (y1 - y0) * 0.27, w * 0.3
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(24, 26, 26), outline=(150, 132, 84), width=4)
    for k in range(3):
        yy = y0 + (y1 - y0) * (0.56 + 0.1 * k)
        d.rectangle([x0 + w * 0.14, yy, x1 - w * 0.14, yy + 7], fill=(150, 132, 84))
    d.rectangle([x0 + 6, y1 - (y1 - y0) * 0.1, x1 - 6, y1 - 4], fill=(120, 104, 70))


def sw_cinema_doors(w, h):
    im = flat(w, h, (40, 34, 30))
    d = ImageDraw.Draw(im)
    for i in range(2):
        deco_door(d, 8 + i * (w / 2 - 4), 8, w / 2 - 4 + i * (w / 2 - 4), h - 4, (74, 96, 92))
    # Boards nailed across.
    rng = np.random.default_rng(411)
    for k, yy in enumerate((0.2, 0.47, 0.72)):
        board = planks(w + 40, 46, 412 + k, (150, 126, 92), 1, False).rotate(rng.normal(0, 3), expand=True, resample=Image.BICUBIC)
        im.alpha_composite(board, (-20, int(h * yy)))
    return grime(im, 415, 0.6, 0.5)


def sw_slot(w, h):
    im = flat(w, h, (30, 36, 36))
    d = ImageDraw.Draw(im)
    rows = 9
    rng = np.random.default_rng(421)
    for r in range(rows):
        for c in range(2):
            x0, y0 = 8 + c * (w - 16) / 2, 6 + r * (h - 12) / rows
            x1, y1 = x0 + (w - 16) / 2 - 6, y0 + (h - 12) / rows - 6
            k = rng.uniform()
            if k < 0.14:
                fill = (10, 10, 10)
            elif k < 0.2:
                fill = (120, 104, 80)
            else:
                g = int(rng.uniform(44, 72))
                fill = (g - 10, g + 6, g + 8)
            d.rectangle([x0, y0, x1, y1], fill=fill)
            if 0.35 <= k < 0.5:
                d.line([(x0, y0 + rng.uniform(0, y1 - y0)), (x1, y0 + rng.uniform(0, y1 - y0))], fill=(170, 180, 176), width=1)
    d.rectangle([0, 0, w - 1, h - 1], outline=(86, 100, 94), width=7)
    d.line([(w / 2, 0), (w / 2, h)], fill=(86, 100, 94), width=7)
    return grime(im, 422, 0.5, 0.5)


def sw_arch_window(w, h):
    im = flat(w, h, (92, 88, 78))
    d = ImageDraw.Draw(im)
    m = 14
    r = (w - 2 * m) / 2
    shape = Image.new("L", (w, h), 0)
    sd = ImageDraw.Draw(shape)
    sd.rectangle([m, m + r, w - m, h - m], fill=255)
    sd.ellipse([m, m, w - m, m + 2 * r], fill=255)
    glass = flat(w, h, (16, 20, 24))
    gd = ImageDraw.Draw(glass)
    rng = np.random.default_rng(431)
    rows = 6
    ph = (h - 2 * m) / rows
    for row in range(rows):
        for c in range(3):
            x0, y0 = m + c * (w - 2 * m) / 3, m + row * ph
            k = rng.uniform()
            g = int(rng.uniform(34, 80))
            fill = (8, 8, 9) if k < 0.22 else (g, g + 8, g + 12)
            gd.rectangle([x0, y0, x0 + (w - 2 * m) / 3, y0 + ph], fill=fill)
    for c in range(1, 3):
        xx = m + c * (w - 2 * m) / 3
        gd.line([(xx, 0), (xx, h)], fill=(120, 124, 110), width=6)
    for row in range(1, rows):
        gd.line([(0, m + row * ph), (w, m + row * ph)], fill=(120, 124, 110), width=5)
    im.paste(glass, (0, 0), shape)
    d.rectangle([m, m + r, w - m, h - m], outline=(120, 124, 110), width=7)
    d.arc([m, m, w - m, m + 2 * r], 180, 360, fill=(120, 124, 110), width=7)
    return grime(im, 432, 0.5, 0.6)


def sw_obs_door(w, h):
    im = planks(w, h, 441, (62, 80, 66), 8)
    d = ImageDraw.Draw(im)
    d.line([(w / 2, 0), (w / 2, h)], fill=(14, 12, 10), width=5)
    for yy in (0.16, 0.5, 0.84):
        d.rectangle([4, h * yy - 13, w - 4, h * yy + 13], fill=(40, 34, 30))
        for xx in range(20, w, 44):
            d.ellipse([xx - 5, h * yy - 5, xx + 5, h * yy + 5], fill=(98, 80, 60))
    d.ellipse([w / 2 - 40, h * 0.5 - 12, w / 2 - 16, h * 0.5 + 12], outline=(120, 100, 60), width=5)
    # Paint gone from the foot, where the rain splashes.
    a = to_array(im)
    wear = smooth(0.45, 0.8, fbm((h, w), 1.8, 442, (12, 1)) * 0.6 + (np.arange(h) / h)[:, None] * 0.6)
    a[..., :3] = mix(a[..., :3], rgb(112, 100, 84) * (0.7 + 0.5 * fbm((h, w), 1.4, 443, (30, 1)))[..., None], wear[..., None] * 0.8)
    return grime(to_image(a), 444, 0.5, 0.6)


def sw_porthole(w, h):
    im = flat(w, h, (40, 44, 44), 0)
    d = ImageDraw.Draw(im)
    d.ellipse([2, 2, w - 3, h - 3], fill=(136, 150, 140, 255))
    d.ellipse([20, 20, w - 21, h - 21], fill=(20, 26, 28, 255))
    rng = np.random.default_rng(451)
    for k in range(4):
        a = k * math.pi / 4
        d.line([(w / 2 - math.cos(a) * w * 0.42, h / 2 - math.sin(a) * h * 0.42), (w / 2 + math.cos(a) * w * 0.42, h / 2 + math.sin(a) * h * 0.42)], fill=(120, 132, 124, 255), width=6)
    for _ in range(5):
        a, b = rng.uniform(0, 2 * math.pi), rng.uniform(0, 2 * math.pi)
        d.line([(w / 2 + math.cos(a) * w * 0.3, h / 2 + math.sin(a) * h * 0.3), (w / 2 + math.cos(b) * w * 0.38, h / 2 + math.sin(b) * h * 0.38)], fill=(150, 160, 156, 255), width=1)
    out = grime(im, 452, 0.4, 0.4)
    out.putalpha(im.getchannel("A"))
    return out


def sw_grille(w, h):
    im = flat(w, h, (46, 40, 34))
    d = ImageDraw.Draw(im)
    for k in range(9):
        yy = 14 + k * (h - 28) / 9
        d.rectangle([14, yy, w - 14, yy + (h - 28) / 9 - 9], fill=(12, 11, 10))
    d.rectangle([0, 0, w - 1, h - 1], outline=(96, 70, 44), width=9)
    return grime(im, 461, 0.5, 0.4)


def sw_exit_door(w, h):
    im = flat(w, h, (40, 34, 30))
    d = ImageDraw.Draw(im)
    d.rectangle([8, 8, w - 8, h - 4], fill=(66, 88, 84), outline=(26, 22, 20), width=3)
    for k in range(4):
        yy = 30 + k * (h - 60) / 4
        d.rectangle([30, yy, w - 30, yy + (h - 60) / 4 - 22], outline=(46, 62, 60), width=5)
    text_centre(d, (0, 10, w, 44), "EXIT", condensed(30), (190, 176, 130))
    d.rectangle([w * 0.2, h * 0.5, w * 0.8, h * 0.5 + 12], fill=(110, 100, 80))
    a = to_array(im)
    wear = smooth(0.5, 0.8, fbm((h, w), 1.8, 471, (10, 1)))
    a[..., :3] = mix(a[..., :3], rgb(112, 70, 40), wear[..., None] * 0.7)
    return grime(to_image(a), 472, 0.6, 0.6)


def sw_dark(w, h):
    n = fbm((h, w), 2.0, 481)
    c = mix(rgb(7, 7, 8), rgb(18, 17, 16), n)
    return to_image(np.dstack([c, np.ones((h, w))]))


def sw_kiosk(w, h):
    im = flat(w, h, (60, 84, 80))
    d = ImageDraw.Draw(im)
    d.rectangle([24, 30, w - 24, h * 0.62], fill=(14, 16, 18), outline=(150, 132, 84), width=6)
    d.pieslice([w / 2 - 34, h * 0.62 - 34, w / 2 + 34, h * 0.62 + 34], 180, 360, fill=(4, 4, 4))
    text_centre(d, (0, h * 0.66, w, h * 0.84), "TICKETS", condensed(44), (206, 190, 140))
    for k in range(3):
        d.rectangle([20, h * 0.88 + k * 9, w - 20, h * 0.88 + k * 9 + 4], fill=(150, 132, 84))
    return grime(im, 491, 0.6, 0.5)


def sw_lettering(w, h):
    im = flat(w, h, (214, 204, 176), 0)
    mask = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(mask)
    size = int(h * 0.62)
    while size > 20 and d.textlength("HOLLOWBROOK TRAMWAYS", font=condensed(size)) > w - 24:
        size -= 4
    text_centre(d, (0, 4, w, h * 0.66), "HOLLOWBROOK TRAMWAYS", condensed(size), 255)
    text_centre(d, (0, h * 0.64, w, h - 4), "· CAR SHED & WORKS ·", condensed(int(h * 0.3)), 255)
    # Paint flaked off the brick in patches.
    flake = smooth(0.2, 0.36, fbm((h, w), 1.6, 501))
    alpha = to_array(mask) * flake
    c = mix(rgb(206, 196, 168), rgb(240, 232, 208), fbm((h, w), 1.8, 502))
    return to_image(np.dstack([c, (alpha > 0.5).astype(np.float32)]))


def sw_enamel(w, h):
    path = os.path.join(OUT, "..", "depot", "sign_albedo.jpg")
    if os.path.exists(path):
        return Image.open(path).convert("RGBA").resize((w, h), Image.LANCZOS)
    return flat(w, h, (24, 40, 110))


def sw_tram(w, h):
    """The side of a derelict car in the dark of the shed: nine windows over a waist panel."""
    im = flat(w, h, (70, 26, 20))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, w, h * 0.12], fill=(120, 108, 84))
    d.rectangle([0, h * 0.58, w, h * 0.63], fill=(124, 106, 60))
    n = 9
    for k in range(n):
        x0 = 20 + k * (w - 40) / n
        d.rectangle([x0 + 5, h * 0.17, x0 + (w - 40) / n - 5, h * 0.55], fill=(10, 11, 12), outline=(96, 60, 36), width=4)
    text_centre(d, (0, h * 0.66, w, h * 0.9), "HOLLOWBROOK  TRAMWAYS", font(int(h * 0.15)), (150, 128, 70))
    a = to_array(grime(im, 511, 0.8, 0.8))
    rust = smooth(0.5, 0.75, fbm((h, w), 1.9, 512))
    a[..., :3] = mix(a[..., :3], rgb(92, 50, 26), rust[..., None] * 0.7) * 0.6
    return to_image(a)


def sw_neon(w, h):
    n = fbm((h, w), 1.5, 521, (1, 20))
    c = mix(rgb(150, 142, 128), rgb(214, 208, 196), n)
    return to_image(np.dstack([c, np.ones((h, w))]))


def ragged(w, h, seed, inner, outer):
    """A ragged ring or blob mask: 1 between radii `inner` and `outer` (fractions of the half
    size), both edges broken by noise."""
    y, x = np.mgrid[0:h, 0:w]
    r = np.hypot((x - w / 2) / (w / 2), (y - h / 2) / (h / 2))
    n = fbm((h, w), 2.0, seed) - 0.5
    return ((r + n * 0.34 < outer) & (r + n * 0.2 > inner)).astype(np.float32), r


def brick_patch(w, h, seed, inner, outer):
    path = os.path.join(OUT, "brick_albedo.jpg")
    brick = Image.open(path).convert("RGB").resize((w, h), Image.LANCZOS)
    b = to_array(brick) * 0.9
    mask, r = ragged(w, h, seed, inner, outer)
    # A rim of bare render where the paint let go first.
    wide, _ = ragged(w, h, seed, inner - 0.05, outer + 0.07)
    rim = mix(rgb(150, 144, 130), rgb(190, 184, 168), fbm((h, w), 1.6, seed + 1))
    c = np.where(mask[..., None] > 0.5, b, rim)
    shadow = gaussian_filter(1 - mask, 3) * mask
    c *= (1 - 0.6 * shadow)[..., None]
    return to_image(np.dstack([c, wide]))


def sw_ring(w, h):
    return brick_patch(w, h, 531, 0.5, 0.82)


def sw_peel(w, h, seed):
    return brick_patch(w, h, seed, -1.0, 0.72)


def sw_soffit(w, h):
    im = flat(w, h, (150, 140, 116))
    d = ImageDraw.Draw(im)
    rng = np.random.default_rng(541)
    for r in range(4):
        for c in range(8):
            cx, cy = (c + 0.5) * w / 8, (r + 0.5) * h / 4
            d.ellipse([cx - 13, cy - 13, cx + 13, cy + 13], fill=(60, 52, 44))
            if rng.uniform() < 0.6:
                d.ellipse([cx - 9, cy - 9, cx + 9, cy + 9], fill=(196, 190, 170))
    a = to_array(grime(im, 542, 0.7, 0.2))
    rust = smooth(0.55, 0.8, fbm((h, w), 2.0, 543))
    a[..., :3] = mix(a[..., :3], rgb(110, 62, 30), rust[..., None] * 0.8)
    return to_image(a)


def sw_moss(w, h):
    """Moss along a ledge with the green it sheds down the wall: alpha fades downward."""
    v = (np.arange(h) / h)[:, None] + np.zeros((1, w))
    n = fbm((h, w), 1.8, 551)
    hang = 0.25 + 0.75 * fbm((h, w), 2.6, 552, (40, 1))
    alpha = ((v < 0.12 + 0.2 * n) | (smooth(0.5, 0.7, fbm((h, w), 1.5, 553, (20, 1))) * (v < hang) > 0.5)).astype(np.float32)
    c = mix(rgb(44, 58, 24), rgb(108, 122, 52), n)
    c = mix(c, rgb(40, 44, 30), smooth(0.15, 0.5, v)[..., None])
    return to_image(np.dstack([c, alpha]))


def sw_rust_plate(w, h):
    n = fbm((h, w), 1.8, 561)
    c = mix(rgb(70, 40, 24), rgb(150, 92, 48), n)
    c = mix(c, rgb(52, 58, 60), smooth(0.6, 0.8, fbm((h, w), 2.2, 562))[..., None] * 0.7)
    im = to_image(np.dstack([c, np.ones((h, w))]))
    d = ImageDraw.Draw(im)
    for k in range(8):
        for edge in (10, w - 10):
            d.ellipse([edge - 4, 14 + k * (h - 28) / 7 - 4, edge + 4, 14 + k * (h - 28) / 7 + 4], fill=(44, 30, 22))
    return im


def sw_boarded(w, h):
    im = flat(w, h, (10, 10, 10))
    rng = np.random.default_rng(571)
    for k in range(5):
        board = planks(w + 30, 40, 572 + k, (132, 112, 84), 1, False).rotate(rng.normal(0, 4), expand=True, resample=Image.BICUBIC)
        im.alpha_composite(board, (-15, int(8 + k * (h - 30) / 5)))
    return grime(im, 578, 0.5, 0.4)


def sw_crate(w, h):
    im = planks(w, h, 581, (120, 98, 66), 5, False)
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, w - 1, h - 1], outline=(64, 50, 34), width=16)
    d.line([(0, 0), (w, h)], fill=(70, 56, 38), width=18)
    return grime(im, 582, 0.7, 0.3)


def bleed(im):
    """Gives fully transparent texels the swatch's mean colour, so mipmaps do not fringe dark."""
    a = to_array(im)
    solid = a[..., 3] > 0.5
    if solid.any() and not solid.all():
        a[~solid, :3] = a[solid, :3].mean(axis=0)
    return to_image(a)


def atlas():
    sheet = Image.new("RGBA", (8 * CELL, 8 * CELL), (20, 20, 20, 255))
    swatches = [
        (0, 0, 1, 4, sw_sign),
        (1, 0, 4, 1, sw_marquee),
        (5, 0, 1, 2, lambda w, h: sw_poster(w, h, 601, ("NIGHT", "TRAM"), (150, 62, 44))),
        (6, 0, 1, 2, lambda w, h: sw_poster(w, h, 611, ("THE", "COMET"), (40, 86, 104))),
        (7, 0, 1, 2, lambda w, h: sw_poster(w, h, 621, ("GLASS", "GARDEN"), (72, 108, 64))),
        (1, 1, 2, 2, sw_cinema_doors),
        (3, 1, 1, 3, sw_slot),
        (4, 1, 1, 2, sw_arch_window),
        (5, 2, 2, 2, sw_obs_door),
        (7, 2, 1, 1, sw_porthole),
        (7, 3, 1, 1, sw_grille),
        (1, 3, 1, 2, sw_exit_door),
        (2, 3, 1, 1, sw_dark),
        (4, 3, 1, 1, sw_kiosk),
        (2, 4, 4, 1, sw_lettering),
        (6, 4, 2, 1, sw_enamel),
        (0, 5, 4, 1, sw_tram),
        (0, 4, 1, 1, sw_neon),
        (0, 6, 2, 2, sw_ring),
        (2, 6, 2, 2, lambda w, h: sw_peel(w, h, 631)),
        (4, 6, 2, 2, lambda w, h: sw_peel(w, h, 641)),
        (4, 5, 2, 1, sw_soffit),
        (6, 5, 2, 1, sw_moss),
        (6, 6, 1, 1, sw_rust_plate),
        (7, 6, 1, 1, lambda w, h: planks(w, h, 651, (104, 90, 70), 6)),
        (6, 7, 1, 1, sw_boarded),
        (7, 7, 1, 1, sw_crate),
    ]
    for col, row, w, h, draw in swatches:
        im = bleed(draw(w * CELL, h * CELL).convert("RGBA"))
        sheet.paste(im, (col * CELL, row * CELL))
    path = os.path.join(OUT, "ext_atlas_albedo.png")
    sheet.save(path, optimize=True)
    print("wrote ext_atlas_albedo.png", sheet.size)


if __name__ == "__main__":
    if want("glazing"):
        glazing()
    if want("stains"):
        stains()
    if want("dome"):
        dome()
    if want("atlas"):
        atlas()
