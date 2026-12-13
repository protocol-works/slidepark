"""Draws the tram's own textures: worn varnish, scuffed bench slats, the grooved floor, the
boarded ceiling, brass, strap leather, window grime, the advert cards and the outside livery.

    python3 assets/links/tools/tram_textures.py assets/links [name ...]

Everything is drawn from noise; nothing is downloaded. Needs Pillow, numpy and scipy. The
advert cards use fonts that ship with macOS and fall back to Pillow's default elsewhere.
"""
import math
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont
from scipy.ndimage import gaussian_filter

OUT = sys.argv[1] if len(sys.argv) > 1 else "assets/links"
ARGS = sys.argv[2:] if __name__ == "__main__" else []


def want(name):
    return not ARGS or name in ARGS


def save(arr, name, quality=90):
    arr = np.clip(arr * 255.0 + 0.5, 0, 255).astype(np.uint8)
    im = Image.fromarray(arr)
    path = os.path.join(OUT, name)
    if name.endswith(".png"):
        im.save(path, optimize=True)
    else:
        im.save(path, quality=quality)
    print("wrote", name, im.size)


def fbm(size, beta=2.0, seed=0, stretch=(1.0, 1.0)):
    """Tileable noise in 0..1 with a 1/f^beta spectrum; stretch > 1 smears along that axis."""
    rng = np.random.default_rng(seed)
    h, w = (size, size) if isinstance(size, int) else size
    white = rng.standard_normal((h, w))
    fy = np.fft.fftfreq(h)[:, None] * stretch[0]
    fx = np.fft.fftfreq(w)[None, :] * stretch[1]
    f = np.sqrt(fx * fx + fy * fy)
    f[0, 0] = 1.0
    spec = np.fft.fft2(white) / f ** (beta / 2.0)
    spec[0, 0] = 0
    n = np.real(np.fft.ifft2(spec))
    lo, hi = np.percentile(n, [0.5, 99.5])
    return np.clip((n - lo) / (hi - lo), 0, 1).astype(np.float32)


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def rgb(*c):
    return np.array(c, np.float32) / 255.0


def mix(a, b, t):
    if np.ndim(t) == 2 and (np.shape(a)[-1:] == (3,) or np.shape(b)[-1:] == (3,)):
        t = t[..., None]
    return a + (b - a) * t


def gray3(g):
    return np.repeat(g[..., None], 3, axis=2)


def scratches(size, count, seed, length=(20, 160), along=0.0, spread=0.5, width=1):
    """Thin random scratches as a 0..1 mask; `along` is their mean angle in radians."""
    h, w = size
    im = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(im)
    rng = np.random.default_rng(seed)
    for _ in range(count):
        x, y = rng.uniform(0, w), rng.uniform(0, h)
        a = along + rng.normal(0, spread)
        n = rng.uniform(*length)
        dx, dy = math.cos(a) * n, math.sin(a) * n
        shade = int(rng.uniform(90, 255))
        for ox in (-w, 0, w):
            for oy in (-h, 0, h):
                d.line((x + ox, y + oy, x + dx + ox, y + dy + oy), fill=shade, width=width)
    return np.asarray(im.filter(ImageFilter.GaussianBlur(0.6))).astype(np.float32) / 255.0


def wood(size, seed, dark, light, ring_scale=5.0):
    """Timber with the grain running down the image: `(colour, pores)`."""
    h, w = size
    streak = fbm(size, 1.6, seed, (26, 1))
    fine = fbm(size, 0.9, seed + 1, (60, 1))
    warp = fbm(size, 2.6, seed + 2, (5, 1))
    u = (np.arange(w) / w)[None, :]
    rings = 0.5 + 0.5 * np.sin((u * ring_scale + warp * 2.2) * 2 * np.pi)
    tone = np.clip(0.5 * streak + 0.3 * rings + 0.2 * fine, 0, 1)
    pores = smooth(0.62, 0.9, fbm(size, 0.6, seed + 3, (90, 1)))
    colour = mix(dark, light, tone) * (1.0 - 0.35 * pores[..., None])
    return colour, pores


