"""Makes what the summer of 1936 needs and no recording has: the film's own whirr and crackle, the
applause of a house in gloves, and a waltz.

    .venv/bin/python <this file> OUT_DIR [REPORT.json]

Reads loop_projector.flac and clap_glove_1..3.flac from OUT_DIR (made by generate.py and process.py)
and writes the files in MADE there. Everything else is computed here with NumPy from fixed seeds:
no samples of anybody's music, and the tune was written for this game (see WALTZ).

Loops are built on a circle: every note, clap, frame and click that runs over the end goes on at the start,
so there is no seam to hide.
"""

import json
import os
import sys

import numpy as np
import soundfile

from process import centroid, db, encode, integrated, level, momentary_max, seam

RATE = 22050
MADE = [
    "amb_film", "loop_gate", "loop_gloves", "loop_applause", "loop_waltz", "piano_waltz", "piano_note",
]


def half_rate(x):
    """44.1 kHz to 22.05 kHz, for a loop: through the spectrum of the whole circle."""
    n = len(x) // 2
    spectrum = np.fft.rfft(x[: 2 * n], axis=0)[: n // 2 + 1]
    return np.fft.irfft(spectrum, n, axis=0) * 0.5


def shape(x, curve):
    """Filters the circle `x` by gain `curve(frequency)`."""
    spectrum = np.fft.rfft(x, axis=0)
    gain = curve(np.fft.rfftfreq(len(x), 1 / RATE))
    return np.fft.irfft(spectrum * (gain[:, None] if x.ndim == 2 else gain), len(x), axis=0)


def band(low, high, slope=2):
    """A gain that is 1 between `low` and `high` Hz and falls off outside."""
    def curve(f):
        f = np.maximum(f, 1e-3)
        return 1 / np.sqrt((1 + (low / f) ** (2 * slope)) * (1 + (f / high) ** (2 * slope)))
    return curve


def add(circle, at, piece):
    """Adds `piece` to `circle` from sample `at`, round the end."""
    index = (int(at) + np.arange(len(piece))) % len(circle)
    np.add.at(circle, index, piece)


# --- The film ----------------------------------------------------------------------------

def crackle(rng, seconds, clicks, pops):
    """Dust and scratches on an optical sound track: so many clicks and pops a second."""
    n = int(seconds * RATE)
    out = np.zeros(n)
    for count, loud, decay in ((clicks, 0.10, 0.0006), (pops, 0.45, 0.0022)):
        for _ in range(int(count * seconds)):
            length = int(decay * 6 * RATE)
            t = np.arange(length) / RATE
            click = rng.standard_normal(length) * np.exp(-t / decay)
            add(out, rng.integers(n), click * loud * rng.lognormal(0, 0.7))
    return out


def film(out, rng):
    """16 s in stereo: the projector heard through the wall of its booth, twice round; hiss; and
    crackle, which comes a little more from one side or the other."""
    projector, rate = soundfile.read(os.path.join(out, "loop_projector.flac"))
    assert rate == 2 * RATE
    whirr = np.tile(half_rate(projector), 2)
    whirr = shape(whirr / np.sqrt((whirr**2).mean()), band(90, 1500))
    n = len(whirr)
    hiss = shape(rng.standard_normal(n), band(1200, 5200, 1))
    seconds = n / RATE
    middle, left, right = (crackle(rng, seconds, 9, 0.8) for _ in range(3))
    # The hiss breathes with the picture, a few times round the loop.
    breath = 1 + 0.25 * np.sin(2 * np.pi * 3 * np.arange(n) / n)
    both = 0.16 * whirr + 0.022 * hiss * breath
    x = np.stack([both + middle + 0.7 * left, both + middle + 0.7 * right], axis=1)
    # No pop is louder than the light of the sound head lets it be.
    most = 7 * np.sqrt((x**2).mean())
    return most * np.tanh(x / most)


def gate(rng):
    """6 s of film running through a gate that one sits in: 24 times a second the claw takes four
    holes and lets go, the pressure plate slaps shut, and the strip flutters in between. A little
    louder and softer once a second, where the reel is not quite round."""
    n = 6 * RATE
    x = np.zeros(n)
    t = np.arange(int(0.03 * RATE)) / RATE
    plate = sum(
        gain * np.sin(2 * np.pi * f * t) * np.exp(-t / fall)
        for f, gain, fall in ((410, 0.9, 0.007), (1130, 0.6, 0.005), (1870, 0.5, 0.003), (3090, 0.3, 0.002))
    )
    for frame in range(144):
        at = frame / 24 * RATE
        round_ = 1 + 0.25 * np.sin(2 * np.pi * frame / 24)
        add(x, at + rng.normal(0, 12), plate * round_ * rng.uniform(0.8, 1.1))
        for hole in range(4):
            tick = rng.standard_normal(len(t)) * np.exp(-t / 0.0012)
            add(x, at + (0.010 + 0.0072 * hole) * RATE + rng.normal(0, 8), tick * 0.35 * rng.uniform(0.6, 1.1))
    flutter = shape(rng.standard_normal(n), band(900, 4200, 1))
    beat = 0.55 + 0.45 * np.cos(2 * np.pi * 24 * np.arange(n) / RATE)
    return shape(x + 0.10 * flutter * beat, band(150, 5200, 1))


# --- The applause ------------------------------------------------------------------------

def claps(out):
    found = []
    for k in (1, 2, 3):
        x, rate = soundfile.read(os.path.join(out, f"clap_glove_{k}.flac"))
        assert rate == RATE
        found.append(x / np.abs(x).max())
    return found


def clapping(out, rng, people, seconds, far, stereo):
    """`people` who clap for `seconds`, each at a pace and with hands of their own, `far` of them (as
    a fraction) at the back, where only the low end of it arrives."""
    kinds = claps(out)
    n = int(seconds * RATE)
    near, back = np.zeros((n, 2)), np.zeros((n, 2))
    for who in range(people):
        kind = kinds[who % len(kinds)]
        # Hands of another size: the same clap, slower or faster.
        size = rng.uniform(0.75, 1.3)
        grid = np.arange(0, len(kind) - 1, size)
        hand = np.interp(grid, np.arange(len(kind)), kind)
        # A whole number of claps goes round the loop, so that nobody stumbles at its end.
        beats = max(1, round(seconds / rng.uniform(0.27, 0.46)))
        phase, loud = rng.uniform(0, 1), rng.lognormal(0, 0.35)
        pan = rng.uniform(0.15, 0.85) if stereo else 0.5
        away = rng.uniform() < far
        for beat in range(beats):
            at = (beat + phase + rng.normal(0, 0.06)) / beats * n
            one = hand * loud * rng.uniform(0.7, 1.0) * (0.55 if away else 1.0)
            side = back if away else near
            for channel, gain in enumerate((np.cos(pan * np.pi / 2), np.sin(pan * np.pi / 2))):
                add(side[:, channel], at, one * gain)
    # The back of the house: duller, and with the room round it.
    hall = np.zeros((n, 2))
    tail = np.arange(int(0.9 * RATE)) / RATE
    for channel in range(2):
        room = rng.standard_normal(len(tail)) * np.exp(-tail / 0.22)
        room /= np.sqrt((room**2).sum())
        padded = np.zeros(n)
        padded[: len(room)] = room
        for source, wet in ((near, 0.35), (back, 0.8)):
            spectrum = np.fft.rfft(source[:, channel]) * np.fft.rfft(padded)
            hall[:, channel] += wet * np.fft.irfft(spectrum, n)
    x = near + shape(back, band(60, 1400, 1)) + shape(hall, band(90, 2600, 1))
    # Gloves: there is no snap in it.
    x = shape(x, band(70, 2600, 1))
    return x if stereo else x.mean(axis=1, keepdims=True)


# --- The waltz ---------------------------------------------------------------------------

# Seconds a beat takes: the piano of the Hotel dances at this pace (`play` in its `descent`).
BEAT = 0.62
# Written for this game: sixteen bars in F, one line a bar. The bass on one, the chord on two and
# three, and the tune as (beat in the bar, length in beats, note).
WALTZ = [
    ("F2", "A3 C4 F4", [(0, 2, "A4"), (2, 1, "C5")]),
    ("C2", "A3 C4 F4", [(0, 1, "D5"), (1, 1, "C5"), (2, 1, "G#4")]),
    ("D2", "A3 D4 F4", [(0, 3, "A4")]),
    ("A2", "A3 D4 F4", [(1, 1, "F4"), (2, 1, "E4")]),
    ("G2", "Bb3 D4 G4", [(0, 2, "D5"), (2, 1, "Bb4")]),
    ("D2", "Bb3 D4 G4", [(0, 1.5, "A4"), (1.5, 1.5, "G4")]),
    ("C2", "Bb3 C4 E4", [(0, 2, "E5"), (2, 1, "C#5")]),
    ("G2", "Bb3 C4 E4", [(0, 1, "D5"), (1, 2, "G4")]),
    ("F2", "A3 C4 F4", [(0, 2, "C5"), (2, 1, "F5")]),
    ("A2", "A3 C4 F4", [(0, 1, "E5"), (1, 1, "Eb5"), (2, 1, "D5")]),
    ("Bb2", "Bb3 D4 F4", [(0, 3, "D5")]),
    ("B2", "Ab3 D4 F4", [(0, 1, "F5"), (1, 1, "D5"), (2, 1, "B4")]),
    ("C3", "A3 C4 F4", [(0, 2, "C5"), (2, 1, "A4")]),
    ("C2", "Bb3 C4 E4", [(0, 1, "G4"), (1, 1, "Bb4"), (2, 1, "E4")]),
    ("F2", "A3 C4 F4", [(0, 3, "F4")]),
    ("C2", "G3 Bb3 E4", [(1, 0.5, "G4"), (1.5, 0.5, "G#4"), (2, 1, "Bb4")]),
]
STEPS = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def pitch(name):
    step = STEPS[name[0]] + name.count("#") - name[1:].count("b")
    return 440 * 2 ** ((step + 12 * (int(name[-1]) + 1) - 69) / 12)


def string(rng, f, seconds, hard=0.5):
    """One note of a piano: a few strings slightly out of tune with each other, whose overtones are
    a little sharp and die the sooner the higher they are, and the knock of the hammer."""
    t = np.arange(int(seconds * RATE)) / RATE
    x = np.zeros(len(t))
    long = 3.2 * (220 / f) ** 0.45
    for k in range(1, 28):
        over = k * f * np.sqrt(1 + 0.00035 * k * k)
        if over > 9000:
            break
        loud = np.sin(np.pi * k / 7.6) / k ** (1.55 - 0.5 * hard)
        for cents in (-1.6, 0.4, 1.9):
            phase = rng.uniform(0, 2 * np.pi)
            tone = np.sin(2 * np.pi * over * 2 ** (cents / 1200) * t + phase)
            # Fast at first and then slowly, as a real one does.
            fall = 0.7 * np.exp(-t / (0.22 * long / k**0.6)) + 0.3 * np.exp(-t / (long / k**0.6))
            x += loud * tone * fall / 3
    knock = rng.standard_normal(len(t)) * np.exp(-t / 0.006)
    x += 0.10 * hard * knock
    return x * np.minimum(1, t / 0.002)


def held(rng, name, beats, hard, ring=0.35):
    """A note held for `beats`, and damped."""
    x = string(rng, pitch(name), beats * BEAT + ring, hard)
    off = int(beats * BEAT * RATE)
    x[off:] *= np.cos(np.linspace(0, np.pi / 2, len(x) - off)) ** 2
    return x


def play(rng, circle, bars, tune=1.0):
    for bar, (bass, chord, melody) in enumerate(bars):
        # The one comes in time, the two a little early, as it was danced.
        for beat, early, names, gain in (
            (0, 0.0, [bass], 0.75),
            (1, 0.03, chord.split(), 0.26),
            (2, 0.0, chord.split(), 0.22),
        ):
            at = ((bar * 3 + beat) * BEAT - early) * RATE
            for name in names:
                add(circle, at, gain * held(rng, name, 1.2 if beat == 0 else 0.5, 0.35))
        for beat, long, name in melody:
            at = (bar * 3 + beat) * BEAT * RATE + rng.normal(0, 0.006) * RATE
            add(circle, at, tune * held(rng, name, long, 0.7))
            # The octave over it, softly.
            octave = name[:-1] + str(int(name[-1]) + 1)
            add(circle, at, 0.28 * tune * held(rng, octave, long, 0.4))


def waltz(rng):
    """The whole of it from a gramophone: only the middle comes out of the horn, the record is not
    quite round and has been played often."""
    n = round(len(WALTZ) * 3 * BEAT * RATE)
    x = np.zeros(n)
    play(rng, x, WALTZ)
    # 78 turns a minute, as near as goes round the loop.
    turns = round(n / RATE * 78 / 60)
    angle = 2 * np.pi * turns * np.arange(n) / n
    drift = 0.0009 * RATE * np.sin(angle) + 0.0022 * RATE * np.sin(angle * 5 / turns)
    index = np.arange(n) + drift
    low = np.floor(index).astype(int)
    part = index - low
    x = x[low % n] * (1 - part) + x[(low + 1) % n] * part
    x = shape(x, lambda f: band(320, 2700)(f) * (1 + 1.2 * np.exp(-(((f - 950) / 330) ** 2))))
    x /= np.abs(x).max()
    x = np.tanh(1.7 * x)
    # The scratch that comes round with every turn.
    noise = shape(rng.standard_normal(n), band(700, 3600, 1)) * 0.012 * (1 + 0.5 * np.sin(angle))
    dust = shape(crackle(rng, n / RATE, 6, 0.5), band(400, 4200, 1)) * 0.35
    scratch = np.zeros(n)
    for turn in range(turns):
        t = np.arange(int(0.012 * RATE)) / RATE
        add(scratch, turn / turns * n, 0.05 * rng.standard_normal(len(t)) * np.exp(-t / 0.002))
    return x * 0.9 + noise + dust + scratch


def shot(x, seconds):
    """Cut to `seconds` and let go."""
    x = x[: int(seconds * RATE)].copy()
    off = int(0.3 * len(x))
    x[-off:] *= np.cos(np.linspace(0, np.pi / 2, off)) ** 2
    return x


def piano_waltz(rng):
    """The first two bars, by the piano itself on its own feet, and a last chord."""
    x = np.zeros(int(9 * RATE))
    play(rng, x, WALTZ[:2])
    for name, gain in (("F1", 0.8), ("F2", 0.6), ("A3", 0.35), ("C4", 0.35), ("F4", 0.6), ("A4", 0.8)):
        add(x, 6 * BEAT * RATE, gain * string(rng, pitch(name), 2.2, 0.6))
    return shot(x, 6 * BEAT + 1.9)


def piano_note(rng):
    """The one red key, down in the bass."""
    x = string(rng, pitch("D2"), 3.6, 0.75) + 0.4 * string(rng, pitch("D1"), 3.6, 0.5)
    return shot(x, 3.4)


def main():
    out = sys.argv[1]
    column = lambda x: x if x.ndim == 2 else x[:, None]
    rng = lambda seed: np.random.default_rng(seed)
    made = {
        "amb_film": (film(out, rng(1936)), -28.0, True),
        "loop_gate": (column(gate(rng(1942))), -24.0, True),
        "loop_gloves": (clapping(out, rng(1937), 6, 6, 0.0, False), -26.0, True),
        "loop_applause": (clapping(out, rng(1938), 95, 9, 0.6, True), -23.0, True),
        "loop_waltz": (column(waltz(rng(1939))), -24.0, True),
        "piano_waltz": (column(piano_waltz(rng(1940))), -21.0, False),
        "piano_note": (column(piano_note(rng(1941))), -21.0, False),
    }
    assert list(made) == MADE
    report = {}
    for name, (x, target, loop) in made.items():
        y, loud = level(x, RATE, target, loop)
        path = os.path.join(out, f"{name}.flac")
        encode(y, RATE, path)
        entry = dict(
            seconds=round(len(y) / RATE, 3),
            channels=y.shape[1],
            loudness=round(integrated(y, RATE) if loop else momentary_max(y, RATE), 1),
            peak=round(db(np.abs(y).max()), 1),
            centroid=round(centroid(y, RATE)),
            bytes=os.path.getsize(path),
        )
        if loop:
            entry["seam"] = round(seam(y, RATE)["jump_over_typical"], 2)
        report[name] = entry
        kind = "loop, " if loop else ""
        print(f"| `{name}.flac` | {kind}{entry['seconds']:g} | {loud:.1f} LUFS | {entry['peak']} dBFS |")
    if len(sys.argv) > 2:
        with open(sys.argv[2], "w") as f:
            json.dump(report, f, indent=1)


if __name__ == "__main__":
    main()
