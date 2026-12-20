"""Paints the whale: gelcoat_{albedo,height,roughness}.jpg as it is today and gelnew_albedo.jpg as
it left the factory. The upper three quarters are the body (along it in x, round it from the back
in y), below them the flippers, flukes, back fin and a patch for barnacles, as body.rs maps them.

  python3 -I assets/whale/tools/paint_whale.py <picture of plain weathered gelcoat>
"""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
fonts = os.path.join(os.path.dirname(here), "shared", "fonts", "Inter-SemiBold.ttf")
W, H = 2048, 2048
BODY = int(H * 0.75)
STUMP, LENGTH = 0.965, 9.0
PROFILE = np.array([
    (0.000, 0.015, -0.085, 0.060), (0.012, 0.075, -0.190, 0.200), (0.030, 0.125, -0.300, 0.325),
    (0.060, 0.180, -0.440, 0.455), (0.100, 0.245, -0.610, 0.585), (0.150, 0.345, -0.790, 0.705),
    (0.200, 0.475, -0.930, 0.800), (0.280, 0.640, -1.050, 0.905), (0.360, 0.735, -1.070, 0.950),
    (0.450, 0.755, -0.990, 0.920), (0.550, 0.700, -0.820, 0.800), (0.650, 0.590, -0.610, 0.620),
    (0.750, 0.445, -0.410, 0.420), (0.840, 0.315, -0.265, 0.245), (0.900, 0.225, -0.180, 0.165),
    (0.940, 0.130, -0.105, 0.205), (0.965, 0.050, -0.040, 0.290)])
rng = np.random.default_rng(31)
table = rng.random((64, 64, 64)).astype(np.float32)

def noise(x, y, z, f):
    """Smooth noise in -1..1 with `f` cells per metre."""
    out = 0
    p = [np.asarray(v, np.float32) * f + o for v, o in ((x, 11.3), (y, 27.1), (z, 41.7))]
    i = [np.floor(v).astype(np.int32) for v in p]; t = [v - k for v, k in zip(p, i)]
    t = [k * k * (3 - 2 * k) for k in t]
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1):
                w = (t[0] if a else 1 - t[0]) * (t[1] if b else 1 - t[1]) * (t[2] if c else 1 - t[2])
                out = out + w * table[(i[0] + a) & 63, (i[1] + b) & 63, (i[2] + c) & 63]
    return out * 2 - 1

def fbm(x, y, z, f, n=4):
    return sum(noise(x + 7 * k, y, z, f * 2.03 ** k) * 0.55 ** k for k in range(n)) / sum(0.55 ** k for k in range(n))

ss = lambda a, b, x: (lambda k: k * k * (3 - 2 * k))(np.clip((x - a) / (b - a), 0, 1))
def blur(v, r):
    f = np.fft.rfft2(v); fy = np.fft.fftfreq(v.shape[0])[:, None]; fx = np.fft.rfftfreq(v.shape[1])[None]
    return np.fft.irfft2(f * np.exp(-2 * (np.pi * r) ** 2 * (fx**2 + fy**2)), s=v.shape).astype(np.float32)
rgb = lambda h: np.array([(h >> 16) & 255, (h >> 8) & 255, h & 255], np.float32) / 255

# --- Where every texel lies on the whale -------------------------------------------------------
v, u = np.mgrid[0:H, 0:W].astype(np.float32)
u = (u + 0.5) / W; v = (v + 0.5) / H
S = u * STUMP; A = v / 0.75 * 2 * np.pi
side = np.where(A > np.pi, 2 * np.pi - A, A)
top, bot, wide = (np.interp(S, PROFILE[:, 0], PROFILE[:, k]) for k in (1, 2, 3))
X = wide * np.sin(side) * np.where(A > np.pi, -1, 1)
Y = np.where(np.cos(side) >= 0, top, -bot) * np.cos(side)
Z = S * LENGTH
fins = v >= 0.75
X = np.where(fins, u * 5.4 + 13, X); Y = np.where(fins, (v - 0.75) * 5.4 + 9, Y); Z = np.where(fins, (v - 0.75) * 4.1 + 31, Z)

