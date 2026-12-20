"""Draws the face of the bath clock: assets/links/baths_clock_albedo.jpg.

Run from the root of the repository: python3 assets/links/tools/baths_clock.py
"""

import math
import random

from PIL import Image, ImageDraw, ImageFilter, ImageFont

SIZE, OVER = 512, 3
W = SIZE * OVER
NAVY = (32, 44, 78)

random.seed(5)
face = Image.new("RGB", (W, W), (231, 229, 215))
draw = ImageDraw.Draw(face)
font = ImageFont.truetype("assets/hud/InterVariable.ttf", int(W * 0.105))
font.set_variation_by_axes([28, 700])
mid = W / 2


def at(angle, radius):
    return mid + radius * W * math.sin(angle), mid - radius * W * math.cos(angle)


def ring(radius, width):
    r = radius * W
    draw.ellipse([mid - r, mid - r, mid + r, mid + r], outline=NAVY, width=int(width * W))


ring(0.475, 0.006)
ring(0.425, 0.003)
for k in range(60):
    a = k / 60 * math.tau
    hour = k % 5 == 0
    draw.line([at(a, 0.425), at(a, 0.465 if not hour else 0.472)], fill=NAVY, width=int(W * (0.012 if hour else 0.004)))
for k in range(1, 13):
    draw.text(at(k / 12 * math.tau, 0.345), str(k), font=font, fill=NAVY, anchor="mm")
small = ImageFont.truetype("assets/hud/InterVariable.ttf", int(W * 0.034))
small.set_variation_by_axes([14, 600])
draw.text((mid, W * 0.665), "THE BATHS", font=small, fill=NAVY, anchor="mm")

# Damp behind the glass: brown at the foot, and freckles.
stain = Image.new("L", (W, W), 0)
pen = ImageDraw.Draw(stain)
for _ in range(90):
    a = random.gauss(math.pi, 0.7)
    x, y = at(a, random.uniform(0.40, 0.5))
    r = random.uniform(0.01, 0.06) * W
    pen.ellipse([x - r, y - r, x + r, y + r], fill=random.randint(20, 70))
stain = stain.filter(ImageFilter.GaussianBlur(W * 0.018))
pen = ImageDraw.Draw(stain)
for _ in range(170):
    x, y, r = random.uniform(0, W), random.uniform(0, W), random.uniform(0.5, 2.6) * OVER
    pen.ellipse([x - r, y - r, x + r, y + r], fill=random.randint(30, 120))
face.paste(Image.new("RGB", (W, W), (122, 92, 52)), (0, 0), stain)
face.resize((SIZE, SIZE), Image.LANCZOS).save("assets/links/baths_clock_albedo.jpg", quality=86)