def maps(name, albedo, height, rough, quality=90):
    save(albedo, name + "_albedo.jpg", quality)
    h = (height - height.min()) / max(height.max() - height.min(), 1e-5)
    save(gray3(h), name + "_height.jpg", 88)
    save(gray3(np.clip(rough, 0, 1)), name + "_roughness.jpg", 88)


def varnish():
    """Dark varnished mahogany, rubbed through in places, the grain running down."""
    size = (1024, 1024)
    colour, pores = wood(size, 11, rgb(30, 14, 9), rgb(84, 40, 22))
    wear = smooth(0.68, 0.9, fbm(size, 2.3, 21) * 0.5 + fbm(size, 1.3, 22, (14, 1)) * 0.6)
    bare, _ = wood(size, 31, rgb(112, 80, 52), rgb(168, 130, 88), 9.0)
    colour = mix(colour, bare * 0.8, wear * 0.7)
    scr = scratches(size, 170, 5, (15, 120), math.pi / 2, 0.9)
    colour = mix(colour, rgb(150, 112, 78), scr * 0.45)
    grime = fbm(size, 2.6, 41)
    colour *= (0.72 + 0.4 * grime)[..., None]
    rough = 0.3 + 0.42 * wear + 0.3 * scr + 0.16 * (grime - 0.5) + 0.1 * pores
    height = 0.5 - 0.25 * pores - 0.3 * scr - 0.12 * wear
    maps("tram_varnish", colour, height, rough)


def bench():
    """Ash slats that were varnished once: pale where sat on, grey and dirty elsewhere."""
    size = (1024, 1024)
    colour, pores = wood(size, 51, rgb(104, 66, 34), rgb(176, 124, 70), 7.0)
    wear = smooth(0.4, 0.85, fbm(size, 2.2, 61) * 0.45 + fbm(size, 1.4, 62, (16, 1)) * 0.6)
    pale, _ = wood(size, 71, rgb(150, 122, 88), rgb(202, 172, 128), 11.0)
    colour = mix(colour, pale, wear * 0.85)
    dirt = smooth(0.55, 0.9, fbm(size, 1.8, 81, (6, 1)))
    colour = mix(colour, rgb(52, 40, 30), dirt * 0.55)
    scr = scratches(size, 260, 9, (10, 90), math.pi / 2, 1.2)
    colour = mix(colour, rgb(200, 176, 140), scr * 0.35)
    rough = 0.42 + 0.3 * wear + 0.2 * dirt + 0.2 * scr
    height = 0.5 - 0.3 * pores - 0.25 * scr
    maps("tram_bench", colour, height, rough)


def floor():
    """The floor: narrow hardwood slats running the length of the car (along u), 4.48 m by the
    2.24 m width (v). Worn pale down the aisle, black with dirt under the benches."""
    h, w = 1024, 2048
    size = (h, w)
    pitch = h / 40.0
    y = np.arange(h)[:, None] + np.zeros((1, w))
    slat = np.floor(y / pitch)
    within = (y / pitch) - slat
    groove = 1.0 - smooth(0.0, 0.11, np.minimum(within, 1.0 - within))
    rng = np.random.default_rng(3)
    per_slat = rng.uniform(0.0, 1.0, 41)[slat.astype(int)]
    grain = fbm(size, 1.5, 91, (1, 30))
    fine = fbm(size, 0.8, 92, (1, 50))
    tone = np.clip(0.45 * grain + 0.2 * fine + 0.35 * per_slat, 0, 1)
    colour = mix(rgb(70, 50, 34), rgb(138, 104, 70), tone)
    # Butt joints, staggered from slat to slat.
    x = np.arange(w)[None, :] + np.zeros((h, 1))
    offset = rng.uniform(0, w, 41)[slat.astype(int)]
    joint = (np.mod(x + offset, w / 2.0) < 2.5).astype(np.float32)
    # Wear: the aisle is scoured pale, the strips under the benches never see a foot.
    v = (np.arange(h) / h)[:, None]
    aisle = smooth(0.34, 0.1, np.abs(v - 0.5)) * (0.55 + 0.45 * fbm(size, 2.4, 93, (1, 3)))
    pale = mix(rgb(128, 110, 86), rgb(176, 156, 122), fine)
    colour = mix(colour, pale, aisle * 0.75)
    under = smooth(0.3, 0.46, np.abs(v - 0.5)) + np.zeros((1, w))
    stains = smooth(0.62, 0.86, fbm(size, 2.5, 94))
    colour = mix(colour, rgb(52, 40, 30), stains * 0.3)
    grit = smooth(0.5, 0.95, fbm(size, 0.4, 95)) * (0.3 + 0.7 * under)
    colour = mix(colour, rgb(30, 26, 22), np.clip(under * 0.8 + grit * 0.4, 0, 1))
    colour = mix(colour, rgb(14, 11, 9), np.clip(groove * 0.9 + joint * 0.7, 0, 1))
    scr = scratches(size, 420, 13, (20, 200), 0.0, 0.5)
    colour = mix(colour, rgb(170, 150, 120), scr * 0.3 * (1 - groove))
    rough = 0.62 - 0.22 * aisle + 0.25 * stains + 0.3 * groove + 0.15 * scr
    height = 0.6 - 0.6 * groove - 0.25 * joint - 0.1 * scr + 0.1 * (grain - 0.5)
    maps("tram_floor", colour, height, rough, 92)