def mouth(s):
    t = np.clip(s / 0.218, 0, 1)
    return 1.62 - 0.30 * np.sin(t * np.pi * 0.80) + 0.50 * ss(0.62, 1.0, t)

broad, mid, fine, grit = fbm(X, Y, Z, 0.9), fbm(X, Y, Z, 3.1), fbm(X, Y, Z, 11.0), fbm(X, Y, Z, 55.0, 2)

# --- The airbrushed livery: slate back, pale belly, a ragged line between ------------------------
back, flank, belly = rgb(0x35505F), rgb(0x587687), rgb(0xD9D7CB)
line = 1.95 - 0.28 * ss(0.0, 0.2, S) + 0.18 * np.sin(S * 9.0) - 0.75 * ss(0.50, 0.80, S) + 0.55 * ss(0.80, 0.93, S)
edge = side + 0.22 * broad + 0.16 * mid + 0.05 * fine - line
pale = ss(-0.13, 0.15, edge)
shade = ss(0.2, 1.5, side + 0.25 * broad)
col = back[None, None] * (1 - shade[..., None]) + flank[None, None] * shade[..., None]
col = col * (1 + 0.10 * mid[..., None] + 0.05 * fine[..., None])
# Speckle: pale flecks on the back near the line, dark ones on the belly.
fleck = ss(0.47, 0.60, fbm(X, Y, Z, 20.0, 2) + 0.12 * mid) * ss(-0.95, -0.1, edge) * (1 - pale)
col = col * (1 - 0.42 * fleck[..., None]) + belly * 0.42 * fleck[..., None]
spots = ss(0.50, 0.62, fbm(X + 3, Y, Z, 8.5, 2)) * (1 - ss(0.1, 0.75, edge)) * pale
bel = belly[None, None] * (1 + 0.03 * mid[..., None])
bel = bel * (1 - 0.5 * spots[..., None]) + flank * 0.5 * spots[..., None]
col = col * (1 - pale[..., None]) + bel * pale[..., None]
# Grooves of the throat, shaded in by hand along the mould's lines.
start = mouth(S) + 0.17 + 0.28 * ss(0.2, 0.5, S)
run = ss(0.018, 0.07, S) * (1 - ss(0.50, 0.585, S + 0.028 * np.sin(side * 11)))
groove = ((0.5 + 0.5 * np.cos(side * 33.0)) ** 5) * ss(start, start + 0.12, side) * run * ss(0.0, 0.06, np.pi - side)
col = col * (1 - 0.40 * groove[..., None]) + rgb(0x49585E) * 0.40 * groove[..., None] * 0.8
# The line of the mouth.
lips = np.exp(-((side - mouth(S)) / 0.030) ** 2) * (1 - ss(0.206, 0.224, S)) * ss(0.0, 0.01, S)
col = col * (1 - 0.72 * lips[..., None]) + rgb(0x1E2A30) * 0.72 * lips[..., None]
# Blowholes: two dark slits.
slit = np.exp(-((S - 0.190) / 0.0085) ** 2 - ((side - 0.075 - (S - 0.19) * 3.0) / 0.020) ** 2)
col = col * (1 - 0.9 * np.clip(slit, 0, 1)[..., None]) + rgb(0x0E1417) * 0.9 * np.clip(slit, 0, 1)[..., None]
# Round the eye.
eye = np.exp(-((S - 0.213) / 0.016) ** 2 - ((side - 1.62) / 0.16) ** 2)
col = col * (1 - 0.42 * eye[..., None])

# --- The fins' own patches ----------------------------------------------------------------------
def patch(x0, y0, x1, y1):
    return (u >= x0) & (u < x1) & (v >= y0) & (v < y1)
