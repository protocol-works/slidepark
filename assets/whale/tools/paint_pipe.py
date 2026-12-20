"""Draws pipe.webp, what is on the outside of a length of pipe, unrolled, with transparency: the
stencilled letters, scuffs, the marks of straps, cement, a delivery label. The same for all five, so that
it tells them apart as little as it tells where they go. Along it is 1.144 m, round it 0.691 m.

  python3 -I assets/whale/tools/paint_pipe.py
"""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
fonts = os.path.join(os.path.dirname(here), "shared", "fonts")
font = lambda size: ImageFont.truetype(os.path.join(fonts, "Inter-SemiBold.ttf"), size)
W, H = 1280, 776
M = W / 1.144

def noise(w, h, cells, seed, octaves=4, stretch=1.0):
    out, amp, total = np.zeros((h, w), np.float32), 1.0, 0.0
    for k in range(octaves):
        r = np.random.default_rng(seed * 31 + k)
        n = cells * 2 ** k
        small = r.random((max(2, int(n * h / w * stretch)) + 3, n + 3)).astype(np.float32)
        out += np.asarray(Image.fromarray(small).resize((w, h), Image.BICUBIC)) * amp; total += amp; amp *= 0.55
    out /= total
    return (out - out.min()) / (out.max() - out.min())

step = lambda a, b, x: (lambda k: k * k * (3 - 2 * k))(np.clip((x - a) / (b - a), 0, 1))

def over(base, color, a):
    a = np.clip(a, 0, 1)[..., None]
    old = base[..., 3:]
    out = a + old * (1 - a)
    rgb = (np.array(color, np.float32) / 255 * a + base[..., :3] * old * (1 - a)) / np.maximum(out, 1e-4)
    return np.dstack([rgb, out])

gray = lambda im: np.asarray(im, np.float32) / 255
pic = np.zeros((H, W, 4), np.float32); pic[..., :3] = 0.75
fine, broad, mid = noise(W, H, 90, 1), noise(W, H, 6, 2), noise(W, H, 24, 3)
yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)

# Chalky where it has lain in the light, dark with handling by the flanges.
pic = over(pic, (236, 232, 222), step(0.50, 0.85, broad * 0.7 + 0.3 * mid) * 0.22)
ends = np.minimum(xx, W - xx) / M
pic = over(pic, (40, 37, 33), np.exp(-ends / 0.035) * (0.35 + 0.4 * mid))
# Where two straps held it: a dull band with a rubbed edge.
for x in (0.205, 0.935):
    d = np.abs(xx / M - x)
    pic = over(pic, (52, 48, 43), step(0.030, 0.024, d) * (0.16 + 0.22 * fine))
    pic = over(pic, (238, 234, 226), np.exp(-((d - 0.026) / 0.0022) ** 2) * step(0.35, 0.65, mid) * 0.7)

# Scratches, most of them along it, some right through the colour into the pale laminate.
r = np.random.default_rng(12)
im = Image.new("L", (W, H), 0); d = ImageDraw.Draw(im)
for _ in range(190):
    x, y, l = r.uniform(0, W), r.uniform(0, H), abs(r.normal(0, 90)) + 8
    a = r.normal(0, 0.16) + (r.random() < 0.12) * r.uniform(-1.4, 1.4)
    pts = [(x + l * t * np.cos(a), y + l * t * np.sin(a) + r.normal(0, 0.8)) for t in np.linspace(0, 1, 6)]
    d.line(pts, fill=int(r.uniform(50, 235)), width=1 + (r.random() < 0.16))
pic = over(pic, (240, 236, 224), gray(im) * (0.35 + 0.65 * step(0.25, 0.6, fine)) * 0.75)
im = Image.new("L", (W, H), 0); d = ImageDraw.Draw(im)
for x, y, l, w in [(330, 640, 250, 24), (770, 90, 190, 18), (930, 560, 160, 30), (120, 250, 120, 16)]:
    for k in range(w):
        o = y + k - w / 2
        if r.random() < 0.6:
            d.line([(x + r.uniform(-30, 30), o), (x + l + r.uniform(-50, 50), o + r.uniform(-4, 4))], fill=int(r.uniform(60, 210)), width=1)
pic = over(pic, (24, 23, 22), gray(im) * step(0.2, 0.6, fine) * 0.8)        # a boot, a tyre
# Chips down to the laminate, and cement that nobody wiped off.
chip = noise(W, H, 34, 7) + 0.25 * np.exp(-ends / 0.06)
pic = over(pic, (218, 208, 178), step(0.86, 0.89, chip) * 0.95)
pic = over(pic, (70, 60, 44), (step(0.845, 0.86, chip) - step(0.86, 0.89, chip)) * 0.5)
for x, y, s in [(905, 660, 54), (250, 120, 38), (640, 700, 30)]:
    blob = noise(W, H, 40, int(x)) * 0.9 + 0.45 - np.hypot((xx - x) / (s * 1.5), (yy - y) / s)
    pic = over(pic, (182, 178, 168), step(0.10, 0.20, blob) * 0.94)
    pic = over(pic, (120, 116, 108), (step(0.02, 0.10, blob) - step(0.10, 0.20, blob)) * 0.5)
