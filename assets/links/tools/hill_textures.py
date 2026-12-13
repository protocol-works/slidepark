"""Draws the hillside's own textures: greenhouse glazing, the weather streaks laid over the
buildings' walls, the cinema's blade sign and weathered sleepers.

    python3 assets/links/tools/hill_textures.py assets/links [name ...]

Everything is drawn from noise; nothing is downloaded. Needs Pillow, numpy and scipy.
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import gaussian_filter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from tram_textures import fbm, gray3, mix, rgb, save, smooth, wood  # noqa: E402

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


if __name__ == "__main__":
    for name, fn in [("glazing", glazing), ("stains", stains), ("sleeper", sleeper), ("sign", sign)]:
        if want(name):
            fn()
