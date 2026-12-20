"""Draws what eight months of building left on the floor and the walls, all with transparency:
wear.webp (the whole floor: damp, dust, spills, trodden ways), marks.webp (an atlas of tyre track,
boot prints, chalk lines and setting-out words) and damp.webp (an atlas of stains on a wall), which
is left as it is without the picture.

  python3 -I assets/whale/tools/paint_floor.py [<picture of six stains on bare concrete>]
"""
import math, os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
fonts = os.path.join(os.path.dirname(here), "shared", "fonts")
font = lambda size: ImageFont.truetype(os.path.join(fonts, "Inter-SemiBold.ttf"), size)

def noise(w, h, cells, seed, octaves=4, stretch=1.0):
    out, amp, total = np.zeros((h, w), np.float32), 1.0, 0.0
    for k in range(octaves):
        r = np.random.default_rng(seed * 31 + k)
        n = cells * 2 ** k
        small = r.random((max(2, int(n * h / w * stretch)) + 3, n + 3)).astype(np.float32)
        big = Image.fromarray(small).resize((w, h), Image.BICUBIC)
        out += np.asarray(big) * amp; total += amp; amp *= 0.55
    out /= total
    return (out - out.min()) / (out.max() - out.min())

step = lambda a, b, x: (lambda k: k * k * (3 - 2 * k))(np.clip((x - a) / (b - a), 0, 1))

def over(base, color, a):
    """Lays `color` at opacity `a` over the straight-alpha picture `base`."""
    a = np.clip(a, 0, 1)[..., None]
    old = base[..., 3:]
    out = a + old * (1 - a)
    rgb = (np.array(color, np.float32) / 255 * a + base[..., :3] * old * (1 - a)) / np.maximum(out, 1e-4)
    return np.dstack([rgb, out])

def save(pic, name, quality=80):
    Image.fromarray((np.clip(pic, 0, 1) * 255).astype(np.uint8)).save(
        os.path.join(here, name), quality=quality, method=6, exact=True)

# --- The floor, 30 by 24 metres ---------------------------------------------------------------
W, H = 1536, 1228
x = np.linspace(-15, 15, W, dtype=np.float32)[None].repeat(H, 0)
z = np.linspace(-12, 12, H, dtype=np.float32)[:, None].repeat(W, 1)
pic = np.zeros((H, W, 4), np.float32); pic[..., :3] = 0.3
fine, broad, mid = noise(W, H, 60, 1), noise(W, H, 7, 2), noise(W, H, 22, 3)
spot = lambda px, pz, r: np.hypot(x - px, z - pz) / r
edge = lambda d, lo, hi: 1 - step(lo, hi, d)
river = 0.9 + 2.7 * np.sin(0.27 * (x + 2.2))
off = (z - river) / np.hypot(1, 2.7 * 0.27 * np.cos(0.27 * (x + 2.2)))
# Bays cast one after the other, each its own grey.
bay = np.random.default_rng(8).uniform(-1, 1, (8, 10))
tone = bay[np.clip(((z + 12) / 4).astype(int), 0, 7), np.clip(((x + 15) / 5).astype(int), 0, 9)]
pic = over(pic, (66, 64, 60), np.clip(tone, 0, 1) * 0.34)
pic = over(pic, (218, 211, 198), np.clip(-tone, 0, 1) * 0.22)
for line in [np.abs((x + 15) % 5 - 2.5) - 2.5, np.abs((z + 12) % 4 - 2) - 2]:
    pic = over(pic, (40, 38, 35), np.exp(-(line / 0.022) ** 2) * 0.75)
    pic = over(pic, (60, 56, 50), np.exp(-(line / 0.16) ** 2) * 0.20 * mid)
# Damp that comes up, darkest along the walls, the river and the puddles.
wall = np.minimum(15 - np.abs(x), 12 - np.abs(z))
damp = step(0.50, 0.78, broad * 0.62 + 0.30 * mid + 0.20 * np.exp(-wall / 1.2) + 0.12 * np.exp(-(np.abs(off) - 1.7) / 0.7))
pic = over(pic, (58, 54, 48), damp * (0.42 + 0.16 * fine))
rim = np.exp(-((damp - 0.35) / 0.16) ** 2)
pic = over(pic, (196, 190, 176), rim * 0.16 * fine)
PUDDLES = [(1.9, -6.5, 1.5), (9.3, -8.3, 1.35), (-4.3, 5.8, 1.9), (12.8, 3.6, 0.9), (-2.1, 7.9, 1.1), (8.2, -5.3, 0.9)]
for px, pz, r in PUDDLES:
    pic = over(pic, (44, 41, 37), edge(spot(px, pz, r) + 0.7 * (mid - 0.5), 0.75, 1.55) * 0.62)
