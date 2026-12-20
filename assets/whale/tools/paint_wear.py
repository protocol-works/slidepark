"""Draws the lower half of marks.webp, what the last week of building left on the floor and the walls,
with transparency: dirt in the joints of the planks, the line where water once stood, a snapped chalk
line, what runs out of weep holes and from under bare steel, cast-in lifting sockets, stencils, level
marks and notes, boots and a gull's feet in screed that was still wet, trowel strokes, droppings of
mortar. `week.rs` and `planks.rs` know where each of them is. The upper half
is left as `paint_floor.py` drew it: this comes after that one.

  python3 -I assets/whale/tools/paint_wear.py
"""
import math, os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
face = os.path.join(os.path.dirname(here), "shared", "fonts", "Inter-SemiBold.ttf")
S = 1024
pic = np.zeros((S, S, 4), np.float32); pic[..., :3] = 0.35
step = lambda a, b, x: (lambda k: k * k * (3 - 2 * k))(np.clip((x - a) / (b - a), 0, 1))

def noise(w, h, size, seed, octaves=4, squash=1.0):
    """Cloudy noise with spots about `size` pixels wide that repeats from left to right."""
    out, amp, total = np.zeros((h, w), np.float32), 1.0, 0.0
    for k in range(octaves):
        s = max(1.0, size / 2 ** k)
        r = np.random.default_rng(seed * 31 + k)
        nx, ny = max(2, round(w / s)), max(2, round(h / s * squash))
        small = r.random((ny + 1, nx)).astype(np.float32)
        small = np.hstack([small[:, -2:], small, small[:, :2]])
        scale = w / nx
        big = Image.fromarray(small).resize((round(small.shape[1] * scale), h), Image.BICUBIC)
        big = np.asarray(big)[:, round(2 * scale):][:, :w]
        big = np.pad(big, ((0, 0), (0, w - big.shape[1])), mode="edge")
        out += big * amp; total += amp; amp *= 0.55
    out /= total
    return np.clip((out - out.mean()) / (out.std() * 4) + 0.5, 0, 1)

def put(x, y, color, a):
    """Lays `color` at opacity `a`, an array, over the picture with its corner at (x, y)."""
    h, w = a.shape
    part = pic[y:y + h, x:x + w]
    a = np.clip(a, 0, 1)[..., None]; old = part[..., 3:]
    out = a + old * (1 - a)
    rgb = (np.array(color, np.float32) / 255 * a + part[..., :3] * old * (1 - a)) / np.maximum(out, 1e-4)
    pic[y:y + h, x:x + w] = np.dstack([np.where(out > 1e-4, rgb, part[..., :3]), out])

def soften(a, r):
    """`a`, an array of 0..1, blurred by `r` pixels."""
    n = max(1, int(3 * r)); k = np.exp(-(np.arange(-n, n + 1) / r) ** 2 / 2); k /= k.sum()
    for axis in (0, 1):
        a = np.apply_along_axis(lambda x: np.convolve(np.pad(x, n, mode="edge"), k, "valid"), axis, a)
    return a.astype(np.float32)

def grid(w, h):
    return np.meshgrid(np.arange(w, dtype=np.float32) + 0.5, np.arange(h, dtype=np.float32) + 0.5)

def words(x, y, w, h, text, size, color, worn, seed, turn=0.0, bridge=False):
    """A line of letters in the middle of the cell."""
    big = Image.new("L", (w * 3, h * 3), 0)
    d = ImageDraw.Draw(big)
    font = ImageFont.truetype(face, size * 3)
    wide = sum(d.textlength(c, font=font) + size * 0.18 for c in text)
    px = (w * 3 - wide) / 2
    for c in text:
        d.text((px, h * 1.5), c, font=font, fill=255, anchor="lm")
        if bridge and c in "ADOPQR0468":
            mid = px + d.textlength(c, font=font) / 2
            d.rectangle([mid - size * 0.09, 0, mid + size * 0.09, h * 3], fill=0)
        px += d.textlength(c, font=font) + size * 0.18
    big = big.rotate(turn, Image.BICUBIC).filter(ImageFilter.GaussianBlur(1.6)).resize((w, h), Image.LANCZOS)
    a = np.asarray(big, np.float32) / 255
    rub = step(worn - 0.10, worn + 0.12, noise(w, h, 22, seed)) * (0.62 + 0.38 * noise(w, h, 4, seed + 1, 2))
    put(x, y, color, a * rub)

