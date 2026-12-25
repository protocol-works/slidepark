#!/usr/bin/env python3
"""Paints the shed as it was in August 1988: everything called `*88_*` in this folder.

Usage: paint_1988.py ASSETS_DIR
The livery keeps the layout of the weathered sheets (src/zones/depot/tram.rs, `paint_fine`), and its
lettering is lifted from them. The rest is drawn from noise with fixed seeds.
"""

import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as nd

HERE = Path(sys.argv[1]) / "depot"


def read(name, mode="RGB", size=None):
    img = Image.open(HERE / name).convert(mode)
    if size and img.size != size:
        img = img.resize(size, Image.LANCZOS)
    return np.asarray(img, np.float32)


def save(name, a, quality=90):
    img = Image.fromarray(np.clip(np.round(a), 0, 255).astype(np.uint8))
    path = HERE / name
    img.save(path, quality=quality) if path.suffix == ".jpg" else img.save(path, optimize=True)


def noise(shape, scale, seed, octaves=5, fall=0.55, stretch=(1.0, 1.0)):
    """Noise without a seam, about 0, with blobs `scale` px across at the coarsest."""
    rng = np.random.default_rng(seed)
    out, amp = np.zeros(shape, np.float32), 1.0
    for k in range(octaves):
        s = scale / 2**k
        if s < 0.7:
            break
        layer = rng.standard_normal(shape).astype(np.float32)
        layer = nd.gaussian_filter(layer, (s * stretch[0] / 2.5, s * stretch[1] / 2.5), mode="wrap")
        out += amp * layer / max(layer.std(), 1e-6)
        amp *= fall
    return out / out.std()


def smooth(a, lo, hi):
    k = np.clip((a - lo) / (hi - lo), 0, 1)
    return k * k * (3 - 2 * k)


def mix(a, b, k):
    k = k[..., None] if a.ndim > k.ndim else k
    return a * (1 - k) + np.asarray(b, np.float32) * k


# --- The cars. 365 px are a metre, and row 0 is 3.3 m up. -------------------------------------------------

CREAM, GOLD = (222, 206, 170), (214, 158, 66)
CRIMSON, GREEN = (132, 16, 18), (22, 74, 62)
WAIST, FOOT = 591, 1018


def lettering():
    """The gold of the weathered side as one long strip: how much of it there is, `0..1`."""
    old = read("liveryrun_albedo.jpg")
    strip = np.concatenate([old[:1024], old[1024:]], axis=1)
    gold = smooth(strip[..., 1] - 0.55 * strip[..., 2], 26, 84)
    keep = np.zeros(gold.shape, np.float32)
    # Both numbers and the name of the line, and nothing else.
    for x0, y0, x1, y1 in [(1075, 655, 1225, 762), (2870, 655, 3022, 762), (1462, 815, 2646, 888)]:
        keep[y0:y1, x0:x1] = 1
    gold = nd.grey_closing(gold * keep, 5)
    marks, count = nd.label(gold > 0.35)
    for i in range(1, count + 1):
        if (marks == i).sum() < 160:
            gold[marks == i] = 0
    return nd.gaussian_filter(gold, 0.6)


def nine(size):
    """A figure nine in the manner of the lettering."""
    s = 4
    h = size * s
    img = Image.new("L", (h, h), 0)
    d = ImageDraw.Draw(img)
    c, r = (h * 0.5, h * 0.33), h * 0.25
    # The tail first, from the right of the ring down to the left, thinner as it goes.
    for i in range(90):
        k = i / 89
        a = -0.15 + 1.95 * k
        x = c[0] - h * 0.16 + math.cos(a) * h * 0.37
        y = c[1] + math.sin(a) * h * 0.52
        w = h * (0.085 * (1 - k) ** 0.8 + 0.028)
        d.ellipse((x - w, y - w, x + w, y + w), fill=255)
    b = h * 0.07
    d.ellipse((h * 0.23 - b, h * 0.76 - b, h * 0.23 + b, h * 0.76 + b), fill=255)
    d.ellipse((c[0] - r, c[1] - r, c[0] + r, c[1] + r), fill=255)
    d.ellipse((c[0] - r * 0.46, c[1] - r * 0.76, c[0] + r * 0.46, c[1] + r * 0.76), fill=0)
    return np.asarray(img.resize((size, size), Image.LANCZOS), np.float32) / 255


