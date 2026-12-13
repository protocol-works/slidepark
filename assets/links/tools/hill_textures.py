"""Draws the hillside's own textures: greenhouse glazing, the weather streaks laid over the
buildings' walls, the cinema's blade sign and weathered sleepers.

    python3 assets/links/tools/hill_textures.py assets/links [name ...]

Everything is drawn from noise; nothing is downloaded. Needs Pillow, numpy and scipy.
"""
import math
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import gaussian_filter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from tram_textures import OUT, fbm, gray3, mix, rgb, save, smooth, wood  # noqa: E402

ARGS = sys.argv[2:]


def want(name):
    return not ARGS or name in ARGS


def glazing():
    """Greenhouse glazing, 2.4 m square: narrow lapped panes between painted iron bars. Alpha
    is how much the pane hides: nothing where one has fallen out, nearly everything where one
    was whitewashed or has grown over; the bars are solid."""
    s = 1024
    size = (s, s)
    cols, rows = 8, 4
    y, x = np.mgrid[0:s, 0:s]
    cw, rh = s / cols, s / rows
    ci, ri = (x // cw).astype(int), (y // rh).astype(int)
    u, v = (x % cw) / cw, (y % rh) / rh
    rng = np.random.default_rng(21)
    kind = rng.uniform(0, 1, (rows, cols))[ri, ci]
    shade = rng.uniform(0, 1, (rows, cols))[ri, ci]
    # Dirt: algae creeping up from the lap at the bottom of each pane, a film over the rest.
    creep = np.exp(-(1 - v) / (0.1 + 0.25 * shade)) * (0.5 + 0.9 * fbm(size, 2.2, 22))
    film = 0.5 + 0.5 * fbm(size, 2.6, 23)
    alpha = 0.2 + 0.16 * film + 0.12 * shade + 0.45 * np.clip(creep, 0, 1)
    colour = mix(rgb(120, 134, 110), rgb(176, 186, 164), fbm(size, 2.0, 24))
    colour = mix(colour, rgb(70, 92, 52), np.clip(creep, 0, 1) * 0.7)
    # Whitewashed or overgrown panes, and missing ones with a few shards left in the putty.
    white = kind > 0.955
    colour = np.where(white[..., None], mix(rgb(170, 176, 160), rgb(206, 206, 190), fbm(size, 1.6, 25))[..., :], colour)
    alpha = np.where(white, 0.62, alpha)
    gone = kind < 0.13
    shard = gone & (fbm(size, 1.8, 26) + 0.9 * np.maximum(np.abs(u - 0.5), np.abs(v - 0.5)) > 1.0)
    alpha = np.where(gone & ~shard, 0.0, alpha)
    # Bars: a glazing bar between panes, a stouter one every fourth, and the faint line of a lap.
    bar = (np.minimum(x % cw, cw - x % cw) < 2.6) | (np.minimum(x % (cw * 4), cw * 4 - x % (cw * 4)) < 5.0)
    lap = np.minimum(y % rh, rh - y % rh) < 1.5
    paint = mix(rgb(176, 190, 170), rgb(214, 220, 204), fbm(size, 1.4, 27))
    rust = mix(rgb(96, 52, 28), rgb(150, 84, 40), fbm(size, 1.2, 28))
    iron = mix(paint, rust, smooth(0.45, 0.6, fbm(size, 1.6, 29, (6, 1))))
    colour = np.where(bar[..., None], iron, colour)
    alpha = np.where(bar, 1.0, np.where(lap & ~gone, np.maximum(alpha, 0.55), alpha))
    save(np.dstack([colour, alpha]), "hill_glazing_albedo.png")


def stains():
    """Weather on a wall, wrapped once round a building: dark streaks let down from the top
    and from ledges, green creeping up from the ground, soot in patches. Alpha is the strength
    of the stain. Tiles left to right."""
    h, w = 512, 2048
    size = (h, w)
    v = (np.arange(h) / h)[:, None] + np.zeros((1, w))
    runs = fbm(size, 1.1, 41, (90, 1))
    streak = smooth(0.52, 0.85, runs) * smooth(1.0, 0.1, v + 0.5 * (fbm(size, 2.0, 42) - 0.5)) ** 0.7
    damp = smooth(0.62, 1.0, v + 0.25 * (fbm(size, 2.2, 43) - 0.5))
    soot = smooth(0.55, 0.8, fbm(size, 2.6, 44)) * 0.5
    alpha = np.clip(0.62 * streak + 0.7 * damp + 0.4 * soot, 0, 0.85)
    colour = mix(rgb(38, 34, 28), rgb(64, 58, 44), fbm(size, 1.6, 45))
    green = mix(rgb(44, 62, 30), rgb(88, 104, 50), fbm(size, 1.4, 46))
    colour = mix(colour, green, np.clip(damp * 1.2 + streak * 0.25, 0, 1))
    save(np.dstack([colour, alpha]), "hill_stains_albedo.png")


def sleeper():
    """An old sleeper: grey split timber, darker where the creosote lasted."""
    size = (512, 1024)
    colour, pores = wood((1024, 512), 171, rgb(52, 44, 38), rgb(118, 106, 92), 6.0)
    colour, pores = np.transpose(colour, (1, 0, 2)), pores.T
    tar = smooth(0.5, 0.8, fbm(size, 2.2, 172))
    colour = mix(colour, rgb(30, 24, 20), tar * 0.7)
    cracks = smooth(0.74, 0.86, fbm(size, 1.0, 173, (1, 30)))
    colour = mix(colour, rgb(14, 12, 10), cracks * 0.85)
    save(colour, "hill_sleeper_albedo.jpg")
    save(gray3(0.6 - 0.5 * cracks - 0.2 * pores), "hill_sleeper_height.jpg")
    save(gray3(0.85 + 0.1 * tar), "hill_sleeper_roughness.jpg")


def sign():
    """The cinema's blade sign: ORRERY down a fin in unlit neon channel letters, one face."""
    w, h = 256, 1024
    size = (h, w)
    panel = mix(rgb(30, 70, 72), rgb(52, 104, 100), fbm(size, 2.0, 51))
    rust = smooth(0.62, 0.8, fbm(size, 1.4, 52) + 0.25 * gaussian_filter(fbm(size, 0.8, 53), (30, 1)))
    panel = mix(panel, mix(rgb(84, 44, 24), rgb(150, 86, 40), fbm(size, 1.0, 54)), rust * 0.9)
    im = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(im)
    try:
        f = ImageFont.truetype("/System/Library/Fonts/Supplemental/Futura.ttc", 150, index=2)
    except OSError:
        f = ImageFont.load_default()
    for i, ch in enumerate("ORRERY"):
        box = d.textbbox((0, 0), ch, font=f)
        d.text(((w - (box[2] - box[0])) / 2 - box[0], 44 + i * 158 - box[1]), ch, font=f, fill=255)
    letters = np.asarray(im).astype(np.float32) / 255.0
    cream = mix(rgb(206, 190, 150), rgb(236, 226, 196), fbm(size, 1.6, 55))
    out = mix(panel, cream, letters * (1 - 0.6 * rust[..., None][..., 0]))
    edge = np.zeros(size, np.float32)
    edge[:10], edge[-10:], edge[:, :10], edge[:, -10:] = 1, 1, 1, 1
    out = mix(out, rgb(196, 160, 90), edge * 0.8)
    save(out, "hill_sign_albedo.jpg")


def spray():
    """Leafy branch ends cut from the hazel photograph (`shrub_albedo.png`): a two by two atlas
    of clusters with ragged outlines, for the edges of tree crowns and for thickets."""
    src = Image.open(os.path.join(OUT, "shrub_albedo.png")).convert("RGBA")
    cell = 1024
    atlas = np.zeros((cell * 2, cell * 2, 4), np.float32)
    boxes = [(120, 90, 820, 790), (640, 140, 1340, 840), (260, 520, 960, 1220), (760, 560, 1460, 1260)]
    yy, xx = np.mgrid[0:cell, 0:cell] / cell
    for i, box in enumerate(boxes):
        crop = np.asarray(src.crop(box).resize((cell, cell), Image.LANCZOS)).astype(np.float32) / 255.0
        # A lobed outline: a few overlapping blobs, their edge broken up by noise.
        rng = np.random.default_rng(300 + i)
        field = np.zeros((cell, cell), np.float32)
        for _ in range(6):
            cx, cy = rng.uniform(0.28, 0.72), rng.uniform(0.25, 0.7)
            r = rng.uniform(0.2, 0.3)
            field = np.maximum(field, 1.0 - np.hypot(xx - cx, yy - cy) / r)
        field += (fbm((cell, cell), 2.2, 310 + i) - 0.5) * 0.5
        field += (fbm((cell, cell), 1.2, 320 + i) - 0.5) * 0.25
        mask = smooth(0.0, 0.06, field)
        alpha = np.where(crop[..., 3] * mask > 0.5, 1.0, 0.0)
        alpha = gaussian_filter(alpha, 0.7)
        # Bleed leaf colour into the cut-away parts so mipmaps do not pick up a dark fringe.
        colour = crop[..., :3].copy()
        solid = alpha > 0.5
        weight = gaussian_filter(solid.astype(np.float32), 6) + 1e-4
        spread = np.dstack([gaussian_filter(colour[..., k] * solid, 6) for k in range(3)]) / weight[..., None]
        colour = np.where(solid[..., None], colour, spread)
        y0, x0 = (i // 2) * cell, (i % 2) * cell
        atlas[y0:y0 + cell, x0:x0 + cell, :3] = colour
        atlas[y0:y0 + cell, x0:x0 + cell, 3] = alpha
    save(atlas, "hill_spray_albedo.png")


def _canvas(w, h, fill):
    """A supersampled RGBA canvas and its drawing context."""
    im = Image.new("RGBA", (w * 3, h * 3), fill + (0,))
    return im, ImageDraw.Draw(im)


def _finish(im, w, h, name):
    im = im.resize((w, h), Image.LANCZOS)
    arr = np.asarray(im).astype(np.float32) / 255.0
    arr[..., :3] *= 0.9 + 0.2 * fbm((h, w), 1.5, 77)[..., None]
    save(arr, name)


def seedgrass():
    """Tall meadow grass gone to seed: thin stems carrying pale feathery heads above a tussock
    of blades. The heads are what catches a low sun."""
    w, h = 1024, 1024
    im, d = _canvas(w, h, (150, 140, 80))
    rng = np.random.default_rng(400)
    k = 3
    # Blades first, behind the stems.
    for _ in range(150):
        x = rng.uniform(0.04, 0.96) * w * k
        top = rng.uniform(0.5, 0.88) * h * k
        lean = rng.normal(0, 0.11) * h * k
        g = rng.uniform(0.6, 1.1)
        col = (int(82 * g + rng.uniform(0, 40)), int(104 * g), int(40 * g), 255)
        pts = [(x + lean * t * t, h * k - (h * k - top) * t) for t in np.linspace(0, 1, 12)]
        for a, b, t in zip(pts, pts[1:], np.linspace(0, 1, 11)):
            d.line([a, b], fill=col, width=max(1, int((1 - t) * 4.2 * k)))
    for _ in range(60):
        x = rng.uniform(0.06, 0.94) * w * k
        top = rng.uniform(0.04, 0.3) * h * k
        lean = rng.normal(0, 0.07) * h * k
        s = rng.uniform(0.85, 1.1)
        stem = (int(168 * s), int(152 * s), int(88 * s), 255)
        pts = [(x + lean * t * t, h * k - (h * k - top) * t) for t in np.linspace(0, 1, 16)]
        d.line(pts, fill=stem, width=int(1.4 * k), joint="curve")
        # The head: little spikelets on short stalks down the last sixth of the stem.
        tip = pts[-1]
        length = rng.uniform(0.09, 0.17) * h * k
        n = int(rng.uniform(22, 40))
        for j in range(n):
            t = j / n
            cy = tip[1] + t * length
            cx = tip[0] - lean * 0.2 * t + rng.normal(0, 1) * (3 + 13 * t) * k
            hs = rng.uniform(0.9, 1.15)
            col = (int(196 * hs), int(168 * hs), int(104 * hs), 255)
            r = rng.uniform(1.6, 3.2) * k
            d.ellipse([cx - r * 0.55, cy - r * 1.6, cx + r * 0.55, cy + r * 1.6], fill=col)
            d.line([(tip[0] - lean * 0.2 * t, cy + r), (cx, cy)], fill=stem, width=k)
    _finish(im, w, h, "hill_seedgrass_albedo.png")


def umbel():
    """Last year's hogweed and this year's cow parsley: ribbed stems forking into flat heads."""
    w, h = 1024, 1024
    im, d = _canvas(w, h, (120, 104, 78))
    rng = np.random.default_rng(410)
    k = 3

    def head(x, y, radius, dead):
        rays = int(rng.uniform(9, 14))
        for j in range(rays):
            a = -math.pi * (0.12 + 0.76 * j / (rays - 1))
            ex, ey = x + math.cos(a) * radius, y + math.sin(a) * radius * 0.5 - radius * 0.25
            d.line([(x, y), (ex, ey)], fill=stalk, width=max(1, int(0.9 * k)))
            for _ in range(int(rng.uniform(7, 12))):
                fx, fy = ex + rng.normal(0, radius * 0.11), ey + rng.normal(0, radius * 0.07)
                r = rng.uniform(2.2, 3.6) * k
                g = rng.uniform(0.8, 1.05)
                col = (int(132 * g), int(104 * g), int(70 * g), 255) if dead else (int(206 * g), int(200 * g), int(170 * g), 255)
                d.ellipse([fx - r, fy - r * 0.8, fx + r, fy + r * 0.8], fill=col)

    for i in range(9):
        dead = i % 3 == 0
        s = rng.uniform(0.8, 1.1)
        stalk = (int(118 * s), int(98 * s), int(70 * s), 255) if dead else (int(96 * s), int(122 * s), int(58 * s), 255)
        x = (0.08 + 0.84 * (i + rng.uniform(0.1, 0.9)) / 9) * w * k
        top = rng.uniform(0.12, 0.45) * h * k
        lean = rng.normal(0, 0.04) * w * k
        pts = [(x + lean * t, h * k - (h * k - top) * t) for t in np.linspace(0, 1, 8)]
        d.line(pts, fill=stalk, width=int(rng.uniform(2.2, 4.0) * k))
        head(pts[-1][0], pts[-1][1], rng.uniform(0.05, 0.085) * w * k, dead)
        for t in (0.55, 0.75):
            if rng.uniform() < 0.75:
                bx, by = x + lean * t, h * k - (h * k - top) * t
                side = rng.choice([-1, 1])
                ex, ey = bx + side * rng.uniform(0.04, 0.09) * w * k, by - rng.uniform(0.07, 0.14) * h * k
                d.line([(bx, by), (ex, ey)], fill=stalk, width=int(1.6 * k))
                head(ex, ey, rng.uniform(0.03, 0.05) * w * k, dead)
        if not dead:
            # Ferny leaves low on the stem.
            for _ in range(5):
                t = rng.uniform(0.05, 0.4)
                bx, by = x + lean * t, h * k - (h * k - top) * t
                side = rng.choice([-1, 1])
                for j in range(9):
                    lx = bx + side * j * 0.008 * w * k
                    ly = by - j * 0.004 * h * k
                    r = (9 - j) * 0.9 * k
                    d.ellipse([lx - r * 0.6, ly - r, lx + r * 0.6, ly + r], fill=(74, 108, 46, 255))
    _finish(im, w, h, "hill_umbel_albedo.png")


def board():
    """The park's notice board: a painted sign long past repainting."""
    w, h = 1024, 512
    size = (h, w)
    paint = mix(rgb(34, 86, 84), rgb(58, 118, 108), fbm(size, 2.0, 501))
    im = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(im)

    def face(name, px, index=0):
        try:
            return ImageFont.truetype("/System/Library/Fonts/Supplemental/" + name, px, index=index)
        except OSError:
            return ImageFont.load_default()

    def centred(text, y, f):
        box = d.textbbox((0, 0), text, font=f)
        d.text(((w - box[2] + box[0]) / 2 - box[0], y), text, font=f, fill=255)

    centred("HILLSIDE LIDO", 50, face("Futura.ttc", 104, 2))
    centred("FLUMES  ·  TRAMWAY  ·  PICTURE HOUSE", 196, face("Futura.ttc", 40))
    centred("Open daily, May to September", 268, face("Georgia Italic.ttf", 44))
    centred("CLOSED UNTIL FURTHER NOTICE", 372, face("Futura.ttc", 50, 2))
    letters = np.asarray(im).astype(np.float32) / 255.0
    cream = mix(rgb(214, 200, 160), rgb(238, 230, 204), fbm(size, 1.6, 502))
    out = mix(paint, cream, letters)
    frame = np.zeros(size, np.float32)
    frame[:14], frame[-14:], frame[:, :14], frame[:, -14:] = 1, 1, 1, 1
    out = mix(out, cream, frame * 0.9)
    # Paint gone in patches down to grey board, rust running from the fixings, green at the foot.
    bare = smooth(0.56, 0.66, fbm(size, 1.5, 503) + 0.12 * fbm(size, 0.6, 504))
    plank = mix(rgb(96, 90, 80), rgb(142, 134, 120), fbm(size, 1.0, 505, (1, 30)))
    out = mix(out, plank, bare * 0.92)
    v = (np.arange(h) / h)[:, None] + np.zeros((1, w))
    runs = smooth(0.6, 0.9, fbm(size, 1.1, 506, (60, 1))) * smooth(0.0, 0.5, v)
    out = mix(out, rgb(96, 54, 30), runs * 0.45)
    out = mix(out, rgb(60, 84, 44), smooth(0.78, 1.0, v + 0.2 * (fbm(size, 2.0, 507) - 0.5)) * 0.6)
    gaps = (np.arange(h) % 128 < 3)[:, None] + np.zeros((1, w))
    out = mix(out, rgb(20, 18, 16), gaps * 0.8)
    save(out, "hill_board_albedo.jpg")


if __name__ == "__main__":
    for name, fn in [("glazing", glazing), ("stains", stains), ("sleeper", sleeper), ("sign", sign),
                     ("spray", spray), ("seedgrass", seedgrass), ("umbel", umbel), ("board", board)]:
        if want(name):
            fn()