# --- Joints of the planks: 1024 px are 2.4 m, 40 px are 94 mm, the joint itself at a third ----------
w, h = 1024, 40; u, v = grid(w, h); n, f = noise(w, h, 90, 1, squash=0.3), noise(w, h, 9, 2)
put(0, 0, (22, 20, 17), np.exp(-((v - 13) / 2.0) ** 2) * 0.92)
put(0, 0, (46, 42, 34), np.exp(-((v - 13) / 5.0) ** 2) * 0.45)
put(0, 0, (58, 52, 42), step(38, 14, v) * step(8, 14, v) * step(0.35, 0.8, n) * (0.35 + 0.5 * f) * 0.62)
put(0, 0, (214, 208, 194), np.exp(-((v - 17 - 3 * f) / 1.6) ** 2) * step(0.60, 0.8, noise(w, h, 60, 3)) * 0.55)

# --- The line where water stood: 1024 px are 3.2 m, 112 px are 0.35 m -------------------------------
w, h, y0 = 1024, 112, 48; u, v = grid(w, h)
wob = (noise(w, 4, 120, 5)[1] - 0.5) * 5
line = 20 + wob[None]
body = step(0, 10, v - line)
put(0, y0, (86, 76, 58), body * (0.26 + 0.30 * noise(w, h, 40, 6)) * (1 - 0.35 * step(40, 112, v)))
for k, (off, strong) in enumerate([(0, 0.80), (9, 0.35), (24, 0.42), (47, 0.22)]):
    thin = 1.1 + 1.3 * noise(w, 4, 30, 7 + k)[1][None]
    gone = step(0.22, 0.5, noise(w, 4, 70, 17 + k)[1])[None]
    put(0, y0, (206, 198, 178), np.exp(-((v - line - off) / thin) ** 2) * strong * gone)
    put(0, y0, (54, 47, 36), np.exp(-((v - line - off - 4) / 3.2) ** 2) * strong * 0.55 * gone)
put(0, y0, (48, 43, 33), step(88, 112, v) * (0.30 + 0.4 * noise(w, h, 16, 27)))

# --- A snapped chalk line: 1024 px are 2.4 m, 16 px are 36 mm ----------------------------------------
w, h, y0 = 1024, 16, 168; u, v = grid(w, h)
a = np.exp(-((v - 8) / 1.5) ** 2) * (0.35 + 0.65 * step(0.25, 0.7, noise(w, h, 26, 30, squash=0.3)))
a += np.exp(-((v - 8) / 4.5) ** 2) * 0.30 * step(0.45, 0.8, noise(w, h, 10, 31))
put(0, y0, (44, 84, 168), a * 0.95)

# --- Out of a weep hole: lime and rust, 128 x 320 px are 0.26 x 0.65 m ------------------------------
for k in range(3):
    w, h, x0, y0 = 128, 320, k * 128, 192; u, v = grid(w, h); t = v / h
    way = 64 + (noise(h, 4, 110, 40 + k)[1][:, None] - 0.5) * 22 * t
    wide = 9 + 15 * step(0, 0.5, t) * (0.6 + 0.8 * noise(w, h, 60, 44 + k))
    s = np.abs(u - way) / wide
    end = step(1.0, 0.45 + 0.1 * k, t + 0.16 * (noise(w, h, 14, 48 + k, squash=0.25) - 0.5))
    run = step(1.1, 0.3, s) * end * step(0, 0.02, t)
    threads = step(0.35, 0.75, noise(w, h, 7, 52 + k, squash=0.08))
    put(x0, y0, (70, 60, 46), run * 0.50)
    put(x0, y0, (126, 70, 34), run * step(0.8, 0.1, s) * threads * (0.75 - 0.5 * t) * (0.55 if k == 1 else 0.85))
    rim = np.exp(-((s - 0.78) / 0.22) ** 2) * end
    put(x0, y0, (222, 216, 202), rim * step(0.3, 0.7, noise(w, h, 18, 56 + k)) * 0.75)
    put(x0, y0, (230, 224, 210), run * np.exp(-((s - 0.1) / 0.2) ** 2) * step(0.55, 0.7, noise(w, h, 9, 60 + k, squash=0.1)) * 0.8)

