#!/usr/bin/env python3
"""Pre-bakes offline procedural VR lookup textures on Mac into git-ignored `cache/vr-bake/` and
stages them into `OUT_DIR/assets/vr/` before `quest/transcode_astc.py` compresses them to ASTC KTX2.

Also stages the second light of the rooms that have a 1936 (`quest/light/`, written by the example
`film_light`) beside the shipped bakes, and lists it in `OUT_DIR/assets/manifest.txt`.

usage: quest/bake_vr.py OUT_DIR
"""

import hashlib
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BAKE_SRC = ROOT / "src" / "vr" / "bake.rs"
CACHE_DIR = ROOT / "cache" / "vr-bake"
SECOND_LIGHT = ROOT / "quest" / "light"
EXPECTED = ("caustic_lut.png", "deep_end_grime.png")


def build_cargo_cmd() -> list[str]:
    cmd = ["cargo", "run", "--release", "--offline"]
    relic_dir = os.environ.get("RELIC_DIR", "").strip()
    if relic_dir:
        for crate in ("relic", "relic-rune"):
            cmd.extend(
                [
                    "--config",
                    f"patch.'https://github.com/protocol-works/relic'.{crate}.path='{relic_dir}/crates/{crate}'",
                ]
            )
    ffr_hal = ROOT / "out" / "quest" / "wgpu-hal-ffr"
    if (ffr_hal / "Cargo.toml").is_file():
        cmd.extend(["--config", f"patch.crates-io.wgpu-hal.path='{ffr_hal}'"])
    cmd.extend(["--", "--bake-vr", str(CACHE_DIR)])
    return cmd


def ensure_bakes() -> None:
    src_hash = hashlib.sha256(BAKE_SRC.read_bytes()).hexdigest()[:24]
    stamp = CACHE_DIR / ".stamp"
    if (
        stamp.is_file()
        and stamp.read_text().strip() == src_hash
        and all((CACHE_DIR / name).is_file() for name in EXPECTED)
    ):
        return
    CACHE_DIR.mkdir(parents=True, exist_ok=True)
    subprocess.run(build_cargo_cmd(), cwd=ROOT, check=True)
    stamp.write_text(src_hash + "\n")


def stage_second_light(assets: Path) -> None:
    manifest = assets / "manifest.txt"
    lines = [line for line in manifest.read_text().splitlines() if "-1936" not in line]
    for source in sorted(SECOND_LIGHT.glob("*-1936*")):
        if source.suffix == ".txt":  # what it was made of, for a test
            continue
        path = f"bake/{source.name}"
        (assets / "bake").mkdir(exist_ok=True)
        shutil.copy2(source, assets / path)
        room = source.name.split("-1936")[0]
        lines.append(f"{room}\t{path}\t{path}\t{source.stat().st_size}")
    manifest.write_text("\n".join(lines) + "\n")


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    ensure_bakes()
    dst_dir = Path(sys.argv[1]) / "assets" / "vr"
    dst_dir.mkdir(parents=True, exist_ok=True)
    for name in EXPECTED:
        shutil.copy2(CACHE_DIR / name, dst_dir / name)
    stage_second_light(dst_dir.parent)


if __name__ == "__main__":
    main()
