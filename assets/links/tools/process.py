"""Turns the raw generated images into the textures in assets/links/.

Usage: python3 process.py RAW_DIR OUT_DIR [name ...]
Raw images are JPEGs named <name>.jpg. Needs Pillow and numpy.
"""
import sys, os
import numpy as np
from PIL import Image, ImageFilter

RAW, OUT = sys.argv[1], sys.argv[2]
ONLY = set(sys.argv[3:])

def load(name):
    return np.asarray(Image.open(os.path.join(RAW, name + ".jpg")).convert("RGB")).astype(np.float32) / 255.0

def save(arr, name, quality=88):
    arr = np.clip(arr * 255.0 + 0.5, 0, 255).astype(np.uint8)
    path = os.path.join(OUT, name)
    im = Image.fromarray(arr)
    if name.endswith(".png"):
        im.save(path, optimize=True)
    else:
        im.save(path, quality=quality)
    print("wrote", name, im.size)

def resize(arr, size):
    im = Image.fromarray(np.clip(arr * 255 + 0.5, 0, 255).astype(np.uint8))
    return np.asarray(im.resize(size, Image.LANCZOS)).astype(np.float32) / 255.0

def blur(arr, r):
    im = Image.fromarray(np.clip(arr * 255 + 0.5, 0, 255).astype(np.uint8))
    return np.asarray(im.filter(ImageFilter.GaussianBlur(r))).astype(np.float32) / 255.0

def seam_score(a):
    """Edge discontinuity relative to interior gradients (1.0 = no visible seam)."""
    g = a.mean(axis=2)
    inner = np.abs(np.diff(g, axis=1)).mean() + 1e-6
    wrap_x = np.abs(g[:, 0] - g[:, -1]).mean()
    wrap_y = np.abs(g[0, :] - g[-1, :]).mean()
    return wrap_x / inner, wrap_y / inner