def worn(a, rough, relief, seams, seed, paint, how):
    """What years in the rain and a hundred hands a day leave on it: streaks under every edge, chips along the
    seams down to the primer, dirt in the corners, and paint that has gone chalky where the sun is."""
    h, w = rough.shape
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    lower = smooth(y, WAIST - 1.0, WAIST + 1.0)
    # The brush: long strokes along the car, which the light catches.
    strokes = noise((h, w), 26, seed + 60, 4, stretch=(0.10, 6.0))
    a = a * (1 + 0.030 * how * strokes)[..., None]
    chalk = smooth(noise((h, w), 420, seed + 61, 4), -0.2, 1.8)
    a = mix(a, a * 0.80 + 42, 0.34 * how * chalk * (0.4 + 0.6 * lower))
    # Rain has run down from the roof, from the bead under the windows, and from the rubbing strip.
    runs = smooth(noise((h, w), 34, seed + 62, 4, stretch=(9.0, 0.35)), 0.2, 2.0)
    fall = lambda at, long: np.where(y >= at, np.exp(-(y - at) / long), 0.0)
    wet = np.clip(0.9 * fall(0, 210) * (1 - lower) + fall(WAIST + 3, 90) + 0.8 * fall(782, 70), 0, 1)
    a = mix(a, (58, 48, 36), 0.52 * how * runs * wet)
    # Dirt that nobody gets out of the corners.
    corner = np.zeros((h, w), np.float32)
    for seam in seams:
        corner = np.maximum(corner, np.exp(-np.abs(x - seam) / 9.0) * lower)
    for at in (WAIST - 4, WAIST + 6, 770, 787):
        corner = np.maximum(corner, 0.8 * np.exp(-np.abs(y - at) / 6.0))
    patches = np.clip(0.55 + 0.5 * noise((h, w), 70, seed + 63, 4), 0, 1)
    a = mix(a, (40, 33, 26), 0.55 * how * corner * patches)
    # Road dirt: thrown up from below, thick at the foot and thin at the waist.
    thrown = smooth(y, 760, 1030) ** 1.5 * np.clip(0.8 + 0.25 * noise((h, w), 90, seed + 64, 5), 0, 1.4)
    spray = np.clip(0.65 + 0.42 * noise((h, w), 7, seed + 67, 3), 0, 1.5)
    a = mix(a, (96, 82, 64), np.clip(0.42 * how * thrown * spray, 0, 0.7))
    # Chips: where a panel ends, on the strip people brush past, and wherever a trolley has hit it.
    where = np.maximum(np.exp(-np.abs(y - 778) / 12.0), np.exp(-np.abs(y - 1012) / 9.0))
    where = np.maximum(where, np.exp(-np.abs(y - WAIST) / 7.0) * 0.9)
    for seam in seams:
        where = np.maximum(where, 0.8 * np.exp(-np.abs(x - seam) / 7.0) * lower)
    grain = noise((h, w), 12, seed + 65, 4)
    chips = smooth(grain + 1.7 * where, 3.0, 3.25) * smooth(noise((h, w), 160, seed + 66, 3), -0.3, 0.8)
    chips = np.maximum(chips, smooth(grain, 3.5, 3.7) * lower * 0.9) * min(1.0, 1.3 * how)
    rim = np.clip(nd.gaussian_filter(chips, 1.4) - chips, 0, 1)
    a = mix(a, (104, 74, 56), chips)
    a = mix(a, np.float32(paint) * 1.5 + 24, 0.8 * rim)
    a = mix(a, (92, 44, 22), 0.5 * how * nd.gaussian_filter(np.roll(chips, 9, 0), (12, 1.2)))
    relief = relief - 26 * chips + 1.6 * how * strokes
    rough = rough + how * (50 * corner * patches + 70 * thrown + 46 * runs * wet + 26 * chalk) + 90 * chips
    return a, relief, rough