# --- From under bare steel, 128 x 256 px are 0.16 x 0.32 m -------------------------------------------
for k in range(2):
    w, h, x0, y0 = 128, 256, 384 + k * 128, 192; u, v = grid(w, h); t = v / h
    way = 64 + (noise(h, 4, 90, 70 + k)[1][:, None] - 0.5) * 18 * t
    s = np.abs(u - way) / (8 + 15 * step(0, 0.25, t) * (0.5 + noise(w, h, 40, 72 + k)))
    end = step(1.0, 0.35, t + 0.2 * (noise(w, h, 10, 74 + k, squash=0.2) - 0.5))
    put(x0, y0, (150, 78, 34), step(1.5, 0.2, s) * end * 0.55)
    put(x0, y0, (92, 42, 20), step(0.8, 0.0, s) * end * (0.4 + 0.6 * step(0.3, 0.7, noise(w, h, 6, 76 + k, squash=0.1))) * 0.85)

# --- Cast-in sockets to lift a plank by, 64 px are 110 mm ---------------------------------------------
# One is open, the other stopped with mortar.
u, v = grid(64, 64); r = np.hypot(u - 32, v - 32) * (1 + 0.05 * noise(64, 64, 14, 160)); a = np.arctan2(v - 32, u - 32)
put(704, 192, (120, 114, 104), step(30, 20, r) * 0.30)
put(704, 192, (158, 152, 141), step(20, 17.5, r) * 0.95)
put(704, 192, (92, 86, 78), np.exp(-((r - 18.5) / 1.5) ** 2) * (0.35 + 0.5 * step(0.4, -0.9, np.sin(a))))
put(704, 192, (196, 190, 178), step(17, 14, r) * step(0.4, 0.8, noise(64, 64, 12, 161)) * 0.5)
for k in range(1):
    x0, y0 = 640 + k * 64, 192; u, v = grid(64, 64); r = np.hypot(u - 32, v - 32); a = np.arctan2(v - 32, u - 32)
    put(x0, y0, (60, 54, 46), step(31, 17, r) * 0.35)
    put(x0, y0, (112, 60, 32), step(19, 17.5, r) * 0.95)
    put(x0, y0, (24, 19, 16), step(15, 13.5, r) * 0.96)
    put(x0, y0, (150, 96, 58), np.exp(-((r - 14.6) / 1.2) ** 2) * step(-0.2, 0.9, np.sin(a)) * 0.8)
    put(x0, y0, (206, 200, 188), np.exp(-((r - 19) / 1.0) ** 2) * step(0, 1, np.sin(a)) * 0.5)
    put(x0, y0, (126, 66, 32), step(6, 2, np.abs(u - 32 - 3 * k)) * step(40, 46, v) * step(64, 48, v) * 0.6)

# --- Rings of tins and buckets, 256 px are 0.6 m -------------------------------------------------------
w, h, x0, y0 = 256, 256, 768, 192; u, v = grid(w, h); n = noise(w, h, 18, 80)
for cx, cy, r, c, strong in [(92, 100, 66, (206, 202, 190), 0.75), (168, 150, 66, (206, 202, 190), 0.4),
                             (150, 62, 34, (44, 84, 150), 0.65), (64, 196, 40, (118, 60, 28), 0.7)]:
    d = np.hypot(u - cx, v - cy); a = np.arctan2(v - cy, u - cx)
    gone = step(-0.35, 0.5, np.sin(a * 1.0 + cx) + 1.6 * (n - 0.5))
    put(x0, y0, c, np.exp(-((d - r) / 2.1) ** 2) * gone * strong)
    put(x0, y0, c, np.exp(-((d - r - 4) / 5.5) ** 2) * gone * strong * 0.22 * n)

