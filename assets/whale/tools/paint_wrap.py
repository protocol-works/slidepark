"""Paints what the whale is wrapped in: film.webp (clear film, with its tears in the alpha) and
film_height.jpg, webbing.jpg, stickers.webp and eye.jpg.

  python3 -I assets/whale/tools/paint_wrap.py <picture of crumpled film on black>
"""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
assets = os.path.dirname(here)
sans = os.path.join(assets, "shared", "fonts", "Inter-SemiBold.ttf"); mono = os.path.join(assets, "hud", "IBMPlexMono-Medium.ttf")
rng = np.random.default_rng(8)
ss = lambda a, b, x: (lambda k: k * k * (3 - 2 * k))(np.clip((x - a) / (b - a), 0, 1))
def blur(v, r):
    f = np.fft.rfft2(v); fy = np.fft.fftfreq(v.shape[0])[:, None]; fx = np.fft.rfftfreq(v.shape[1])[None]
    return np.fft.irfft2(f * np.exp(-2 * (np.pi * r) ** 2 * (fx**2 + fy**2)), s=v.shape)
def cloud(n, r):
    b = blur(rng.random((n, n)), r); return (b - b.mean()) / b.std()

# --- Film ------------------------------------------------------------------------------------------
N = 1024
src = np.asarray(Image.open(sys.argv[1]).convert("L").resize((N, N), Image.LANCZOS), np.float32) / 255
other = src.T[::-1]
y, x = np.mgrid[0:N, 0:N] / N
m = ss(-0.6, 0.6, cloud(N, 60)); wr = src * m + other * (1 - m)
edge = np.minimum.reduce([y, 1 - y]); w = ss(0.0, 0.12, edge); wr = wr * w + np.roll(wr, N // 2, 0) * (1 - w)
# Wound on in turns that overlap: each lap has a bright rolled edge and is thicker where it doubles.
turn = (x * 3.4 + y * 1.0 + 0.012 * cloud(N, 30)) % 1.0
lap = np.exp(-((turn - 0.03) / 0.010) ** 2) + 0.6 * np.exp(-((turn - 0.33) / 0.007) ** 2); double = (turn < 0.33).astype(float)
shine = np.clip(wr * 1.5 - 0.10, 0, 1)
alpha = 0.10 + 0.06 * double + 0.72 * shine ** 1.2 + 0.30 * lap * (0.5 + 0.5 * ss(-1, 1, cloud(N, 14)))
haze = 0.05 * ss(-0.5, 1.5, cloud(N, 80)); alpha += haze
# Torn away: ragged ends and long rips that follow the winding.
rag = 0.055 * cloud(N, 16) + 0.030 * cloud(N, 5) + 0.012 * cloud(N, 1.6)
keep = ss(0.0, 0.006, x - 0.075 + rag * 1.0) * ss(0.0, 0.006, 0.915 - x + rag * 1.2)
tear = cloud(N, 34) * 0.7 + 0.5 * np.sin((x * 3.4 + y) * 2 * np.pi) + 0.20 * cloud(N, 7) + 0.08 * cloud(N, 2)
hole = ss(1.28, 1.32, tear); rip = ss(1.16, 1.28, tear) - hole
alpha = (alpha + 0.45 * rip) * keep * (1 - hole)
white = 0.80 + 0.20 * shine
rgb = np.stack([white * 0.965, white * 0.985, white], -1)
rgba = np.dstack([np.clip(rgb, 0, 1), np.clip(alpha, 0, 0.95)])
Image.fromarray((rgba * 255 + 0.5).astype(np.uint8), "RGBA").save(os.path.join(here, "film.webp"), quality=86, alpha_quality=90, exact=True)
h = blur(wr, 1.2); h = np.clip(0.5 + (h - blur(h, 24)) * 2.0 + 0.25 * lap, 0, 1)
Image.fromarray((h * 255).astype(np.uint8)).save(os.path.join(here, "film_height.jpg"), quality=86)

# --- Webbing: a twill with two black lines, one repeat 0.29 m by 72 mm ------------------------------
w, hh = 512, 128
y, x = np.mgrid[0:hh, 0:w]
rib = 0.5 + 0.5 * np.sin((x + np.abs((y % 32) - 16) * 1.0) * 2 * np.pi / 8)
warp = 0.5 + 0.5 * np.sin(y * 2 * np.pi / 4)
c = np.array([0.80, 0.30, 0.075]) * (0.62 + 0.30 * rib + 0.12 * warp)[..., None]
line = ((np.abs(y - 26) < 4) | (np.abs(y - 101) < 4))[..., None]
c = np.where(line, np.array([0.07, 0.07, 0.08]) * (0.7 + 0.5 * rib)[..., None], c)
dirt = blur(rng.random((hh, w)), 9); dirt = ss(-0.6, 2.0, (dirt - dirt.mean()) / dirt.std())[..., None]
c = c * (1 - 0.38 * dirt) + np.array([0.34, 0.31, 0.26]) * 0.38 * dirt
c[:3] *= 0.6; c[-3:] *= 0.6
Image.fromarray((np.clip(c, 0, 1) * 255).astype(np.uint8)).save(os.path.join(here, "webbing.jpg"), quality=90)

# --- Stickers --------------------------------------------------------------------------------------
N = 1024
sheet = Image.new("RGBA", (N, N), (255, 255, 255, 0)); d = ImageDraw.Draw(sheet)
F = lambda size, f=sans: ImageFont.truetype(f, size)
def fit(box, text, f=sans, fill=(255, 255, 255, 255), most=400):
    size = most
    while F(size, f).getlength(text) > box[2] - box[0] or size > (box[3] - box[1]) * 1.15: size -= 2
    b = F(size, f).getbbox(text)
    d.text(((box[0] + box[2] - b[0] - b[2]) / 2, (box[1] + box[3] - b[1] - b[3]) / 2), text, font=F(size, f), fill=fill)
dark = (32, 34, 38, 255)
# The delivery note.
d.rounded_rectangle([10, 10, 502, 502], 10, fill=(236, 233, 222, 255)); d.rectangle([24, 24, 488, 104], fill=(38, 62, 92, 255))
fit((40, 30, 472, 98), "DELIVERY NOTE")
rows = [("ITEM", "WHALE, 1 OFF"), ("MADE OF", "GLASS FIBRE"), ("LENGTH", "9.0 M"), ("WEIGHT", "HANGS"), ("FOR", "PHASE TWO"), ("FIX TO", "ROOF, 4 PTS"), ("DUE", "AUG 1988")]
for i, (a, b) in enumerate(rows):
    y0 = 120 + i * 42; d.line([24, y0 + 38, 488, y0 + 38], fill=(150, 150, 146, 255), width=2)
    d.text((30, y0 + 6), a, font=F(22), fill=(96, 98, 104, 255)); d.text((176, y0 + 1), b, font=F(29, mono), fill=dark)
for i, wd in enumerate(rng.integers(2, 8, 46)): d.rectangle([34 + i * 9, 424, 34 + i * 9 + int(wd), 484], fill=dark)
d.ellipse([370, 330, 480, 440], outline=(170, 46, 38, 190), width=7); d.text((388, 366), "PAID", font=F(32), fill=(170, 46, 38, 190))
d.rounded_rectangle([520, 10, 1016, 182], 12, fill=(176, 38, 30, 255)); d.rounded_rectangle([534, 24, 1002, 168], 6, outline=(240, 236, 226, 255), width=5)
fit((556, 30, 980, 160), "FRAGILE", fill=(240, 236, 226, 255))
# This way up.
d.rounded_rectangle([520, 200, 760, 504], 10, fill=(238, 236, 228, 255)); d.rounded_rectangle([532, 212, 748, 492], 4, outline=dark, width=6)
for x0 in (590, 690): d.polygon([(x0, 236), (x0 - 38, 296), (x0 - 14, 296), (x0 - 14, 400), (x0 + 14, 400), (x0 + 14, 296), (x0 + 38, 296)], fill=dark)
d.rectangle([548, 414, 732, 424], fill=dark); fit((546, 430, 734, 484), "THIS WAY UP", fill=dark)
d.rounded_rectangle([776, 200, 1016, 504], 10, fill=(226, 172, 30, 255)); d.rounded_rectangle([788, 212, 1004, 492], 4, outline=dark, width=6)
d.arc([846, 236, 946, 336], 150, 400, fill=dark, width=16); d.line([896, 336, 896, 370], fill=dark, width=14)
fit((806, 374, 986, 430), "LIFT", fill=dark); fit((806, 430, 986, 484), "HERE", fill=dark)
d.ellipse([12, 522, 244, 754], fill=(44, 104, 62, 255)); d.ellipse([26, 536, 230, 740], outline=(236, 234, 224, 255), width=5)
d.line([72, 640, 112, 684, 186, 588], fill=(236, 234, 224, 255), width=18, joint="curve"); fit((80, 556, 176, 588), "CHECKED")
d.rounded_rectangle([262, 522, 760, 632], 8, fill=(238, 236, 228, 255)); fit((280, 526, 742, 626), "PART 1 OF 1", f=mono, fill=dark)
d.rectangle([258, 646, 766, 762], fill=(168, 128, 78, 235))
im = np.asarray(sheet, np.float32) / 255
g = cloud(N, 2.5); g2 = cloud(N, 22); wear = ss(1.1, 1.7, 0.5 * g + 0.9 * g2)
im[..., :3] = im[..., :3] * (1 - 0.10 * ss(-1, 1.5, g2))[..., None] * np.array([1.0, 0.985, 0.94])
im[..., :3] = im[..., :3] * (1 - 0.45 * wear[..., None]) + np.array([0.72, 0.69, 0.62]) * 0.45 * wear[..., None]
im[..., 3] = np.where(im[..., 3] > 0.1, 1.0, 0.0)
torn = ss(1.9, 2.0, cloud(N, 9) + 0.2 * g); im[..., 3] *= 1 - torn
Image.fromarray((np.clip(im, 0, 1) * 255 + 0.5).astype(np.uint8), "RGBA").save(os.path.join(here, "stickers.webp"), quality=90, alpha_quality=95, exact=True)

# --- The painted eye: `u` round it, `v` from the middle out is not how an egg is mapped, so it is
# painted for a sphere whose pole is up: the iris sits in the middle of the front ------------------
w, hh = 1024, 512
y, x = np.mgrid[0:hh, 0:w]
lon = (x + 0.5) / w * 2 * np.pi; lat = (0.5 - (y + 0.5) / hh) * np.pi
front = np.stack([np.cos(lat) * np.cos(lon), np.sin(lat), np.cos(lat) * np.sin(lon)], -1)
r = np.min([np.arccos(np.clip(front @ np.array(v), -1, 1)) for v in ((0, 0, 1.0), (0, 0, -1.0))], 0)
ang = np.arctan2(front[..., 1], front[..., 0])
n = cloud(w, 3)[:hh]
iris = np.array([0.20, 0.135, 0.075]) * (0.75 + 0.35 * np.sin(ang * 46 + n * 1.2) + 0.5 * ss(0.30, 0.55, r))[..., None]
ball = np.array([0.36, 0.33, 0.30]) * (1 + 0.05 * n)[..., None]
c = np.where((r < 0.66)[..., None], iris, ball)
c = c * (1 - 0.85 * np.exp(-((r - 0.66) / 0.07) ** 2))[..., None]
pupil = np.hypot(front[..., 0] / 0.36, front[..., 1] / 0.20)
c = np.where((pupil < 1)[..., None], np.array([0.008, 0.009, 0.011]), c)
Image.fromarray((np.clip(c, 0, 1) * 255).astype(np.uint8)).save(os.path.join(here, "eye.jpg"), quality=92)
