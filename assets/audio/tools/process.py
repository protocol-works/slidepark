"""Picks among the generated candidates by analysis, then trims, loops, levels and encodes them.

    .venv/bin/python <this file> RAW_DIR OUT_DIR REPORT.json [NAME ...]

RAW_DIR holds generate.py's <name>__<seed>.wav files. OUT_DIR receives the game's FLAC files
(assets/audio). Nobody listens: every choice here is made from measurements, and the report
records them (chosen seed, loudness, peak, loop seam continuity). With names it makes only those and
prints their rows for SOURCES.md; without, it makes all of them and writes that file.

Needs numpy, soundfile and torchaudio (all in the stable-audio-3 environment) and ffmpeg.
"""

import json
import math
import os
import subprocess
import sys
import tempfile

import numpy as np
import soundfile
import torch
import torchaudio.functional as AF

from sounds import MODEL, SOUNDS, TARGET

FFMPEG = "/opt/homebrew/bin/ffmpeg"
PEAK_CEILING_DB = -1.0


# --- Measurement -------------------------------------------------------------------------

def biquad_k(fs):
    """ITU-R BS.1770 K-weighting as two biquads for sample rate fs."""
    # High shelf.
    g, q, fc = 3.99984385397, 0.7071752369554193, 1681.9744509555319
    a = 10 ** (g / 40)
    w0 = 2 * math.pi * fc / fs
    alpha = math.sin(w0) / (2 * q)
    c = math.cos(w0)
    sa = 2 * math.sqrt(a) * alpha
    b_shelf = [a * ((a + 1) + (a - 1) * c + sa), -2 * a * ((a - 1) + (a + 1) * c), a * ((a + 1) + (a - 1) * c - sa)]
    a_shelf = [(a + 1) - (a - 1) * c + sa, 2 * ((a - 1) - (a + 1) * c), (a + 1) - (a - 1) * c - sa]
    # High pass.
    q, fc = 0.5003270373253953, 38.13547087613982
    w0 = 2 * math.pi * fc / fs
    alpha = math.sin(w0) / (2 * q)
    c = math.cos(w0)
    b_hp = [(1 + c) / 2, -(1 + c), (1 + c) / 2]
    a_hp = [1 + alpha, -2 * c, 1 - alpha]
    norm = lambda b, a: ([x / a[0] for x in b], [x / a[0] for x in a])
    return [norm(b_shelf, a_shelf), norm(b_hp, a_hp)]


def k_weight(x, fs):
    """x: (samples, channels) -> K-weighted copy."""
    t = torch.from_numpy(np.ascontiguousarray(x.T)).to(torch.float64)
    for b, a in biquad_k(fs):
        t = AF.lfilter(t, torch.tensor(a, dtype=torch.float64), torch.tensor(b, dtype=torch.float64), clamp=False)
    return t.numpy().T


def block_loudness(x, fs, block=0.4, hop=0.1):
    z = k_weight(x, fs) ** 2
    n, h = int(block * fs), int(hop * fs)
    if len(z) < n:
        z = np.concatenate([z, np.zeros((n - len(z), z.shape[1]))])
    out = []
    for start in range(0, len(z) - n + 1, h):
        power = z[start:start + n].mean(axis=0).sum()
        out.append(-0.691 + 10 * math.log10(max(power, 1e-12)))
    return np.array(out)


def integrated(x, fs):
    """Gated integrated loudness, LUFS (BS.1770-4)."""
    blocks = block_loudness(x, fs)
    gated = blocks[blocks > -70]
    if len(gated) == 0:
        return -70.0
    power = lambda l: np.mean(10 ** ((l + 0.691) / 10))
    relative = -0.691 + 10 * math.log10(power(gated)) - 10
    gated = gated[gated > relative]
    return -0.691 + 10 * math.log10(power(gated))


def momentary_max(x, fs):
    return float(block_loudness(x, fs).max())


def db(v):
    return 20 * math.log10(max(float(v), 1e-9))


