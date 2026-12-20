"""Packs the lightmaps of the office on the way round, as its test `trace_the_light` left them in
out/look/light/, into assets/links/office_light_{a,b,c}.webp.

Run from the root of the repository: python3 assets/links/tools/office_light.py
"""

from PIL import Image

for name in "abc":
    picture = Image.open(f"out/look/light/{name}.png").convert("RGB")
    picture.save(f"assets/links/office_light_{name}.webp", quality=86, method=6)
