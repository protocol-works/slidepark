"""Builds the textures that are composed rather than generated: surfaces made from noise and
the photographed detail of other textures, the grass and leaf sprites, the cracked tube panel
and the arched window.

Usage: python3 procedural.py ASSETS_LINKS_DIR [name ...]
Run process.py first: this reads plastic_grime, bark, ground_forest, ground_meadow, shrub and
ivy from the output directory. A name is skipped when RAW_DIR-generated art already replaced it
(pass --force to overwrite). Needs Pillow and numpy.
"""
import sys, os, math
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

OUT = sys.argv[1]
ARGS = [a for a in sys.argv[2:] if not a.startswith("--")]
RNG = np.random.default_rng(7)

def want(name):
    return not ARGS or name in ARGS

def img(name, size=None, mode="RGB"):
    im = Image.open(os.path.join(OUT, name)).convert(mode)
    if size:
        im = im.resize(size, Image.LANCZOS)
    return np.asarray(im).astype(np.float32) / 255.0

def save(arr, name, quality=88):
    arr = np.clip(arr * 255.0 + 0.5, 0, 255).astype(np.uint8)
    im = Image.fromarray(arr)
    path = os.path.join(OUT, name)
    if name.endswith(".png"):
        im.save(path, optimize=True)
    else:
        im.save(path, quality=quality)
    print("wrote", name, im.size)

def fbm(size, beta=2.0, seed=0, stretch=(1.0, 1.0)):
    """Tileable noise in 0..1 with a 1/f^beta spectrum; stretch > 1 smears along that axis."""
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

def ramp(t, stops):
    """Colour ramp: stops is [(t, (r, g, b)), ...] with colours in 0..255."""
    t = np.clip(t, 0, 1)
    out = np.zeros(t.shape + (3,), np.float32)
    for (t0, c0), (t1, c1) in zip(stops, stops[1:]):
        k = np.clip((t - t0) / max(t1 - t0, 1e-6), 0, 1)[..., None]
        seg = ((t >= t0) & (t <= t1))[..., None]
        out = np.where(seg, np.array(c0) / 255.0 * (1 - k) + np.array(c1) / 255.0 * k, out)
    return out

def lum(a):
    return a[..., :3].mean(axis=2)