def ceiling():
    """The ceiling: painted tongue-and-groove boards running the length of the car (along u),
    2.6 m (two bays) by the whole arc (v). A lamp rose sits at the centre of the tile and a
    ventilator plate at the middle of its seam."""
    h, w = 1024, 2048
    size = (h, w)
    boards = 30
    pitch = h / boards
    y = np.arange(h)[:, None] + np.zeros((1, w))
    x = np.arange(w)[None, :] + np.zeros((h, 1))
    within = (y / pitch) - np.floor(y / pitch)
    bead = 1.0 - smooth(0.0, 0.06, np.minimum(within, 1.0 - within))
    rng = np.random.default_rng(8)
    per = rng.uniform(0, 1, boards + 1)[np.floor(y / pitch).astype(int)]
    paint = mix(rgb(196, 184, 146), rgb(232, 222, 190), fbm(size, 2.2, 101) * 0.7 + per * 0.3)
    # Nicotine and soot: darker towards the walls and around the lamp.
    v = (np.arange(h) / h)[:, None]
    u = (np.arange(w) / w)[None, :]
    edge = smooth(0.2, 0.5, np.abs(v - 0.5))
    lamp = np.exp(-(((u - 0.5) * 2.6) ** 2 + ((v - 0.5) * 2.7) ** 2) / 0.05)
    soot = np.clip(edge * 0.4 + lamp * 0.5 + 0.2 * fbm(size, 2.6, 102), 0, 1)
    paint = mix(paint, rgb(138, 120, 86), soot * 0.4)
    # Water stains creeping in from the edges, each with a darker tide line.
    wet = fbm(size, 2.8, 103) + 0.5 * edge
    stain = smooth(0.74, 0.86, wet)
    tide = smooth(0.72, 0.78, wet) * (1 - smooth(0.78, 0.84, wet))
    paint = mix(paint, rgb(170, 144, 100), stain * 0.25)
    paint = mix(paint, rgb(120, 94, 60), tide * 0.25)
    # Paint flaking along some board edges down to dark wood.
    flake = smooth(0.7, 0.8, fbm(size, 1.4, 104, (1, 9)) * 0.6 + bead * 0.5 + 0.25 * fbm(size, 0.5, 105))
    paint = mix(paint, rgb(70, 48, 30), flake * 0.85)
    paint = mix(paint, rgb(96, 82, 58), bead * 0.5)
    height = 0.6 - 0.45 * bead - 0.2 * flake
    rough = 0.55 + 0.25 * soot + 0.2 * flake
    # The ventilator: a slotted brass plate on the centre line at the tile seam.
    for cx in (0, w):
        dx, dy = (x - cx) / (0.19 / 2.6 * w), (y - h / 2) / (0.075 / 2.9 * h)
        d = np.sqrt(dx * dx + dy * dy)
        plate = smooth(1.02, 0.96, d)
        slots = plate * smooth(0.82, 0.76, d) * (np.sin((x - cx) / w * 2.6 / 0.022 * 2 * np.pi) > 0.1)
        brass = mix(rgb(96, 74, 34), rgb(150, 118, 56), fbm(size, 1.5, 106))
        paint = mix(paint, brass, plate)
        paint = mix(paint, rgb(8, 7, 6), slots)
        height = height + 0.25 * plate - 0.5 * slots
        rough = mix(rough, 0.45, plate)
        # Soot drawn out of the vent.
        halo = np.exp(-(d - 1.0).clip(0) ** 2 / 0.5) * (1 - plate)
        paint = mix(paint, rgb(70, 58, 40), halo * 0.35)
    maps("tram_ceiling", paint, height, rough, 92)


