"""Paints what the set outside is made of: plywood and canvas flats, crepe paper, coachwork, and the
grass matting its ground is covered with. The cells are those of paints.py, but a cell is 2.9 metres
of the set here: python3 -I flats.py (needs numpy, PIL)."""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CELL = 512
METRE = CELL * 0.88 / 2.857
rng = np.random.default_rng(1938)

def cloud(n, scale):
    """Smooth noise that wraps, about 0 with a spread of 1; `scale` = waves down and across."""
    f = np.fft.rfft2(rng.standard_normal((n, n)))
    fy = np.abs(np.fft.fftfreq(n))[:, None] * n / scale[0]
    fx = np.fft.rfftfreq(n)[None] * n / scale[1]
    x = np.fft.irfft2(f * np.exp(-(fy**2 + fx**2)), s=(n, n))
    return x / x.std()

def rgb(hexed):
    return np.array([hexed >> 16, hexed >> 8 & 255, hexed & 255]) / 255

def save(x, name, quality=88):
    Image.fromarray((np.clip(x, 0, 1) * 255).astype(np.uint8)).save(os.path.join(HERE, name), quality=quality)

def lines(n, places, thick):
    """1 on lines at `places` along the first axis, falling off over `thick` pixels."""
    at = np.arange(n)[:, None]
    return np.max([np.exp(-((at - p) / thick) ** 2) for p in places], axis=0) * np.ones((1, n))

def screws(n, seams, metre):
    """Heads of screws on both sides of every seam, both ways: round, and a little sunk."""
    y, x = np.mgrid[0:n, 0:n].astype(float)
    dots = np.zeros((n, n))
    step, off, r = 0.20 * metre, 0.035 * metre, max(0.010 * metre, 1.3)
    for s in seams:
        for side in (-off, off):
            for k in np.arange(step * 0.5, n, step):
                for a, b in ((y, x), (x, y)):
                    dots = np.maximum(dots, np.exp(-(((a - s - side) ** 2 + (b - k) ** 2) / r**2) ** 2))
    return dots

def ply(n, metre, colour, seams, worn=1.0):
    """Sheets of plywood with two coats of paint on them, that have been carried about."""
    broad, grain = cloud(n, (5, 4)), cloud(n, (14, 210))
    brush = 0.6 * cloud(n, (9, 150)) + 0.4 * cloud(n, (150, 9))
    seam = np.maximum(lines(n, seams, 1.1), lines(n, seams, 1.1).T)
    lip = np.maximum(lines(n, seams, 6.0), lines(n, seams, 6.0).T)
    heads = screws(n, seams, metre)
    runs = np.clip(cloud(n, (3, 60)) - 1.5, 0, 1) * np.clip(broad, 0, 1)
    tone = 1 + 0.045 * broad + 0.045 * brush + 0.02 * grain
    chips = np.clip((0.7 * cloud(n, (40, 26)) + 1.9 * lip - 2.55) * 3.0, 0, 1) * worn
    x = colour[None, None] * tone[..., None]
    x = x * (1 - 0.17 * worn * runs[..., None] * np.array([0.6, 0.9, 1.2]))
    wood = np.array([0.66, 0.50, 0.33])[None, None] * (1 + 0.10 * grain[..., None])
    x = x * (1 - chips[..., None]) + wood * chips[..., None]
    x = x * (1 - 0.72 * seam[..., None]) * (1 - 0.42 * heads[..., None]) * (1 - 0.08 * lip[..., None])
    high = 0.6 + 0.010 * brush + 0.012 * grain - 0.30 * seam - 0.10 * heads - 0.05 * chips
    rough = 0.52 + 0.05 * broad + 0.04 * brush + 0.25 * chips
    return x, high, rough

def crepe(n, colour):
    """Crepe paper: fine wrinkles one way, a few folds, and paler where it is stretched."""
    fine = cloud(n, (3, 85))
    folds = cloud(n, (4, 12))
    tone = 1 + 0.075 * fine + 0.09 * folds
    x = colour[None, None] * tone[..., None]
    x = x + (1 - x) * (0.10 * np.clip(folds, 0, 2))[..., None]
    return x, 0.5 + 0.055 * fine + 0.05 * folds, np.full((n, n), 0.88)

def canvas(n, colour, coarse=0.05):
    """Sized canvas with scene paint scumbled on."""
    weave = np.sin(np.arange(n) * 2.1)[:, None] * np.sin(np.arange(n) * 2.1)[None]
    broad, dabs = cloud(n, (6, 6)), cloud(n, (34, 26))
    tone = 1 + 0.07 * broad + 0.07 * dabs + coarse * 0.4 * weave
    x = colour[None, None] * tone[..., None]
    return x, 0.5 + 0.02 * weave + 0.012 * dabs, 0.86 + 0.04 * broad

def slates(n, metre, colour):
    """Slates that a scene painter has painted on canvas."""
    x, high, rough = canvas(n, colour)
    y0, x0 = np.mgrid[0:n, 0:n].astype(float)
    tall, wide = 0.357 * metre * 2.857 / (0.357 * 8), 0.25 * metre
    tall = n / 10
    row = np.floor(y0 / tall)
    across = (x0 + row % 2 * wide * 0.5) / wide
    own = np.sin(row * 12.9 + np.floor(across) * 78.2) * 43758.5
    own = own - np.floor(own)
    edge = np.exp(-(((y0 / tall) % 1) * 7.0)) + 0.8 * np.exp(-((((across % 1) - 0.5).__abs__() - 0.5) * wide / 1.2) ** 2)
    x = x * (0.80 + 0.36 * own)[..., None] * (1 - 0.48 * np.clip(edge, 0, 1))[..., None]
    return x, high - 0.05 * edge, rough

