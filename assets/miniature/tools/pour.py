"""Paints what falls from the can and from the jug, and the pool of colour under it:
python3 -I pour.py (needs numpy, PIL)."""
import os, site, sys
sys.path.append(site.getusersitepackages())
import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
rng = np.random.default_rng(1937)

def noise(h, w, down, across):
    """Smooth noise about 0 with a spread of 1, that wraps; `down` and `across` are its waves."""
    f = np.fft.rfft2(rng.standard_normal((h, w)))
    fy = np.abs(np.fft.fftfreq(h))[:, None] * h / down
    fx = np.fft.rfftfreq(w)[None] * w / across
    x = np.fft.irfft2(f * np.exp(-(fy**2 + fx**2)), s=(h, w))
    return x / x.std()

def step(a, b, x):
    k = np.clip((x - a) / (b - a), 0, 1)
    return k * k * (3 - 2 * k)

def save(x, name, **options):
    Image.fromarray((np.clip(x, 0, 1) * 255).astype(np.uint8)).save(os.path.join(HERE, name), **options)

# Down the picture run the seconds in which it left the can, as `Flow` in
# src/zones/miniature/pour.rs has them: it begins at 0, is cut at 4, and 1.0..3.4 repeats.
FROM, TO, CUT, LOOP = -0.6, 4.6, 4.0, (1.0, 3.4)
W, H = 192, 1536
e = FROM + (TO - FROM) * (np.arange(H) + 0.5)[:, None] / H * np.ones((1, W))
u = (np.arange(W) + 0.5)[None] / W * np.ones((H, 1))
LONG = int(round(H * (LOOP[1] - LOOP[0]) / (TO - FROM)))
start = int(round(H * (LOOP[0] - FROM) / (TO - FROM)))

def looped(down, across):
    """Noise that repeats with the loop."""
    n = noise(LONG, W, down, across)
    return n[(np.arange(H) - start) % LONG]

PAINTS = np.array([[0.90, 0.13, 0.07], [0.98, 0.66, 0.06], [0.05, 0.42, 0.66], [0.97, 0.93, 0.82],
                   [0.95, 0.36, 0.10], [0.20, 0.58, 0.32]])
def marbled(phase):
    """Bands of the paints, `phase` counted in bands."""
    k = np.floor(phase).astype(int) % len(PAINTS)
    f = phase - np.floor(phase)
    edge = step(0.90, 1.0, f)[..., None]
    return PAINTS[k] * (1 - edge) + PAINTS[(k + 1) % len(PAINTS)] * edge

# Six bands round it (so that it closes), that wander as they fall.
colour = marbled(u * 6 + 0.55 * looped(4, 2) + 0.16 * looped(16, 5) + 12)
colour = colour * (1 + 0.05 * looped(24, 40))[..., None]
tongues = 0.10 * (1 + np.sin(u * 2 * np.pi * 3 + 1)) + 0.05 * noise(1, W, 1, 9) + 0.03
strings = 0.22 * np.clip(np.sin(u * 2 * np.pi * 4) ** 3, -0.2, 1)
alpha = ((e > tongues) & (e < CUT + strings)).astype(float)
save(np.dstack([colour, alpha]), "pour.png", optimize=True)

# Water: white where it is torn, clear between.
torn = np.clip(0.42 + 0.20 * looped(5, 14) + 0.14 * looped(30, 30), 0, 1)
body = step(-0.05, 0.12, e - tongues) * step(0.0, 0.2, CUT + strings - e)
shade = np.dstack([0.72 + 0.28 * torn, 0.84 + 0.16 * torn, 0.88 + 0.12 * torn])
save(np.dstack([shade, body * (0.30 + 0.62 * torn)]), "pour_water.png", optimize=True)

# The pool: the bands wound up round the place where they land.
N = 512
y, x = (np.mgrid[0:N, 0:N] + 0.5) / N * 2 - 1
r, a = np.hypot(x, y), np.arctan2(y, x)
winds = a / (2 * np.pi) * 6 + 7.0 * np.sqrt(r) + 0.55 * noise(N, N, 5, 5) + 0.22 * noise(N, N, 14, 14) + 24
save(marbled(winds), "pool.jpg", quality=88)