def inside(x0, y0, x1, y1):
    return np.clip((u - x0) / (x1 - x0), 0, 1), np.clip((v - y0) / (y1 - y0), 0, 1)
t, k = inside(0.0, 0.755, 0.505, 0.875)   # flipper, upper side: dark root, white patches to the tip
w = ss(-0.1, 0.45, broad * 0.9 + mid * 0.5 + t * 1.2 - 0.62)
f = back * (1 + 0.12 * mid[..., None]); f = f * (1 - w[..., None]) + belly * w[..., None]
col = np.where(patch(0.0, 0.75, 0.505, 0.876)[..., None], f, col)
t, k = inside(0.0, 0.88, 0.505, 1.0)      # under side: white with dark blotches
w = 1 - 0.75 * ss(0.22, 0.5, mid + 0.4 * broad - 0.15 + 0.5 * ss(0.8, 1.0, k))
f = flank * (1 - w[..., None]) + belly * 1.0 * w[..., None]
col = np.where(patch(0.0, 0.876, 0.505, 1.0)[..., None], f, col)
f = back * (1.02 + 0.14 * mid[..., None] + 0.06 * fine[..., None])
col = np.where((patch(0.505, 0.75, 1.0, 0.876))[..., None], f, col)
t, k = inside(0.51, 0.88, 0.80, 0.995)    # flukes from below: white with a dark rim
rim = np.clip(ss(0.10, 0.02, 1 - k + 0.10 * mid) + ss(0.10, 0.02, k + 0.08 * mid) + ss(0.80, 0.97, t + 0.10 * mid), 0, 1)
w = (1 - rim) * ss(-0.35, 0.0, mid + 0.3 - 0.3 * broad)
f = back * (1 - w[..., None]) + belly * w[..., None]
col = np.where(patch(0.505, 0.876, 0.81, 1.0)[..., None], f, col)
shell = rgb(0xB9B09C) * (1 + 0.16 * fine[..., None] + 0.12 * mid[..., None]) * (0.75 + 0.5 * inside(0.82, 0.89, 0.98, 0.985)[1][..., None] * 0.6)
col = np.where(patch(0.81, 0.876, 1.0, 1.0)[..., None], shell, col)

new = np.clip(col, 0, 1).copy()
height = 0.5 + 0.006 * grit + 0.014 * fine - 0.30 * groove - 0.50 * lips - 0.6 * np.clip(slit, 0, 1)
rough = 0.34 + 0.05 * mid
body = ~fins

# --- Today: the mould's seams, filler, knocks, dust and the factory's pencil ------------------------
def seam(d, half, strength):
    """A joint that was filled and sanded, `d` metres from its line."""
    return np.exp(-(d / half) ** 4) * strength
over = np.minimum(np.abs(side * np.maximum(top, 0.05)), np.abs((np.pi - side) * np.maximum(-bot, 0.05)))
joint = np.maximum(seam(over + 0.012 * mid, 0.050, 1.0), seam((S - 0.487) * LENGTH + 0.010 * mid, 0.055, 1.0))
joint = np.maximum(joint, seam((S - 0.872) * LENGTH + 0.008 * mid, 0.045, 1.0)) * body
sand = np.clip(joint * (0.62 + 0.55 * broad + 0.35 * mid), 0, 1)
filler = rgb(0xA9A79B)
def lay(c, mask, colour, how):
    m = np.clip(mask * how, 0, 1)[..., None]
    return c * (1 - m) + colour * m
col = lay(col, sand, filler, 0.62)
hair = np.maximum(np.exp(-(over / 0.0045) ** 2), np.exp(-((S - 0.487) * LENGTH / 0.0045) ** 2)) * body
hair = np.maximum(hair, np.exp(-((S - 0.872) * LENGTH / 0.0045) ** 2) * body)
col = lay(col, hair, rgb(0x39434A), 0.55); height += 0.12 * np.exp(-(over / 0.012) ** 2) * body - 0.30 * hair; rough += 0.28 * sand