def lacquer(n, colour):
    """Coach paint, rubbed down and varnished, with fine scratches."""
    broad, wipe, scratch = cloud(n, (4, 4)), cloud(n, (120, 5)), cloud(n, (200, 30))
    marks = np.clip(scratch - 2.6, 0, 1)
    x = colour[None, None] * (1 + 0.05 * broad + 0.025 * wipe)[..., None] + 0.16 * marks[..., None]
    return x, 0.5 + 0.004 * wipe - 0.02 * marks, 0.27 + 0.05 * broad + 0.03 * wipe + 0.2 * marks

def gloss(n, colour):
    """White paint on wood, with the laps of the brush in it."""
    broad, brush = cloud(n, (4, 4)), cloud(n, (5, 110))
    x = colour[None, None] * (1 + 0.03 * broad + 0.025 * brush)[..., None]
    return x, 0.5 + 0.012 * brush, 0.46 + 0.04 * broad + 0.03 * brush

def wool(n, colour):
    """Melton, brushed."""
    nap, broad = cloud(n, (70, 90)), cloud(n, (5, 5))
    x = colour[None, None] * (1 + 0.10 * nap + 0.06 * broad)[..., None]
    return x, 0.5 + 0.02 * nap, 0.93 + 0.02 * nap

def oilskin(n, colour):
    """Waxed cotton with soft creases that have rubbed pale."""
    soft, fine = cloud(n, (9, 11)), cloud(n, (90, 90))
    crease = np.clip(1 - np.abs(cloud(n, (7, 5))) * 7, 0, 1) ** 2
    x = colour[None, None] * (1 + 0.055 * soft + 0.02 * fine)[..., None]
    x = x + (1 - x) * 0.12 * crease[..., None]
    return x, 0.5 + 0.05 * soft + 0.05 * crease + 0.006 * fine, 0.42 + 0.05 * soft + 0.10 * crease

SEAMS = (CELL * 0.06, CELL * 0.50, CELL * 0.94)
sheets = lambda c, worn=1.0: ply(CELL, METRE, rgb(c), SEAMS, worn)
paper = lambda c: crepe(CELL, rgb(c))
CELLS = [
    slates(CELL, METRE, rgb(0x5E6A75)), canvas(CELL, rgb(0x3E403E)), canvas(CELL, rgb(0x0D0F13)), sheets(0x1C948F),
    sheets(0xD9674F), sheets(0xDFAE34), lacquer(CELL, rgb(0x9C2A26)), gloss(CELL, rgb(0xE9E4D6)),
    paper(0xD63A26), paper(0xEFAE22), paper(0xF2EDE0), paper(0x4F8238),
    canvas(CELL, rgb(0x6B523A), 0.12), canvas(CELL, rgb(0xD6A27C)), wool(CELL, rgb(0x2B4760)), oilskin(CELL, rgb(0xF0B614)),
]
size = 4 * CELL
albedo, high, rough = np.zeros((size, size, 3)), np.zeros((size, size)), np.zeros((size, size))
for k, (a, h, r) in enumerate(CELLS):
    here = np.s_[k // 4 * CELL:(k // 4 + 1) * CELL, k % 4 * CELL:(k % 4 + 1) * CELL]
    albedo[here], high[here], rough[here] = a, h, r
save(albedo, "flats_albedo.jpg", 86); save(high, "flats_height.jpg", 84)
save(rough[::2, ::2], "flats_roughness.jpg", 80)

# The walls of the cinema: flats four by eight feet, painted to look like render. 2.44 metres each way.
N = 1024
M = N / 2.44
a, h, r = ply(N, M, rgb(0xE6D3AE), (2.0, N * 0.5, N - 2.0), 0.8)
stipple = np.clip(cloud(N, (150, 150)) - 0.6, 0, 2)
a = a * (1 - 0.06 * stipple[..., None]) * (1 + 0.03 * cloud(N, (30, 30)))[..., None]
save(a, "plywood_albedo.jpg", 86); save(h + 0.006 * stipple, "plywood_height.jpg", 84)
save((r + 0.2)[::2, ::2], "plywood_roughness.jpg", 80)

# Grass matting: rows of dyed raffia sewn to a cloth, as greys about the middle one. It tiles.
N = 1024
BLADES = 52000
sheet = Image.new("L", (N, N), 74)
high = Image.new("L", (N, N), 40)
one, two = ImageDraw.Draw(sheet), ImageDraw.Draw(high)
for k in range(BLADES):
    up = k / BLADES
    x, y = rng.uniform(0, N, 2)
    way = rng.normal(1.2, 0.95)
    long = rng.uniform(16, 44)
    dx, dy = np.cos(way) * long, np.sin(way) * long
    bright = int(np.clip(66 + 92 * up + rng.normal(0, 20), 20, 245))
    for ox in (-N, 0, N):
        for oy in (-N, 0, N):
            if -60 < x + ox < N + 60 and -60 < y + oy < N + 60:
                p = [(x + ox, y + oy), (x + ox + dx, y + oy + dy)]
                one.line(p, fill=bright, width=2 + int(k % 3 == 0))
                two.line(p, fill=int(40 + 190 * up), width=3)
grass = np.asarray(sheet.filter(ImageFilter.GaussianBlur(0.6))).astype(float) / 255
grass = grass * (1 + 0.10 * cloud(N, (5, 5)))
rows = np.sin(np.arange(N) / N * np.pi * 2 * 8)[:, None]
grass = grass * (1 + 0.07 * rows)
grass = grass / grass.mean() * 0.42
save(grass, "matting.jpg", 82)
save(np.asarray(high.filter(ImageFilter.GaussianBlur(1.0))).astype(float) / 255, "matting_height.jpg", 80)
