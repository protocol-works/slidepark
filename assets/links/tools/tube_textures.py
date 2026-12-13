"""Procedural textures for the inside of the waterslide tubes.

Usage: python3 assets/links/tools/tube_textures.py assets/links

The wall textures are laid out for the tube's UVs: x runs along the tube and spans exactly two
sections (joints at x = 0 and x = 0.5, water flowing towards +x); y runs once around the tube
with the bottom centreline on the top and bottom rows and the crown on the middle row. They
are multiplied by the gelcoat colour, so they are mostly grey: dirt, stains and wear.
"""
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

OUT = sys.argv[1] if len(sys.argv) > 1 else "assets/links"
S = 2048


def fbm(size, beta=2.0, seed=0, stretch=(1.0, 1.0)):
    """Tileable noise in 0..1; a small stretch on an axis makes it vary fast along that axis."""
    rng = np.random.default_rng(seed)
    h, w = (size, size) if isinstance(size, int) else size
    white = rng.standard_normal((h, w))
    fy = np.fft.fftfreq(h)[:, None] * stretch[0]
    fx = np.fft.fftfreq(w)[None, :] * stretch[1]
    f = np.sqrt(fx * fx + fy * fy)
    f[0, 0] = 1.0
    spec = np.fft.fft2(white) / f ** (beta / 2.0)
    spec[0, 0] = 0
    n = np.real(np.fft.ifft2(spec))
    n = (n - n.min()) / (n.max() - n.min())
    return n.astype(np.float32)


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def save(arr, name, quality=90):
    im = Image.fromarray((np.clip(arr, 0, 1) * 255).astype(np.uint8))
    im.save(f"{OUT}/{name}", quality=quality)
    print("wrote", name, im.size)


def mul(a, mask, colour):
    """Multiplies `a` towards `colour` where `mask` is 1."""
    c = np.array(colour, np.float32)
    return a * (1 - mask[..., None] * (1 - c))


def scratches(seed, count, y_sigma, length, width=1):
    """Fine lines along the tube, densest on the bottom centreline (which wraps)."""
    rng = np.random.default_rng(seed)
    im = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(im)
    for _ in range(count):
        x = rng.uniform(0, S)
        y = rng.normal(0, y_sigma) % S
        ln = rng.uniform(*length)
        tilt = rng.normal(0, 0.035) * ln
        v = int(rng.uniform(90, 255))
        for dx in (-S, 0, S):
            for dy in (-S, 0, S):
                d.line([(x + dx, y + dy), (x + dx + ln, y + dy + tilt)], fill=v, width=width)
    return np.asarray(im.filter(ImageFilter.GaussianBlur(0.6)), np.float32) / 255