def brass():
    """Brass on a rod: u runs round it, v along one metre. Rubbed bright by hands across the
    middle of the tile, brown and spotted green elsewhere."""
    h, w = 1024, 256
    size = (h, w)
    v = (np.arange(h) / h)[:, None] + np.zeros((1, w))
    rubbed = smooth(0.26, 0.08, np.abs(v - 0.5) + (fbm(size, 2.0, 111) - 0.5) * 0.2)
    bright = mix(rgb(196, 150, 66), rgb(236, 196, 112), fbm(size, 1.2, 112, (1, 12)))
    dull = mix(rgb(70, 52, 26), rgb(120, 90, 42), fbm(size, 2.0, 113))
    spots = smooth(0.72, 0.86, fbm(size, 1.0, 114))
    dull = mix(dull, rgb(62, 92, 74), spots * 0.6)
    colour = mix(dull, bright, rubbed)
    rough = mix(0.62 + 0.2 * spots, 0.2 + 0.12 * fbm(size, 1.0, 115), rubbed)
    save(colour, "tram_brass_albedo.jpg")
    save(gray3(rough), "tram_brass_roughness.jpg")


def leather():
    """Strap leather: u across the strap, v along it. Dark, dry and cracked across the bend."""
    h, w = 1024, 256
    size = (h, w)
    base = mix(rgb(34, 20, 12), rgb(86, 52, 30), fbm(size, 1.6, 121, (3, 1)))
    cracks = smooth(0.6, 0.72, fbm(size, 0.9, 122, (1, 7)))
    base = mix(base, rgb(150, 110, 74), cracks * 0.55)
    u = (np.arange(w) / w)[None, :]
    edge = smooth(0.38, 0.5, np.abs(u - 0.5))
    base = mix(base, rgb(128, 92, 60), edge * 0.6)
    stitch = (np.abs(np.abs(u - 0.5) - 0.36) < 0.022) * (np.mod(np.arange(h)[:, None], 20) < 11)
    base = mix(base, rgb(176, 150, 110), stitch * 0.7)
    save(base, "tram_leather_albedo.jpg")
    save(gray3(0.5 - 0.5 * cracks + 0.2 * stitch), "tram_leather_height.jpg")
    save(gray3(0.5 + 0.3 * cracks + 0.1 * edge), "tram_leather_roughness.jpg")


def glass():
    """Window grime, one pane per tile: dust thick in the corners and along the bottom bead,
    thin rain streaks, a wiped arc. Colour is the dirt, alpha how much of it there is."""
    s = 1024
    size = (s, s)
    v = (np.arange(s) / s)[:, None] + np.zeros((1, s))
    u = (np.arange(s) / s)[None, :] + np.zeros((s, 1))
    side = np.minimum(u, 1 - u)
    corner = np.exp(-side / 0.04) * 0.7 + np.exp(-(1 - v) / 0.035) + np.exp(-v / 0.025) * 0.4
    corner *= 0.75 + 0.5 * fbm(size, 3.2, 131)
    film = 0.5 + 0.5 * fbm(size, 3.0, 132)
    streak = smooth(0.66, 0.92, fbm(size, 1.0, 133, (70, 1))) * smooth(0.3, 0.7, fbm(size, 2.5, 134))
    runs = smooth(0.8, 0.97, fbm(size, 0.8, 135, (160, 1))) * 0.8
    speck = smooth(0.95, 1.0, fbm(size, 0.2, 136))
    # Somebody wiped a patch with a sleeve, long ago.
    wiped = smooth(0.34, 0.2, np.sqrt(((u - 0.55) / 1.3) ** 2 + (v - 0.52) ** 2) + (fbm(size, 2.6, 137) - 0.5) * 0.2)
    alpha = 0.035 + 0.07 * film * (1 - 0.6 * wiped) + 0.2 * np.clip(corner, 0, 1.3) + 0.11 * streak * (1 - 0.5 * wiped) + 0.1 * runs + 0.2 * speck
    tone = mix(rgb(150, 138, 116), rgb(214, 204, 184), fbm(size, 1.8, 138))
    out = np.dstack([tone, np.clip(alpha, 0, 0.8)])
    save(out, "tram_glass_albedo.png")


