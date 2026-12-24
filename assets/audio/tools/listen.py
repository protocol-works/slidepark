"""Mixes and measures what a run was heard to do, for whoever cannot listen to it.

    SOUND_TAPES=DIR cargo test --lib whole_story -- --ignored
    python3 <this file> DIR/story.tape [--wav OUT_DIR] [--from SECONDS --to SECONDS] [SCENE ...]

Needs NumPy and the `flac` program. Reads a tape (`src/audio/tape.rs`), mixes its scenes as the game does (`src/audio/out.rs`:
panning, the master level and the compressor, but not the narrator, nor the way everything makes way for them), and
prints for each: how long it is, how loud (LUFS, gated), the loudest 0.4 s and when, the peak before and after the
compressor, the largest step up from one tenth of a second to the next and when, how much of it is next to silent, and
the longest stretch of that. With --wav each scene, or the part of it from FROM to TO, is written to OUT_DIR.

SCENE is a name as it stands in the tape, with @N for the Nth time it comes. With --join they are taken as one, so that
the change from one to the next is heard and measured too.
"""

import argparse
import subprocess
import wave
from pathlib import Path

import numpy as np

RATE, FPS = 44100, 60
AUDIO = Path(__file__).resolve().parent.parent
MASTER = 10 ** (-4 / 20)
FOLLOW = 0.12
QUIET = -55.0
decoded = {}