for _ in range(70):
    x, y, s = r.uniform(0, W), r.uniform(0, H), abs(r.normal(0, 2.4)) + 1
    pic = over(pic, (186, 182, 172), step(s, s * 0.6, np.hypot(xx - x, yy - y)) * 0.9) if _ < 34 else pic

# The letters, sprayed through a stencil: bridges across every one, mist round their edges.
def stencil(lines, at, size, seed, turn=0):
    global pic
    im = Image.new("L", (W, H), 0); d = ImageDraw.Draw(im); f = font(size)
    y = at[1]
    for line in lines:
        wide = sum(f.getlength(c) + size * 0.07 for c in line)
        x = at[0] - wide / 2
        for c in line:
            w = f.getlength(c)
            d.text((x, y), c, font=f, fill=255, anchor="lm")
            if c in "DPRO0268BA":
                d.rectangle([x + w / 2 - size * 0.035, y - size, x + w / 2 + size * 0.035, y + size], fill=0)
            x += w + size * 0.07
        y += size * 1.02
    if turn:
        im = im.rotate(turn, Image.BICUBIC, center=at)
    sharp = gray(im.filter(ImageFilter.GaussianBlur(1.1)))
    mist = gray(im.filter(ImageFilter.GaussianBlur(size * 0.10)))
    worn = 0.45 + 0.55 * step(0.22, 0.50, noise(W, H, 46, seed))
    pic = over(pic, (238, 234, 222), mist * 0.16)
    pic = over(pic, (240, 236, 226), step(0.30, 0.70, sharp) * worn * 0.94)
V = 0.5 * H
stencil(["DN 220", "PN 10"], (322, V - 40), 78, 21)
stencil(["PHASE", "TWO"], (962, V - 40), 78, 22)
stencil(["DN 220  PN 10"], (640, V + 0.5 * H - 70), 74, 23, 180)

# A delivery label on the back of it, dog-eared: ruled lines and a box, too small to read.
im = Image.new("RGBA", (210, 130), (232, 226, 208, 255)); d = ImageDraw.Draw(im)
d.rectangle([8, 8, 201, 34], fill=(176, 44, 34, 255)); d.text((105, 21), "PHASE TWO", font=font(20), fill=(240, 236, 226, 255), anchor="mm")
for k in range(4):
    d.line([12, 50 + k * 14, 130 - 18 * (k == 3), 50 + k * 14], fill=(92, 90, 88, 255), width=3)
for k in range(17):
    d.line([144 + k * 3.4, 46, 144 + k * 3.4, 96], fill=(30, 30, 30, 255), width=1 + (k * 7) % 3 // 2)
d.text((12, 112), "24 KG", font=font(19), fill=(40, 40, 40, 255), anchor="lm")
im = im.rotate(3.5, Image.BICUBIC, expand=True)
lab = np.asarray(im, np.float32) / 255
h, w = lab.shape[:2]; l, t = 960, 96
torn = step(0.16, 0.24, noise(w, h, 10, 31) + 0.6 * np.minimum(np.minimum(xx[:h, :w], w - xx[:h, :w]), np.minimum(yy[:h, :w], h - yy[:h, :w])) / 40)
a = lab[..., 3] * torn
box = pic[t:t + h, l:l + w]
dirt = (0.80 + 0.20 * noise(w, h, 12, 32))[..., None]
rgb = lab[..., :3] * dirt
al = a[..., None]; old = box[..., 3:]
out = al + old * (1 - al)
pic[t:t + h, l:l + w] = np.dstack([(rgb * al + box[..., :3] * old * (1 - al)) / np.maximum(out, 1e-4), out])
# Nothing lies on the sight glass.
d = np.hypot(np.maximum(np.abs(xx - W / 2) - 0.062 * M, 0), yy - V) / M
pic[..., 3] *= step(0.047, 0.052, d)
Image.fromarray((np.clip(pic, 0, 1) * 255).astype(np.uint8)).save(os.path.join(here, "pipe.webp"), quality=84, method=6, exact=False)
base = np.ones((H, W, 3), np.float32) * np.array([0xd9, 0xa5, 0x20]) / 255
if len(sys.argv) > 1:
    Image.fromarray(((base * (1 - pic[..., 3:]) + pic[..., :3] * pic[..., 3:]) * 255).astype(np.uint8)).save(sys.argv[1])