FONTS = "/System/Library/Fonts/Supplemental/"


def font(name, size, index=0):
    try:
        return ImageFont.truetype(FONTS + name, size, index=index)
    except OSError:
        return ImageFont.load_default()


def card(w, h, paper, ink, accent, lines, seed, border=True):
    """One printed advert card. `lines` is `[(text, font, colour key, y fraction)]`."""
    im = Image.new("RGB", (w, h), paper)
    d = ImageDraw.Draw(im)
    if border:
        d.rectangle((7, 7, w - 8, h - 8), outline=accent, width=4)
        d.rectangle((14, 14, w - 15, h - 15), outline=ink, width=1)
    for text, f, key, fy in lines:
        colour = {"ink": ink, "accent": accent, "paper": paper}[key]
        box = d.textbbox((0, 0), text, font=f)
        tw, th = box[2] - box[0], box[3] - box[1]
        if key == "paper":
            d.rectangle((24, fy * h - th * 0.2 - 6, w - 24, fy * h + th * 1.05 + 6), fill=accent)
        d.text(((w - tw) / 2 - box[0], fy * h - box[1]), text, font=f, fill=colour)
    a = np.asarray(im).astype(np.float32) / 255.0
    # Age: fading, foxing, a water mark and a few lost corners of print.
    size = (h, w)
    fade = fbm(size, 2.4, seed)
    a = mix(a, np.array(paper, np.float32) / 255.0, 0.12 + 0.3 * fade)
    fox = smooth(0.8, 0.94, fbm(size, 0.9, seed + 1))
    a = mix(a, rgb(128, 86, 44), fox * 0.5)
    wet = smooth(0.6, 0.72, fbm(size, 2.8, seed + 2))
    a = mix(a, rgb(150, 120, 78), wet * 0.3)
    a *= (0.8 + 0.25 * fbm(size, 2.0, seed + 3))[..., None]
    return a