def wall(name, wear, seed):
    yy, xx = np.mgrid[0:S, 0:S].astype(np.float32) / S
    d = np.minimum(yy, 1 - yy)                       # 0 on the bottom line, 0.5 at the crown
    joint = np.minimum(np.minimum(xx, np.abs(xx - 0.5)), 1 - xx)
    a = np.ones((S, S, 3), np.float32) * 0.86

    # Patchy fading: big blotches, chalky and bleached towards the crown.
    blotch = fbm(S, 3.0, seed + 1)
    a *= (0.8 + 0.34 * blotch)[..., None]
    a *= (1 + 0.16 * smooth(0.22, 0.5, d))[..., None]
    a *= (0.93 + 0.14 * fbm(S, 1.1, seed + 2))[..., None]

    # Dirt run down the walls from the crown in streaks, thickening lower down.
    streak = fbm(S, 2.1, seed + 3, stretch=(1.0, 0.035)) * 0.7 + fbm(S, 1.6, seed + 4, stretch=(1.0, 0.1)) * 0.3
    run = smooth(0.5 - 0.1 * wear, 0.8, streak) * (0.35 + 0.65 * smooth(0.5, 0.14, d)) * (0.5 + 0.5 * blotch)
    a = mul(a, np.clip(run * 0.75 * wear, 0, 0.85), (0.42, 0.37, 0.27))

    # Mildew: fine dark speckle in drifts, everywhere.
    speck = smooth(0.62, 0.75, fbm(S, 0.7, seed + 16)) * smooth(0.4, 0.65, fbm(S, 2.4, seed + 17))
    a = mul(a, np.clip(speck * 0.7 * wear, 0, 0.8), (0.3, 0.32, 0.25))

    # Rust weeping from the bolts at each joint, and the grime caught behind the rib.
    weep = fbm(S, 2.0, seed + 5, stretch=(1.0, 0.05))
    stain = np.exp(-(joint / 0.012) ** 2) * 0.55 + np.exp(-joint / 0.045) * smooth(0.45, 0.8, weep) * 0.6
    a = mul(a, np.clip(stain * wear, 0, 0.85), (0.5, 0.33, 0.2))

    # The waterline: algae in a ragged band above the stream, with tide lines over it.
    wobble = (fbm(S, 2.6, seed + 6, stretch=(0.02, 1.0)) - 0.5) * 0.11
    edge = d + wobble
    rag = fbm(S, 2.0, seed + 7)
    reach = 0.105 + 0.07 * wear * rag
    algae = smooth(0.05, 0.072, edge) * smooth(reach + 0.03, reach - 0.01, edge)
    algae *= 0.3 + 0.7 * smooth(0.35, 0.6, fbm(S, 2.4, seed + 8))
    a = mul(a, np.clip(algae * (0.6 + 0.35 * wear), 0, 0.92), (0.27, 0.36, 0.13))
    for level, strength in ((0.082, 0.5), (0.1, 0.35), (0.123, 0.28), (0.15, 0.2)):
        line = np.exp(-((edge - level) / 0.0022) ** 2) * strength * min(wear + 0.2, 1.2)
        a = mul(a, np.clip(line, 0, 0.8), (0.3, 0.3, 0.2))

    # Under the stream: brown slime in patches, drawn out along the flow.
    slime = smooth(0.075, 0.045, edge) * smooth(0.35, 0.7, fbm(S, 2.2, seed + 9, stretch=(0.25, 1.0)))
    a = mul(a, slime * min(0.45 + 0.35 * wear, 0.9), (0.5, 0.47, 0.3))
    a = mul(a, smooth(0.09, 0.03, edge) * 0.22, (0.6, 0.66, 0.6))

    # Moss and black mould where it never dries, on the older tubes.
    if wear > 0.7:
        mould = smooth(0.66 - 0.07 * wear, 0.8, fbm(S, 2.3, seed + 10)) * smooth(0.42, 0.15, d)
        a = mul(a, mould * 0.85, (0.2, 0.27, 0.12))
    if wear > 1.0:
        soot = smooth(0.7, 0.85, fbm(S, 2.8, seed + 11))
        a = mul(a, soot * 0.6, (0.4, 0.34, 0.3))
        # Hairline cracks in the gelcoat.
        rng = np.random.default_rng(seed + 12)
        im = Image.new("L", (S, S), 0)
        dr = ImageDraw.Draw(im)
        for _ in range(26):
            p = np.array([rng.uniform(0, S), rng.uniform(0, S)])
            heading = rng.uniform(0, 6.28)
            for _ in range(int(rng.uniform(8, 30))):
                heading += rng.normal(0, 0.5)
                q = p + np.array([np.cos(heading), np.sin(heading)]) * rng.uniform(8, 28)
                dr.line([tuple(p), tuple(q)], fill=255, width=2)
                p = q
        crack = np.asarray(im.filter(ImageFilter.GaussianBlur(0.8)), np.float32) / 255
        a = mul(a, crack * 0.8, (0.2, 0.18, 0.15))

    # Scuffs from thirty summers of riders: pale scratches low down, a few dark gouges.
    pale = scratches(seed + 13, int(1500 * (0.5 + wear)), S * 0.085, (20, 420))
    pale = np.maximum(pale, scratches(seed + 14, int(260 * wear), S * 0.2, (60, 900), 2) * 0.8)
    a = a * (1 - 0.5 * pale[..., None]) + 0.92 * 0.5 * pale[..., None]
    dark = scratches(seed + 15, int(240 * wear), S * 0.14, (30, 300))
    a = mul(a, dark * 0.6, (0.35, 0.3, 0.25))
    save(a, f"tube_wall_{name}_albedo.jpg")

    rough = 0.5 + 0.25 * smooth(0.2, 0.5, d) + 0.2 * pale + 0.25 * algae + 0.2 * run
    rough = rough * (1 - smooth(0.11, 0.06, edge) * 0.75)      # wet low down
    small = Image.fromarray((np.clip(rough, 0, 1) * 255).astype(np.uint8)).resize((S // 2, S // 2), Image.LANCZOS)
    small.convert("RGB").save(f"{OUT}/tube_wall_{name}_roughness.jpg", quality=85)

    return a


def cracked(a):
    """The weathered wall with shards knocked out of its upper half."""
    rng = np.random.default_rng(77)
    mask = Image.new("L", (S, S), 255)
    lines = Image.new("L", (S, S), 0)
    d, dl = ImageDraw.Draw(mask), ImageDraw.Draw(lines)
    # One big hole in the crown of each section (the builder turns it to face the sun), and
    # smaller ones round it.
    spots = [(0.25, 0.5, 0.1), (0.75, 0.5, 0.085)]
    spots += [(rng.uniform(0.06, 0.94), rng.uniform(0.27, 0.73), rng.uniform(0.025, 0.06)) for _ in range(7)]
    for sx, sy, sr in spots:
        cx, cy, r = sx * S, sy * S, sr * S
        n = int(rng.integers(6, 10))
        angles = np.sort(rng.uniform(0, 6.283, n))
        pts = [(cx + np.cos(t) * r * rng.uniform(0.55, 1.0), cy + np.sin(t) * r * rng.uniform(0.55, 1.0)) for t in angles]
        d.polygon(pts, fill=0)
        for (px, py) in pts:
            # Cracks run on from each corner of the hole.
            hx, hy = px - cx, py - cy
            ln = rng.uniform(0.6, 2.2)
            qx, qy = px + hx * ln + rng.normal(0, 14), py + hy * ln + rng.normal(0, 14)
            dl.line([(px, py), (qx, qy)], fill=255, width=3)
    line = np.asarray(lines.filter(ImageFilter.GaussianBlur(1.0)), np.float32) / 255
    rgb = mul(a.copy(), line * 0.85, (0.16, 0.15, 0.13))
    alpha = np.asarray(mask, np.float32) / 255
    out = np.dstack([np.clip(rgb, 0, 1), alpha])
    Image.fromarray((out * 255).astype(np.uint8)).resize((1024, 1024), Image.LANCZOS).save(f"{OUT}/tube_cracked_albedo.png")
    print("wrote tube_cracked_albedo.png")


def paint():
    """Paint on steel, chipped back to rust along edges and in scabs; x runs round a ring."""
    n = 1024
    big, mid, fine = fbm(n, 2.6, 201), fbm(n, 1.8, 202), fbm(n, 1.0, 203)
    a = np.ones((n, n, 3), np.float32) * 0.84
    a *= (0.86 + 0.2 * big)[..., None] * (0.94 + 0.12 * fine)[..., None]
    streak = fbm(n, 2.0, 204, stretch=(0.06, 1.0))
    a = mul(a, smooth(0.55, 0.85, streak) * 0.5, (0.55, 0.5, 0.42))
    chip = smooth(0.57, 0.6, mid * 0.6 + big * 0.4)
    halo = smooth(0.5, 0.6, mid * 0.6 + big * 0.4) - chip
    rust = np.array([0.36, 0.2, 0.11]) * (0.6 + 0.9 * fine)[..., None]
    a = mul(a, np.clip(halo, 0, 1) * 0.6, (0.6, 0.45, 0.3))
    a = a * (1 - chip[..., None]) + rust * chip[..., None]
    save(a, "tube_paint_albedo.jpg")
    rough = 0.45 + 0.45 * chip + 0.1 * fine
    Image.fromarray((np.clip(rough, 0, 1) * 255).astype(np.uint8)).convert("RGB").save(f"{OUT}/tube_paint_roughness.jpg", quality=85)


def leaves():
    """A 4 x 4 sheet of fallen leaves, stemless, wet and half rotted."""
    cell, n = 160, 4
    rng = np.random.default_rng(31)
    im = Image.new("RGBA", (cell * n, cell * n), (70, 50, 30, 0))
    d = ImageDraw.Draw(im)
    palette = [(112, 74, 34), (140, 96, 40), (88, 58, 30), (150, 118, 52), (70, 62, 34), (120, 60, 30), (60, 44, 28), (132, 108, 60)]
    for k in range(n * n):
        cx, cy = (k % n + 0.5) * cell, (k // n + 0.5) * cell
        length = cell * rng.uniform(0.36, 0.44)
        wide = length * rng.uniform(0.42, 0.62)
        bend = rng.normal(0, 0.12)
        lobes = rng.integers(0, 4) if k % 3 == 0 else 0
        left, right = [], []
        for i in range(25):
            t = i / 24
            w = wide * np.sin(np.pi * t ** 0.8) ** 0.9 * (1 - 0.25 * t)
            if lobes:
                w *= 1 + 0.28 * np.sin(t * np.pi * (2 * lobes + 1))
            w *= 1 + rng.normal(0, 0.04)
            x = (t - 0.5) * 2 * length
            y = bend * length * np.sin(np.pi * t)
            left.append((cx + x, cy + y - w))
            right.append((cx + x, cy + y + w))
        base = np.array(palette[int(rng.integers(len(palette)))], np.float32) * rng.uniform(0.7, 1.05)
        d.polygon(left + right[::-1], fill=tuple(int(c) for c in base) + (255,))
        rib = tuple(int(c * 0.62) for c in base) + (255,)
        d.line([(cx - length, cy), (cx + length * 0.95, cy + bend * length * 0.2)], fill=rib, width=2)
        for i in range(3, 22, 3):
            t = i / 24
            x = cx + (t - 0.5) * 2 * length
            w = wide * np.sin(np.pi * t ** 0.8) * 0.8
            for s in (-1, 1):
                d.line([(x, cy + bend * length * np.sin(np.pi * t)), (x + length * 0.14, cy + s * w)], fill=rib, width=1)
        for _ in range(int(rng.integers(2, 7))):      # rot spots and nibbled holes
            t = rng.uniform(0.15, 0.85)
            x, y = cx + (t - 0.5) * 2 * length, cy + rng.normal(0, wide * 0.3)
            r = rng.uniform(2, 6)
            hole = rng.uniform() < 0.3
            d.ellipse([x - r, y - r, x + r, y + r], fill=(0, 0, 0, 0) if hole else tuple(int(c * 0.5) for c in base) + (255,))
    arr = np.asarray(im, np.float32) / 255
    grain = fbm(cell * n, 1.4, 33)
    arr[..., :3] *= (0.8 + 0.4 * grain)[..., None]
    Image.fromarray((np.clip(arr, 0, 1) * 255).astype(np.uint8)).save(f"{OUT}/tube_leaves_albedo.png")
    print("wrote tube_leaves_albedo.png")


def litter():
    """A mat of rotted leaf mould and silt fetched up behind a rib: u runs downstream towards
    the rib (thickest there), v across the mat."""
    n = 512
    yy, xx = np.mgrid[0:n, 0:n].astype(np.float32) / n
    t = fbm(n, 1.6, 41) * 0.6 + fbm(n, 0.8, 42) * 0.4
    col = np.stack([0.1 + 0.16 * t, 0.075 + 0.12 * t, 0.04 + 0.06 * t], -1)
    shape = smooth(0.0, 0.9, xx) * np.sin(np.pi * yy) ** 0.7       # a wedge against the rib
    ragged = fbm(n, 2.0, 43) * 0.65 + fbm(n, 1.0, 44) * 0.35
    cover = smooth(0.42, 0.5, shape * 0.75 + ragged * 0.55 - 0.12)
    out = np.dstack([col, cover])
    Image.fromarray((np.clip(out, 0, 1) * 255).astype(np.uint8)).save(f"{OUT}/tube_litter_albedo.png")
    print("wrote tube_litter_albedo.png")


if __name__ == "__main__":
    wall("clean", 0.5, 300)
    weathered = wall("worn", 0.85, 400)
    wall("derelict", 1.25, 500)
    cracked(weathered)
    paint()
    leaves()
    litter()
