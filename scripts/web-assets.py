#!/usr/bin/env python3
"""Copies the files the game reads into a web build, smaller where that is lossless or transparent.

usage: scripts/web-assets.py OUT_DIR

Reads web/files.txt (written by `cargo run --release -- --export-web web`), takes each file
from web/ (the shipped bakes) or assets/, and writes it under OUT_DIR/assets/ with
OUT_DIR/assets/manifest.txt listing `group<TAB>path<TAB>url<TAB>bytes` for the page's
downloader.
- PNG images become lossless WebP when `cwebp` is installed and the result is smaller: the pixels
  the game decodes are the same.
- FLAC audio becomes Ogg Vorbis when `oggenc` or `ffmpeg` (with `libvorbis` or `vorbis`) is
  installed and the result is smaller (set `SLIDEPARK_WEB_AUDIO=flac` to keep FLAC).
- Optional KTX2 GPU-compressed textures: set `SLIDEPARK_WEB_KTX2=1` with `toktx` installed to
  transcode non-height textures into ASTC 4x4 + Zstd KTX2 (`relic` `ktx2` feature required).
- JPEG photographs are copied as they are unless KTX2 transcoding is enabled.
A converted file is reused while it is newer than its source.
"""

import os
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def entries():
    for number, line in enumerate((ROOT / "web" / "files.txt").read_text().splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        group, path = line.split("\t")
        source = ROOT / ("web" if path.startswith("bake/") else "assets") / path
        if not source.is_file():
            sys.exit(f"web-assets: web/files.txt line {number}: {source} is missing; "
                     "run `cargo run --release -- --export-web web`")
        yield group, path, source


def detect_vorbis_encoder():
    """Returns a command builder `(src, dst) -> list[str]` for Ogg Vorbis, or None."""
    if os.environ.get("SLIDEPARK_WEB_AUDIO", "").lower() == "flac":
        return None
    if oggenc := shutil.which("oggenc"):
        return ("oggenc", lambda src, dst: [oggenc, "-Q", "-q", "5", "-o", str(dst), str(src)])
    if ffmpeg := shutil.which("ffmpeg"):
        out = subprocess.run(
            [ffmpeg, "-hide_banner", "-encoders"],
            capture_output=True, text=True, check=False,
        ).stdout
        if " libvorbis " in out:
            return (
                "ffmpeg (libvorbis)",
                lambda src, dst: [
                    ffmpeg, "-y", "-v", "error", "-i", str(src),
                    "-c:a", "libvorbis", "-q:a", "5", str(dst),
                ],
            )
        if " vorbis " in out:
            return (
                "ffmpeg (vorbis)",
                lambda src, dst: [
                    ffmpeg, "-y", "-v", "error", "-i", str(src),
                    "-strict", "-2", "-c:a", "vorbis", "-ac", "2", "-q:a", "5", str(dst),
                ],
            )
    return None


def ktx2_eligible(path: str) -> bool:
    """Whether `path` can be transcoded to GPU-compressed KTX2 without breaking CPU pipelines."""
    lower = path.lower()
    if lower.startswith("bake/") or not lower.endswith((".png", ".jpg", ".jpeg")):
        return False
    stem = Path(lower).stem
    # `_height` and `_normalgl` are decoded on the CPU to derive normal/relief maps.
    return not (stem.endswith("_height") or stem.endswith("_normalgl"))


def is_linear_data_texture(path: str) -> bool:
    stem = Path(path.lower()).stem
    return stem.endswith(("_normal", "_roughness", "_ao", "_height"))


def place(path, source, out, cwebp, vorbis, toktx):
    """Writes one file under `out`, returning its url relative to `out`."""
    suffix = source.suffix.lower()
    if toktx and ktx2_eligible(path):
        url = str(Path(path).with_suffix(".ktx2"))
        target = out / url
        if not (target.is_file() and target.stat().st_mtime >= source.stat().st_mtime):
            target.parent.mkdir(parents=True, exist_ok=True)
            oetf = "linear" if is_linear_data_texture(path) else "srgb"
            subprocess.run(
                [toktx, "--t2", "--encode", "astc", "--astc_blk_d", "4x4",
                 "--zcmp", "18", "--genmipmap", "--assign_oetf", oetf,
                 str(target), str(source)],
                check=True,
            )
        return url
    if vorbis and suffix == ".flac":
        url = str(Path(path).with_suffix(".ogg"))
        target = out / url
        if not (target.is_file() and target.stat().st_mtime >= source.stat().st_mtime):
            target.parent.mkdir(parents=True, exist_ok=True)
            subprocess.run(vorbis[1](source, target), check=True)
        if target.stat().st_size < source.stat().st_size:
            return url
        target.unlink()
    if cwebp and suffix == ".png":
        url = str(Path(path).with_suffix(".webp"))
        target = out / url
        if not (target.is_file() and target.stat().st_mtime >= source.stat().st_mtime):
            target.parent.mkdir(parents=True, exist_ok=True)
            subprocess.run([cwebp, "-quiet", "-lossless", "-exact", "-z", "6", "-mt",
                            str(source), "-o", str(target)], check=True)
        if target.stat().st_size < source.stat().st_size:
            return url
        target.unlink()
    target = out / path
    if not (target.is_file() and target.stat().st_mtime >= source.stat().st_mtime
            and target.stat().st_size == source.stat().st_size):
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, target)
    return path


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = Path(sys.argv[1]) / "assets"
    out.mkdir(parents=True, exist_ok=True)
    cwebp = shutil.which("cwebp")
    if not cwebp:
        print("web-assets: cwebp not found; PNG files are copied as they are "
              "(install the `webp` package for a smaller download)", file=sys.stderr)
    vorbis = detect_vorbis_encoder()
    if not vorbis and os.environ.get("SLIDEPARK_WEB_AUDIO", "").lower() != "flac":
        print("web-assets: oggenc/ffmpeg not found; FLAC files are copied as they are",
              file=sys.stderr)
    toktx = shutil.which("toktx") if os.environ.get("SLIDEPARK_WEB_KTX2") == "1" else None
    if os.environ.get("SLIDEPARK_WEB_KTX2") == "1" and not toktx:
        print("web-assets: SLIDEPARK_WEB_KTX2=1 set but toktx not found; skipping KTX2",
              file=sys.stderr)
    files = list(entries())
    with ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as pool:
        urls = list(pool.map(lambda f: place(f[1], f[2], out, cwebp, vorbis, toktx), files))
    lines = ["# group\tpath\turl\tbytes"]
    total = 0
    by_kind = {}
    for (group, path, source), url in zip(files, urls):
        size = (out / url).stat().st_size
        total += size
        kind = Path(url).suffix.lstrip(".")
        by_kind[kind] = by_kind.get(kind, 0) + size
        lines.append(f"{group}\t{path}\t{url}\t{size}")
    (out / "manifest.txt").write_text("\n".join(lines) + "\n")
    # Drop files from earlier builds that the game no longer reads.
    keep = {out / url for url in urls} | {out / "manifest.txt"}
    for file in out.rglob("*"):
        if file.is_file() and file not in keep:
            file.unlink()
    parts = ", ".join(f"{kind} {size / 1e6:.1f} MB" for kind, size in sorted(by_kind.items()))
    print(f"web-assets: {len(files)} files, {total / 1e6:.1f} MB ({parts})")


if __name__ == "__main__":
    main()