# Cement round the mixer and the bags, sand round the heap, sawdust by the bench.
for px, pz, r, c, a in [(4.4, 7.1, 2.4, (214, 212, 206), 0.62), (3.0, 10.4, 1.9, (206, 204, 198), 0.6), (13.0, -7.7, 2.6, (172, 138, 88), 0.72),
                        (8.6, 8.3, 1.7, (190, 152, 98), 0.5), (12.6, 8.9, 1.6, (200, 196, 188), 0.3), (-7.8, 2.0, 1.9, (205, 202, 195), 0.45)]:
    pic = over(pic, c, edge(spot(px, pz, r) + 0.9 * (fine - 0.5) + 0.5 * (mid - 0.5), 0.35, 1.15) * a * (0.35 + 0.65 * step(0.35, 0.7, fine)))
# Ways trodden between them, dusty in the middle.
def path(points, wide, color, a):
    global pic
    d = np.full((H, W), 99.0, np.float32)
    for (ax, az), (bx, bz) in zip(points, points[1:]):
        dx, dz = bx - ax, bz - az
        t = np.clip(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz), 0, 1)
        d = np.minimum(d, np.hypot(x - ax - t * dx, z - az - t * dz))
    pic = over(pic, color, edge(d / wide + 0.8 * (mid - 0.5), 0.3, 1.1) * a * (0.5 + 0.5 * fine))
path([(-4, 11), (-6.6, 8.0), (-7.1, 5.4), (-4.7, 2.6)], 0.9, (206, 198, 182), 0.42)
path([(-4.2, -2.5), (-3, -6), (3.4, -9.8), (8.4, -10), (11.4, -10)], 0.8, (206, 198, 182), 0.34)
path([(-4, 11), (-0.8, 9.4), (3, 8.4), (7, 8.4), (10, 7)], 0.8, (206, 198, 182), 0.40)
# Drips of paint and oil.
r = np.random.default_rng(4)
fat = 4     # drawn larger and made smaller, or a drop of two pixels is a clover leaf
dots = Image.new("L", (W * fat, H * fat), 0); d = ImageDraw.Draw(dots)
for _ in range(900):
    px, py, s = r.uniform(0, W), r.uniform(0, H), abs(r.normal(0, 1.5)) + 0.5
    box = [px - s, py - s * r.uniform(0.7, 1.2), px + s, py + s]
    d.ellipse([v * fat for v in box], fill=int(r.uniform(60, 190)))
dots = dots.resize((W, H), Image.LANCZOS).filter(ImageFilter.GaussianBlur(0.8))
pic = over(pic, (46, 43, 40), np.asarray(dots, np.float32) / 255)
pic[..., 3] *= step(1.72, 1.80, np.abs(off))
save(pic, "wear.webp", 78)

# --- Marks, an atlas of 1024 ----------------------------------------------------------------
S = 1024
atlas = np.zeros((S, S, 4), np.float32); atlas[..., :3] = 0.8
def put(mask, box, color):
    """`mask` (0..1) into `box` = (left, top) of the atlas."""
    h, w = mask.shape; l, t = box
    atlas[t:t + h, l:l + w] = over(atlas[t:t + h, l:l + w], color, mask)