# --- Words --------------------------------------------------------------------------------------------
words(0, 520, 512, 72, "RW 4600  2.1 T", 46, (38, 36, 34), 0.24, 90, bridge=True)
words(0, 600, 512, 72, "THIS SIDE OUT", 46, (38, 36, 34), 0.26, 92, bridge=True)
words(520, 672, 504, 80, "SKIM  WED", 58, (222, 220, 212), 0.30, 94, turn=2.0)
words(0, 680, 512, 72, "NOT THIS BAY", 52, (198, 74, 36), 0.28, 96, turn=-1.5)
# A level mark: the line, the triangle on it and what it stands for.
mark = Image.new("L", (256 * 3, 144 * 3), 0); d = ImageDraw.Draw(mark)
d.line([(20, 330), (748, 324)], fill=255, width=9)
d.line([(70, 246), (126, 326), (182, 244), (70, 246)], fill=255, width=9, joint="curve")
d.text((216, 270), "+1.000", font=ImageFont.truetype(face, 132), fill=255, anchor="ls")
mark = np.asarray(mark.filter(ImageFilter.GaussianBlur(1.5)).resize((256, 144), Image.LANCZOS), np.float32) / 255
put(520, 520, (42, 78, 156), mark * (0.45 + 0.55 * step(0.25, 0.6, noise(256, 144, 12, 98))))

# --- Pressed into screed while it was wet: lit from above the toes ----------------------------------
def pressed(x, y, deep, strong=1.0):
    """What a hollow of the depth `deep`, an array of 0..1, looks like."""
    soft = soften(deep, 1.2)
    gy, gx = np.gradient(soft)
    lit = gy * 0.9 + gx * 0.45
    put(x, y, (40, 37, 32), step(0.02, 0.5, soft) * 0.26 * strong)
    put(x, y, (18, 16, 14), np.clip(-lit * 5.0, 0, 0.80) * strong)
    put(x, y, (226, 220, 208), np.clip(lit * 4.2, 0, 0.62) * strong)

for k in range(4):
    w, h, x0, y0 = 128, 264, k * 128, 756
    im = Image.new("L", (w * 4, h * 4), 0); d = ImageDraw.Draw(im); left = k % 2 == 0
    flip = lambda p: [(w * 4 - x if left else x, y) for x, y in p]
    # The ball of the foot, a waist and the heel.
    sole = [(256 + 4 * (a * math.cos(t) + b), 4 * (cy + c * math.sin(t))) for a, b, cy, c in [(41, 4, 84, 72)]
            for t in np.linspace(0, math.tau, 60)]
    d.polygon(flip(sole), fill=255)
    d.polygon(flip([(150, 360), (398, 360), (372, 640), (186, 640)]), fill=255)
    d.polygon(flip([(256 + 4 * 33 * math.cos(t) + 12, 4 * (204 + 46 * math.sin(t))) for t in np.linspace(0, math.tau, 60)]), fill=255)
    edge = np.asarray(im.resize((w, h), Image.LANCZOS), np.float32) / 255
    tread = Image.new("L", (w * 4, h * 4), 0); d = ImageDraw.Draw(tread)
    for j in range(7):
        y = 100 + j * 66
        d.line(flip([(90, y + 44), (262, y - 10), (440, y + 44)]), fill=255, width=26, joint="curve")
    for j in range(5):
        d.line(flip([(120, 700 + j * 62), (410, 700 + j * 62)]), fill=255, width=26)
    tread = np.asarray(tread.resize((w, h), Image.LANCZOS), np.float32) / 255
    firm = 0.55 + 0.45 * step(0.2, 0.6, noise(w, h, 60, 110 + k))
    pressed(x0, y0, edge * (0.62 + 0.38 * tread) * firm)
    # The screed it pushed up round its edge.
    rim = soften(edge, 5) * (1 - edge)
    put(x0, y0, (214, 208, 196), rim * 0.34 * noise(w, h, 14, 116 + k))

