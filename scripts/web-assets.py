#!/usr/bin/env python3
"""Copies the files the game reads into a web build, smaller where that is lossless.

usage: scripts/web-assets.py OUT_DIR

Reads web/files.txt (written by `cargo run --release -- --export-web web`), takes each file
from web/ (the shipped bakes) or assets/, and writes it under OUT_DIR/assets/ with
OUT_DIR/assets/manifest.txt listing `group<TAB>path<TAB>url<TAB>bytes` for the page's
downloader. PNG images become lossless WebP when `cwebp` is installed and the result is
smaller: the pixels the game decodes are the same. JPEG photographs and FLAC sound are copied
as they are (recompressing a JPEG loses detail; the browser build decodes FLAC itself).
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


def place(path, source, out, cwebp):
    """Writes one file under `out`, returning its url relative to `out`."""
    if cwebp and source.suffix.lower() == ".png":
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
    files = list(entries())
    with ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as pool:
        urls = list(pool.map(lambda f: place(f[1], f[2], out, cwebp), files))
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
