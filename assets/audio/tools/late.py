"""Makes what the last lap needs: one slow chord, one pure tone, three kinds of air and many slippers.

    python3 <this file> OUT_DIR

Needs NumPy and the `flac` program. loop_glass, tone_glass and amb_high are computed from fixed seeds and nothing else.
amb_bath, amb_shallows and loop_robes are mixed from sounds that are in OUT_DIR already (made by generate.py and
process.py): amb_cistern, loop_water, slosh, drip_1..2 and step_bare_1..4.

Loops are built on a circle: whatever runs over the end goes on at the start, so there is no seam to hide.
"""

import subprocess
import sys
import tempfile
import wave
from pathlib import Path

import numpy as np

RATE = 22050
OUT = Path(sys.argv[1])
# The four chords of the song of August 1988 (summer.py), a tone higher: in D, as the piano's note is.
CHORDS = [(-4, (0, 4, 7, 11)), (3, (0, 4, 7, 9)), (-2, (0, 4, 7, 14)), (0, (0, 3, 7, 10))]
HIGHER = 2
# Four times as slow as there.
CHORD = 16 / 1.9


def read(name):
    """A sound of OUT_DIR at RATE, as (frames, channels)."""
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "x.wav"
        subprocess.run(["flac", "-d", "-s", "-f", "-o", str(path), str(OUT / f"{name}.flac")], check=True)
        with wave.open(str(path)) as w:
            assert w.getsampwidth() == 2
            pcm = np.frombuffer(w.readframes(w.getnframes()), "<i2").reshape(-1, w.getnchannels())
            rate = w.getframerate()
    x = pcm / 32768
    return x if rate == RATE else stretch(x, round(len(x) * RATE / rate))


