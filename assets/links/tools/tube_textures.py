"""Procedural textures for the inside of the waterslide tubes.

Usage: python3 assets/links/tools/tube_textures.py assets/links

The wall textures are laid out for the tube's UVs: x runs along the tube and spans exactly two
sections (joints at x = 0 and x = 0.5, water flowing towards +x); y runs once around the tube
with the bottom centreline on the top and bottom rows and the crown on the middle row. Each
is baked in both gelcoat colours, since chalking bleaches the colour as well as dirtying it.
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


HUES = {"teal": (0.20, 0.52, 0.46), "coral": (0.80, 0.36, 0.25)}
CHALK = np.array([0.86, 0.87, 0.82], np.float32)


def mix(a, mask, colour):
    """Blends `a` towards `colour` where `mask` is 1."""
    c = np.array(colour, np.float32)
    m = np.clip(mask, 0, 1)[..., None]
    return a * (1 - m) + c * m


def drips(seed, starts, length, width, sign_from_row=True):
    """Runs of stain from the points `starts` (x, y in 0..1) down the wall towards the bottom
    line, which is the top row for the upper half of the image and the bottom row for the rest."""
    rng = np.random.default_rng(seed)
    im = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(im)
    for (x, y) in starts:
        ln = rng.uniform(*length) * S
        down = -1 if y < 0.5 else 1
        px, py = x * S, y * S
        steps = 14
        for k in range(steps):
            t = k / steps
            nx = px + rng.normal(0, 1.6) + 0.04 * ln / steps      # carried a little downstream
            ny = py + down * ln / steps
            w = max(1, int(width * (1 - t) ** 0.5 * rng.uniform(0.6, 1.3)))
            v = int(200 * (1 - t) ** 1.6)
            for dx in (-S, 0, S):
                d.line([(px + dx, py), (nx + dx, ny)], fill=v, width=w)
            px, py = nx, ny
    return np.asarray(im.filter(ImageFilter.GaussianBlur(3.0)), np.float32) / 255


def crazing(seed, cells):
    """A network of hairline cracks: the borders of scattered cells."""
    rng = np.random.default_rng(seed)
    n = 512
    pts = rng.uniform(0, n, (cells, 2))
    yy, xx = np.mgrid[0:n, 0:n].astype(np.float32)
    best = np.full((n, n), 1e9, np.float32)
    second = np.full((n, n), 1e9, np.float32)
    for (px, py) in pts:
        dx = np.abs(xx - px); dx = np.minimum(dx, n - dx)
        dy = np.abs(yy - py); dy = np.minimum(dy, n - dy)
        dist = np.sqrt(dx * dx + dy * dy)
        second = np.where(dist < best, best, np.minimum(second, dist))
        best = np.minimum(best, dist)
    edge = np.exp(-((second - best) / 0.7) ** 2)
    im = Image.fromarray((edge * 255).astype(np.uint8)).resize((S, S), Image.BICUBIC)
    return np.asarray(im, np.float32) / 255


def wear_layers(wear, seed):
    """The stains a wall of this age carries, each a 0..1 mask, shared by every colour."""
    yy, xx = np.mgrid[0:S, 0:S].astype(np.float32) / S
    d = np.minimum(yy, 1 - yy)                       # 0 on the bottom line, 0.5 at the crown
    joint = np.minimum(np.minimum(xx, np.abs(xx - 0.5)), 1 - xx)
    upstream = np.minimum(np.where(xx < 0.5, 0.5 - xx, 1.0 - xx), 0.5)   # distance to the next joint
    L = {"d": d, "joint": joint}
    blotch = fbm(S, 3.2, seed + 1)
    L["blotch"] = blotch
    # Each section is two half shells bolted along its sides, and no two came out of the mould
    # (or have faded) quite alike.
    panel = (xx >= 0.5).astype(np.float32) * 2 + (d > 0.25).astype(np.float32)
    rng = np.random.default_rng(seed + 50)
    tone = rng.uniform(-1, 1, 4)
    L["panel"] = tone[panel.astype(int)]

    # Chalking: the gelcoat has gone to powder, most where the sun reaches, and the rain has
    # dragged it down the wall in brushy runs.
    brush = fbm(S, 2.0, seed + 2, stretch=(1.0, 0.06)) * 0.6 + fbm(S, 1.4, seed + 3, stretch=(1.0, 0.2)) * 0.4
    chalk = smooth(0.3, 0.75, brush * 0.65 + blotch * 0.45) * smooth(0.07, 0.2, d)
    chalk = np.clip(chalk * (0.3 + 0.4 * wear) + 0.1 * smooth(0.1, 0.3, d), 0, 0.8)
    L["chalk"] = chalk

    # Dirt run down the walls in streaks, thickening lower down.
    streak = fbm(S, 2.1, seed + 4, stretch=(1.0, 0.03)) * 0.7 + fbm(S, 1.6, seed + 5, stretch=(1.0, 0.1)) * 0.3
    L["run"] = smooth(0.52 - 0.1 * wear, 0.8, streak) * (0.3 + 0.7 * smooth(0.5, 0.1, d)) * (0.4 + 0.6 * fbm(S, 2.8, seed + 6))

    # Rain has washed the dirt off the rim and the side seams in black runs, and lichen has
    # settled on the dry upper wall in pale and mustard rosettes.
    rng = np.random.default_rng(seed + 40)
    starts = [((rng.uniform(0, 1) ** 2 * 0.5 + rng.choice([0.0, 0.5])) % 1, row + rng.normal(0, 0.004)) for row in (0.255, 0.745) for _ in range(int(20 + 22 * wear))]
    rain = drips(seed + 41, starts[::2], (0.01, 0.1), 10) + drips(seed + 47, starts[1::2], (0.08, 0.28), 20)
    L["rain"] = np.clip(rain * 1.2, 0, 1) * smooth(0.25, 0.6, fbm(S, 2.4, seed + 42))
    spots = fbm(S, 1.5, seed + 43) * 0.6 + fbm(S, 0.6, seed + 44) * 0.4
    L["lichen"] = smooth(0.66 - 0.05 * wear, 0.7, spots) * smooth(0.14, 0.24, d) * smooth(0.45, 0.6, fbm(S, 2.8, seed + 45))
    L["stain"] = smooth(0.5, 0.75, fbm(S, 2.6, seed + 46)) * smooth(0.08, 0.2, d)

    # Mildew: fine dark speckle in drifts.
    L["speck"] = smooth(0.6, 0.74, fbm(S, 0.7, seed + 16)) * smooth(0.4, 0.62, fbm(S, 2.4, seed + 17))

    # Rust: weeping from the flange bolts at each joint and from the bolts along the side seams.
    weep = fbm(S, 2.0, seed + 7, stretch=(1.0, 0.04))
    rust = np.exp(-(joint / 0.006) ** 2) * (0.3 + 0.6 * fbm(S, 1.8, seed + 32)) + np.exp(-joint / 0.011) * smooth(0.45, 0.8, weep) * 0.6
    rng = np.random.default_rng(seed + 8)
    starts = []
    for sec in (0.0, 0.5):
        for k in range(6):
            for row in (0.25, 0.75):
                if rng.uniform() < 0.45 + 0.4 * wear:
                    starts.append((sec + (0.2 + 0.4 * k) / 4.8 + rng.normal(0, 0.002), row))
        for _ in range(int(6 + 8 * wear)):               # flange bolts, all the way round
            starts.append((sec + rng.normal(0.004, 0.002), rng.uniform(0.08, 0.92)))
    rust += drips(seed + 9, starts, (0.04, 0.14), 10) * 0.9
    rust += np.exp(-((d - 0.25) / 0.005) ** 2) * 0.5 * smooth(0.4, 0.75, fbm(S, 1.5, seed + 10, stretch=(0.1, 1.0)))
    L["rust"] = np.clip(rust * (0.55 + 0.45 * wear), 0, 1)

    # The waterline: algae in a ragged band above the stream, fingers of it climbing the wall,
    # and tide lines over it.
    wobble = (fbm(S, 2.6, seed + 11, stretch=(0.02, 1.0)) - 0.5) * 0.1
    edge = d + wobble
    L["edge"] = edge
    rag = fbm(S, 2.2, seed + 12)
    finger = fbm(S, 2.0, seed + 13, stretch=(1.0, 0.05))
    reach = 0.085 + 0.05 * wear * rag + 0.09 * wear * smooth(0.55, 0.9, finger)
    algae = smooth(reach + 0.025, reach - 0.012, edge)
    algae *= 0.35 + 0.65 * smooth(0.3, 0.6, fbm(S, 2.4, seed + 14))
    L["algae"] = algae
    slime = smooth(reach + 0.13, reach, edge) * smooth(0.35, 0.7, fbm(S, 2.4, seed + 15)) * (0.5 + 0.5 * wear)
    L["slime"] = np.clip(slime, 0, 1)
    tide = np.zeros_like(d)
    for level, strength in ((0.1, 0.55), (0.118, 0.4), (0.14, 0.35), (0.17, 0.25)):
        tide += np.exp(-((edge - level) / 0.0022) ** 2) * strength
    L["tide"] = tide * min(wear + 0.2, 1.2)

    # Moss packed in against the upstream face of every rib, low down.
    fuzz = fbm(S, 0.9, seed + 18)
    moss = np.exp(-upstream / (0.012 + 0.02 * fbm(S, 2.0, seed + 19))) * smooth(0.3, 0.14, d) * smooth(0.35, 0.6, fuzz * 0.5 + fbm(S, 2.2, seed + 20) * 0.5)
    moss += smooth(0.68 - 0.08 * wear, 0.8, fbm(S, 2.3, seed + 21)) * smooth(0.36, 0.12, d) * (wear > 0.7)
    L["moss"] = np.clip(moss * (0.6 + 0.5 * wear), 0, 1)
    L["fuzz"] = fuzz

    # Crazing in the gelcoat, in patches; and the resin patches laid over the worst of it.
    L["craze"] = crazing(seed + 22, 2600) * (0.4 + 0.6 * fbm(S, 1.2, seed + 31)) * smooth(0.62 - 0.12 * wear, 0.75, fbm(S, 2.6, seed + 23)) * (wear > 0.6)
    patch = np.zeros((S, S), np.float32)
    if wear > 1.0:
        rng = np.random.default_rng(seed + 24)
        im = Image.new("L", (S, S), 0)
        dr = ImageDraw.Draw(im)
        for _ in range(5):
            cx, cy = rng.uniform(0.08, 0.92) * S, rng.choice([rng.uniform(0.14, 0.42), rng.uniform(0.58, 0.86)]) * S
            w, h = rng.uniform(0.04, 0.09) * S, rng.uniform(0.03, 0.07) * S
            dr.rounded_rectangle([cx - w, cy - h, cx + w, cy + h], radius=int(0.012 * S), fill=255)
        soft = np.asarray(im.filter(ImageFilter.GaussianBlur(16)), np.float32) / 255
        patch = smooth(0.42, 0.5, soft + (fbm(S, 1.8, seed + 25) - 0.5) * 0.9)
    L["patch"] = patch

    # Scuffs from thirty summers of riders: pale scratches low down, a few dark gouges.
    pale = scratches(seed + 26, int(350 * (0.5 + wear)), S * 0.085, (20, 260)) * 0.7
    L["pale"] = np.maximum(pale, scratches(seed + 27, int(60 * wear), S * 0.2, (60, 500), 2) * 0.6)
    L["dark"] = scratches(seed + 28, int(70 * wear), S * 0.14, (30, 200))
    L["grain"] = fbm(S, 1.0, seed + 29)
    L["weave"] = fbm(S, 0.4, seed + 30)
    return L


def wall(hue, name, wear, L):
    """The wall in one gelcoat colour at one age."""
    d = L["d"]
    pigment = np.array(HUES[hue], np.float32)
    # The gelcoat fades unevenly: paler towards the crown and in big blotches.
    fade = np.clip(0.05 + 0.3 * L["blotch"] + 0.15 * smooth(0.1, 0.4, d) + 0.14 * L["panel"], 0, 0.8) * (0.6 + 0.3 * wear)
    a = pigment[None, None, :] * (1 - fade[..., None]) + (CHALK * 0.92)[None, None, :] * fade[..., None]
    a *= (1 + 0.1 * L["panel"])[..., None] * (0.9 + 0.2 * L["grain"])[..., None]
    a = mix(a, L["chalk"], CHALK)
    patch_colour = pigment * 0.8 + CHALK * 0.15      # resin patches, never quite the colour
    a = mix(a, L["patch"] * (0.35 + 0.4 * L["grain"]), patch_colour)
    brushed = np.abs(np.gradient(L["patch"], axis=1)) + np.abs(np.gradient(L["patch"], axis=0))
    a = mix(a, np.clip(brushed * 10, 0, 0.4), (0.4, 0.36, 0.26))
    a = mix(a, L["craze"] * 0.38, (0.36, 0.34, 0.28))
    a = mix(a, L["run"] * 0.85 * wear, (0.27, 0.24, 0.16))
    a = mix(a, L["stain"] * 0.38 * wear, (0.33, 0.33, 0.24))
    a = mix(a, L["rain"] * 0.75, (0.1, 0.1, 0.08))
    a = mix(a, L["lichen"] * 0.7 * min(wear, 1.0), np.array([0.6, 0.58, 0.3]) * 0.9)
    a = mix(a, L["speck"] * 0.6 * wear, (0.16, 0.18, 0.12))
    a = mix(a, L["rust"] * 0.88, np.array([0.42, 0.2, 0.08]) * (0.75 + 0.5 * L["grain"])[..., None].mean())
    a = mix(a, L["slime"] * 0.6, (0.33, 0.37, 0.13))
    a = mix(a, L["tide"] * 0.75, (0.2, 0.2, 0.12))
    algae_colour = np.array([0.1, 0.15, 0.05], np.float32)[None, None, :] * (0.6 + 0.9 * L["grain"])[..., None]
    m = np.clip(L["algae"] * (0.75 + 0.2 * wear), 0, 0.97)[..., None]
    a = a * (1 - m) + algae_colour * m
    moss_colour = np.array([0.17, 0.27, 0.06], np.float32)[None, None, :] * (0.45 + 1.1 * L["fuzz"])[..., None]
    m = np.clip(L["moss"], 0, 0.95)[..., None]
    a = a * (1 - m) + moss_colour * m
    pale = L["pale"][..., None] * 0.45
    a = a * (1 - pale) + CHALK * pale
    a = mix(a, L["dark"] * 0.6, (0.2, 0.17, 0.14))
    save(a, f"tube_wall_{hue}_{name}_albedo.jpg", 84)
    return a


def roughness(name, L):
    rough = 0.55 + 0.38 * L["chalk"] + 0.15 * L["pale"] + 0.2 * L["run"] + 0.3 * L["rust"] + 0.3 * L["moss"]
    rough = rough * (1 - L["algae"] * 0.55)
    rough = rough * (1 - smooth(0.11, 0.06, L["edge"]) * 0.5)      # wet low down
    small = Image.fromarray((np.clip(rough, 0, 1) * 255).astype(np.uint8)).resize((S // 2, S // 2), Image.LANCZOS)
    small.convert("RGB").save(f"{OUT}/tube_wall_{name}_roughness.jpg", quality=85)


def cracked():
    """A broken panel. Alpha is how far a point is from the nearest hole: under 0.5 is hole,
    and the band just above it is the frayed edge. The colour darkens the wall along the
    cracks that run on from the holes and bleaches it where the glass fibre is laid bare."""
    rng = np.random.default_rng(77)
    mask = Image.new("L", (S, S), 255)
    lines = Image.new("L", (S, S), 0)
    d, dl = ImageDraw.Draw(mask), ImageDraw.Draw(lines)
    # One big hole in the crown of each section (the builder turns it to face the sun), and a
    # couple of smaller ones near it.
    spots = [(0.25, 0.5, 0.095, 0.075), (0.75, 0.5, 0.07, 0.09), (0.1, 0.42, 0.03, 0.022), (0.62, 0.6, 0.022, 0.035), (0.9, 0.44, 0.02, 0.028)]
    for sx, sy, rx, ry in spots:
        cx, cy = sx * S, sy * S
        n = int(rng.integers(11, 16))
        angles = np.sort(rng.uniform(0, 6.283, n))
        pts = []
        for k, t in enumerate(angles):
            r = rng.uniform(0.82, 1.0) if k % 2 else rng.uniform(0.38, 0.7)     # shards between bites
            pts.append((cx + np.cos(t) * rx * S * r, cy + np.sin(t) * ry * S * r))
        d.polygon(pts, fill=0)
        for k, (px, py) in enumerate(pts):
            if k % 2:
                continue
            # Cracks run on from the root of each bite, forking once.
            hx, hy = px - cx, py - cy
            p = np.array([px, py])
            heading = np.arctan2(hy, hx)
            for seg in range(int(rng.integers(3, 8))):
                heading += rng.normal(0, 0.35)
                q = p + np.array([np.cos(heading), np.sin(heading)]) * rng.uniform(18, 60)
                dl.line([tuple(p), tuple(q)], fill=255, width=2 if seg < 3 else 1)
                p = q
    line = np.asarray(lines.filter(ImageFilter.GaussianBlur(0.9)), np.float32) / 255
    hard = np.asarray(mask, np.float32) / 255
    field = np.asarray(mask.filter(ImageFilter.GaussianBlur(12)), np.float32) / 255
    bare = smooth(0.5, 0.62, field) * smooth(0.9, 0.66, field)
    rgb = np.ones((S, S, 3), np.float32) * 0.8
    rgb = mix(rgb, bare * 0.8, (1.0, 0.97, 0.86))
    rgb = mix(rgb, line * 0.85 * hard, (0.12, 0.11, 0.1))
    out = np.dstack([np.clip(rgb, 0, 1), field])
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


if __name__ == "__main__":
    for name, wear, seed in (("clean", 0.55, 300), ("worn", 0.9, 400), ("derelict", 1.25, 500)):
        layers = wear_layers(wear, seed)
        roughness(name, layers)
        for hue in HUES:
            wall(hue, name, wear, layers)
    cracked()
    paint()
    leaves()