def make_tileable(a, band=0.12):
    """Cross-fades the wrapped edges into the interior so the tile repeats without a seam."""
    h, w, _ = a.shape
    out = a.copy()
    bw, bh = int(w * band), int(h * band)
    shifted = np.roll(a, w // 2, axis=1)
    ramp = np.concatenate([np.linspace(1, 0, bw), np.zeros(w - 2 * bw), np.linspace(0, 1, bw)])[None, :, None]
    out = out * (1 - ramp) + shifted * ramp
    shifted = np.roll(out, h // 2, axis=0)
    ramp = np.concatenate([np.linspace(1, 0, bh), np.zeros(h - 2 * bh), np.linspace(0, 1, bh)])[:, None, None]
    return out * (1 - ramp) + shifted * ramp

def flatten(a, r=64, amount=0.8):
    """Removes large-scale brightness blotches so tiling shows less."""
    low = blur(a, r)
    mean = a.mean(axis=(0, 1), keepdims=True)
    return np.clip(a - (low - mean) * amount, 0, 1)

def height_of(a):
    g = a.mean(axis=2)
    g = (g - g.min()) / max(g.max() - g.min(), 1e-5)
    return np.repeat(g[:, :, None], 3, axis=2)

def tile(name, out=None, size=1024, flat=0.6, height=True, rough=None, gain=1.0):
    if (ONLY and name not in ONLY) or not os.path.exists(os.path.join(RAW, name + ".jpg")):
        return
    out = out or name
    a = load(name)
    sx, sy = seam_score(a)
    if max(sx, sy) > 2.2:
        a = make_tileable(a)
        print(f"  {name}: seam {sx:.1f}/{sy:.1f} -> blended")
    if flat > 0:
        a = flatten(a, amount=flat)
    a = resize(a, (size, size)) * gain
    save(a, out + "_albedo.jpg")
    if height:
        save(resize(height_of(a), (size // 2, size // 2)), out + "_height.jpg", 85)
    if rough is not None:
        lo, hi, invert = rough
        g = height_of(a)[:, :, 0]
        if invert:
            g = 1 - g
        r = lo + (hi - lo) * g
        save(resize(np.repeat(r[:, :, None], 3, axis=2), (size // 2, size // 2)), out + "_roughness.jpg", 85)

def cutout(name, max_side=1024, cutoff_soft=(0.10, 0.26), out=None, leafy=False):
    """Keys a subject off a flat magenta background to RGBA, despilled and cropped."""
    if ONLY and name not in ONLY:
        return
    a = load(name)
    r, g, b = a[:, :, 0], a[:, :, 1], a[:, :, 2]
    # Magenta-ness: how far red and blue both exceed green.
    key = np.minimum(r, b) - g
    alpha = 1.0 - np.clip((key - cutoff_soft[0]) / (cutoff_soft[1] - cutoff_soft[0]), 0, 1)
    # Despill: pull red and blue down towards green where they exceed it together.
    spill = np.clip(np.minimum(r, b) - g, 0, 1)
    rgb = a.copy()
    rgb[:, :, 0] = r - spill
    rgb[:, :, 2] = b - spill
    # Estimate the subject colour around every pixel from pixels well inside the subject,
    # then use it wherever the key colour touches a pixel (edges, gaps) and in the whole
    # transparent area, so neither edges nor mip-maps ever pick up magenta.
    solid = Image.fromarray(((alpha > 0.99) * 255).astype(np.uint8)).filter(ImageFilter.MinFilter(5))
    clean = ((np.asarray(solid) > 127) & (key < 0.02)).astype(np.float32)
    est = np.zeros_like(rgb)
    have = np.zeros(rgb.shape[:2], np.float32)
    for radius in (2, 5, 12, 40, 120):
        fb = blur(rgb * clean[:, :, None], radius)
        wb = blur(np.repeat(clean[:, :, None], 3, axis=2), radius)[:, :, 0]
        ok = (have < 0.5) & (wb > 0.04)
        est[ok] = (fb / np.maximum(wb, 1e-3)[:, :, None])[ok]
        have = np.where(ok, 1.0, have)
    est[have < 0.5] = rgb[clean > 0.5].mean(axis=0)
    near_edge = blur(np.repeat((1.0 - clean)[:, :, None], 3, axis=2), 1.2)[:, :, 0]
    mix = np.clip(np.maximum(key * 12.0 + 0.5, 0) * (key > -0.02) + (alpha < 0.98), 0, 1) * np.clip(near_edge * 3, 0, 1)
    # Leaves at the silhouette also carry a paler pink cast the key does not catch.
    band = np.clip(blur(np.repeat((alpha < 0.9).astype(np.float32)[:, :, None], 3, axis=2), 5)[:, :, 0] * 6, 0, 1)
    pink = np.clip((rgb[:, :, 2] - 0.72 * rgb[:, :, 1]) * 9, 0, 1) * band
    mix = np.maximum(mix, pink)[:, :, None]
    rgb = rgb * (1 - mix) + est * mix
    ys, xs = np.where(alpha > 0.5)
    y0, y1, x0, x1 = ys.min(), ys.max() + 1, xs.min(), xs.max() + 1
    pad = 6
    y0, x0 = max(y0 - pad, 0), max(x0 - pad, 0)
    y1, x1 = min(y1 + pad, a.shape[0]), min(x1 + pad, a.shape[1])
    rgba = np.dstack([rgb, alpha])[y0:y1, x0:x1]
    h, w = rgba.shape[:2]
    s = min(1.0, max_side / max(h, w))
    im = Image.fromarray(np.clip(rgba * 255 + 0.5, 0, 255).astype(np.uint8))
    if s < 1.0:
        im = im.resize((int(w * s), int(h * s)), Image.LANCZOS)
    if leafy:
        im = leafy_edges(im)
    path = os.path.join(OUT, (out or name) + "_albedo.png")
    im.save(path, optimize=True)
    print("wrote", os.path.basename(path), im.size, f"aspect {im.size[0] / im.size[1]:.3f}")

def leafy_edges(im, side=1536):
    """Doubles a foliage cut-out's resolution and gives it what the photograph was too small to
    hold: a ragged, leaf-sized silhouette and sky showing through the dark gaps in the crown."""
    w, h = im.size
    k = side / max(w, h)
    im = im.resize((int(w * k), int(h * k)), Image.BICUBIC)
    a = np.asarray(im).astype(np.float32) / 255.0
    rgb, alpha = a[:, :, :3], a[:, :, 3]
    h, w = alpha.shape
    rng = np.random.default_rng(5)
    def grain(radius):
        n = blur(np.repeat(rng.random((h, w), dtype=np.float32)[:, :, None], 3, axis=2), radius)[:, :, 0]
        return (n - n.mean()) / (n.std() + 1e-6)
    leaf = grain(2.2) * 0.6 + grain(5.0) * 0.4
    soft = blur(np.repeat(alpha[:, :, None], 3, axis=2), 5)[:, :, 0]
    edge = np.clip(4.0 * soft * (1.0 - soft), 0, 1)
    ragged = np.clip((alpha - 0.5) * 3.0 + 0.5 + leaf * 0.55 * edge, 0, 1)
    # Gaps: the darkest pixels inside the crown are holes, except in the trunk.
    lum = rgb.mean(axis=2)
    xs = (np.arange(w)[None, :] + 0.5) / w
    ys = (np.arange(h)[:, None] + 0.5) / h
    trunk = (np.abs(xs - 0.5) < 0.07) & (ys > 0.6)
    inside = blur(np.repeat(alpha[:, :, None], 3, axis=2), 9)[:, :, 0] > 0.8
    gap = np.clip((0.115 + 0.03 * leaf - lum) * 22.0, 0, 1) * inside * (~trunk)
    alpha2 = ragged * (1.0 - gap)
    out = np.dstack([rgb, alpha2])
    return Image.fromarray(np.clip(out * 255 + 0.5, 0, 255).astype(np.uint8))

def sky(name="sky_pano"):
    if ONLY and name not in ONLY:
        return
    a = load(name)
    h, w, _ = a.shape
    lum = a.mean(axis=2)
    # The horizon is the row below which the image is featureless haze.
    row_detail = np.abs(np.diff(lum, axis=1)).mean(axis=1)
    horizon = int(h * 0.5)
    for y in range(int(h * 0.35), int(h * 0.65)):
        if row_detail[y:y + 6].mean() < 0.002:
            horizon = y
            break
    sun_x = int(np.argmax(blur(a, 6)[max(horizon - 40, 0):horizon].mean(axis=2).max(axis=0)))
    print(f"  sky: horizon row {horizon}/{h}, sun column {sun_x}/{w} (u = {sun_x / w:.4f})")
    up = a[:horizon]
    # Make the wrap seamless.
    band = int(w * 0.08)
    ramp = np.linspace(0, 1, band)[None, :, None] ** 2
    up = up.copy()
    up[:, -band:] = up[:, -band:] * (1 - ramp) + up[:, :band][:, ::-1] * ramp
    out = resize(up, (4096, 1024))
    # A touch of sharpening after the upscale.
    out = np.clip(out + (out - blur(out, 2.0)) * 0.6, 0, 1)
    save(out, "sky.jpg", 90)

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    sky()
    tile("ground_forest", size=2048, flat=0.7, rough=(0.82, 1.0, False))
    tile("ground_meadow", size=1024, flat=0.7)
    tile("bark", rough=(0.8, 1.0, False))
    tile("rust_steel", rough=(0.45, 0.95, True))
    tile("plastic_grime", size=2048, flat=0.3, rough=(0.25, 0.7, True))
    tile("rock_moss", rough=(0.75, 1.0, False))
    tile("stone_wall", rough=(0.75, 1.0, False))
    tile("dome_metal", rough=(0.4, 0.9, True))
    tile("brick", rough=(0.8, 1.0, False))
    tile("stucco", rough=(0.75, 1.0, False))
    tile("roof_rust", rough=(0.5, 0.95, True))
    tile("concrete", rough=(0.8, 1.0, False))
    tile("wood_planks", rough=(0.45, 0.9, True))
    tile("ballast", rough=(0.85, 1.0, False))
    tile("tram_paint", rough=(0.35, 0.9, True))
    for c in ("tree_beech", "tree_oak", "tree_spruce", "tree_birch", "tree_pine", "shrub", "fern",
              "grass_tuft", "ivy", "leaves_fallen", "tree_dead"):
        if os.path.exists(os.path.join(RAW, c + ".jpg")):
            cutout(c, leafy=c.startswith("tree_") or c == "shrub")