def stretch(x, n):
    """The circle `x` in `n` samples: played faster or slower."""
    spectrum = np.fft.rfft(x, axis=0)
    much = np.zeros((n // 2 + 1, *x.shape[1:]), complex)
    k = min(len(much), len(spectrum))
    much[:k] = spectrum[:k]
    return np.fft.irfft(much, n, axis=0) * n / len(x)


def pitched(x, rate):
    """The one-shot `x`, played `rate` times as fast."""
    padded = np.concatenate([x, np.zeros((RATE // 4, *x.shape[1:]))])
    return stretch(padded, round(len(padded) / rate))


def shape(x, curve):
    """Filters the circle `x` by gain `curve(frequency)`."""
    gain = curve(np.fft.rfftfreq(len(x), 1 / RATE))
    return np.fft.irfft(np.fft.rfft(x, axis=0) * gain.reshape(-1, *[1] * (x.ndim - 1)), len(x), axis=0)


def band(low, high, slope=2):
    def curve(f):
        f = np.maximum(f, 1e-3)
        return 1 / np.sqrt((1 + (low / f) ** (2 * slope)) * (1 + (f / high) ** (2 * slope)))
    return curve


def add(circle, at, piece):
    """Adds `piece` to `circle` from sample `at`, round the end."""
    np.add.at(circle, (int(at) + np.arange(len(piece))) % len(circle), piece)


def k_weighted(f):
    """How loud BS.1770 takes a frequency to be: its two filters, for 48 kHz."""
    z = np.exp(-2j * np.pi * np.asarray(f) / 48000)
    shelf = (1.53512485958697 - 2.69169618940638 * z + 1.19839281085285 * z**2) / (
        1 - 1.69065929318241 * z + 0.73248077421585 * z**2)
    high = (1 - 2 * z + z**2) / (1 - 1.99004745483398 * z + 0.99007225036621 * z**2)
    return np.abs(shelf * high)


def loudness(x):
    """LUFS of a loop: what is heard over and over needs no gate."""
    heard = shape(x.reshape(len(x), -1), k_weighted)
    return -0.691 + 10 * np.log10((heard**2).mean(axis=0).sum())


def write(name, x, lufs, rng, most=None):
    """Levels `x` and packs it. What is louder than `most` dBFS is rounded off: one drop must not stand out."""
    x = x * 10 ** ((lufs - loudness(x)) / 20)
    if most is not None:
        top = 10 ** (most / 20)
        for _ in range(6):
            x = top * np.tanh(x / top)
            x *= 10 ** ((lufs - loudness(x)) / 20)
    peak = np.abs(x).max()
    assert peak < 0.9, f"{name} peaks at {peak:.2f}"
    pcm = np.round(x * 32767 + rng.uniform(-0.5, 0.5, x.shape)).astype("<i2")
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "x.wav"
        with wave.open(str(path), "wb") as w:
            w.setnchannels(1 if x.ndim == 1 else x.shape[1])
            w.setsampwidth(2)
            w.setframerate(RATE)
            w.writeframes(pcm.tobytes())
        to = OUT / f"{name}.flac"
        subprocess.run(["flac", "-8", "-s", "-f", "-o", str(to), str(path)], check=True)
    seam = np.abs(x[0] - x[-1]).max() / np.abs(np.diff(x, axis=0)).max()
    print(f"| `{name}.flac` | loop, {len(x) / RATE:.2f} | {loudness(x):.1f} LUFS | {20 * np.log10(peak):.1f} dBFS | "
          f"seam {seam:.2f} of the largest step | {to.stat().st_size // 1024} KB")


def glass(rng):
    """The four chords on glasses that are stroked, not struck: each comes in while the last still goes."""
    comes, goes = 1.5, 2.0
    n = round(4 * CHORD * RATE)
    out = np.zeros(n)
    length = int((CHORD + goes) * RATE)
    t = np.arange(length) / RATE
    ease = lambda k: np.clip(k, 0, 1) ** 2 * (3 - 2 * np.clip(k, 0, 1))
    for k, (root, notes) in enumerate(CHORDS):
        for j, step in enumerate((-12, *notes)):
            f = 220 * 2 ** ((root + HIGHER + step) / 12)
            # Not all of them at once, and each breathes at its own pace.
            late = 0.18 * j
            hull = ease((t - late) / comes) * ease((length / RATE - t) / goes)
            hull = hull * (1 + 0.12 * np.sin(2 * np.pi * (0.11 + 0.03 * j) * t + rng.uniform(0, 6.3)))
            tone = np.zeros(length)
            for cents, much in ((-0.7, 1.0), (0.8, 0.8)):
                own = f * 2 ** (cents / 1200)
                for partial, level in ((1, 1.0), (2, 0.09), (3, 0.035)):
                    tone += much * level * np.sin(2 * np.pi * own * partial * t + rng.uniform(0, 6.3))
            add(out, k * CHORD * RATE, tone * hull * (220 / f) ** 0.6 * (0.7 if j == 0 else 1.0))
    return out


def tone():
    """One second of A, almost pure: whole periods, and nothing that beats, for it is played at any height."""
    t = np.arange(RATE) / RATE
    return sum(level * np.sin(2 * np.pi * 440 * partial * t) for partial, level in ((1, 1), (2, 0.05), (3, 0.02)))


def pink(rng, n, channels, tied):
    """Pink noise whose channels have `tied` of it in common."""
    white = rng.standard_normal((n, channels)) * (1 - tied) + rng.standard_normal((n, 1)) * tied
    return shape(white, lambda f: 1 / np.sqrt(np.maximum(f, 20)))


def high(rng):
    """The air over a cloud: no birds, no whistle, two slow swells."""
    n = 28 * RATE
    t = np.arange(n) / n * 2 * np.pi
    air = shape(pink(rng, n, 2, 0.45), band(150, 900))
    swell = 1 + 0.28 * np.cos(2 * t) + 0.12 * np.cos(t + 1.0)
    side = 0.10 * np.sin(t + 0.5)
    return air * np.stack([swell * (1 + side), swell * (1 - side)], axis=1)


def bath(rng):
    """The cistern's drops and their echo, and water behind the tiles."""
    drops = read("amb_cistern")
    water = np.tile(stretch(read("loop_water"), len(drops) // 3), (3, 1))
    water = np.concatenate([water, water[: len(drops) - len(water)]])
    water = shape(np.stack([water[:, 0], np.roll(water[:, 0], RATE * 3)], axis=1), band(60, 700))
    rms = lambda x: np.sqrt((x**2).mean())
    return drops + water * rms(drops) / rms(water) * 0.45


def shallows(rng):
    """Laps of a hand's breadth of water on a sand bank, far apart, and nothing else for miles."""
    n = 24 * RATE
    far = stretch(read("loop_water"), n // 3)[:, 0]
    out = shape(np.stack([np.tile(far, 3), np.roll(np.tile(far, 3), 5 * RATE)], axis=1), band(80, 520))
    out *= 0.05 / np.sqrt((out**2).mean())
    slosh, drips = read("slosh")[:, 0], [read(f"drip_{k}")[:, 0] for k in (1, 2)]
    at = 0.0
    while at < 23.3:
        lap = pitched(slosh, rng.uniform(1.5, 2.1))
        # Soft on both sides.
        k = np.linspace(0, 1, len(lap))
        lap = shape(lap * np.sin(np.pi * k) ** 1.5, band(250, 2400))
        lap *= rng.uniform(0.05, 0.11) / np.sqrt((lap**2).mean())
        side = rng.uniform(0.25, 0.75)
        add(out, at * RATE, np.stack([lap * (1 - side), lap * side], axis=1))
        if rng.random() < 0.3:
            drop = pitched(drips[rng.integers(2)], rng.uniform(1.2, 1.7))
            drop *= 0.08 / np.abs(drop).max()
            add(out, (at + 0.5) * RATE, np.stack([drop * side, drop * (1 - side)], axis=1))
        at += rng.uniform(1.1, 2.4)
    return out


def robes(rng):
    """Ten pairs of slippers on tiles, each at a pace of its own, and the robes round them."""
    n = 6 * RATE
    steps = [read(f"step_bare_{k}")[:, 0] for k in (1, 2, 3, 4)]
    out, cloth = np.zeros(n), np.zeros(n)
    for person in range(10):
        # A whole number of steps goes into the loop, or somebody would stumble at its end.
        paces = int(rng.integers(9, 13))
        late, own, loud = rng.uniform(0, 1), rng.uniform(0.72, 1.12), rng.uniform(0.35, 1.0)
        for k in range(paces):
            step = pitched(steps[rng.integers(4)], own * rng.uniform(0.96, 1.04))
            at = (k + late + rng.normal(0, 0.03)) / paces * n
            add(out, at, step * loud * rng.uniform(0.75, 1.0))
            m = int(0.34 * RATE)
            swish = rng.standard_normal(m) * np.sin(np.pi * np.arange(m) / m) ** 2
            add(cloth, at + 0.1 * RATE, swish * loud)
    out = shape(out, band(110, 3800))
    cloth = shape(cloth, band(500, 2600))
    return out + cloth * np.sqrt((out**2).mean() / (cloth**2).mean()) * 0.28


rng = np.random.default_rng
write("loop_glass", glass(rng(1988)), -26, rng(1))
write("tone_glass", tone(), -26, rng(2))
write("amb_high", high(rng(41)), -32, rng(3))
write("amb_bath", bath(rng(42)), -30, rng(4), -14)
write("amb_shallows", shallows(rng(43)), -32, rng(5), -15)
write("loop_robes", robes(rng(44)), -26, rng(6), -10)