def adverts():
    """Eight bay panels in a 2 by 4 grid, each 1.3 m by 0.3 m of cove above the windows: a
    varnished rail top and bottom and two or three cards slipped between them. Every name on
    them is invented."""
    cols, rows, pw, ph = 2, 4, 1024, 256
    did = lambda s: font("Didot.ttc", s, 1)
    rock = lambda s: font("Rockwell.ttc", s, 1)
    fut = lambda s: font("Futura.ttc", s, 2)
    cop = lambda s: font("Copperplate.ttc", s, 1)
    bask = lambda s: font("Baskerville.ttc", s, 2)
    typ = lambda s: font("AmericanTypewriter.ttc", s, 0)
    cream, bone, sage, rose = (226, 212, 172), (214, 206, 186), (176, 190, 160), (222, 190, 170)
    navy, oxblood, bottle, black, ochre = (30, 38, 74), (122, 30, 26), (24, 70, 52), (28, 24, 22), (190, 130, 30)
    cards = [
        (cream, navy, oxblood, [("OLD HOLLIN", did(58), "ink", 0.14), ("TEA", did(70), "accent", 0.42), ("the cup that cheers the climb", bask(22), "ink", 0.8)]),
        (bone, black, bottle, [("VESPER", fut(64), "accent", 0.12), ("TOOTH POWDER", rock(34), "ink", 0.48), ("bright as the evening star", bask(21), "ink", 0.78)]),
        (sage, black, oxblood, [("HILLSIDE LIDO", cop(44), "ink", 0.12), ("RIDE THE FLUMES", rock(40), "paper", 0.4), ("alight at the Depot  ·  1d. all the way", typ(19), "ink", 0.8)]),
        (cream, oxblood, navy, [("Marrowby's", bask(60), "ink", 0.1), ("MEAT EXTRACT", fut(34), "accent", 0.5), ("strength in every spoonful", bask(21), "ink", 0.78)]),
        (rose, navy, navy, [("ORRERY", did(64), "ink", 0.1), ("PICTURE HOUSE", cop(34), "ink", 0.45), ("nightly at seven  ·  change at Terrace Halt", typ(18), "ink", 0.8)]),
        (bone, bottle, ochre, [("PELHAM & ROOK", rock(42), "ink", 0.14), ("BOOT POLISH", fut(46), "paper", 0.42), ("a shine that lasts the week", bask(21), "ink", 0.8)]),
        (cream, black, ochre, [("SUNWREN", fut(66), "accent", 0.1), ("SOAP FLAKES", rock(36), "ink", 0.48), ("for woollens and fine things", bask(21), "ink", 0.78)]),
        (sage, navy, oxblood, [("Dr. Quillon's", bask(54), "ink", 0.1), ("NERVE TONIC", cop(42), "accent", 0.46), ("of all good chemists", bask(21), "ink", 0.78)]),
        (bone, black, oxblood, [("PASSENGERS", rock(40), "ink", 0.12), ("MUST NOT STAND", rock(34), "ink", 0.4), ("ON THE PLATFORM", rock(34), "ink", 0.62)]),
        (cream, bottle, bottle, [("KESTREL", cop(60), "ink", 0.12), ("LAMP OIL", did(46), "accent", 0.46), ("burns clear  ·  burns long", typ(19), "ink", 0.8)]),
        (rose, oxblood, black, [("CALLOWMERE", did(48), "ink", 0.14), ("COCOA", fut(66), "accent", 0.4), ("the nightcap of the hills", bask(21), "ink", 0.8)]),
        (bone, navy, ochre, [("OBSERVATORY HILL", cop(34), "ink", 0.12), ("TRAMWAY", rock(60), "accent", 0.34), ("mind the step  ·  no spitting", typ(19), "ink", 0.8)]),
    ]
    sheet = np.zeros((rows * ph, cols * pw, 3), np.float32)
    rng = np.random.default_rng(5)
    rail_wood, _ = wood((ph, pw), 141, rgb(30, 13, 8), rgb(84, 38, 18))
    rail_wood = np.rot90(rail_wood)[:ph, :pw] if rail_wood.shape[0] != ph else rail_wood
    order = [0, 2, 1, 4, 3, 11, 5, 8, 6, 9, 7, 10, 2, 0, 11, 4]
    k = 0
    for row in range(rows):
        for col in range(cols):
            panel = wood((ph, pw), 150 + k, rgb(40, 20, 12), rgb(86, 44, 24))[0].copy()
            panel = np.transpose(wood((pw, ph), 150 + k, rgb(40, 20, 12), rgb(86, 44, 24))[0], (1, 0, 2)).copy()
            ch = ph - 60
            widths = [470, 470] if (row + col) % 3 else [300, 640]
            x = (pw - sum(widths) - 24 * (len(widths) - 1)) // 2
            for cw in widths:
                paper, ink, accent, lines = cards[order[k % len(order)]]
                k += 1
                scale = cw / 470.0
                art = card(470, ch, paper, ink, accent, lines, 200 + k)
                if cw != 470:
                    art = np.asarray(Image.fromarray((art * 255).astype(np.uint8)).resize((cw, ch), Image.LANCZOS)).astype(np.float32) / 255.0
                if rng.uniform() < 0.2:
                    # A card long gone: the bare backing board with its tack holes.
                    art = panel[30 : 30 + ch, x : x + cw] * 0.8
                dy = int(rng.integers(-3, 4))
                panel[30 + dy : 30 + dy + ch, x : x + cw] = art
                # Shadow under the top rail.
                panel[30 + dy : 40 + dy, x : x + cw] *= np.linspace(0.45, 1.0, 10)[:, None, None]
                x += cw + 24
            # The rails that hold the cards.
            for y0, y1 in ((0, 30), (ph - 30, ph)):
                panel[y0:y1] = mix(rgb(28, 12, 8), rgb(92, 44, 22), fbm((y1 - y0, pw), 1.6, 300 + k, (1, 30)))
                panel[y0 : y0 + 2] *= 1.5
                panel[y1 - 3 : y1] *= 0.5
            sheet[row * ph : (row + 1) * ph, col * pw : (col + 1) * pw] = panel
    save(sheet, "tram_adverts_albedo.jpg", 92)