def envelope(x, fs, frame=0.01):
    m = x.mean(axis=1) if x.ndim == 2 else x
    n = max(1, int(frame * fs))
    k = len(m) // n
    e = np.sqrt((m[: k * n].reshape(k, n) ** 2).mean(axis=1) + 1e-12)
    return 20 * np.log10(e)


def onsets(env, rise=9.0, floor=-45.0, gap=8):
    """Frames where the 10 ms envelope jumps `rise` dB above the previous 50 ms minimum."""
    out = []
    for i in range(5, len(env)):
        if env[i] > floor and env[i] - env[i - 5:i].min() > rise:
            if not out or i - out[-1] > gap:
                out.append(i)
    return out


def centroid(x, fs):
    m = x.mean(axis=1) if x.ndim == 2 else x
    spec = np.abs(np.fft.rfft(m * np.hanning(len(m))))
    freqs = np.fft.rfftfreq(len(m), 1 / fs)
    return float((spec * freqs).sum() / max(spec.sum(), 1e-9))


def analyse(x, fs):
    env = envelope(x, fs)
    peak = db(np.abs(x).max())
    active = env > peak - 40
    first = int(np.argmax(active)) if active.any() else 0
    last = len(env) - int(np.argmax(active[::-1])) if active.any() else len(env)
    steady = envelope(x, fs, 0.1)
    return dict(
        seconds=len(x) / fs,
        rms_db=db(np.sqrt((x ** 2).mean())),
        peak_db=peak,
        crest_db=peak - db(np.sqrt((x ** 2).mean())),
        lead_s=first * 0.01,
        tail_s=(len(env) - last) * 0.01,
        onsets=len(onsets(env)),
        centroid_hz=centroid(x, fs),
        steady_std_db=float(np.std(steady[steady > steady.max() - 50])) if len(steady) else 0.0,
        clipped=float((np.abs(x) >= 0.999).mean()),
    )


# --- Choosing ----------------------------------------------------------------------------

def score(spec, a):
    """Higher is better. Measurements only: steady loops, clear single-event one-shots."""
    if a["peak_db"] < -40:
        return -1e9  # near silence
    if a["clipped"] > 0.002 or (a["centroid_hz"] > 7500 and a["rms_db"] > -18):
        return -1e9  # the model's failure mode: clipped broadband noise
    if spec["kind"] in ("bed", "loop"):
        # Steady texture, no sudden spikes standing out of the bed.
        return -a["steady_std_db"] - 0.4 * max(0.0, a["crest_db"] - 20) + 0.05 * a["rms_db"]
    target = 1 if spec["max_len"] and spec["max_len"] < 1.6 else 2
    return (
        min(a["crest_db"], 30)
        - 3 * abs(a["onsets"] - target)
        - 8 * a["lead_s"]
        + 0.1 * a["rms_db"]
    )


# --- Shaping -----------------------------------------------------------------------------

def fade(n, kind="out"):
    t = np.linspace(0, 1, n)
    curve = np.cos(t * math.pi / 2) ** 2 if kind == "out" else np.sin(t * math.pi / 2) ** 2
    return curve[:, None]


def to_channels(x, mono):
    if mono and x.shape[1] > 1:
        return x.mean(axis=1, keepdims=True)
    return x


def shape_shot(x, fs, max_len):
    env = envelope(x, fs)
    peak = env.max()
    active = np.where(env > peak - 38)[0]
    start = max(0, int(active[0] * 0.01 * fs) - int(0.004 * fs)) if len(active) else 0
    end_env = int(active[-1] * 0.01 * fs) + int(0.06 * fs) if len(active) else len(x)
    end = min(len(x), end_env, start + int((max_len or 99) * fs))
    y = x[start:end].copy()
    n_in = min(int(0.003 * fs), len(y))
    y[:n_in] *= fade(n_in, "in")
    n_out = max(int(0.05 * fs), int(len(y) * 0.25))
    n_out = min(n_out, len(y))
    y[-n_out:] *= fade(n_out, "out")
    return y


