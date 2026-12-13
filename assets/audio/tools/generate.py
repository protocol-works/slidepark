"""Generates every candidate in sounds.SOUNDS with Stable Audio 3 Small-SFX, offline.

Run from the stable-audio-3 checkout's environment:

    HF_HUB_OFFLINE=1 .venv/bin/python <this file> OUT_DIR [NAME ...]

Writes OUT_DIR/<name>__<seed>.wav (44.1 kHz stereo float) and OUT_DIR/timing.json. Skips
candidates that already exist, so it can be re-run after a change to one entry.
"""

import json
import os
import sys
import time

import soundfile
import torch

from sounds import MODEL, SOUNDS


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    out = sys.argv[1]
    only = set(sys.argv[2:])
    os.makedirs(out, exist_ok=True)
    from stable_audio_3 import StableAudioModel

    t0 = time.time()
    model = StableAudioModel.from_pretrained(MODEL, device="cpu")
    rate = model.model.sample_rate
    timing = {"load_seconds": time.time() - t0, "items": {}}
    print(f"loaded {MODEL} in {timing['load_seconds']:.1f} s, {rate} Hz", flush=True)
    for spec in SOUNDS:
        if only and spec["name"] not in only:
            continue
        for seed in spec["seeds"]:
            path = os.path.join(out, f"{spec['name']}__{seed}.wav")
            if os.path.exists(path):
                continue
            t = time.time()
            with torch.no_grad():
                audio = model.generate(
                    prompt=spec["prompt"],
                    duration=spec["duration"],
                    seed=seed,
                )
            data = audio[0].cpu().numpy().T  # (samples, channels)
            soundfile.write(path, data, rate, subtype="FLOAT")
            dt = time.time() - t
            timing["items"][f"{spec['name']}__{seed}"] = dt
            print(f"{spec['name']} seed {seed}: {data.shape[0] / rate:.2f} s in {dt:.1f} s", flush=True)
    timing["total_seconds"] = time.time() - t0
    with open(os.path.join(out, "timing.json"), "w") as f:
        json.dump(timing, f, indent=1)
    print(f"done in {timing['total_seconds']:.1f} s")


if __name__ == "__main__":
    main()
