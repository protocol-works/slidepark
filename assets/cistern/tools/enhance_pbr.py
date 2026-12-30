#!/usr/bin/env python3
"""Deterministic PBR texture enhancement for the Cistern zone.

Upgrades resolution, material authenticity, micro-relief, and specular/roughness
breakup while preserving exact UV alignment and seamless tiling.
"""

import os
import numpy as np
from PIL import Image, ImageFilter

ASSETS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def tileable_fbm(h, w, octaves, seed, aniso=(1.0, 1.0)):
    """Seamless periodic multi-octave value noise via FFT."""
    rng = np.random.default_rng(seed)
    fy = np.fft.fftfreq(h) * h * aniso[0]
    fx = np.fft.fftfreq(w) * w * aniso[1]
    FX, FY = np.meshgrid(fx, fy)
    freq = np.sqrt(FX * FX + FY * FY)
    out = np.zeros((h, w), dtype=np.float32)
    amp = 1.0
    total = 0.0
    for cutoff in octaves:
        phase = rng.uniform(0.0, 2.0 * np.pi, (h, w))
        spec = np.exp(-0.5 * (freq / cutoff) ** 2) * np.exp(1j * phase)
        spec[0, 0] = 0.0
        layer = np.fft.ifft2(spec).real.astype(np.float32)
        std = layer.std()
        if std > 1e-6:
            layer /= std
        out += layer * amp
        total += amp
        amp *= 0.52
    return out / total


def load_rgb(name, size=None):
    im = Image.open(os.path.join(ASSETS, name)).convert("RGB")
    if size and im.size != size:
        im = im.resize(size, Image.Resampling.LANCZOS)
    return np.asarray(im, dtype=np.float32)


def load_l(name, size=None):
    im = Image.open(os.path.join(ASSETS, name)).convert("L")
    if size and im.size != size:
        im = im.resize(size, Image.Resampling.LANCZOS)
    return np.asarray(im, dtype=np.float32)


def save_jpg(arr, name, quality=92):
    arr = np.clip(np.round(arr), 0, 255).astype(np.uint8)
    mode = "RGB" if arr.ndim == 3 else "L"
    Image.fromarray(arr, mode=mode).save(
        os.path.join(ASSETS, name), quality=quality, subsampling=0
    )


def enhance_iron():
    """Transform pale brownish-grey iron into rich dark Victorian damp cast iron."""
    albedo = load_rgb("iron_albedo.jpg")
    height = load_l("iron_height.jpg")
    rough = load_l("iron_roughness.jpg")
    h, w = height.shape

    # Detect existing orange rust flecks so we preserve and sharpen them
    r, g, b = albedo[..., 0], albedo[..., 1], albedo[..., 2]
    rust_mask = np.clip(((r - b) - 24.0) / 36.0, 0.0, 1.0)

    # Multi-scale cast-iron peening + subtle damp vertical run streaks
    fine = tileable_fbm(h, w, [48, 128, 280], seed=101)
    med = tileable_fbm(h, w, [8, 20, 48], seed=102)
    streaks = tileable_fbm(h, w, [14, 36], seed=103, aniso=(0.22, 1.8))

    # Rich Victorian dark slate-iron paint (cool charcoal with faint oil-green/blue iron tint)
    luma = (0.3 * r + 0.59 * g + 0.11 * b) / 255.0
    luma_dev = luma - luma.mean()
    base = np.stack([
        52.0 + 55.0 * luma_dev + 4.5 * med + 3.0 * fine - 3.5 * np.maximum(streaks, 0.0),
        57.0 + 55.0 * luma_dev + 4.8 * med + 3.0 * fine - 3.0 * np.maximum(streaks, 0.0),
        56.0 + 52.0 * luma_dev + 4.2 * med + 2.8 * fine - 2.5 * np.maximum(streaks, 0.0),
    ], axis=-1)

    # Deepen and warm the rust spots slightly for authentic iron-oxide contrast
    rust_col = np.stack([
        np.clip(r * 1.05 + 10.0 * fine, 0, 255),
        np.clip(g * 0.78 + 5.0 * fine, 0, 255),
        np.clip(b * 0.58 + 3.0 * fine, 0, 255),
    ], axis=-1)
    new_albedo = base * (1.0 - rust_mask[..., None]) + rust_col * rust_mask[..., None]

    # Crisp peened cast-iron micro-relief in height
    new_height = (
        128.0
        + (height - height.mean()) * 1.15
        + 10.0 * fine
        + 6.0 * med
        - 16.0 * rust_mask
    )

    # Specular breakup: damp/oiled cast iron satin (68-145), matte oxidized rust (205-242)
    damp_patches = np.clip(0.5 + 0.35 * med - 0.25 * streaks, 0.0, 1.0)
    new_rough = (
        82.0
        + 72.0 * damp_patches
        + 10.0 * fine
        + (rough - rough.mean()) * 0.35
    )
    new_rough = new_rough * (1.0 - rust_mask) + (218.0 + 14.0 * fine) * rust_mask

    save_jpg(new_albedo, "iron_albedo.jpg")
    save_jpg(new_height, "iron_height.jpg")
    save_jpg(new_rough, "iron_roughness.jpg")
    print("enhanced iron (1024x1024)")