def steady_start(x, fs, total, block=0.25, prefer=1.0):
    """Start of a `total`-sample window that avoids the model's fade-in and fade-out: every
    quarter second inside stays within 8 dB of the clip's median level. Prefers the earliest
    such window starting after `prefer` seconds."""
    m = x.mean(axis=1)
    n = int(block * fs)
    env = np.array([db(np.sqrt((m[i:i + n] ** 2).mean())) for i in range(0, len(m) - n + 1, n)])
    good = env > np.median(env) - 8
    need = int(math.ceil(total / n))
    candidates = range(0, len(env) - need + 1)
    starts = [b for b in candidates if good[b:b + need].all()]
    if not starts:
        # No stretch is steady throughout: take the one whose quietest moment is loudest.
        best = max(candidates, key=lambda b: env[b:b + need].min(), default=None)
        return None if best is None else best * n
    later = [b for b in starts if b * block >= prefer]
    return (later or starts)[0] * n


def make_loop(x, fs, seconds, cross=1.5):
    """A seamless loop of `seconds`: the end crossfades into the start (equal power), cut from
    a steady stretch of the clip."""
    total = int((seconds + cross) * fs)
    start = steady_start(x, fs, total)
    if start is None:
        print(f"  no steady {seconds + cross:.1f} s stretch; using the middle")
        start = max(0, (len(x) - total) // 2)
    a = x[start:start + total]
    n, c = int(seconds * fs), int(cross * fs)
    y = a[:n].copy()
    t = np.linspace(0, 1, c)[:, None]
    y[:c] = a[:c] * np.sin(t * math.pi / 2) + a[n:n + c] * np.cos(t * math.pi / 2)
    return y


def slice_steps(x, fs, keep):
    """Single footsteps cut out of a recording of several: (score, clip) pairs."""
    env = envelope(x, fs)
    hits = onsets(env, rise=10.0, floor=env.max() - 30, gap=30)
    out = []
    for i, frame in enumerate(hits):
        start = max(0, int(frame * 0.01 * fs) - int(0.006 * fs))
        nxt = int(hits[i + 1] * 0.01 * fs) if i + 1 < len(hits) else len(x)
        end = min(nxt - int(0.01 * fs), start + int(0.5 * fs))
        if end - start < int(0.2 * fs):
            continue
        clip = x[start:end].copy()
        before = x[max(0, start - int(0.05 * fs)):start]
        isolation = db(np.abs(clip).max()) - (db(np.sqrt((before ** 2).mean())) if len(before) else -90)
        a = analyse(clip, fs)
        out.append((min(isolation, 40) + min(a["crest_db"], 25) + 0.2 * a["peak_db"], clip))
    return out


def resample(y, fs, rate, loop):
    """To the file's own rate. A loop is resampled as the circle it is, so that it stays closed."""
    if rate == fs:
        return y
    if loop:
        n = round(len(y) * rate / fs)
        spectrum = np.fft.rfft(y, axis=0)[: n // 2 + 1]
        return np.fft.irfft(spectrum, n, axis=0) * (n / len(y))
    t = torch.from_numpy(np.ascontiguousarray(y.T))
    return AF.resample(t, fs, rate).numpy().T


# --- Levels and encoding -----------------------------------------------------------------

def level(y, fs, target, loop):
    loud = integrated(y, fs) if loop else momentary_max(y, fs)
    gain = target - loud
    peak = db(np.abs(y).max())
    gain = min(gain, PEAK_CEILING_DB - peak)
    return y * 10 ** (gain / 20), loud + gain


def encode(y, fs, path):
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as tmp:
        soundfile.write(tmp.name, y, fs, subtype="FLOAT")
        subprocess.run(
            [FFMPEG, "-hide_banner", "-loglevel", "error", "-y", "-i", tmp.name,
             "-c:a", "flac", "-sample_fmt", "s16", "-compression_level", "12", path],
            check=True,
        )
        os.unlink(tmp.name)


def seam(y, fs):
    """How well the end of a loop meets its start."""
    n = int(0.05 * fs)
    tail, head = y[-n:], y[:n]
    rms = lambda v: db(np.sqrt((v ** 2).mean()))
    step = float(np.abs(y[0] - y[-1]).max())
    typical = float(np.abs(np.diff(y, axis=0)).mean(axis=0).max())
    return dict(
        tail_rms_db=rms(tail),
        head_rms_db=rms(head),
        rms_jump_db=abs(rms(tail) - rms(head)),
        sample_jump=step,
        typical_step=typical,
        # A click shows as a jump across the seam far above the usual sample-to-sample step.
        jump_over_typical=step / max(typical, 1e-9),
    )


def main():
    raw, out, report_path = sys.argv[1:4]
    only = set(sys.argv[4:])
    os.makedirs(out, exist_ok=True)
    report = {"model": MODEL, "files": {}}
    for spec in SOUNDS:
        if only and spec["name"] not in only:
            continue
        cands = []
        for seed in spec["seeds"]:
            path = os.path.join(raw, f"{spec['name']}__{seed}.wav")
            if not os.path.exists(path):
                print("missing", path)
                continue
            x, fs = soundfile.read(path, always_2d=True)
            cands.append((seed, x, analyse(x, fs)))
        if not cands:
            continue
        mono = spec["mono"]
        target = TARGET[spec["cat"]]
        made = []
        if spec["kind"] == "steps":
            pool = []
            for seed, x, a in cands:
                if score(dict(spec, kind="shot"), a) <= -1e8:
                    continue
                for sc, clip in slice_steps(to_channels(x, True), fs, spec["keep"]):
                    pool.append((sc, seed, clip))
            # Prefer one recording for a consistent shoe and room, if it has enough steps.
            by_seed = {}
            for sc, seed, clip in pool:
                by_seed.setdefault(seed, []).append((sc, clip))
            best_seed = max(by_seed, key=lambda s: (len(by_seed[s]) >= spec["keep"], sum(sorted((c[0] for c in by_seed[s]), reverse=True)[: spec["keep"]])))
            chosen = sorted(by_seed[best_seed], key=lambda c: -c[0])[: spec["keep"]]
            if len(chosen) < spec["keep"]:
                rest = sorted([p for p in pool if p[1] != best_seed], key=lambda c: -c[0])
                chosen += [(p[0], p[2]) for p in rest[: spec["keep"] - len(chosen)]]
            for i, (sc, clip) in enumerate(chosen):
                n_out = min(len(clip), max(int(0.06 * fs), int(len(clip) * 0.4)))
                clip[-n_out:] *= fade(n_out, "out")
                made.append((f"{spec['name']}_{i + 1}", best_seed, clip, False))
        else:
            ranked = sorted(cands, key=lambda c: -score(spec, c[2]))
            usable = [c for c in ranked if score(spec, c[2]) > -1e8]
            if len(usable) < spec["keep"]:
                print(f"WARNING {spec['name']}: only {len(usable)} usable candidates")
            for i, (seed, x, a) in enumerate((usable or ranked)[: spec["keep"]]):
                x = to_channels(x, mono)
                if spec["kind"] in ("bed", "loop"):
                    cross = min(2.0, spec["loop"] * 0.25)
                    y = make_loop(x, fs, spec["loop"], cross=cross)
                    is_loop = True
                else:
                    y = shape_shot(x, fs, spec["max_len"])
                    is_loop = False
                name = spec["name"] if spec["keep"] == 1 else f"{spec['name']}_{i + 1}"
                made.append((name, seed, y, is_loop))
        for name, seed, y, is_loop in made:
            fs = 44100
            y, fs = resample(y, fs, spec["rate"], is_loop), spec["rate"]
            y, loud = level(y, fs, target, is_loop)
            path = os.path.join(out, f"{name}.flac")
            encode(y, fs, path)
            entry = dict(
                prompt=spec["prompt"],
                seed=seed,
                generated_seconds=spec["duration"],
                seconds=round(len(y) / fs, 3),
                channels=y.shape[1],
                loop=is_loop,
                loudness_lufs=round(loud, 1),
                loudness_measure="integrated" if is_loop else "momentary max",
                peak_dbfs=round(db(np.abs(y).max()), 1),
                candidates={str(s): {k: round(v, 2) for k, v in a.items()} for s, _, a in cands},
                bytes=os.path.getsize(path),
            )
            if is_loop:
                entry["seam"] = {k: round(v, 4) for k, v in seam(y, fs).items()}
            report["files"][name] = entry
            print(f"{name:22s} seed {seed}  {entry['seconds']:6.2f} s  {entry['loudness_lufs']:6.1f} LUFS  "
                  f"peak {entry['peak_dbfs']:5.1f}  {entry['bytes'] / 1024:7.0f} KiB"
                  + (f"  seam x{entry['seam']['jump_over_typical']:.1f}" if is_loop else ""))
    with open(report_path, "w") as f:
        json.dump(report, f, indent=1)
    if only:
        print("\n".join(rows(report)))
    else:
        write_sources(report, os.path.join(out, "SOURCES.md"))


def rows(report):
    """The lines of the table in SOURCES.md."""
    return [
        f"| `{name}.flac` | {e['prompt']} | {e['seed']} | {e['generated_seconds']:g} | "
        f"{'loop, ' if e['loop'] else ''}{e['seconds']:g} | {e['loudness_lufs']} LUFS | {e['peak_dbfs']} dBFS |"
        for name, e in report["files"].items()
    ]


COMPUTED = "## Computed"


def write_sources(report, path):
    lines = [
        "# Sound sources",
        "",
        "Every sound in the first table was generated locally with **Stable Audio 3 Small-SFX**",
        "(`stabilityai/stable-audio-3-small-sfx`, model id `small-sfx`, 44.1 kHz stereo), run offline",
        "on the CPU from a local checkout of Stability AI's `stable-audio-3` repository, with 8 sampling",
        "steps and the fixed seeds below. The model weights and their outputs are covered by the",
        "Stability AI Community License (see the model card); the inference code is MIT-licensed",
        "(the checkout's `LICENSE`).",
        "",
        "`tools/sounds.py` holds the prompts and seeds, `tools/generate.py` generates the candidates and",
        "`tools/process.py` picks among them by measurement (nobody listened), then trims, loops",
        "(equal-power crossfade of the end into the start), downmixes positional and one-shot sounds",
        "to mono, levels them (BS.1770 loudness per category, peaks at most -1 dBFS) and encodes",
        "16-bit FLAC with ffmpeg. Footstep variants are single steps cut from one generated walk.",
        "What belongs to the summer of 1936 is at 22.05 kHz: nothing in it is higher, and it is half",
        "the size. With names after REPORT.json only those are made, and their rows are printed.",
        "",
        "Regenerate (about 15 minutes on an Apple laptop CPU):",
        "",
        "```bash",
        "cd <stable-audio-3 checkout>",
        "HF_HUB_OFFLINE=1 .venv/bin/python <slidepark>/assets/audio/tools/generate.py RAW_DIR",
        ".venv/bin/python <slidepark>/assets/audio/tools/process.py RAW_DIR <slidepark>/assets/audio REPORT.json",
        "```",
        "",
        "| File | Prompt | Seed | Generated (s) | Final (s) | Loudness | Peak |",
        "| --- | --- | --- | --- | --- | --- | --- |",
    ]
    lines += rows(report)
    # What film.py makes is described below that, by hand.
    computed = ""
    if os.path.exists(path):
        with open(path) as f:
            _, mark, rest = f.read().partition(COMPUTED)
        computed = "\n" + mark + rest if mark else ""
    with open(path, "w") as f:
        f.write("\n".join(lines) + "\n" + computed)


if __name__ == "__main__":
    main()