# A gull's feet, 64 px are 90 mm.
for k in range(2):
    im = Image.new("L", (256, 256), 0); d = ImageDraw.Draw(im); c = (128, 188)
    toes = [(40 + 8 * k, 66), (122, 26), (212 - 6 * k, 60)]
    web = [(62, 88), (122, 62), (190, 84)]
    d.polygon([c, *web], fill=110)
    for t in toes: d.line([c, t], fill=255, width=20); d.ellipse([t[0] - 9, t[1] - 12, t[0] + 9, t[1] + 9], fill=255)
    d.line([c, (130, 220)], fill=255, width=16)
    pressed(512 + k * 64, 756, np.asarray(im.resize((64, 64), Image.LANCZOS), np.float32) / 255, 1.0)

# --- Strokes of the steel float, 384 x 264 px are 1.6 x 1.1 m ---------------------------------------
w, h, x0, y0 = 384, 264, 640, 760; u, v = grid(w, h); a = np.zeros((h, w), np.float32); light = a.copy()
r = np.random.default_rng(130)
for _ in range(26):
    cx, cy, rad = r.uniform(40, 344), r.uniform(110, 420), r.uniform(120, 230)
    d, t = np.hypot(u - cx, v - cy), np.arctan2(v - cy, u - cx)
    mid, span = r.uniform(-2.4, -0.8), r.uniform(0.25, 0.55)
    run = np.exp(-((t - mid) / span) ** 4)
    a = np.maximum(a, np.exp(-((d - rad) / 1.2) ** 2) * run)
    light = np.maximum(light, np.exp(-((d - rad - 3) / 2.2) ** 2) * run)
fade = step(0, 50, u) * step(w, w - 50, u) * step(0, 40, v) * step(h, h - 40, v)
put(x0, y0, (60, 56, 50), a * fade * 0.34); put(x0, y0, (198, 192, 182), light * fade * 0.10)

# --- Droppings of mortar, 128 x 96 px are 0.20 x 0.15 m ------------------------------------------------
for k in range(2):
    w, h, x0, y0 = 128, 92, 512, 828 + k * 96; u, v = grid(w, h); deep = np.zeros((h, w), np.float32)
    r = np.random.default_rng(140 + k)
    for j in range(16):
        far = r.normal(0, 1, 2) * (26, 18) * min(1, j / 6)
        rad = r.uniform(12, 18) if j < 2 else r.uniform(1.5, 6)
        deep = np.maximum(deep, step(1.15, 0.75, np.hypot(u - 64 - far[0], v - 46 - far[1]) / rad + 0.25 * noise(w, h, 9, 150 + j)))
    put(x0, y0, (20, 18, 16), np.roll(deep, (3, 2), (0, 1)) * 0.45)
    put(x0, y0, (176, 170, 158), deep * 0.95)
    soft = soften(deep, 2); gy, gx = np.gradient(soft)
    put(x0, y0, (226, 222, 212), np.clip((gy + gx * 0.5) * 4, 0, 0.8) * deep)
    put(x0, y0, (74, 70, 62), np.clip(-(gy + gx * 0.5) * 4, 0, 0.8) * deep)

# --- A shade darker all over, in clouds ---------------------------------------------------------------
w, h, x0, y0 = 120, 176, 644, 266; n = noise(w, h, 60, 170)
put(x0, y0, (88, 82, 72), 0.20 + 0.20 * n)

sheet = Image.new("RGBA", (S, 2 * S))
sheet.paste(Image.open(os.path.join(here, "marks.webp")).convert("RGBA").crop((0, 0, S, S)), (0, 0))
sheet.paste(Image.fromarray((np.clip(pic, 0, 1) * 255).astype(np.uint8)), (0, S))
sheet.save(os.path.join(here, "marks.webp"), quality=82, alpha_quality=88, method=6)