# Plugged bolt heads either side of the two cross joints.
for s0 in (0.487, 0.872):
    for a0 in np.linspace(0, 2 * np.pi, 24 if s0 < 0.6 else 12, endpoint=False) + 0.09:
        for off in (-0.016, 0.016):
            r = np.interp(s0 + off, PROFILE[:, 0], PROFILE[:, 3]) * 0.95
            da = (A - a0 + np.pi) % (2 * np.pi) - np.pi
            d = np.hypot((S - s0 - off) * LENGTH, da * r) * body + 9 * fins
            plug = ss(0.021, 0.017, d); ring = np.exp(-((d - 0.019) / 0.003) ** 2)
            col = lay(col, plug, filler * (0.85 + 0.2 * rng.random()), 0.6); col = lay(col, ring, rgb(0x2E373C), 0.5); height -= 0.2 * ring

# Chips down to the glass, with a chalky rim; more where it has been knocked.
where = 0.10 * ss(0.12, 0.0, S) + 0.06 * np.exp(-((side - 1.5) / 0.5) ** 2) + 0.05 * joint
c = fbm(X, Y, Z, 15.0, 3) + where
chip = ss(0.600, 0.615, c); rimc = ss(0.575, 0.603, c) - chip
col = lay(col, rimc, rgb(0xCFCFC4), 0.55); col = lay(col, chip, rgb(0xB7AE86) * 1.0, 0.92)
weave = 0.5 + 0.5 * np.sin(u * W * 0.9) * np.sin(v * H * 0.9)
col = lay(col, chip * weave, rgb(0x8A8260), 0.35); height -= 0.35 * chip; rough += 0.42 * chip

# Long scratches from the road, along it and slightly askew.
ink = Image.new("L", (W, H), 0); d = ImageDraw.Draw(ink)
for _ in range(120):
    x0, y0 = rng.random() * W, rng.random() * BODY
    n = rng.uniform(40, 420); ang = rng.normal(0, 0.22) if rng.random() < 0.75 else rng.normal(1.4, 0.3)
    pts = [(x0 + n * t * np.cos(ang), y0 + n * t * np.sin(ang) + 6 * np.sin(t * 5 + x0)) for t in np.linspace(0, 1, 12)]
    d.line(pts, fill=int(rng.uniform(70, 230)), width=1 if rng.random() < 0.8 else 2)
scratch = np.asarray(ink.filter(ImageFilter.GaussianBlur(0.5)), np.float32) / 255 * ss(-0.3, 0.2, mid)
col = lay(col, scratch, rgb(0xC9CEC9), 0.55); height -= 0.14 * scratch; rough += 0.2 * scratch

# Fine crazing where it was screwed down too hard.
ink = Image.new("L", (W, H), 0); d = ImageDraw.Draw(ink)
def craze(s, a, n, reach):
    for k in range(n):
        ang = k / n * 2 * np.pi + rng.normal(0, 0.1); x, y = s / STUMP * W, a / (2 * np.pi) * BODY
        for _ in range(int(rng.uniform(5, 12))):
            step = reach * rng.uniform(0.5, 1.0); nx, ny = x + step * np.cos(ang), y + step * np.sin(ang)
            d.line([(x, y), (nx, ny)], fill=170, width=1); x, y = nx, ny; ang += rng.normal(0, 0.28)
for s, a in ((0.262, 0.06), (0.262, 6.22), (0.70, 0.07), (0.70, 6.2), (0.302, 1.80), (0.302, 4.48), (0.335, 2.05), (0.335, 4.22), (0.60, 1.2)):
    craze(s, a, 15, 8)
crack = np.asarray(ink, np.float32) / 255
col = lay(col, crack, rgb(0x2B3338), 0.42); height -= 0.10 * crack