def enhance_floor():
    """Upgrade floor flagstones to 2048x2048 with natural damp mortar and wet specular puddles."""
    size = (2048, 2048)
    albedo = load_rgb("floor_albedo.jpg", size=size)
    height = load_l("floor_height.jpg", size=size)
    rough = load_l("floor_roughness.jpg", size=size)
    h, w = height.shape

    fine = tileable_fbm(h, w, [96, 220, 480], seed=201)
    med = tileable_fbm(h, w, [12, 32, 72], seed=202)
    puddle_noise = tileable_fbm(h, w, [4, 10, 22], seed=203)

    # Identify mortar joints vs stone faces from height
    joint_mask = np.clip((145.0 - height) / 95.0, 0.0, 1.0)
    stone_mask = 1.0 - joint_mask

    # Lift overly pitch-black mortar joints to natural damp silty grey-brown mortar
    mortar_col = np.stack([
        44.0 + 7.0 * fine + 4.0 * med,
        45.0 + 7.0 * fine + 4.0 * med,
        41.0 + 6.0 * fine + 4.0 * med,
    ], axis=-1)

    # Enrich Yorkstone flagstone faces with subtle mineral grain and warm/cool stone nuance
    grain = 6.5 * fine + 4.5 * med
    warmth = 3.5 * med
    stone_col = np.stack([
        albedo[..., 0] + grain + warmth,
        albedo[..., 1] + grain + 0.4 * warmth,
        albedo[..., 2] + grain - 0.6 * warmth,
    ], axis=-1)
    # Gently darken wet puddles on the stone
    puddle = np.clip((puddle_noise - 0.25) / 0.85, 0.0, 1.0) * stone_mask
    stone_col *= (1.0 - 0.14 * puddle[..., None])

    new_albedo = stone_col * stone_mask[..., None] + mortar_col * joint_mask[..., None]

    # Slightly ease extreme pitch-black trench depth while sharpening stone chisel micro-relief
    new_height = np.where(
        height < 130.0,
        height * 0.78 + 26.0 + 4.0 * fine,
        height + 6.5 * fine + 3.0 * med,
    )

    # Realistic damp floor roughness: glassy wet puddles (40-72), damp stone (118-165), silty mortar (205-232)
    stone_rough = np.clip(
        rough * 0.88 + 10.0 * fine - 82.0 * puddle,
        38.0,
        195.0,
    )
    mortar_rough = 212.0 + 12.0 * fine
    new_rough = stone_rough * stone_mask + mortar_rough * joint_mask

    save_jpg(new_albedo, "floor_albedo.jpg")
    save_jpg(new_height, "floor_height.jpg")
    save_jpg(new_rough, "floor_roughness.jpg")
    print("enhanced floor (2048x2048)")


def enhance_stone():
    """Upgrade dressed stone (imposts, kerbs, portals) from 512x512 to 1024x1024."""
    size = (1024, 1024)
    albedo = load_rgb("stone_albedo.jpg", size=size)
    height = load_l("stone_height.jpg", size=size)
    rough = load_l("stone_roughness.jpg", size=size)
    h, w = height.shape

    fine = tileable_fbm(h, w, [64, 160, 340], seed=301)
    chisel = tileable_fbm(h, w, [28, 76], seed=302, aniso=(2.2, 0.45))
    damp = tileable_fbm(h, w, [6, 16], seed=303)

    # Crisp sandstone/limestone tooling & subtle damp lichen/mineral tone
    new_albedo = np.stack([
        albedo[..., 0] + 6.0 * fine + 3.5 * chisel - 6.0 * np.maximum(damp, 0.0),
        albedo[..., 1] + 6.0 * fine + 3.5 * chisel - 4.0 * np.maximum(damp, 0.0),
        albedo[..., 2] + 5.5 * fine + 3.0 * chisel - 7.5 * np.maximum(damp, 0.0),
    ], axis=-1)
    new_height = height + 9.0 * fine + 7.5 * chisel
    new_rough = rough + 12.0 * fine - 22.0 * np.maximum(damp, 0.0)

    save_jpg(new_albedo, "stone_albedo.jpg")
    save_jpg(new_height, "stone_height.jpg")
    save_jpg(new_rough, "stone_roughness.jpg")
    print("enhanced stone (1024x1024)")