# A dumper's tyre, 0..256 px: 2.0 m long, 0.5 m wide, carries on over its ends.
h, w = 256, S
yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
v, u = yy / h * 2 - 1, xx / w * 16
bar = np.abs(((u + np.abs(v) * 0.9 + 0.5 * (v > 0)) % 1) - 0.5) * 2
lug = step(0.28, 0.66, bar) * step(0.90, 0.72, np.abs(v)) * step(0.01, 0.12, np.abs(v))
ends = lambda n: n * 0.5 + np.roll(n, w // 2, 1) * 0.5
worn = step(0.40, 0.72, ends(noise(w, h, 9, 11))) * (0.45 + 0.55 * ends(noise(w, h, 60, 13)))
put(step(1.0, 0.6, np.abs(v)) * 0.42 * ends(noise(w, h, 14, 12)), (0, 0), (168, 156, 134))
put(lug * worn * 0.90, (0, 0), (46, 40, 33))
# Boot prints, left and right, 0.36 m boxes of 192 px.
def boot(mirror, seed):
    n = 192
    yy, xx = np.mgrid[0:n, 0:n].astype(np.float32) / n * 2 - 1
    xx = xx * (-1 if mirror else 1)
    middle = 0.05 * np.sin(yy * 2.2)
    half = np.where(yy < 0.18, 0.31 * np.sqrt(np.clip(1 - ((yy + 0.33) / 0.60) ** 2, 0, 1)) ** 0.8, 0.235 * np.sqrt(np.clip(1 - ((yy - 0.55) / 0.37) ** 2, 0, 1)) ** 0.6)
    sole = step(0.03, -0.02, np.abs(xx - middle) - half) * (np.abs(yy - 0.20) > 0.035)
    rib = np.where(yy < 0.18, (yy * 9 + np.abs(xx - middle) * 4) % 1, (yy * 8) % 1)
    return sole * step(0.28, 0.42, np.abs(rib - 0.5) * 2) * step(0.30, 0.65, noise(n, n, 5, seed))
for k in range(4):
    put(boot(k % 2 == 1, 20 + k) * 0.82, (k * 192, 256), (70, 62, 53))
# One in pale dust, for the wall.
put(np.clip(boot(False, 33) * 1.2, 0, 1) * 0.85, (812, 829), (206, 200, 188))
# A snapped chalk line, 448..480 px, 2.0 m long.
yy, xx = np.mgrid[0:32, 0:S].astype(np.float32)
line = np.exp(-((yy - 15.5) / 3.2) ** 2) * step(0.20, 0.45, noise(S, 32, 90, 31)) + 0.18 * np.exp(-((yy - 15.5) / 8) ** 2) * noise(S, 32, 60, 32)
put(np.clip(line, 0, 1), (0, 448), (190, 214, 232))
# Words somebody sprayed or chalked where things were to stand.
def words(text, size, box, color, rough, seed):
    l, t, w, h = box
    im = Image.new("L", (w, h), 0)
    ImageDraw.Draw(im).multiline_text((w / 2, h / 2), text, font=font(size), fill=255, anchor="mm", align="center", spacing=size * 0.15)
    im = im.rotate(np.random.default_rng(seed).uniform(-2, 2), Image.BICUBIC).filter(ImageFilter.GaussianBlur(1.2))
    m = np.asarray(im, np.float32) / 255
    put(step(0.25, 0.75, m) * (1 - rough + rough * step(0.25, 0.6, noise(w, h, 40, seed))), (l, t), color)
blue, orange, white = (186, 212, 232), (224, 92, 30), (236, 234, 226)
words("SNACK BAR", 92, (0, 490, 560, 120), blue, 0.75, 41)
words("LOCKERS", 92, (560, 490, 464, 120), blue, 0.75, 42)
words("WHALE HANGS HERE", 72, (0, 612, 800, 104), orange, 0.35, 43)
words("KEEP CLEAR", 84, (0, 716, 560, 110), orange, 0.45, 44)
words("TOWELS", 92, (560, 716, 464, 110), blue, 0.75, 45)
words("2400", 60, (800, 612, 224, 104), blue, 0.6, 46)
# A surveyor's cross in a ring, and an arrow.
im = Image.new("L", (196, 196), 0); d = ImageDraw.Draw(im)
d.ellipse([34, 34, 162, 162], outline=255, width=9); d.line([98, 6, 98, 190], fill=255, width=9); d.line([6, 98, 190, 98], fill=255, width=9)
put(np.asarray(im.filter(ImageFilter.GaussianBlur(1.6)), np.float32) / 255 * (0.5 + 0.5 * step(0.2, 0.6, noise(196, 196, 24, 51))), (0, 828), orange)
im = Image.new("L", (300, 196), 0); d = ImageDraw.Draw(im)
d.line([20, 98, 270, 98], fill=255, width=15); d.line([200, 40, 276, 98, 200, 156], fill=255, width=15, joint="curve")
put(np.asarray(im.filter(ImageFilter.GaussianBlur(1.8)), np.float32) / 255 * (0.5 + 0.5 * step(0.2, 0.6, noise(300, 196, 24, 52))), (200, 828), orange)
words("SITE HOOTER", 35, (768, 256, 256, 60), (24, 24, 24), 0.25, 53)
im = Image.new("L", (256, 64), 0); d = ImageDraw.Draw(im)
for k in range(-1, 5):
    d.polygon([(k * 64, 64), (k * 64 + 32, 64), (k * 64 + 96, 0), (k * 64 + 64, 0)], fill=255)
put(np.asarray(im, np.float32) / 255 * (0.80 + 0.20 * step(0.2, 0.5, noise(256, 64, 30, 54))), (768, 330), (26, 25, 24))
# A splash of set mortar.
yy, xx = np.mgrid[0:196, 0:300].astype(np.float32)
blob = noise(300, 196, 6, 61) * 1.25 - np.hypot((xx - 150) / 150, (yy - 98) / 98)
put(step(-0.18, -0.10, blob) * 0.9, (510, 828), (176, 173, 166))
save(np.clip(atlas, 0, 1), "marks.webp", 84)

# --- Stains on a wall, an atlas of 1024 ------------------------------------------------------
# Six of them out of the picture, 341 x 341 each, and below them two strips of damp come up from the
# floor, 1024 x 171 each, that fade out at both ends. Each is used once or twice, never in a row.
if len(sys.argv) < 2: sys.exit()
stains = np.asarray(Image.open(sys.argv[1]).convert("RGB"), np.float32) / 255
atlas = np.zeros((S, S, 4), np.float32); atlas[..., :3] = 0.2
rows, cols = stains.shape[0] // 2, stains.shape[1] // 3
for k in range(6):
    c = stains[k // 3 * rows:(k // 3 + 1) * rows, k % 3 * cols:(k % 3 + 1) * cols]
    h, w = c.shape[:2]
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32) / max(h, w)
    rim = np.minimum(xx, w / max(h, w) - xx) < 0.10
    basis = np.stack([np.ones_like(xx), xx, yy, xx * yy], -1)
    bare = np.dstack([basis @ np.linalg.lstsq(basis[rim], c[rim][:, n], rcond=None)[0] for n in range(3)])
    off = c - bare
    if k == 3: off[: int(h * 0.33)] = 0          # the bolt itself stays in the picture
    strong = np.abs(off).max(-1)
    soft = np.asarray(Image.fromarray((strong.clip(0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(5)), np.float32) / 255
    keep = step(0.035, 0.09, soft) * step(0.0, 0.10, np.minimum(xx, w / max(h, w) - xx)) * step(0.0, 0.05, h / max(h, w) - yy)
    # As dark as the picture has it on grey blocks, whatever the light there.
    a = np.clip(strong / 0.36, 0, 1) * keep
    rgb = np.clip(bare + off / np.maximum(strong / 0.36, 1e-3)[..., None], 0, 1)
    pale = step(0.0, 0.05, off.mean(-1))[..., None]        # salt is white, not blue
    rgb = rgb * (1 - pale) + rgb.mean(-1, keepdims=True) * np.array([1.0, 0.985, 0.95]) * pale
    rgb = np.where(a[..., None] > 0.02, rgb, 0.25)
    cell = np.dstack([rgb, a]); s = 341
    out = np.dstack([np.asarray(Image.fromarray(cell[..., n].astype(np.float32)).resize((s, s), Image.LANCZOS)) for n in range(4)])
    atlas[k // 3 * s:(k // 3 + 1) * s, k % 3 * s:(k % 3 + 1) * s] = np.clip(out, 0, 1)
for k in range(2):
    W, H = 1024, 171
    yy = np.linspace(0, 1, H, dtype=np.float32)[:, None].repeat(W, 1); u = np.linspace(0, 1, W)[None]
    high = 0.30 + 0.62 * noise(W, 4, 5, 90 + k, 5).mean(0)[None]          # how far up it came
    fine, grain = noise(W, H, 60, 92 + k), noise(W, H, 160, 94 + k)
    line = (1 - yy) / high + 0.16 * (fine - 0.5)
    ends = step(0, 0.14, u) * step(1, 0.86, u)
    pic = np.zeros((H, W, 4), np.float32); pic[..., :3] = 0.2
    pic = over(pic, (44, 42, 36), step(1.02, 0.35, line) * (0.46 + 0.20 * grain) * ends)
    pic = over(pic, (216, 212, 202), np.exp(-((line - 1.02) / 0.05) ** 2) * step(0.35, 0.65, grain) * step(0.3, 0.6, fine) * 0.62 * ends)
    pic = over(pic, (212, 207, 195), step(0.62, 0.85, fine) * step(1.5, 0.9, line) * step(0.45, 0.8, grain) * 0.30 * ends)
    atlas[682 + k * H:682 + (k + 1) * H] = pic
save(atlas, "damp.webp", 76)