# Runs of dirt down its sides from the seams and bolts, dust settled on its back.
drips = np.zeros((H, W), np.float32)
for _ in range(150):
    x0 = rng.random() * W; down = rng.random() < 0.5
    s0 = x0 / W * STUMP; length = rng.uniform(0.15, 0.75) * BODY * 0.25; width = rng.uniform(1.0, 4.5)
    from_a = rng.uniform(0.02, 0.5) / (2 * np.pi) * BODY
    ys = np.arange(BODY, dtype=np.float32); yy = ys if down else BODY - 1 - ys
    k = ss(from_a - 4, from_a + 10, yy) * (1 - ss(from_a + length * 0.4, from_a + length, yy))
    xs = np.arange(W, dtype=np.float32)[None, :]
    wob = x0 + 2.5 * np.sin(ys / 37 + x0)
    drips[:BODY] = np.maximum(drips[:BODY], (np.exp(-((xs - wob[:, None]) / width) ** 2) * k[:, None] * rng.uniform(0.25, 0.8)).astype(np.float32))
drips *= np.clip(0.75 + 0.6 * fine, 0, 1)
col = lay(col, drips, rgb(0x4A4636), 0.38); rough += 0.15 * drips
dust = ss(1.35, 0.1, side + 0.25 * mid) * body * np.clip(0.55 + 0.55 * broad + 0.4 * mid + 0.2 * fine, 0, 1)
dust = np.maximum(dust, np.where(v < 0.876, 1, 0) * fins * np.clip(0.35 + 0.5 * broad + 0.5 * mid, 0, 1) * 0.8)
col = lay(col, dust, rgb(0xB4A88F), 0.34); rough += 0.34 * dust
grime = np.clip(0.25 + 0.7 * mid + 0.5 * fine, 0, 1) * ss(1.2, 2.6, side) * body
col = lay(col, grime, rgb(0x7B7460), 0.16)
# Wiped with a hand or a sleeve here and there.
wipe = ss(0.35, 0.5, fbm(X * 0.6, Y, Z * 1.6, 1.7, 2)) * dust
col = lay(col, wipe, new, 0.55); rough -= 0.16 * wipe
tooth = np.asarray(Image.open(sys.argv[1]).convert("L").resize((1024, 1024), Image.LANCZOS), np.float32) / 255
tooth = np.tile(tooth, (2, 2)); tooth = tooth - blur(tooth, 18)
col *= (1 + 0.75 * tooth)[..., None]

# The factory's pencil and stencil.
def write(text, s, a, metres, colour, how, flip=False, turn=0.0, stencil=False):
    """Writes with letters `metres` high, upright for someone standing beside the whale."""
    global col, rough
    r = float(np.interp(s, PROFILE[:, 0], PROFILE[:, 3])); px = W / (STUMP * LENGTH); py = BODY / (2 * np.pi * r)
    size = 160; font = ImageFont.truetype(fonts, size); box = font.getbbox(text)
    im = Image.new("L", (box[2] + 40, size + 60), 0); ImageDraw.Draw(im).text((20, 10), text, fill=255, font=font)
    if stencil:
        cut = ImageDraw.Draw(im)
        for x in range(34, im.width, 96): cut.rectangle([x, 0, x + 9, im.height], fill=0)
    im = im.rotate(turn, expand=True, resample=Image.BICUBIC)
    k = metres / size; im = im.resize((max(1, int(im.width * k * px)), max(1, int(im.height * k * py))), Image.LANCZOS)
    # On its right side the tail is to the reader's left; on its left side the belly is at smaller v.
    im = im.transpose(Image.FLIP_LEFT_RIGHT) if not flip else im.transpose(Image.FLIP_TOP_BOTTOM)
    full = Image.new("L", (W, H), 0); full.paste(im, (int(s / STUMP * W - im.width / 2), int(a / (2 * np.pi) * BODY - im.height / 2)))
    m = np.asarray(full.filter(ImageFilter.GaussianBlur(0.7 if stencil else 0.4)), np.float32) / 255
    worn = np.clip(0.80 + 0.9 * fine + 0.4 * mid, 0, 1) if stencil else np.clip(0.6 + 0.9 * grit, 0, 1)
    col = lay(col, m * worn, rgb(colour), how); rough = rough + 0.1 * m