def detail(name, size):
    """High-frequency luminance detail of a photographed texture, centred on 0."""
    a = img(name, (size, size))
    g = lum(a)
    low = np.asarray(Image.fromarray((g * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(size / 40))).astype(np.float32) / 255.0
    return g - low

def gray3(g):
    return np.repeat(g[..., None], 3, axis=2)

def maps(name, albedo, height, rough):
    save(albedo, name + "_albedo.jpg")
    h = (height - height.min()) / max(height.max() - height.min(), 1e-5)
    half = (albedo.shape[1] // 2, albedo.shape[0] // 2)
    save(np.asarray(Image.fromarray((gray3(h) * 255).astype(np.uint8)).resize(half, Image.LANCZOS)).astype(np.float32) / 255, name + "_height.jpg", 85)
    save(np.asarray(Image.fromarray((gray3(np.clip(rough, 0, 1)) * 255).astype(np.uint8)).resize(half, Image.LANCZOS)).astype(np.float32) / 255, name + "_roughness.jpg", 85)

def exists(name):
    return any(os.path.exists(os.path.join(OUT, name + e)) for e in ("_albedo.jpg", "_albedo.png"))

S = 1024

def rust_steel():
    big, mid, fine = fbm(S, 2.4, 1), fbm(S, 1.6, 2), fbm(S, 0.9, 3)
    streak = fbm(S, 2.0, 4, stretch=(0.12, 1.0))
    rust_t = np.clip(mid * 0.6 + fine * 0.25 + streak * 0.35 - 0.1, 0, 1)
    rust = ramp(rust_t, [(0, (40, 26, 20)), (0.35, (78, 46, 30)), (0.6, (108, 64, 38)), (0.85, (132, 88, 54)), (1, (92, 60, 42))])
    paint_mask = np.clip((big * 0.7 + mid * 0.3 - 0.47) * 14, 0, 1)
    paint = np.array([74, 88, 80]) / 255.0 * (0.8 + 0.4 * fbm(S, 1.2, 5))[..., None]
    edge = np.clip(1 - np.abs(paint_mask - 0.5) * 2, 0, 1)[..., None]
    a = rust * (1 - paint_mask[..., None]) + paint * paint_mask[..., None]
    a = a * (1 - 0.35 * edge) + np.array([0.75, 0.72, 0.62]) * 0.12 * edge
    a *= (1 + detail("bark_albedo.jpg", S) * 0.3 + detail("plastic_grime_albedo.jpg", S) * 1.0)[..., None]
    pits = (fbm(S, 0.2, 6) > 0.8).astype(np.float32) * (1 - paint_mask) * 0.25
    a *= (1 - pits)[..., None]
    maps("rust_steel", a, paint_mask * 0.5 + fine * 0.5, 0.92 - 0.45 * paint_mask + 0.1 * fine)

def blocks(size, courses, min_len, max_len, joint, seed):
    """A coursed masonry layout: returns (block id map, joint mask 0..1)."""
    rng = np.random.default_rng(seed)
    ids = np.zeros((size, size), np.int32)
    mask = np.zeros((size, size), np.float32)
    ch = size / courses
    n = 1
    for c in range(courses):
        y0, y1 = int(round(c * ch)), int(round((c + 1) * ch))
        x = int(rng.uniform(0, max_len) * size)
        start = x
        while x < start + size:
            ln = int(rng.uniform(min_len, max_len) * size)
            ln = min(ln, start + size - x)
            if start + size - (x + ln) < min_len * size * 0.6:
                ln = start + size - x
            xs = np.arange(x, x + ln) % size
            ids[y0:y1, xs] = n
            mask[y0:y1, np.arange(x, x + joint) % size] = 1
            n += 1
            x += ln
        mask[y0:y0 + joint, :] = 1
    return ids, mask

def soften(a, r):
    return np.asarray(Image.fromarray((np.clip(a, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(r))).astype(np.float32) / 255.0

def brick():
    ids, joint = blocks(S, 27, 0.105, 0.112, 5, 11)
    rng = np.random.default_rng(12)
    tone = rng.uniform(0, 1, ids.max() + 1)[ids]
    burn = (rng.uniform(0, 1, ids.max() + 1) > 0.9)[ids]
    a = ramp(tone, [(0, (112, 52, 40)), (0.5, (142, 70, 50)), (1, (168, 92, 62))])
    a = np.where(burn[..., None], a * np.array([0.55, 0.55, 0.62]), a)
    a *= (0.85 + 0.3 * fbm(S, 1.0, 13))[..., None]
    a *= (1 + detail("bark_albedo.jpg", S) * 0.5 + detail("plastic_grime_albedo.jpg", S) * 1.0)[..., None]
    j = soften(joint, 1.2)
    mortar = np.array([150, 140, 122]) / 255.0 * (0.75 + 0.4 * fbm(S, 0.8, 14))[..., None]
    a = a * (1 - j[..., None]) + mortar * j[..., None]
    soot = np.clip(fbm(S, 2.6, 15, stretch=(0.3, 1.0)) * 1.6 - 0.55, 0, 1)
    a *= (1 - 0.45 * soot)[..., None]
    moss = np.clip(fbm(S, 2.2, 16) * 2.2 - 1.35, 0, 1) * j
    a = a * (1 - moss[..., None] * 0.8) + np.array([0.25, 0.33, 0.14]) * moss[..., None] * 0.8
    maps("brick", a, (1 - j) * 0.8 + fbm(S, 0.6, 17) * 0.2, 0.95 - 0.12 * tone)

def stone_wall():
    ids, joint = blocks(S, 8, 0.17, 0.31, 6, 21)
    rng = np.random.default_rng(22)
    tone = rng.uniform(0, 1, ids.max() + 1)[ids]
    warm = rng.uniform(0, 1, ids.max() + 1)[ids]
    a = ramp(tone, [(0, (112, 106, 96)), (0.5, (138, 131, 118)), (1, (160, 152, 136))])
    a *= np.stack([1 + 0.06 * warm, np.ones_like(warm), 1 - 0.07 * warm], axis=2)
    a *= (0.8 + 0.4 * fbm(S, 1.4, 23))[..., None]
    a *= (1 + detail("bark_albedo.jpg", S) * 0.3 + detail("plastic_grime_albedo.jpg", S) * 1.6)[..., None]
    j = soften(joint, 2.0)
    # Blocks are pillowed: darker towards the joints.
    pillow = soften(joint, 9.0)
    a *= (1 - 0.3 * pillow)[..., None]
    a = a * (1 - j[..., None]) + np.array([0.2, 0.19, 0.16]) * j[..., None]
    stain = np.clip(fbm(S, 2.4, 24, stretch=(0.1, 1.0)) * 1.7 - 0.6, 0, 1)
    a *= (1 - 0.4 * stain)[..., None]
    moss = np.clip(fbm(S, 2.0, 25) * 2.4 - 1.25, 0, 1) * np.clip(pillow * 3, 0, 1)
    a = a * (1 - moss[..., None] * 0.85) + np.array([0.24, 0.31, 0.12]) * (0.7 + 0.6 * fbm(S, 0.5, 26))[..., None] * moss[..., None] * 0.85
    maps("stone_wall", a, (1 - pillow) * 0.75 + fbm(S, 0.7, 27) * 0.25, 0.96 - 0.1 * tone)

def from_grime(name, color, gain, seed, peel=None, chips=None, extra=None):
    g = img("plastic_grime_albedo.jpg", (S, S))
    g = g / g.mean(axis=(0, 1), keepdims=True)
    a = g ** gain * (np.array(color) / 255.0)
    a *= (0.88 + 0.24 * fbm(S, 2.0, seed))[..., None]
    height = lum(g)
    rough = np.full((S, S), 0.85, np.float32)
    if peel:
        colors, amount = peel
        n = fbm(S, 2.3, seed + 1) * 0.75 + fbm(S, 1.0, seed + 2) * 0.25
        for i, c in enumerate(colors):
            m = np.clip((n - (amount + 0.07 * i)) * 30, 0, 1)[..., None]
            a = a * (1 - m) + (np.array(c) / 255.0) * (0.85 + 0.3 * fbm(S, 1.5, seed + 3 + i))[..., None] * m
            height = height - m[..., 0] * 0.3
    if chips:
        m = np.clip((fbm(S, 1.1, seed + 9) - chips) * 40, 0, 1)[..., None]
        a = a * (1 - m) + np.array([0.3, 0.17, 0.1]) * m
        rough = rough * (1 - m[..., 0]) + 0.95 * m[..., 0]
    if extra:
        a, height, rough = extra(a, height, rough)
    maps(name, a, height, rough)

def dome_extra(a, height, rough):
    # Standing seams every half metre (3 m tile) and a horizontal lap every metre.
    seam = np.zeros((S, S), np.float32)
    for i in range(6):
        x = int(i * S / 6)
        seam[:, x:x + 5] = 1
    for i in range(3):
        y = int(i * S / 3)
        seam[y:y + 4, :] = 0.7
    s = soften(seam, 1.5)
    a = a * (1 - 0.45 * s[..., None]) + 0.08 * soften(np.roll(seam, 3, axis=1), 1.5)[..., None]
    rivets = np.zeros((S, S), np.float32)
    for i in range(6):
        for k in range(24):
            y, x = int((k + 0.5) * S / 24), int(i * S / 6) + 12
            rivets[y - 2:y + 2, x - 2:x + 2] = 1
    a = a * (1 - 0.4 * soften(rivets, 1.0)[..., None])
    return a, height + s * 0.8 + rivets * 0.5, rough

def roof_rust():
    ridges = 40
    x = np.arange(S)[None, :] / S * ridges * 2 * np.pi
    wave = np.cos(x) * np.ones((S, 1), np.float32)
    rust_t = np.clip(fbm(S, 1.8, 41) * 0.7 + fbm(S, 2.2, 42, stretch=(0.08, 1.0)) * 0.5 - 0.1, 0, 1)
    rust = ramp(rust_t, [(0, (70, 36, 22)), (0.4, (126, 64, 30)), (0.75, (160, 92, 46)), (1, (140, 132, 120))])
    zinc_mask = np.clip((fbm(S, 2.4, 43) - 0.62) * 9, 0, 1)[..., None]
    a = rust * (1 - zinc_mask) + np.array([0.5, 0.52, 0.52]) * zinc_mask
    a *= (0.72 + 0.28 * (wave * 0.5 + 0.5))[..., None]
    a *= (1 + detail("bark_albedo.jpg", S) * 0.8)[..., None]
    for i in range(2):
        y = int(i * S / 2)
        a[y:y + 5] *= 0.55
    maps("roof_rust", a, wave * 0.5 + 0.5, 0.9 - 0.4 * zinc_mask[..., 0])

def wood_planks():
    slats = 20
    x = np.arange(S) / S * slats
    gap = (np.abs(x - np.round(x)) < 0.055).astype(np.float32)[None, :] * np.ones((S, 1), np.float32)
    idx = np.floor(x).astype(int)
    rng = np.random.default_rng(51)
    tone = rng.uniform(0, 1, slats)[idx][None, :] * np.ones((S, 1))
    grain = fbm(S, 1.7, 52, stretch=(0.04, 1.0)) * 0.7 + fbm(S, 0.8, 53, stretch=(0.1, 1.0)) * 0.3
    a = ramp(np.clip(grain * 0.8 + tone * 0.3 - 0.05, 0, 1), [(0, (70, 42, 22)), (0.45, (128, 82, 42)), (0.8, (164, 116, 66)), (1, (190, 150, 100))])
    wear = np.clip(fbm(S, 2.4, 54) * 2.4 - 1.2, 0, 1)[..., None]
    a = a * (1 - wear * 0.6) + np.array([0.62, 0.55, 0.45]) * wear * 0.6
    a *= (1 - 0.88 * soften(gap, 1.0))[..., None]
    maps("wood_planks", a, grain * 0.3 + (1 - gap) * 0.7, 0.5 + 0.4 * wear[..., 0] + 0.1 * grain)

def wood_boards():
    """Varnished tongue-and-groove boards, 11 cm wide on a 0.9 m tile: grain, faint joints."""
    boards = 8
    x = np.arange(S) / S * boards
    joint = np.exp(-(np.abs(x - np.round(x)) / 0.012) ** 2)[None, :] * np.ones((S, 1), np.float32)
    idx = np.floor(x).astype(int) % boards
    rng = np.random.default_rng(151)
    tone = rng.uniform(0, 1, boards)[idx][None, :] * np.ones((S, 1))
    grain = fbm(S, 1.8, 152, stretch=(1.0, 0.03)) * 0.65 + fbm(S, 0.9, 153, stretch=(1.0, 0.06)) * 0.35
    a = ramp(np.clip(grain * 0.7 + tone * 0.35, 0, 1), [(0, (96, 58, 30)), (0.5, (150, 98, 54)), (1, (196, 146, 92))])
    wear = np.clip(fbm(S, 2.4, 154) * 2.2 - 1.15, 0, 1)[..., None]
    a = a * (1 - wear * 0.45) + np.array([0.5, 0.44, 0.36]) * wear * 0.45
    a *= (1 - 0.55 * joint)[..., None]
    maps("wood_boards", a, grain * 0.25 + (1 - joint) * 0.75, 0.3 + 0.45 * wear[..., 0] + 0.15 * grain)

def wood_plain():
    """Worn varnished timber with no joints, for slats and mouldings cut from one piece."""
    mottle = fbm(S, 2.2, 161) * 0.6 + fbm(S, 1.2, 162) * 0.4
    wear = np.clip(fbm(S, 2.4, 163) * 2.4 - 1.2, 0, 1)[..., None]
    a = ramp(mottle, [(0, (112, 70, 38)), (0.5, (156, 104, 60)), (1, (190, 140, 88))])
    a = a * (1 - wear * 0.5) + np.array([0.52, 0.46, 0.38]) * wear * 0.5
    # No height map: a derived normal map only makes thin slats shimmer.
    save(a, "wood_plain_albedo.jpg")
    save(gray3(np.clip(0.28 + 0.5 * wear[..., 0] + 0.12 * mottle, 0, 1)), "wood_plain_roughness.jpg", 85)

def ballast():
    big = 2
    canvas = Image.new("RGB", (S * big, S * big), (38, 34, 30))
    draw = ImageDraw.Draw(canvas)
    rng = np.random.default_rng(61)
    for i in range(15000):
        cx, cy = rng.uniform(0, S), rng.uniform(0, S)
        r = rng.uniform(4.5, 13) * (0.6 + 0.4 * i / 15000)
        k = rng.integers(5, 8)
        ang = np.sort(rng.uniform(0, 2 * np.pi, k))
        rad = r * rng.uniform(0.65, 1.0, k)
        tone = rng.uniform(0.55, 1.0)
        warm = rng.uniform(-1, 1)
        col = (int(128 * tone + 12 * warm), int(122 * tone + 4 * warm), int(114 * tone - 10 * warm))
        if rng.uniform() < 0.12:
            col = (int(120 * tone), int(78 * tone), int(52 * tone))
        for ox in (0, S):
            for oy in (0, S):
                pts = [((cx + ox + rad[j] * math.cos(ang[j])) % (S * big), (cy + oy + rad[j] * math.sin(ang[j])) % (S * big)) for j in range(k)]
                if max(p[0] for p in pts) - min(p[0] for p in pts) < 100 and max(p[1] for p in pts) - min(p[1] for p in pts) < 100:
                    draw.polygon(pts, fill=col, outline=tuple(int(c * 0.5) for c in col))
    a = np.asarray(canvas.crop((S // 2, S // 2, S // 2 + S, S // 2 + S))).astype(np.float32) / 255.0
    a = np.roll(a, (S // 2, S // 2), axis=(0, 1))
    h = lum(a)
    a *= (1 + detail("bark_albedo.jpg", S) * 0.9)[..., None]
    weeds = np.clip(fbm(S, 2.6, 62) * 3.0 - 1.75, 0, 1)[..., None]
    grass = img("ground_meadow_albedo.jpg", (S, S)) * 0.8
    a = a * (1 - weeds) + grass * weeds
    maps("ballast", a, h, np.full((S, S), 0.93, np.float32))

def rock_moss():
    b = img("bark_albedo.jpg", (S, S))
    g = lum(b)
    g = (g - g.mean()) * 1.3 + 0.5
    a = gray3(g) * np.array([0.6, 0.6, 0.6]) * (0.75 + 0.5 * fbm(S, 2.2, 71))[..., None]
    a *= np.array([1.02, 1.0, 0.96])
    lichen = np.clip(fbm(S, 1.4, 72) * 3 - 1.9, 0, 1)[..., None]
    a = a * (1 - lichen * 0.6) + np.array([0.62, 0.64, 0.52]) * lichen * 0.6
    moss = np.clip(fbm(S, 2.4, 73) * 2.6 - 1.2, 0, 1)[..., None]
    green = img("ground_forest_albedo.jpg", (S, S))
    green = green * np.array([0.55, 0.9, 0.4]) + np.array([0.05, 0.1, 0.0])
    a = a * (1 - moss) + green * moss
    maps("rock_moss", a, g + moss[..., 0] * 0.2, 0.9 + 0.1 * moss[..., 0])

def glasshouse():
    """Glazing: 4 x 6 panes of old glass in a thin painted iron frame. Glass is dark and smooth
    (it mirrors the sky in the renderer); dirt, algae and the frame are rough."""
    w, h = 512, 768
    cols, rows = 4, 6
    rng = np.random.default_rng(81)
    a = np.zeros((h, w, 3), np.float32)
    rough = np.zeros((h, w), np.float32)
    pw, ph = w / cols, h / rows
    yy, xx = np.mgrid[0:h, 0:w]
    grime = img("plastic_grime_albedo.jpg", (w, h))
    gl = lum(grime)
    dirt = np.clip((0.86 - gl) * 3.4, 0, 1)
    for r in range(rows):
        for c in range(cols):
            y0, y1, x0, x1 = int(r * ph), int((r + 1) * ph), int(c * pw), int((c + 1) * pw)
            tone = rng.uniform(0.85, 1.1)
            base = np.array([30, 42, 40]) / 255.0 * tone
            rgh = 0.08
            roll = rng.uniform()
            if roll < 0.08:      # missing: the dark inside
                base, rgh = np.array([6, 8, 7]) / 255.0, 1.0
            elif roll < 0.13:    # whitewashed
                base, rgh = np.array([120, 126, 116]) / 255.0 * tone, 0.8
            a[y0:y1, x0:x1] = base
            rough[y0:y1, x0:x1] = rgh
    algae = np.clip(((yy % ph) / ph - 0.5) * 2.0, 0, 1) * fbm((h, w), 2.0, 82)
    a = a * (1 - 0.35 * dirt[..., None]) + np.array([0.3, 0.3, 0.24]) * 0.35 * dirt[..., None]
    a = a * (1 - 0.7 * algae[..., None]) + np.array([0.16, 0.24, 0.1]) * 0.7 * algae[..., None]
    rough = np.clip(rough + dirt * 0.6 + algae * 0.8, 0, 1)
    bar = ((xx % pw < 4) | (xx % pw > pw - 4) | (yy % ph < 3) | (yy % ph > ph - 3)).astype(np.float32)
    paint = np.array([168, 180, 160]) / 255.0 * (0.7 + 0.5 * fbm((h, w), 1.5, 83))[..., None]
    rusty = np.clip(fbm((h, w), 1.8, 84) * 2.5 - 1.1, 0, 1)[..., None]
    paint = paint * (1 - rusty) + np.array([0.3, 0.17, 0.1]) * rusty
    a = a * (1 - bar[..., None]) + paint * bar[..., None]
    rough = rough * (1 - bar) + 0.8 * bar
    save(a, "glasshouse_albedo.jpg")
    save(gray3(bar), "glasshouse_height.jpg", 85)
    save(gray3(rough), "glasshouse_roughness.jpg", 85)

def stamp_tile(name, sprite, count, sizes, base, seed, shade=True):
    rng = np.random.default_rng(seed)
    canvas = Image.new("RGB", (S, S), base)
    sp = Image.open(os.path.join(OUT, sprite)).convert("RGBA")
    for i in range(count):
        s = int(rng.uniform(*sizes))
        im = sp.resize((s, s), Image.BILINEAR).rotate(rng.uniform(0, 360), expand=True)
        arr = np.asarray(im).astype(np.float32)
        t = rng.uniform(0.55, 1.1)
        warm = rng.uniform(0, 1) ** 3
        arr[..., 0] *= t * (1 + 0.45 * warm)
        arr[..., 1] *= t * (1 + 0.1 * warm)
        arr[..., 2] *= t * (1 - 0.3 * warm)
        if shade:
            hh, ww = arr.shape[:2]
            gy, gx = np.mgrid[0:hh, 0:ww]
            lightness = 1.15 - 0.5 * ((gx / ww) * 0.6 + (gy / hh) * 0.4)
            arr[..., :3] *= lightness[..., None]
        im = Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8))
        x, y = int(rng.uniform(0, S)), int(rng.uniform(0, S))
        for ox in (-S, 0, S):
            for oy in (-S, 0, S):
                canvas.paste(im, (x + ox - im.size[0] // 2, y + oy - im.size[1] // 2), im)
    a = np.asarray(canvas).astype(np.float32) / 255.0
    save(a, name + "_albedo.jpg")
    save(gray3(lum(a)), name + "_height.jpg", 85)

def blade_sprite(name, seed, flowers=False):
    rng = np.random.default_rng(seed)
    big = 1024
    im = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    n = 150 if not flowers else 90
    heads = []
    for i in range(n):
        bx = big / 2 + rng.normal(0, big * 0.035)
        lean = rng.normal(0, 0.42)
        length = big * rng.uniform(0.35, 0.93) * (0.75 if flowers else 1.0)
        droop = rng.uniform(0.0, 0.5) * np.sign(lean) * rng.uniform(0.3, 1)
        dry = rng.uniform(0, 1)
        col = (int(92 + 110 * dry), int(120 + 50 * dry), int(48 + 40 * dry))
        dark = rng.uniform(0.5, 1.0)
        col = tuple(int(c * dark) for c in col)
        width = rng.uniform(5, 11)
        pts = []
        for k in range(13):
            t = k / 12
            x = bx + length * (lean * t + droop * t * t)
            y = big - 4 - length * (t - 0.18 * abs(droop + lean) * t * t)
            pts.append((x, y))
        for k in range(12):
            w = max(width * (1 - k / 12) ** 0.8, 1.4)
            d.line([pts[k], pts[k + 1]], fill=col + (255,), width=int(round(w)))
        if rng.uniform() < (0.5 if flowers else 0.14) and length > big * 0.45:
            heads.append((pts[-1], dry))
    for (x, y), dry in heads:
        if flowers:
            kind = rng.integers(0, 3)
            if kind == 0:  # white umbel
                for _ in range(46):
                    ox, oy = rng.normal(0, 26), rng.normal(0, 9)
                    d.ellipse([x + ox - 5, y + oy - 5, x + ox + 5, y + oy + 5], fill=(236, 232, 214, 255))
            elif kind == 1:  # purple thistle
                d.ellipse([x - 13, y - 10, x + 13, y + 16], fill=(88, 110, 60, 255))
                for _ in range(26):
                    ox, oy = rng.normal(0, 10), -abs(rng.normal(0, 12)) - 6
                    d.line([x, y - 4, x + ox, y + oy], fill=(150, 80, 170, 255), width=4)
            else:  # yellow ragwort
                for _ in range(9):
                    ox, oy = rng.normal(0, 22), rng.normal(0, 12)
                    d.ellipse([x + ox - 9, y + oy - 9, x + ox + 9, y + oy + 9], fill=(226, 190, 46, 255))
                    d.ellipse([x + ox - 3, y + oy - 3, x + ox + 3, y + oy + 3], fill=(170, 120, 30, 255))
        else:
            for k in range(9):
                j = rng.normal(0, 3)
                d.ellipse([x - 5 + j, y + k * 9 - 4, x + 5 + j, y + k * 9 + 7], fill=(176, 150, 92, 255))
    im = im.resize((512, 512), Image.LANCZOS)
    arr = np.asarray(im).astype(np.float32) / 255.0
    # Fill the transparent area with the mean blade colour so mip-maps stay green.
    solid = arr[..., 3] > 0.5
    mean = arr[solid][:, :3].mean(axis=0)
    arr[..., :3] = np.where(arr[..., 3:4] > 0.05, arr[..., :3], mean)
    noise = 0.85 + 0.3 * fbm(512, 1.0, seed + 1)
    arr[..., :3] *= noise[..., None]
    save(arr, name + "_albedo.png")

def grass_strip():
    """A 2.2 m run of rough meadow grass, 0.9 m at its tallest: many overlapping tufts."""
    rng = np.random.default_rng(181)
    w, h = 2048, 768
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    blades = []
    for _ in range(1000):
        bx = rng.uniform(-40, w + 40)
        tall = rng.uniform(0.25, 1.0) ** 1.5
        blades.append((tall, bx))
    blades.sort()                       # short blades in front are drawn last
    for tall, bx in blades[::-1]:
        length = h * (0.3 + 0.68 * tall)
        lean = rng.normal(0, 0.28)
        droop = rng.uniform(0, 0.5) * np.sign(lean)
        dry = rng.uniform(0, 1) ** 2
        shade = rng.uniform(0.5, 1.0) * (0.75 + 0.25 * tall)
        col = (int((66 + 110 * dry) * shade), int((132 + 36 * dry) * shade), int((40 + 30 * dry) * shade))
        width = rng.uniform(5, 10)
        pts = []
        for k in range(11):
            t = k / 10
            pts.append((bx + length * (lean * t + droop * t * t), h - 2 - length * (t - 0.15 * abs(droop + lean) * t * t)))
        for k in range(10):
            wd = max(width * (1 - k / 10) ** 0.8, 1.6)
            d.line([pts[k], pts[k + 1]], fill=col + (255,), width=int(round(wd)))
        if tall > 0.8 and rng.uniform() < 0.25:
            x, y = pts[-1]
            for k in range(8):
                j = rng.normal(0, 3)
                d.ellipse([x - 5 + j, y + k * 9 - 4, x + 5 + j, y + k * 9 + 7], fill=(int(170 * shade), int(150 * shade), int(96 * shade), 255))
    im = im.resize((1024, 384), Image.LANCZOS)
    arr = np.asarray(im).astype(np.float32) / 255.0
    solid = arr[..., 3] > 0.5
    mean = arr[solid][:, :3].mean(axis=0)
    arr[..., :3] = np.where(arr[..., 3:4] > 0.05, arr[..., :3], mean)
    arr[..., :3] *= (0.8 + 0.4 * fbm((384, 1024), 1.0, 182))[..., None]
    # Darker towards the roots, where less light reaches.
    arr[..., :3] *= np.linspace(1.08, 0.6, 384)[:, None, None]
    save(arr, "grass_strip_albedo.png")

def fern():
    """A clump of fern fronds arching out from one crown."""
    rng = np.random.default_rng(171)
    big = 1024
    im = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    fronds = sorted(rng.uniform(-1.25, 1.25, 17), key=lambda a: -abs(a))
    for lean in fronds:
        length = big * rng.uniform(0.55, 0.95) * (1 - 0.25 * abs(lean) / 1.25)
        dark = rng.uniform(0.55, 1.0)
        col = (int(58 * dark), int(104 * dark), int(40 * dark))
        if rng.uniform() < 0.15:
            col = (int(132 * dark), int(104 * dark), int(46 * dark))
        n = 34
        pts = []
        for k in range(n + 1):
            t = k / n
            ang = lean * (0.35 + 0.9 * t)          # the frond arches over
            x = big / 2 + length * math.sin(ang) * t
            y = big - 6 - length * math.cos(ang * 0.8) * t * (1 - 0.25 * t * abs(lean))
            pts.append((x, y))
        for k in range(n):
            d.line([pts[k], pts[k + 1]], fill=(60, 50, 30, 255), width=3)
        for k in range(2, n):
            t = k / n
            (x0, y0), (x1, y1) = pts[k - 1], pts[k]
            dx, dy = x1 - x0, y1 - y0
            ln = math.hypot(dx, dy) or 1.0
            nx, ny = -dy / ln, dx / ln
            reach = length * 0.2 * math.sin(math.pi * min(t * 1.15, 1.0)) ** 0.8 + 3
            for sgn in (-1, 1):
                tipx = x1 + sgn * nx * reach + dx / ln * reach * 0.45
                tipy = y1 + sgn * ny * reach + dy / ln * reach * 0.45
                w = max(ln * 0.42, 2.5)
                d.polygon([(x1 - dx / ln * w, y1 - dy / ln * w), (tipx, tipy), (x1 + dx / ln * w, y1 + dy / ln * w)], fill=col + (255,))
    im = im.resize((512, 512), Image.LANCZOS)
    arr = np.asarray(im).astype(np.float32) / 255.0
    solid = arr[..., 3] > 0.5
    mean = arr[solid][:, :3].mean(axis=0)
    arr[..., :3] = np.where(arr[..., 3:4] > 0.05, arr[..., :3], mean)
    arr[..., :3] *= (0.75 + 0.5 * fbm(512, 1.2, 172))[..., None]
    save(arr, "fern_albedo.png")

def leaves():
    cell = 256
    sheet = Image.new("RGBA", (cell * 4, cell * 3), (0, 0, 0, 0))
    rng = np.random.default_rng(91)
    palette = [(112, 74, 38), (134, 96, 44), (92, 58, 32), (150, 118, 56), (84, 86, 46), (118, 64, 36)]
    for i in range(12):
        im = Image.new("RGBA", (cell * 2, cell * 2), (0, 0, 0, 0))
        d = ImageDraw.Draw(im)
        c = cell
        col = palette[i % len(palette)]
        kind = i % 3
        pts = []
        for k in range(120):
            t = k / 120 * 2 * math.pi
            if kind == 0:  # beech: pointed oval
                r = 0.78 * (1 - 0.42 * abs(math.sin(t))) * (0.9 + 0.1 * math.cos(2 * t))
                x, y = r * math.sin(t) * 0.62, -r * math.cos(t)
            elif kind == 1:  # oak: lobed
                r = 0.7 * (1 - 0.3 * abs(math.sin(t))) * (1 + 0.2 * math.cos(9 * t))
                x, y = r * math.sin(t) * 0.7, -r * math.cos(t)
            else:  # maple: five points
                r = 0.52 + 0.3 * abs(math.cos(2.5 * t)) ** 3 + 0.07 * math.cos(15 * t)
                x, y = r * math.sin(t), -r * math.cos(t) * 0.95
            pts.append((c + x * c * 0.92, c + y * c * 0.92))
        d.polygon(pts, fill=col + (255,))
        vein = tuple(int(v * 0.6) for v in col) + (255,)
        d.line([(c, c - 0.7 * c), (c, c + 0.95 * c)], fill=vein, width=7)
        for k in range(5):
            y = c - 0.45 * c + k * 0.24 * c
            for sx in (-1, 1):
                d.line([(c, y), (c + sx * 0.42 * c, y - 0.2 * c)], fill=vein, width=4)
        im = im.rotate(rng.uniform(-25, 25)).resize((cell, cell), Image.LANCZOS)
        arr = np.asarray(im).astype(np.float32) / 255.0
        blot = (0.45 + 0.8 * fbm(cell, 1.8, 92 + i)) * (0.7 + 0.5 * fbm(cell, 0.6, 192 + i))
        arr[..., :3] = np.where(arr[..., 3:4] > 0.02, arr[..., :3] * blot[..., None], np.array(col) / 255.0)
        sheet.paste(Image.fromarray((np.clip(arr, 0, 1) * 255).astype(np.uint8)), ((i % 4) * cell, (i // 4) * cell))
    sheet.save(os.path.join(OUT, "leaves_albedo.png"), optimize=True)
    print("wrote leaves_albedo.png", sheet.size)

def tube_wall_base():
    """One 5.34 m length of tube wall unrolled: u along the tube, v once around it with the
    top seam at v = 0 and the water line at v = 0.5. Returns albedo (near white, to be tinted)."""
    w = h = 1024
    photo = img("plastic_grime_albedo.jpg", (w, h))
    pl = lum(photo)
    pl = pl / pl.mean()
    v = (np.mgrid[0:h, 0:w][0] + 0.5) / h
    low = 1 - np.abs(v - 0.5) * 2          # 1 at the bottom of the tube, 0 at the top
    a = np.ones((h, w, 3), np.float32) * 0.86
    a *= (pl ** 2.4)[..., None]
    # Dirt that has run down the wall: streaks along v, stronger low down.
    runs = fbm((h, w), 2.2, 201, stretch=(0.035, 1.0))
    runs2 = fbm((h, w), 1.6, 202, stretch=(0.08, 1.0))
    dirt = np.clip((runs * 0.65 + runs2 * 0.35 - 0.4) * 4.2, 0, 1) * (0.55 + 0.45 * low)
    a = a * (1 - dirt[..., None] * 0.85) + np.array([0.3, 0.24, 0.15]) * dirt[..., None] * 0.3
    # Algae: green-black growth from the water line up, in blotches.
    blot = fbm((h, w), 2.0, 203) * 0.6 + fbm((h, w), 1.0, 204) * 0.4
    algae = np.clip((low - 0.62) * 3.2, 0, 1) * np.clip((blot - 0.3) * 3.5, 0, 1)
    a = a * (1 - algae[..., None] * 0.85) + np.array([0.2, 0.3, 0.1]) * algae[..., None] * 0.5
    # A chalky tide line either side of the water.
    tide = np.exp(-((np.abs(v - 0.5) - 0.085) / 0.012) ** 2) * (0.4 + 0.6 * fbm((h, w), 1.5, 205, stretch=(1.0, 0.1)))
    a = a * (1 - tide[..., None] * 0.35) + np.array([0.85, 0.82, 0.74]) * tide[..., None] * 0.35
    # Scratches from thousands of riders, along the flow, on the lower half.
    sc = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(sc)
    rng = np.random.default_rng(206)
    for _ in range(900):
        y = int(np.clip(rng.normal(0.5, 0.13), 0.05, 0.95) * h)
        x = int(rng.uniform(0, w))
        ln = int(rng.uniform(20, 260))
        dy = rng.normal(0, 3)
        for ox in (-w, 0, w):
            d.line([x + ox, y, x + ox + ln, y + dy], fill=int(rng.uniform(60, 200)), width=1)
    scr = np.asarray(sc).astype(np.float32) / 255.0
    a = a * (1 - scr[..., None] * 0.3) + scr[..., None] * 0.22
    # Mould spots.
    spots = np.clip((fbm((h, w), 0.6, 207) - 0.68) * 9, 0, 1) * np.clip(fbm((h, w), 2.4, 208) * 2 - 0.6, 0, 1)
    a *= (1 - spots * 0.6)[..., None]
    rough = np.clip(0.3 + dirt * 0.5 + algae * 0.4 + spots * 0.3 + scr * 0.3 + (1 - pl) * 0.4, 0.12, 1)
    return a, rough

def tube_wall():
    a, rough = tube_wall_base()
    save(a, "tube_wall_albedo.jpg", 90)
    save(gray3(rough), "tube_wall_roughness.jpg", 85)

def plastic_cracked():
    """The same wall with a panel smashed out of the flank that faces the sun."""
    a, _ = tube_wall_base()
    h, w = a.shape[:2]
    alpha = Image.new("L", (w * 2, h * 2), 255)
    lines = Image.new("L", (w * 2, h * 2), 0)
    d, dl = ImageDraw.Draw(alpha), ImageDraw.Draw(lines)
    rng = np.random.default_rng(101)
    # u covers 5.34 m but a section is 2.4 m, so holes repeat every 0.45 in u.
    for (cu, cv, r) in [(0.2, 0.2, 0.085), (0.34, 0.3, 0.04), (0.66, 0.17, 0.07), (0.8, 0.27, 0.05), (0.52, 0.8, 0.05)]:
        cx, cy = cu * w * 2, cv * h * 2
        k = 12
        ang = np.sort(rng.uniform(0, 2 * np.pi, k))
        rad = r * w * 2 * rng.uniform(0.4, 1.0, k)
        pts = [(cx + rad[j] * math.cos(ang[j]), cy + rad[j] * math.sin(ang[j]) * 1.25) for j in range(k)]
        d.polygon(pts, fill=0)
        for j in range(k):
            x, y = pts[j]
            for _ in range(3):
                t = ang[j] + rng.normal(0, 0.5)
                ln = rng.uniform(0.25, 0.8) * r * w * 2
                x2, y2 = x + ln * math.cos(t), y + ln * math.sin(t)
                dl.line([(x, y), (x2, y2)], fill=255, width=4)
                x, y = x2, y2
    alpha = alpha.resize((w, h), Image.LANCZOS)
    lines = lines.resize((w, h), Image.LANCZOS)
    crack = np.asarray(lines).astype(np.float32)[..., None] / 255.0
    rim = np.asarray(alpha.filter(ImageFilter.GaussianBlur(5))).astype(np.float32)[..., None] / 255.0
    a = a * (1 - 0.8 * crack)
    a = a * (0.5 + 0.5 * rim)
    out = np.dstack([a, np.asarray(alpha).astype(np.float32)[..., None] / 255.0])
    save(out, "plastic_cracked_albedo.png")

def window_arched():
    w, h = 384, 640
    big = 2
    im = Image.new("RGBA", (w * big, h * big), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    W, H = w * big, h * big
    r = W / 2
    rng = np.random.default_rng(111)
    cols, rows = 4, 8
    # Panes behind, then the iron bars.
    glass = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    dg = ImageDraw.Draw(glass)
    pw, ph = W / cols, H / rows
    for rr in range(rows):
        for c in range(cols):
            t = rng.uniform(0.5, 1.0)
            col = (int(120 * t), int(140 * t), int(142 * t), 255)
            if rng.uniform() < 0.3:
                col = (12, 14, 14, 255)
            dg.rectangle([c * pw, rr * ph, (c + 1) * pw, (rr + 1) * ph], fill=col)
    for c in range(cols + 1):
        dg.rectangle([c * pw - 7, 0, c * pw + 7, H], fill=(58, 40, 30, 255))
    for rr in range(rows + 1):
        dg.rectangle([0, rr * ph - 6, W, rr * ph + 6], fill=(58, 40, 30, 255))
    dg.rectangle([0, 0, 16, H], fill=(52, 36, 28, 255))
    dg.rectangle([W - 16, 0, W, H], fill=(52, 36, 28, 255))
    dg.rectangle([0, H - 16, W, H], fill=(52, 36, 28, 255))
    mask = Image.new("L", (W, H), 0)
    dm = ImageDraw.Draw(mask)
    dm.rectangle([0, r, W, H], fill=255)
    dm.pieslice([0, 0, W, 2 * r], 180, 360, fill=255)
    im.paste(glass, (0, 0), mask)
    d.arc([8, 8, W - 8, 2 * r - 8], 180, 360, fill=(52, 36, 28, 255), width=18)
    im = im.resize((w, h), Image.LANCZOS)
    arr = np.asarray(im).astype(np.float32) / 255.0
    grime = img("plastic_grime_albedo.jpg", (w, h))
    arr[..., :3] *= (0.55 + 0.6 * lum(grime))[..., None]
    arr[..., :3] = np.where(arr[..., 3:4] > 0.02, arr[..., :3], np.array([0.2, 0.15, 0.12]))
    save(arr, "window_arched_albedo.png")

def tiled(name, px_per_tile, size):
    """A w x h crop of a tiling texture at px_per_tile pixels per repeat."""
    w, h = size
    t = Image.open(os.path.join(OUT, name)).convert("RGB").resize((px_per_tile, px_per_tile), Image.LANCZOS)
    sheet = Image.new("RGB", (w, h))
    for y in range(0, h, px_per_tile):
        for x in range(0, w, px_per_tile):
            sheet.paste(t, (x, y))
    return sheet

def framed_window(name, wall, wall_px, size, win_w, sill_y, trim):
    """An arched window set in a wall: `wall` tiles every wall_px pixels."""
    w, h = size
    sheet = tiled(wall, wall_px, size)
    win = Image.open(os.path.join(OUT, "window_arched_albedo.png")).convert("RGBA")
    win_h = int(win_w * win.size[1] / win.size[0])
    win = win.resize((win_w, win_h), Image.LANCZOS)
    x0, y0 = (w - win_w) // 2, h - sill_y - win_h
    big = Image.new("RGBA", (w * 2, h * 2), (0, 0, 0, 0))
    d = ImageDraw.Draw(big)
    m, r = 2 * int(win_w * 0.11), win_w
    cx, top = w, 2 * y0
    # Surround: an arch ring and jambs in the trim colour, a recess shadow inside it.
    d.pieslice([cx - r - m, top - m, cx + r + m, top + 2 * r + m], 180, 360, fill=trim + (255,))
    d.rectangle([cx - r - m, top + r, cx + r + m, 2 * (y0 + win_h)], fill=trim + (255,))
    d.rectangle([cx - r - 2 * m, 2 * (y0 + win_h), cx + r + 2 * m, 2 * (y0 + win_h) + m], fill=tuple(int(c * 1.1) for c in trim) + (255,))
    d.polygon([(cx - m * 0.7, top - m * 1.4), (cx + m * 0.7, top - m * 1.4), (cx + m * 0.5, top + m * 0.2), (cx - m * 0.5, top + m * 0.2)], fill=tuple(int(c * 1.15) for c in trim) + (255,))
    for k in range(1, 9):
        a = math.pi * k / 9
        d.line([cx - (r) * math.cos(a), top + r - r * math.sin(a), cx - (r + m) * math.cos(a), top + r - (r + m) * math.sin(a)], fill=(40, 34, 30, 255), width=3)
    big = big.resize((w, h), Image.LANCZOS)
    tex = np.asarray(tiled("plastic_grime_albedo.jpg", 512, size)).astype(np.float32) / 255.0
    arr = np.asarray(big).astype(np.float32) / 255.0
    arr[..., :3] *= (0.5 + 0.75 * lum(tex))[..., None]
    sheet.paste(Image.fromarray((np.clip(arr, 0, 1) * 255).astype(np.uint8)), (0, 0), big.split()[3])
    shadow = Image.new("RGBA", (win_w, win_h), (0, 0, 0, 0))
    ds = ImageDraw.Draw(shadow)
    ds.rectangle([0, 0, win_w, int(win_h * 0.07)], fill=(0, 0, 0, 150))
    ds.rectangle([0, 0, int(win_w * 0.07), win_h], fill=(0, 0, 0, 110))
    win = Image.alpha_composite(win, Image.composite(shadow, Image.new("RGBA", win.size, (0, 0, 0, 0)), win.split()[3]))
    sheet.paste(win, (x0, y0), win)
    a = np.asarray(sheet).astype(np.float32) / 255.0
    streak = np.clip(fbm((h, w), 2.2, 151, stretch=(0.1, 1.0)) * 1.6 - 0.5, 0, 1)
    yy = np.mgrid[0:h, 0:w][0]
    below = np.clip((yy - (y0 + win_h)) / 40.0, 0, 1) * (np.abs(np.mgrid[0:h, 0:w][1] - w / 2) < win_w * 0.62)
    a *= (1 - 0.45 * streak * below)[..., None]
    save(a, name + ".jpg")

def cinema_front():
    """Front elevation, 80 px per metre: 15.2 m wide, 12.5 m tall, ground at the bottom edge."""
    ppm = 80
    w, h = int(15.2 * ppm), int(12.5 * ppm)
    X = lambda m: int((m + 7.6) * ppm)   # metres from the centre line
    Y = lambda m: int(h - m * ppm)       # metres above the ground
    pink, mint, cream, dark = (214, 150, 132), (150, 190, 168), (226, 214, 184), (30, 26, 24)
    im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    rect = lambda x0, y0, x1, y1, c: d.rectangle([X(x0), Y(y1), X(x1), Y(y0)], fill=c + (255,))
    # Body, stepped parapet and the central fin.
    rect(-7.0, 0, 7.0, 9.0, pink)
    rect(-5.2, 9.0, 5.2, 9.7, pink)
    rect(-3.4, 9.7, 3.4, 10.4, pink)
    rect(-1.5, 3.9, 1.5, 11.4, mint)
    rect(-1.0, 11.4, 1.0, 11.9, mint)
    rect(-0.5, 11.9, 0.5, 12.4, mint)
    for i in range(7):  # fluting on the fin
        x = -1.26 + i * 0.42
        rect(x - 0.07, 4.2, x + 0.07, 11.2, tuple(int(c * 0.72) for c in mint))
        rect(x + 0.07, 4.2, x + 0.11, 11.2, tuple(min(255, int(c * 1.12)) for c in mint))
    # Cream bands: speed lines round the corners, copings on each step.
    for y in (6.2, 6.6, 7.0):
        rect(-7.0, y, -1.5, y + 0.16, cream)
        rect(1.5, y, 7.0, y + 0.16, cream)
    for (x0, x1, y) in [(-7.0, 7.0, 8.85), (-5.2, 5.2, 9.55), (-3.4, 3.4, 10.25), (-1.5, 1.5, 11.3), (-1.0, 1.0, 11.8), (-0.5, 0.5, 12.3)]:
        rect(x0 - 0.1, y, x1 + 0.1, y + 0.2, cream)
    rect(-7.0, 0, 7.0, 0.7, (112, 108, 100))
    # Mint pilaster panels with a sunburst relief.
    for sx in (-1, 1):
        rect(sx * 5.6 - 0.9, 0.7, sx * 5.6 + 0.9, 6.0, mint)
        cx, cy = X(sx * 3.5), Y(7.9)
        d.ellipse([cx - 62, cy - 62, cx + 62, cy + 62], fill=cream + (255,))
        d.ellipse([cx - 46, cy - 46, cx + 46, cy + 46], fill=(22, 26, 28, 255))
        d.line([cx - 46, cy, cx + 46, cy], fill=(70, 50, 38, 255), width=5)
        d.line([cx, cy - 46, cx, cy + 46], fill=(70, 50, 38, 255), width=5)
        for k in range(7):
            a = math.pi * (0.15 + 0.7 * k / 6)
            bx, by = X(sx * 5.6), Y(4.6)
            d.line([bx, by, bx + 66 * math.cos(a), by - 100 * math.sin(a)], fill=cream + (255,), width=5)
        # Poster cases.
        rect(sx * 3.5 - 0.75, 1.2, sx * 3.5 + 0.75, 3.1, (60, 44, 34))
        rect(sx * 3.5 - 0.62, 1.32, sx * 3.5 + 0.62, 2.98, (150, 140, 112))
    # Letter board above the canopy line and the boarded doors below it.
    rect(-4.2, 3.9, 4.2, 5.6, (70, 52, 40))
    rect(-4.0, 4.05, 4.0, 5.45, (196, 188, 160))
    for y in (4.4, 4.75, 5.1):
        rect(-4.0, y, 4.0, y + 0.025, (120, 112, 96))
    rect(-3.0, 0.0, 3.0, 3.1, (44, 34, 28))
    for i in range(4):
        x = -2.9 + i * 1.47
        rect(x, 0.08, x + 1.38, 3.0, (104, 80, 54) if i != 2 else (86, 70, 52))
        rect(x + 0.2, 1.6, x + 1.18, 2.7, (62, 52, 42) if i % 2 else (124, 100, 66))
    arr = np.asarray(im).astype(np.float32) / 255.0
    alpha = arr[..., 3]
    tex = np.asarray(tiled("stucco_albedo.jpg", 3 * ppm, (w, h))).astype(np.float32) / 255.0
    tl = lum(tex)
    arr[..., :3] *= (0.55 + 0.6 * tl / tl.mean())[..., None]
    # Edge shading on every colour change, then decades of weather.
    g = lum(arr)
    drop = np.clip(np.roll(g, 3, axis=0) - g, 0, 1) + np.clip(np.roll(g, 3, axis=1) - g, 0, 1)
    arr[..., :3] *= (1 - np.clip(drop * 2.0, 0, 0.5))[..., None]
    streak = np.clip(fbm((h, w), 2.3, 161, stretch=(0.06, 1.0)) * 1.8 - 0.62, 0, 1)
    arr[..., :3] *= (1 - 0.5 * streak)[..., None]
    peel = np.clip((fbm((h, w), 2.2, 162) * 0.7 + fbm((h, w), 1.0, 163) * 0.3 - 0.6) * 30, 0, 1)[..., None]
    under = np.array([0.56, 0.54, 0.5]) * (0.8 + 0.4 * tl / tl.mean())[..., None]
    arr[..., :3] = arr[..., :3] * (1 - peel) + under * peel
    yy = np.mgrid[0:h, 0:w][0] / h
    damp = np.clip((yy - 0.8) * 5, 0, 1) * fbm((h, w), 1.8, 164)
    arr[..., :3] = arr[..., :3] * (1 - 0.6 * damp[..., None]) + np.array([0.16, 0.2, 0.1]) * 0.6 * damp[..., None]
    arr[..., :3] = np.where(alpha[..., None] > 0.02, arr[..., :3], np.array([0.6, 0.5, 0.45]))
    arr[..., 3] = alpha
    save(arr, "cinema_front_albedo.png")

BUILDERS = {
    "obs_window": lambda: framed_window("obs_window", "stone_wall_albedo.jpg", 512, (384, 512), 150, 70, (150, 142, 126)),
    "depot_window": lambda: framed_window("depot_window", "brick_albedo.jpg", 400, (680, 780), 300, 110, (150, 120, 96)),
    "cinema_front": cinema_front,
    "rust_steel": rust_steel,
    "brick": brick,
    "stone_wall": stone_wall,
    "concrete": lambda: from_grime("concrete", (128, 126, 120), 1.5, 31),
    "stucco": lambda: from_grime("stucco", (214, 150, 132), 1.3, 33, peel=([(206, 196, 172), (128, 124, 116)], 0.6)),
    "tram_paint": lambda: from_grime("tram_paint", (222, 208, 172), 0.9, 35, chips=0.74),
    "dome_metal": lambda: from_grime("dome_metal", (112, 142, 128), 1.7, 37, peel=([(118, 120, 118)], 0.55), extra=dome_extra),
    "roof_rust": roof_rust,
    "wood_planks": wood_planks,
    "wood_boards": wood_boards,
    "wood_plain": wood_plain,
    "ballast": ballast,
    "rock_moss": rock_moss,
    "glasshouse": glasshouse,
    "canopy_far": lambda: stamp_tile("canopy_far", "shrub_albedo.png", 620, (70, 150), (20, 30, 14), 121),
    "grass_tuft": lambda: blade_sprite("grass_tuft", 131),
    "wildflowers": lambda: blade_sprite("wildflowers", 141, flowers=True),
    "fern": fern,
    "grass_strip": grass_strip,
    "leaves": leaves,
    "tube_wall": tube_wall,
    "plastic_cracked": plastic_cracked,
    "window_arched": window_arched,
}

if __name__ == "__main__":
    force = "--force" in sys.argv
    generated = os.path.join(OUT, "GENERATED.txt")
    keep = set(open(generated).read().split()) if os.path.exists(generated) else set()
    for name, build in BUILDERS.items():
        if want(name) and (force or name not in keep):
            build()
