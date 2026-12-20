"""Draws mural.webp, an atlas of what is on the primed bays of the right-hand wall, with transparency:
snapped chalk, a taut string, brush strokes with ragged ends in the three colours of the bands, and the
painter's notes.

  python3 -I assets/whale/tools/paint_mural.py
"""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
font = lambda size: ImageFont.truetype(os.path.join(os.path.dirname(here), "shared", "fonts", "Inter-SemiBold.ttf"), size)
W, H = 1024, 512
step = lambda a, b, x: (lambda k: k * k * (3 - 2 * k))(np.clip((x - a) / (b - a), 0, 1))

def noise(w, h, across, down, seed, octaves=4):
    out, amp, total = np.zeros((h, w), np.float32), 1.0, 0.0
    for k in range(octaves):
        small = np.random.default_rng(seed * 31 + k).random((down * 2 ** k + 3, across * 2 ** k + 3)).astype(np.float32)
        out += np.asarray(Image.fromarray(small).resize((w, h), Image.BICUBIC)) * amp; total += amp; amp *= 0.55
    out /= total
    return (out - out.min()) / (out.max() - out.min())

atlas = np.zeros((H, W, 4), np.float32)
def put(top, left, color, alpha):
    h, w = alpha.shape
    rgb = np.ones((h, w, 3), np.float32) * np.asarray(color, np.float32) / 255 if np.ndim(color) == 1 else color
    atlas[top:top + h, left:left + w] = np.dstack([rgb, np.clip(alpha, 0, 1)])

# 0..32: chalk, blue, 2 m long. It breaks where the plaster is low.
y = np.mgrid[0:32, 0:W][0].astype(np.float32)
put(0, 0, (70, 112, 168), np.exp(-((y - 15.5) / 3.0) ** 2) * step(0.22, 0.50, noise(W, 32, 120, 3, 1)) * 0.9
    + np.exp(-((y - 15.5) / 8.5) ** 2) * noise(W, 32, 70, 3, 2) * 0.22)
# 40..56: string, with its twist.
y, x = np.mgrid[0:16, 0:W].astype(np.float32)
twist = 0.72 + 0.28 * np.sin((x + y * 2.2) * 0.9)
put(40, 0, np.array((226, 214, 186), np.float32)[None, None] / 255 * twist[..., None], step(4.6, 3.2, np.abs(y - 7.5)))
# 64..352: three bands, 96 px high each. A quarter at either end is where the brush ran dry.
for k, color in enumerate([(38, 132, 138), (28, 44, 92), (184, 52, 42)]):
    h = 96; yy, xx = np.mgrid[0:h, 0:W].astype(np.float32); u = xx / W
    hairs = noise(W, h, 5, 46, 20 + k, 2)                      # long streaks along the stroke
    dry = noise(W, h, 60, 30, 24 + k)
    # Each hair lifts off at a place of its own.
    ends = np.repeat(noise(8, h, 2, 26, 30 + k, 3)[:, 3:4], W, 1)
    reach = step(0.0, 0.035, u - 0.01 - 0.03 * ends) * step(0.0, 0.10, 0.985 - 0.24 * ends - u)
    thin = step(0.60, 0.98, u + 0.10 * ends)                   # dry towards its far end
    side = np.minimum(yy, h - 1 - yy) - 3.5 * noise(W, h, 26, 2, 34 + k)
    cover = step(0.0, 2.5, side) * reach * (1 - thin * step(0.25, 0.62, dry * 0.5 + hairs * 0.5))
    tone = (0.86 + 0.26 * hairs + 0.05 * dry)[..., None]
    put(64 + k * h, 0, np.clip(np.asarray(color, np.float32) / 255 * tone, 0, 1), cover * (0.93 + 0.07 * dry))
# 360..512: notes in pencil and chalk, a cross, and the roller's test patch.
def words(text, size, box, color, seed, rough=0.55):
    left, top, w, h = box
    im = Image.new("L", (w, h), 0)
    ImageDraw.Draw(im).text((w / 2, h / 2), text, font=font(size), fill=255, anchor="mm")
    m = np.asarray(im.rotate(np.random.default_rng(seed).uniform(-1.5, 1.5), Image.BICUBIC).filter(ImageFilter.GaussianBlur(0.8)), np.float32) / 255
    put(top, left, color, step(0.25, 0.75, m) * (1 - rough + rough * step(0.25, 0.6, noise(w, h, 40, 12, seed))))
pencil = (62, 66, 78)
words("TEAL", 54, (0, 364, 168, 64), pencil, 41)
words("NAVY", 54, (172, 364, 168, 64), pencil, 42)
words("RED", 54, (344, 364, 132, 64), pencil, 43)
words("+4.620", 48, (480, 364, 200, 64), pencil, 44)
words("UP AND DOWN LIKE THE RIVER", 46, (0, 436, 760, 70), pencil, 45)
im = Image.new("L", (72, 72), 0); d = ImageDraw.Draw(im)
d.line([4, 36, 68, 36], fill=255, width=4); d.line([36, 4, 36, 68], fill=255, width=4); d.ellipse([20, 20, 52, 52], outline=255, width=3)
put(364, 690, pencil, np.asarray(im.filter(ImageFilter.GaussianBlur(0.8)), np.float32) / 255 * 0.8)
yy, xx = np.mgrid[0:140, 0:250].astype(np.float32)
edge = np.minimum(np.minimum(xx, 249 - xx), np.minimum(yy, 139 - yy)) - 9 * noise(250, 140, 22, 12, 50)
put(368, 772, (38, 132, 138), step(0, 5, edge) * (0.35 + 0.5 * step(0.3, 0.6, noise(250, 140, 50, 28, 51))))
rgb, a = atlas[..., :3], atlas[..., 3:]
atlas[..., :3] = np.where(a > 0.004, rgb, 0.45)
Image.fromarray((np.clip(atlas, 0, 1) * 255).astype(np.uint8)).save(os.path.join(here, "mural.webp"), quality=82, method=6, exact=True)