def enhance_timber():
    """Upgrade larch timber (boats, rack) from 512x512 to 1024x1024 with crisp wood grain."""
    size = (1024, 1024)
    albedo = load_rgb("timber_albedo.jpg", size=size)
    height = load_l("timber_height.jpg", size=size)
    rough = load_l("timber_roughness.jpg", size=size)
    h, w = height.shape

    # Strong horizontal wood-fiber anisotropy matching existing grain direction
    fibers = tileable_fbm(h, w, [36, 96, 220], seed=401, aniso=(2.8, 0.25))
    pores = tileable_fbm(h, w, [90, 240], seed=402, aniso=(1.8, 0.35))
    var = tileable_fbm(h, w, [6, 18], seed=403, aniso=(1.4, 0.4))

    # Rich weathered larch with crisp fiber micro-detail
    new_albedo = np.stack([
        albedo[..., 0] + 7.0 * fibers + 3.5 * pores + 4.5 * var,
        albedo[..., 1] + 5.8 * fibers + 3.0 * pores + 3.5 * var,
        albedo[..., 2] + 4.2 * fibers + 2.2 * pores + 2.2 * var,
    ], axis=-1)
    new_height = height + 9.5 * fibers + 5.5 * pores
    new_rough = rough - 14.0 * fibers + 12.0 * pores + 10.0 * var

    save_jpg(new_albedo, "timber_albedo.jpg")
    save_jpg(new_height, "timber_height.jpg")
    save_jpg(new_rough, "timber_roughness.jpg")
    print("enhanced timber (1024x1024)")


def enhance_hull():
    """Upgrade crazed marine boat gloss paint from 512x512 to 1024x1024."""
    size = (1024, 1024)
    albedo = load_rgb("hull_albedo.jpg", size=size)
    height = load_l("hull_height.jpg", size=size)
    rough = load_l("hull_roughness.jpg", size=size)
    h, w = height.shape

    brush = tileable_fbm(h, w, [48, 130, 280], seed=501, aniso=(2.4, 0.35))
    crackle = tileable_fbm(h, w, [32, 96], seed=502)
    fine_craze = np.exp(-np.abs(crackle) * 5.5)

    new_albedo = albedo + 4.0 * brush[..., None] - 10.0 * fine_craze[..., None]
    new_height = height + 6.0 * brush - 14.0 * fine_craze
    new_rough = rough - 8.0 * brush + 28.0 * fine_craze

    save_jpg(new_albedo, "hull_albedo.jpg")
    save_jpg(new_height, "hull_height.jpg")
    save_jpg(new_rough, "hull_roughness.jpg")
    print("enhanced hull (1024x1024)")


def enhance_brick_roughness():
    """Sharpen specular separation between damp Victorian engineering brick and matte mortar."""
    height = load_l("brick_height.jpg")
    rough = load_l("brick_roughness.jpg")
    h, w = height.shape

    fine = tileable_fbm(h, w, [80, 200, 420], seed=601)
    sheen = tileable_fbm(h, w, [10, 28], seed=602)

    # Recessed mortar stays matte (218-246); glazed damp brick faces catch warm lamp highlights (88-168)
    mortar = np.clip((112.0 - height) / 60.0, 0.0, 1.0)
    brick_r = np.clip(rough * 0.84 + 14.0 * sheen + 8.0 * fine, 78.0, 185.0)
    mortar_r = np.clip(226.0 + 12.0 * fine, 205.0, 250.0)
    new_rough = brick_r * (1.0 - mortar) + mortar_r * mortar

    save_jpg(new_rough, "brick_roughness.jpg")
    print("enhanced brick_roughness (2048x2048)")


def enhance_age():
    """Crisp up mineral efflorescence crusts on age_albedo.webp so they read as crystalline salt/lime."""
    im = Image.open(os.path.join(ASSETS, "age_albedo.webp")).convert("RGBA")
    arr = np.asarray(im, dtype=np.float32)
    h, w = arr.shape[:2]

    crust = tileable_fbm(h, w, [48, 120, 260], seed=701)
    streaks = tileable_fbm(h, w, [20, 64], seed=702, aniso=(0.25, 2.0))

    # Modulate alpha edges where pale efflorescence lives so it breaks up organically instead of soft airbrush
    luma = 0.3 * arr[..., 0] + 0.59 * arr[..., 1] + 0.11 * arr[..., 2]
    pale = np.clip((luma - 120.0) / 80.0, 0.0, 1.0)
    edge = np.clip(1.0 - np.abs(arr[..., 3] / 255.0 - 0.5) * 2.0, 0.0, 1.0)
    alpha_mod = arr[..., 3] + pale * edge * (26.0 * crust + 16.0 * streaks)
    arr[..., 3] = np.clip(alpha_mod, 0.0, 255.0)
    arr[..., :3] = np.clip(arr[..., :3] + pale[..., None] * (8.0 * crust[..., None]), 0.0, 255.0)

    Image.fromarray(np.round(arr).astype(np.uint8), mode="RGBA").save(
        os.path.join(ASSETS, "age_albedo.webp"), quality=90, method=6
    )
    print("enhanced age_albedo.webp (3072x1368)")


if __name__ == "__main__":
    enhance_iron()
    enhance_floor()
    enhance_stone()
    enhance_timber()
    enhance_hull()
    enhance_brick_roughness()
    enhance_age()