def panels(w, seams, seed, paint, gold, how=0.0):
    """`w` px of bodywork: its picture, its relief and its roughness. `how` worn it is, from 0 to 1."""
    h = 1024
    y, x = np.mgrid[0:h, 0:w].astype(np.float32)
    lower = smooth(y, WAIST - 1.0, WAIST + 1.0)
    a = mix(np.broadcast_to(np.float32(CREAM), (h, w, 3)), paint, lower)
    # Painted by hand, under two coats of varnish: hardly a cloud in it.
    a = a * (1 + 0.012 * noise((h, w), 300, seed, 3) + 0.006 * noise((h, w), 30, seed + 1, 2, stretch=(9, 0.6)))[..., None]
    line = np.zeros((h, w), np.float32)
    band = lambda at, half: np.clip(half + 0.5 - np.abs(y - at), 0, 1)
    line = np.maximum(line, band(637, 2.6))
    line = np.maximum(line, band(650, 1.0))
    line = np.maximum(line, band(915.5, 2.6))
    line = np.maximum(line, band(902, 1.0))
    # A thin line round each panel of the cream as well, in the colour of the car.
    cream_line = np.maximum(band(556, 1.1), band(330, 1.1))
    a = mix(a, paint, 0.85 * cream_line * (1 - lower))
    line = np.maximum(line, gold)
    # The letters have a shadow, as sign writers give them.
    shade = np.roll(gold, (3, 3), (0, 1)) * (1 - gold)
    a = mix(a, np.float32(paint) * 0.35, 0.8 * shade)
    sheen = 1 + 0.10 * (noise((h, w), 40, seed + 2, 3))
    a = mix(a, np.float32(GOLD), line * np.clip(0.95 * sheen, 0, 1))
    # The bead under the windows and the dark foot.
    a = mix(a, np.float32(paint) * 0.45, band(WAIST, 2.2))
    a = mix(a, (30, 26, 24), smooth(y, FOOT + 1, FOOT + 3))
    # A summer's dust, low down.
    dust = 0.10 * smooth(y, 930, 1024) * np.clip(1 + 0.5 * noise((h, w), 90, seed + 3), 0, 2)
    a = mix(a, (150, 128, 100), dust)

    relief = np.full((h, w), 150.0, np.float32)
    dome = np.zeros((h, w), np.float32)

    def rivet(cx, cy, r=5.5):
        x0, x1, y0, y1 = int(cx - 9), int(cx + 10), int(cy - 9), int(cy + 10)
        if x0 < 0 or y0 < 0 or x1 > w or y1 > h:
            return
        d2 = (x[y0:y1, x0:x1] - cx) ** 2 + (y[y0:y1, x0:x1] - cy) ** 2
        dome[y0:y1, x0:x1] = np.maximum(dome[y0:y1, x0:x1], np.sqrt(np.clip(1 - d2 / r**2, 0, 1)))

    for row in (610, 1000):
        for k in range(int(w / 45.2) + 1):
            rivet(22 + 45.2 * k, row)
    for seam in seams:
        cut = np.exp(-(((x - seam) / 1.7) ** 2)) * smooth(y, WAIST, WAIST + 6)
        # The sign writer has filled it where he wrote.
        cut = cut * (1 - nd.maximum_filter(gold, (41, 1)))
        relief -= 60 * cut
        a = mix(a, np.float32(paint) * 0.4, 0.75 * cut)
        for k in range(8):
            for side in (-24, 24):
                rivet(seam + side, 668 + 40 * k)
    # The rubbing strip, the bead, and the edge of the foot.
    relief += 46 * np.exp(-(((y - 778) / 9) ** 4)) + 60 * np.exp(-(((y - WAIST) / 5) ** 4))
    relief += 34 * dome
    edge = nd.gaussian_filter(dome, 1.6) - 0.8 * dome
    a = a * (1 - 0.35 * np.clip(edge, 0, 1))[..., None]
    rough = 58 + 6 * noise((h, w), 120, seed + 4) + 60 * dust * 10 * 0.35
    if how:
        return worn(a, rough, relief, seams, seed, paint, how)
    return a, relief, rough