write("PHASE TWO", 0.735, 1.02, 0.15, 0xE4E1D2, 0.85, stencil=True)
write("PHASE TWO", 0.735, 2 * np.pi - 1.02, 0.15, 0xE4E1D2, 0.85, flip=True, stencil=True)
write("FIG. 1", 0.800, 1.30, 0.10, 0xE4E1D2, 0.8, stencil=True)
write("FIG. 1", 0.800, 2 * np.pi - 1.30, 0.10, 0xE4E1D2, 0.8, flip=True, stencil=True)
write("fill + sand", 0.520, 0.80, 0.09, 0x1B2428, 0.75, turn=7)
write("OK  12/6", 0.452, 2 * np.pi - 0.9, 0.08, 0x9E2C22, 0.8, flip=True, turn=-9)
write("front  >", 0.300, 2 * np.pi - 0.55, 0.09, 0x1B2428, 0.7, flip=True, turn=4)

rough = np.where(patch(0.81, 0.876, 1.0, 1.0), 0.85, rough)
hole = patch(0.983, 0.988, 1.0, 1.0); col[hole] = rgb(0x17191A)
q = lambda x: Image.fromarray((np.clip(x, 0, 1) * 255 + 0.5).astype(np.uint8))
out = os.path.join(here, "gelcoat")
q(col).save(out + "_albedo.jpg", quality=88, subsampling=0)
q(height).resize((2048, 2048)).save(out + "_height.jpg", quality=84)
q(rough).resize((1024, 1024), Image.LANCZOS).save(out + "_roughness.jpg", quality=80)
q(new * (1 + 0.15 * tooth)[..., None]).resize((1024, 1024), Image.LANCZOS).save(os.path.join(here, "gelnew_albedo.jpg"), quality=88)

# --- The plates of the mouth: one repeat is 64 of them ---------------------------------------
import site, sys
sys.path.append(site.getusersitepackages())
r = np.random.default_rng(5); W, H, N = 1024, 192, 64
x = np.arange(W); y = np.linspace(0, 1, H)[:, None]
p = x // (W // N); f = (x % (W // N)) / (W // N)
tone = r.uniform(.75, 1.15, N)[p]; tip = r.uniform(.50, .80, N)[p]
ridge = np.sin(f * np.pi) ** .45
hair = r.uniform(.6, 1.25, (1, W)); hair = (hair + np.roll(hair, 1, 1)) / 2
k = np.clip((y - tip[None] + .10 * (hair - .9)) / .22, 0, 1)
dark = np.array([64, 60, 47.]); pale = np.array([176, 158, 118.])
streak = 1 + .10 * np.sin(y * 9 + p * 1.7)
a = (dark[None, None] * (tone * (.35 + .65 * ridge))[None, :, None] * streak[..., None]) * (1 - k[..., None])
a = a + (pale[None, None] * (.55 + .45 * hair)[..., None] * (.55 + .45 * ridge)[None, :, None]) * k[..., None]
a *= (0.35 + 0.65 * np.clip(y / .16, 0, 1))[..., None]
a += r.normal(0, 3, (H, W, 1))
Image.fromarray(np.clip(a, 0, 255).astype("uint8")).save("assets/whale/baleen_albedo.jpg", quality=88)
h = ridge[None] * (1 - k * .5) + k * .5 * hair
gx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * 1.5; gy = np.gradient(h, axis=0) * 1.5
n = np.dstack([-gx, -gy, np.ones_like(h)]); n /= np.linalg.norm(n, axis=2, keepdims=True)
Image.fromarray(((n * .5 + .5) * 255).astype("uint8")).save("assets/whale/baleen_normal.png", optimize=True)