def sound(name):
    """A file of the game as (frames, channels), and its rate."""
    if name not in decoded:
        path = str(AUDIO / f"{name}.flac")
        raw = subprocess.run(["flac", "-d", "-s", "-c", path], check=True, capture_output=True).stdout
        rate, channels = int.from_bytes(raw[24:28], "little"), int.from_bytes(raw[22:24], "little")
        data = raw[raw.index(b"data") + 8:]
        pcm = np.frombuffer(data[: len(data) // 2 * 2], "<i2").reshape(-1, channels)
        decoded[name] = (pcm / 32768, rate)
    return decoded[name]


def scenes(path):
    """The scenes of a tape: name, and its frames as (beds, loops, cues)."""
    now, frame = None, None
    with open(path) as tape:
        for text in tape:
            kind, *rest = text.split()
            if kind == "S":
                if now:
                    yield now
                now = (rest[0], [])
            elif kind == "F":
                frame = ({}, {}, [], [])
                now[1].append(frame)
            elif kind == "B":
                frame[0][rest[0]] = float(rest[1])
            elif kind == "L":
                frame[1][(rest[0], rest[1])] = tuple(map(float, rest[2:]))
            elif kind == "C":
                frame[2].append((rest[0], *map(float, rest[1:])))
            elif kind == "N":
                frame[3].append(rest[0])
    if now:
        yield now


def panned(x, pan):
    """As the mixer does it: `x` is (n, channels), and `pan` a number or one for each frame."""
    if x.shape[1] == 1:
        x = np.repeat(x, 2, axis=1)
    p = (np.asarray(pan) + 1) / 2
    return x * np.stack(np.broadcast_arrays(np.sqrt(2 * (1 - p)), np.sqrt(2 * p)), axis=-1)


def followed(level):
    """A level for each frame of the game as one for each sample, following as fast as the mixer does."""
    k = max(1, round(FOLLOW * FPS))
    smooth = np.convolve(np.concatenate([np.full(k - 1, level[0]), level]), np.ones(k) / k, "valid")
    n = len(level) * RATE // FPS
    return np.interp(np.arange(n) * FPS / RATE, np.arange(len(level)), smooth)


def looped(name, gain, pan, rate):
    data, own = sound(name)
    at = np.cumsum(followed(rate)) * own / RATE
    low = at.astype(np.int64)
    part = (at - low)[:, None]
    n = len(data)
    x = data[low % n] * (1 - part) + data[(low + 1) % n] * part
    return panned(x, followed(pan)) * followed(gain)[:, None]


def mix(frames):
    n = len(frames)
    out = np.zeros((n * RATE // FPS, 2))
    for name in sorted({name for frame in frames for name in frame[0]}):
        gain = np.array([frame[0].get(name, 0.0) for frame in frames])
        out += looped(name, gain, np.zeros(n), np.ones(n))
    for key in sorted({key for frame in frames for key in frame[1]}):
        levels = np.array([frame[1].get(key, (0.0, 0.0, 1.0)) for frame in frames])
        out += looped(key[1], *levels.T)
    for k, frame in enumerate(frames):
        for name, gain, pan, rate in frame[2]:
            data, own = sound(name)
            at = np.arange(int(len(data) * RATE / own / rate)) * rate * own / RATE
            x = np.stack([np.interp(at, np.arange(len(data)), side) for side in data.T], axis=1)
            start = k * RATE // FPS
            x = panned(x, pan)[: len(out) - start] * gain
            out[start : start + len(x)] += x
    return out * MASTER


def compressed(x, threshold=-12.0, ratio=6.0, attack=0.005, release=0.15, block=16):
    """The compressor of the main track, a third of a millisecond at a time."""
    n = len(x) // block * block
    over = np.abs(x[:n]).reshape(-1, block, 2).max(axis=1)
    over = np.maximum(20 * np.log10(np.maximum(over, 1e-9)) - threshold, 0)
    if not over.any():
        return x
    up, down = (np.exp(-block / RATE / t) for t in (attack, release))
    gain = np.empty_like(over)
    for side in range(2):
        held, line = 0.0, over[:, side].tolist()
        for k, now in enumerate(line):
            held = now + (down if held > now else up) * (held - now)
            line[k] = held
        gain[:, side] = line
    gain = 10 ** (gain * (1 / ratio - 1) / 20)
    out = x.copy()
    out[:n] *= np.repeat(gain, block, axis=0)
    return out


def weighted(x):
    """As loud as BS.1770 takes it to be."""
    f = np.fft.rfftfreq(len(x), 1 / RATE)
    z = np.exp(-2j * np.pi * np.minimum(f, 23999) / 48000)
    shelf = (1.53512485958697 - 2.69169618940638 * z + 1.19839281085285 * z**2) / (
        1 - 1.69065929318241 * z + 0.73248077421585 * z**2)
    high = (1 - 2 * z + z**2) / (1 - 1.99004745483398 * z + 0.99007225036621 * z**2)
    return np.fft.irfft(np.fft.rfft(x, axis=0) * np.abs(shelf * high)[:, None], len(x), axis=0)


def over(x, seconds, hop=0.1):
    """Loudness of every `seconds` of the weighted `x`, one for each `hop`."""
    power = np.concatenate([[0], np.cumsum((x**2).sum(axis=1))])
    long, step = int(seconds * RATE), int(hop * RATE)
    starts = np.arange(0, max(len(x) - long, 1), step)
    ends = np.minimum(starts + long, len(x))
    return -0.691 + 10 * np.log10((power[ends] - power[starts]) / (ends - starts) + 1e-12)


def db(x):
    return 20 * np.log10(max(np.abs(x).max(), 1e-9))


def measure(name, frames, raw, x):
    heard = weighted(x)
    blocks = over(heard, 0.4)
    loud = blocks[blocks > -70]
    if len(loud):
        mean = lambda b: 10 * np.log10((10 ** (b / 10)).mean())
        loud = loud[loud > mean(loud) - 10]
        whole = mean(loud)
    else:
        whole = -99.0
    tenths = np.maximum(over(heard, 0.1), -60)
    steps = np.diff(tenths)
    second = over(heard, 1.0)
    quiet, run, most, when = second < QUIET, 0, 0, 0
    for k, q in enumerate(quiet):
        run = run + 1 if q else 0
        if run > most:
            most, when = run, k - run + 1
    jump = int(steps.argmax()) if len(steps) else 0
    print(f"{name:34} {len(x) / RATE:6.1f} s {whole:6.1f} LUFS  loudest {blocks.max():6.1f} at {blocks.argmax() / 10:5.1f}"
          f"  peak {db(raw):5.1f} / {db(x):5.1f} dBFS  step {steps.max() if len(steps) else 0:4.1f} dB at {jump / 10:5.1f}"
          f" to {tenths[jump + 1] if len(steps) else 0:5.1f}  quiet {quiet.mean() * 100:3.0f} %, {most / 10:4.1f} s at {when / 10:5.1f}")
    return blocks


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("tape")
    args.add_argument("scene", nargs="*")
    args.add_argument("--wav")
    args.add_argument("--from", dest="start", type=float, default=0.0)
    args.add_argument("--to", type=float)
    args.add_argument("--curve", action="store_true", help="print the loudness second by second, and what starts")
    args.add_argument("--join", action="store_true", help="take the scenes as one")
    args.add_argument("--name", help="what the file is called")
    args = args.parse_intermixed_args()
    chosen, seen = [], {}
    for name, frames in scenes(args.tape):
        seen[name] = seen.get(name, 0) + 1
        own = f"{name}@{seen[name]}"
        if not args.scene or name in args.scene or own in args.scene:
            chosen.append((own, frames))
    if args.join and chosen:
        chosen = [("+".join(own for own, _ in chosen), [frame for _, frames in chosen for frame in frames])]
    for own, frames in chosen:
        frames = frames[int(args.start * FPS) : int(args.to * FPS) if args.to else None]
        if len(frames) < 30:
            continue
        raw = mix(frames)
        x = compressed(raw)
        blocks = measure(own, frames, raw, x)
        if args.curve:
            for s in range(0, len(blocks), 10):
                part = frames[s * 6 : s * 6 + 60]
                cues = " ".join(f"{c[0]}:{c[1]:.2f}" for f in part for c in f[2] if c[1] > 0.02)
                called = " ".join(n for f in part for n in f[3])
                print(f"  {args.start + s / 10:5.0f} s {blocks[s : s + 10].max():6.1f}  {cues}  <{called}>")
        if args.wav:
            path = Path(args.wav) / f"{args.name or own.replace('@1', '')}.wav"
            path.parent.mkdir(parents=True, exist_ok=True)
            fade = min(RATE // 2, len(x) // 4)
            x[:fade] *= np.linspace(0, 1, fade)[:, None]
            x[-fade:] *= np.linspace(1, 0, fade)[:, None]
            with wave.open(str(path), "wb") as w:
                w.setnchannels(2)
                w.setsampwidth(2)
                w.setframerate(RATE)
                w.writeframes((np.clip(x, -1, 1) * 32767).astype("<i2").tobytes())


main()