def frames(a, rows):
    """The window frames of the running car, varnished dark like those of the late ride: from over the sill up to the
    cant rail, in each of the `rows` of the sheet. The grain stands upright."""
    high = a.shape[0] // rows
    top, low = (int((3.3 - y) / 2.8 * high) for y in (2.612, 1.762))
    rng = np.random.default_rng(88)
    for row in range(rows):
        g = np.zeros((low - top, a.shape[1]), np.float32)
        for wide, long, much in ((3, 60, 0.5), (9, 160, 0.35), (40, 300, 0.3)):
            n = rng.standard_normal((g.shape[0] // long + 3, g.shape[1] // wide + 3)).astype(np.float32)
            g += much * np.asarray(Image.fromarray(n).resize((g.shape[1], g.shape[0]), Image.BICUBIC))
        wood = np.float32((74, 43, 27)) * (1 + 0.20 * g[..., None])
        wood += np.clip(g, 0, None)[..., None] * np.float32((6, 3.6, 1.8))
        at = row * high
        a[at + top : at + low] = np.clip(wood, 14, 150)
        for k in range(3):
            a[at + top - 1 - k] *= 0.55 + 0.15 * k
            a[at + low + k] *= 0.55 + 0.15 * k
    return a


def livery():
    seams = [2048 + 452 * k for k in range(-4, 5) if 0 < 2048 + 452 * k < 4096]
    gold = lettering()
    a, relief, rough = panels(4096, seams, 14, CRIMSON, gold, 0.45)
    fold = lambda m: np.concatenate([m[:, :2048], m[:, 2048:]], axis=0)
    save("liveryrun88_albedo.jpg", frames(np.float32(fold(a)), 2), 93)
    save("liveryrun88_height.jpg", fold(relief), 94)
    save("liveryrun88_roughness.jpg", fold(rough)[::2, ::2])
    number = gold[655:762, 1075:1225]
    end = np.zeros((1024, 1024), np.float32)
    # On either side of the headlamp, which would hide it in the middle, as high as that and clear of the bracket.
    small = np.clip(np.asarray(Image.fromarray(number).resize((120, 86), Image.LANCZOS)), 0, 1)
    for middle in (512 - 150, 512 + 150):
        end[775 - 43:775 + 43, middle - 60:middle + 60] = small
    a, relief, rough = panels(1024, [], 15, CRIMSON, end, 0.45)
    save("liveryrunend88_albedo.jpg", frames(np.float32(a), 1), 93)
    save("liveryrunend88_height.jpg", relief, 94)
    save("liveryrunend88_roughness.jpg", rough[::2, ::2])

    # The other car, on one sheet at half the size: the side above, an end below on the left.
    figure = nine(112)
    side = gold.copy()
    side[655:762] = 0
    for cx in (1150, 2946):
        side[652:764, cx - 56:cx + 56] = figure
    front = np.zeros((1024, 1024), np.float32)
    front[668:780, 456:568] = figure
    sheets = []
    for strip, w, cut in [(side, 4096, seams), (front, 1024, [])]:
        sheets.append(panels(w, cut, 9, GREEN, strip, 1.0))
    half = lambda m: (m[::2, ::2] + m[1::2, ::2] + m[::2, 1::2] + m[1::2, 1::2]) / 4
    for i, (name, blank) in enumerate([("albedo", 110), ("height", 150), ("roughness", 60)]):
        long, short = half(sheets[0][i]), half(sheets[1][i])
        whole = np.full((1024, 2048) + long.shape[2:], blank, np.float32)
        whole[:512], whole[512:, :512] = long, short
        save(f"liverywreck88_{name}.jpg", whole, 93)


def enamel():
    """Paint on iron, a metre of it and without a seam: grey, to be tinted. Brushed on thick, chipped and grimy."""
    n = 1024
    shape = (n, n)
    strokes = noise(shape, 22, 201, 4, stretch=(6.0, 0.12))
    cloud = noise(shape, 260, 202, 4)
    a = np.full((n, n, 3), 232.0, np.float32) * (1 + 0.022 * strokes + 0.030 * cloud)[..., None]
    grime = smooth(noise(shape, 150, 203, 6), 0.1, 2.0)
    a = mix(a, (120, 104, 84), 0.42 * grime)
    runs = smooth(noise(shape, 26, 204, 4, stretch=(10.0, 0.4)), 0.9, 2.4)
    a = mix(a, (110, 88, 66), 0.32 * runs)
    chips = smooth(noise(shape, 15, 205, 5) + 0.7 * noise(shape, 190, 206, 3), 3.05, 3.2)
    rim = np.clip(nd.gaussian_filter(chips, 1.6, mode="wrap") - chips, 0, 1)
    a = mix(a, (252, 250, 244), 0.8 * rim)
    a = mix(a, (92, 62, 46), chips)
    scratch = smooth(noise(shape, 9, 207, 3, stretch=(0.12, 9.0)), 3.2, 3.8)
    a = mix(a, (150, 138, 124), 0.5 * scratch)
    save("enamel88_albedo.jpg", a, 92)
    save("enamel88_height.jpg", 150 + 5 * strokes - 34 * chips - 8 * scratch, 92)
    rough = 118 + 5 * strokes + 60 * grime + 70 * chips + 30 * runs
    save("enamel88_roughness.jpg", rough[::2, ::2], 92)


# --- The house. -------------------------------------------------------------------------------------------


def bricks():
    old = read("brick_albedo.jpg")
    light = old.mean(2)
    # The soot is what is darker than its surroundings over more than a brick.
    broad = nd.gaussian_filter(nd.percentile_filter(light[::8, ::8], 72, (7, 5), mode="wrap"), (2.2, 0.9), mode="wrap")
    broad = nd.zoom(broad, 8, order=1)
    a = old * (112 / np.clip(broad, 22, None))[..., None]
    grey = a.mean(2, keepdims=True)
    a = grey + (a - grey) * 1.02
    # And every brick has a colour of its own.
    a = a * (1 + 0.035 * noise(light.shape, 260, 3, 3))[..., None]
    save("brick88_albedo.jpg", np.clip(a, 14, 226))
    # The lower part of the wall is painted, thickly, brush over brick.
    joint = read("brick_height.jpg", "L", (2048, 2048))
    joint = np.clip((joint - np.percentile(joint, 4)) / np.ptp(np.percentile(joint, [4, 96])), 0, 1)
    paint = np.broadcast_to(np.float32((206, 200, 178)), a.shape)
    paint = paint * (0.76 + 0.24 * joint)[..., None]
    paint = paint * (1 + 0.02 * noise(joint.shape, 240, 5) + 0.012 * noise(joint.shape, 24, 6, 2, stretch=(0.5, 6)))[..., None]
    save("brickw88_albedo.jpg", paint)


def concrete():
    """The floor, swept: 8 m of it, floated smooth and polished by eighty years of boots."""
    n = 2048
    shape = (n, n)
    tone = 142 + 7.5 * noise(shape, 640, 21, 4) + 4.0 * noise(shape, 90, 22, 3) + 3.4 * noise(shape, 5, 23, 3, 0.8)
    a = np.stack([tone * 1.02, tone * 0.985, tone * 0.915], 2)
    # A few old oil spots that have gone into it, and sand grains.
    spots = smooth(noise(shape, 120, 24, 3), 2.0, 3.0)
    a = mix(a, a * 0.78, 0.7 * spots)
    grains = np.random.default_rng(25).random(shape)
    a = a * (1 - 0.16 * (grains > 0.992) + 0.10 * (grains < 0.006))[..., None]
    # Two hair cracks somebody has filled.
    crack = np.zeros(shape, np.float32)
    for seed, start, way in [(1, (300, 0), 1.35), (2, (0, 1400), 0.2)]:
        rng = np.random.default_rng(seed + 40)
        x, y, turn = float(start[0]), float(start[1]), way
        for _ in range(2600):
            turn += rng.normal(0, 0.06) + 0.012 * (way - turn)
            x, y = (x + math.cos(turn)) % n, (y + math.sin(turn)) % n
            crack[int(y), int(x)] = 1
    crack = np.clip(nd.gaussian_filter(crack, 0.8, mode="wrap") * 2.2, 0, 1)
    a = mix(a, a * 0.72, crack)
    save("floor88_albedo.jpg", a, 92)
    height = 150 + 9 * noise(shape, 300, 21, 3) + 5 * noise(shape, 5, 23, 3, 0.8) - 22 * crack
    save("floor88_height.jpg", height[::2, ::2])
    rough = 150 - 16 * noise(shape, 420, 27, 3) + 40 * spots
    save("floor88_roughness.jpg", rough[::2, ::2])


def boards():
    """The underside of the roof: 2 m of matchboard, twelve to the two metres, limed long ago."""
    n, count = 1024, 12
    y, x = np.mgrid[0:n, 0:n].astype(np.float32)
    wide = n / count
    which = np.floor(y / wide).astype(int)
    off = y / wide - which
    rng = np.random.default_rng(31)
    own = rng.random((count, 3))
    base = np.float32((178, 140, 94))
    grain = np.zeros((n, n), np.float32)
    for k in range(count):
        row = which == k
        layer = noise((n, n), 26, 100 + k, 4, 0.7, stretch=(0.22, 9))
        grain[row] = layer[row]
    light = 1 + 0.10 * (own[which, 0] - 0.5) * 2 + 0.075 * grain
    a = base * light[..., None]
    a = a * (1 + np.stack([0.03 * (own[which, 1] - 0.5), 0 * y, -0.05 * (own[which, 1] - 0.5)], 2))
    knots = np.zeros((n, n), np.float32)
    for _ in range(26):
        k, cx = rng.integers(0, count), rng.random() * n
        cy, r = (k + 0.25 + 0.5 * rng.random()) * wide, 4 + 7 * rng.random()
        dx = np.minimum(np.abs(x - cx), n - np.abs(x - cx))
        knots = np.maximum(knots, np.exp(-((dx / (1.5 * r)) ** 2 + ((y - cy) / r) ** 2) ** 1.4))
    a = mix(a, base * 0.45, 0.75 * knots)
    joint = np.exp(-((np.minimum(off, 1 - off) * wide / 2.4) ** 2))
    a = mix(a, base * 0.2, 0.9 * joint)
    save("boards88_albedo.jpg", a)
    save("boards88_height.jpg", 160 + 5 * grain - 95 * np.exp(-((np.minimum(off, 1 - off) * wide / 4.5) ** 2)))


def puddles():
    """The damp round the water: the floor grows darker towards it, and nothing has an edge."""
    w, h = 1024, 512
    halves = [(1.25, 2.1), (0.9, 1.3), (1.0, 2.3), (0.85, 1.5), (1.3, 2.0)]
    phases = [(0.4, 2.1, 4.4, 1.0), (3.3, 0.7, 5.2, 2.6), (1.9, 4.9, 0.3, 3.8), (5.6, 3.0, 2.2, 0.5), (2.7, 1.3, 3.9, 5.1)]
    out = np.zeros((h, w, 4), np.float32)
    # Wet concrete is the same concrete, darker.
    grain = 1 + 0.10 * noise((h, w), 30, 59, 4)
    out[..., :3] = np.array([84, 77, 66]) * grain[..., None]
    for i, ph in enumerate(phases):
        x0, x1 = round(w * i / 5), round(w * (i + 1) / 5)
        y, x = np.mgrid[0:h, 0 : x1 - x0].astype(np.float32)
        # The card reaches 1.6 times as far as the cell of the puddle.
        u, v = ((x + 0.5) / (x1 - x0) * 2 - 1) * 1.6, ((y + 0.5) / h * 2 - 1) * 1.6
        a = np.arctan2(v * halves[i][1], u * halves[i][0])
        lobes = 0.10 * np.sin(2 * a + ph[0]) + 0.08 * np.sin(3 * a + ph[1])
        lobes += 0.05 * np.sin(5 * a + ph[2]) + 0.03 * np.sin(8 * a + ph[3])
        far = np.hypot(u, v) / (0.69 - lobes)
        wave = 0.045 * noise((h, x1 - x0), 60, 60 + i, 4)
        far = far + wave
        # 1 is the waterline. The floor is soaked beside it and dries over a hand's breadth or three; under
        # the shallow water it shows through, until the water is deep enough to be a mirror.
        damp = 0.85 * (1 - smooth(far, 1.0, 1.62))
        # Nowhere is that quite so: it is a finger deep, and one sees the floor through what it mirrors.
        over = 0.72 + 0.28 * smooth(far, 0.45, 1.02)
        out[:, x0:x1, 3] = 255 * damp * over
    save("puddles88_albedo.png", out)


def rubble():
    """What a floor looks like where it broke, above, and what it lay on, below. A metre and a half wide."""
    w, h = 1024, 512
    rng = np.random.default_rng(71)
    # Broken concrete: pebbles of every colour in grey sand.
    tone = 122 + 9 * noise((h, w), 60, 72, 5, 0.75)
    a = np.stack([tone * 1.03, tone * 0.98, tone * 0.90], 2)
    height = 110 + 16 * noise((h, w), 40, 73, 5, 0.8)
    for size, count in [(19, 70), (12, 260), (6.5, 900), (3.5, 2200)]:
        for _ in range(count):
            r = size * (0.6 + 0.8 * rng.random())
            cx, cy = rng.random() * w, rng.random() * h
            flat, turn = 0.62 + 0.38 * rng.random(), rng.random() * math.pi
            m = int(r * 1.4 + 3)
            xs, ys = np.arange(int(cx) - m, int(cx) + m + 1), np.arange(int(cy) - m, int(cy) + m + 1)
            gx, gy = np.meshgrid(xs - cx, ys - cy)
            p = (gx * math.cos(turn) + gy * math.sin(turn)) / r
            q = (-gx * math.sin(turn) + gy * math.cos(turn)) / (r * flat)
            d = np.sqrt(np.abs(p) ** 2.4 + np.abs(q) ** 2.4)
            k = np.clip((1 - d) * r * 0.7, 0, 1)
            ix = np.ix_(ys % h, xs % w)
            stone = np.float32([(150, 143, 130), (104, 98, 92), (142, 112, 84), (174, 164, 146), (92, 82, 74)][rng.integers(5)])
            stone = stone * (0.85 + 0.3 * rng.random()) * (1.08 - 0.22 * np.clip(q + 0.4, 0, 1))[..., None]
            a[ix] = mix(a[ix], stone, k)
            rim = np.clip(1 - np.abs(d - 1.05) * r * 0.5, 0, 1)
            a[ix] *= (1 - 0.35 * rim)[..., None]
            height[ix] = mix(height[ix], 130 + 90 * np.sqrt(np.clip(1 - d**2, 0, 1)), k)
    h = 1024
    # Damp earth: dark, with stones and thin pale roots in it.
    soil = 46 + 11 * noise((h, w), 70, 81, 6, 0.75)
    b = np.stack([soil * 1.16, soil * 0.92, soil * 0.70], 2)
    deep = 110 + 26 * noise((h, w), 34, 82, 6, 0.8)
    for _ in range(840):
        r, cx, cy = 1.5 + 6 * rng.random() ** 2, rng.random() * w, rng.random() * h
        m = int(r + 3)
        xs, ys = np.arange(int(cx) - m, int(cx) + m + 1), np.arange(int(cy) - m, int(cy) + m + 1)
        gx, gy = np.meshgrid(xs - cx, ys - cy)
        d = np.hypot(gx, gy * 1.3) / r
        k = np.clip((1 - d) * r, 0, 1)
        ix = np.ix_(ys % h, xs % w)
        b[ix] = mix(b[ix], np.float32((96, 84, 70)) * (0.7 + 0.5 * rng.random()), 0.8 * k)
        deep[ix] = mix(deep[ix], 190.0, k)
    root = np.zeros((h, w), np.float32)
    for i in range(92):
        x, y, turn = rng.random() * w, rng.random() * h, rng.random() * math.tau
        thick = 0.7 + 1.7 * rng.random() ** 2
        for s in range(int(120 + 260 * rng.random())):
            turn += rng.normal(0, 0.13)
            x, y = (x + math.cos(turn)) % w, (y + math.sin(turn)) % h
            r = thick * (1 - s / 420)
            m = 3
            xs, ys = np.arange(int(x) - m, int(x) + m + 1), np.arange(int(y) - m, int(y) + m + 1)
            gx, gy = np.meshgrid(xs - x, ys - y)
            ix = np.ix_(ys % h, xs % w)
            root[ix] = np.maximum(root[ix], np.clip(r + 0.6 - np.hypot(gx, gy), 0, 1))
    b = mix(b, (146, 118, 82), 0.85 * root)
    deep = deep + 70 * root
    save("rubble88_albedo.jpg", np.concatenate([a, b[: h // 2]]), 92)
    save("rubble88_height.jpg", np.concatenate([height, deep[: h // 2]]), 92)
    # The ground the rails came out of is that earth as well, without a seam.
    save("earth88_albedo.jpg", b, 92)
    save("earth88_height.jpg", deep, 92)


for part in [livery, enamel, bricks, concrete, boards, puddles, rubble]:
    if len(sys.argv) < 3 or part.__name__ in sys.argv[2:]:
        part()
        print(part.__name__, flush=True)
