"""Makes the song of August 1988 that the queue for the late tram waits with.

    python3 <this file> OUT_DIR

Needs NumPy and the `flac` program. Everything is computed here from fixed seeds: a drum machine, a
bass, two chords of a synthesiser and a tune on a bell-like one. The song was written for this game
(see CHORDS and TUNE); it is no known one, and there is no sample in it.

summer_song.flac is what a boombox makes of it, summer_thin.flac what others hear of headphones. One
phrase of sixteen beats, as a loop: what rings on at its end does so over its beginning.
"""

import subprocess
import sys
import tempfile
import wave
from pathlib import Path

import numpy as np

RATE = 22050
BEAT = 1 / 1.9
BEATS = 16
TAIL = 0.7
N = int((BEATS * BEAT + TAIL) * RATE)
LOOP = round(BEATS * BEAT * RATE)
RNG = np.random.default_rng(1988)

# A chord every four beats: roots in semitones over A2, and what is on top of them.
CHORDS = [(-4, (0, 4, 7, 11)), (3, (0, 4, 7, 9)), (-2, (0, 4, 7, 14)), (0, (0, 3, 7, 10))]
# Beat, length in beats, semitones over A4.
TUNE = [
    (0, 0.5, 3), (0.75, 0.5, 7), (1.5, 0.5, 8), (2.0, 1.2, 7), (3.5, 0.4, 3),
    (4, 0.5, 5), (4.75, 0.5, 3), (5.5, 0.5, 0), (6.0, 1.6, 3),
    (8, 0.5, 5), (8.75, 0.5, 7), (9.5, 0.5, 10), (10.0, 1.2, 7), (11.5, 0.4, 5),
    (12, 0.75, 3), (13, 0.75, 0), (14, 0.5, -2), (14.75, 1.1, 0),
]


def hz(semitones, base):
    return base * 2 ** (semitones / 12)


def saw(f, n, detune=0.0):
    t = np.arange(n) / RATE
    out = np.zeros(n)
    for k in range(1, int(min(24, RATE / 2 / f))):
        out += np.sin(2 * np.pi * f * (1 + detune) * k * t + k * k) / k
    return out


def band(x, low, high, slope=2):
    s = np.fft.rfft(x, 2 * len(x))
    f = np.maximum(np.fft.rfftfreq(2 * len(x), 1 / RATE), 1e-3)
    s /= np.sqrt((1 + (low / f) ** (2 * slope)) * (1 + (f / high) ** (2 * slope)))
    return np.fft.irfft(s)[: len(x)]


def env(n, rise, fall, hold=0.0):
    t = np.arange(n) / RATE
    return np.clip(t / rise, 0, 1) * np.exp(-np.maximum(t - hold, 0) / fall)


def put(track, beat, piece, gain=1.0):
    at = int(beat * BEAT * RATE)
    piece = piece[: max(0, len(track) - at)]
    track[at : at + len(piece)] += piece * gain


drums, bass, pad, bell = (np.zeros(N) for _ in range(4))
for beat in range(BEATS):
    n = int(0.32 * RATE)
    t = np.arange(n) / RATE
    if beat % 2 == 0:
        kick = np.sin(2 * np.pi * (52 * t + 9 * (1 - np.exp(-t / 0.03)))) * env(n, 0.002, 0.09)
        put(drums, beat, kick, 1.0)
        put(drums, beat + 1.5 if beat % 4 == 2 else beat + 3.5, kick, 0.55)
    else:
        # The snare of that year: a gate shuts on a large room.
        room = band(RNG.standard_normal(n), 300, 5200, 1) * np.where(t < 0.17, np.exp(-t / 0.16), 0)
        crack = np.sin(2 * np.pi * 190 * t) * env(n, 0.001, 0.05)
        put(drums, beat, room * 1.1 + crack * 0.5, 0.8)
    for half in (0, 0.5):
        m = int(0.06 * RATE)
        hat = band(RNG.standard_normal(m), 6000, 10500, 2) * env(m, 0.001, 0.014 + 0.012 * half)
        put(drums, beat + half, hat, 0.34)
for k, (root, notes) in enumerate(CHORDS):
    for i, step in enumerate((0, 0, 12, 0, 7, 0, 12, 10 if root == 0 else 7)):
        n = int(0.36 * RATE)
        note = band(saw(hz(root + step, 55), n), 40, 700, 1) * env(n, 0.004, 0.10, 0.06)
        put(bass, k * 4 + i * 0.5, note, 0.5)
    n = int((4 * BEAT + 0.35) * RATE)
    chord = sum(saw(hz(root + 12 + s, 110), n, d) for s in notes for d in (-0.003, 0.003))
    t = np.arange(n) / RATE
    hold = np.clip(t / 0.05, 0, 1) * np.clip((n / RATE - t) / 0.33, 0, 1)
    put(pad, k * 4, band(chord, 220, 2100, 1) * hold, 0.055)
for beat, length, step in TUNE:
    n = int((length * BEAT + 0.5) * RATE)
    t = np.arange(n) / RATE
    f = hz(step, 440)
    # Two operators, as the electric piano of every hit then had them.
    mod = np.sin(2 * np.pi * f * 3.5 * t) * 1.3 * np.exp(-t / 0.09)
    tone = np.sin(2 * np.pi * f * t + mod) * env(n, 0.003, 0.26, length * BEAT * 0.5)
    put(bell, beat, tone, 0.42)
    put(bell, beat + 0.75, tone, 0.10)

mix = 0.95 * drums + 0.85 * bass + 0.8 * pad + 0.62 * bell
fade = np.clip((N - np.arange(N)) / (0.25 * RATE), 0, 1)


def out(name, x, peak):
    x = x * fade
    x[: N - LOOP] += x[LOOP:]
    x = x[:LOOP]
    x = np.tanh(x / np.abs(x).max() * 1.5) / np.tanh(1.5) * peak
    pcm = (x * 32767 + RNG.uniform(-0.5, 0.5, len(x))).astype("<i2")
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "x.wav"
        with wave.open(str(path), "wb") as w:
            w.setnchannels(1)
            w.setsampwidth(2)
            w.setframerate(RATE)
            w.writeframes(pcm.tobytes())
        to = Path(sys.argv[1]) / f"{name}.flac"
        subprocess.run(["flac", "-8", "-s", "-f", "-o", str(to), str(path)], check=True)
    rms = 20 * np.log10(np.sqrt((x**2).mean()))
    print(f"{name}: {len(x) / RATE:.2f} s, rms {rms:.1f} dBFS, {to.stat().st_size // 1024} KB")


out("summer_song", band(mix, 95, 7500, 1), 0.62)
out("summer_thin", band(mix, 1300, 6500, 2), 0.30)