def livery():
    """The outside: coach paint gone chalky, rust weeping from the panel joints and the
    beading, lined out in gold that has mostly worn away. One panel 1.3 m wide per tile; the
    top of the tile is the waist rail."""
    s = 1024
    size = (s, s)
    v = (np.arange(s) / s)[:, None] + np.zeros((1, s))
    u = (np.arange(s) / s)[None, :] + np.zeros((s, 1))
    paint = mix(rgb(96, 24, 20), rgb(142, 44, 32), fbm(size, 2.2, 161))
    chalk = smooth(0.4, 0.8, fbm(size, 2.6, 162))
    paint = mix(paint, rgb(150, 86, 72), chalk * 0.45)
    # Gold lining a hand's width inside the panel edge.
    inset = np.maximum(np.abs(u - 0.5) / 0.5, np.abs(v - 0.5) / 0.5)
    line = (np.abs(inset - 0.86) < 0.008) * smooth(0.35, 0.6, fbm(size, 1.6, 163))
    paint = mix(paint, rgb(206, 170, 90), line * 0.8)
    # Beading at the panel joint, and rust running down from it and from chips.
    bead = smooth(0.985, 0.995, np.abs(u - 0.5) / 0.5)
    chips = smooth(0.8, 0.9, fbm(size, 0.9, 164))
    runs = gaussian_filter(np.clip(chips + bead * 0.6, 0, 1), (60, 1)) * 2.2
    rust = np.clip(chips + smooth(0.2, 0.7, runs) * 0.7 + smooth(0.86, 1.0, v) * 0.8 * fbm(size, 1.8, 165), 0, 1)
    paint = mix(paint, mix(rgb(70, 36, 20), rgb(140, 78, 36), fbm(size, 1.2, 166)), rust * 0.85)
    paint *= (0.75 + 0.3 * fbm(size, 2.8, 167))[..., None]
    grime = smooth(0.6, 1.0, v) * 0.5
    paint = mix(paint, rgb(46, 40, 34), grime)
    rough = 0.45 + 0.3 * chalk + 0.3 * rust
    height = 0.5 + 0.3 * bead - 0.3 * chips
    maps("tram_livery", paint, height, rough)


def ao():
    """How much sky light reaches each surface inside the car: the roof and walls shut most of
    it out. The floor and ceiling maps follow their one-off layouts; the rest are flat."""
    for name, level in (("varnish", 0.4), ("bench", 0.5), ("adverts", 0.5), ("leather", 0.5)):
        save(np.full((16, 16, 3), level, np.float32), f"tram_{name}_ao.jpg")
    v = (np.arange(128) / 128)[:, None] + np.zeros((1, 256))
    under = smooth(0.26, 0.36, np.abs(v - 0.5))
    save(gray3(0.5 - 0.42 * under), "tram_floor_ao.jpg")
    edge = smooth(0.15, 0.5, np.abs(v - 0.5))
    save(gray3(0.62 - 0.3 * edge), "tram_ceiling_ao.jpg")


if __name__ == "__main__":
    for name, fn in [("varnish", varnish), ("bench", bench), ("floor", floor), ("ceiling", ceiling),
                     ("brass", brass), ("leather", leather), ("glass", glass), ("adverts", adverts),
                     ("livery", livery), ("ao", ao)]:
        if want(name):
            fn()
