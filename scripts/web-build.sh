#!/usr/bin/env bash
# Builds slidepark for the browser (WebGPU): a static folder holding `index.html`, `app.js`,
# `app_bg.wasm` and `assets/` that any HTTPS host (GitHub Pages) can serve as it is.
#
# usage: scripts/web-build.sh [OUT_DIR] [RUNE_WEB_BUILD_FLAGS...]
#   OUT_DIR defaults to out/web. Extra flags (`--dev`, `--opt`, `--names`) pass straight through
#   to Rune's own `scripts/web-build.sh`, taken from the pinned Rune checkout so the build recipe
#   always matches the Rune revision this repository depends on.
#
# The lighting is not baked here: web/bake/ holds the final bakes and web/files.txt the files
# the game reads, both written by `cargo run --release -- --export-web web` and committed.
#
# needs: `rustup target add wasm32-unknown-unknown`, the `wasm-bindgen-cli` version in
# Cargo.lock, Python 3.11+ (`python3`, or a `python3.11`..`python3.14` on PATH), and
# optionally `cwebp` (the `webp` package) for a smaller download.
#
# Serve the result with any static server, for example:
#   python3 -m http.server 8000 --bind 127.0.0.1 -d out/web
set -euo pipefail

cd "$(dirname "$0")/.."
root=$PWD
package=slidepark

out=out/web
if [ $# -gt 0 ] && [ "${1#-}" = "$1" ]; then
  out=$1
  shift
fi
case "$out" in
  /*) ;;
  *) out="$root/$out" ;;
esac

# Rune's script calls `python3` and needs 3.11+ (tomllib). When the first `python3` on PATH is
# older (macOS ships 3.9), put a newer interpreter that is installed in front of it for this run.
if ! python3 -c 'import tomllib' 2>/dev/null; then
  for candidate in python3.14 python3.13 python3.12 python3.11; do
    if command -v "$candidate" >/dev/null && "$candidate" -c 'import tomllib' 2>/dev/null; then
      shim=$(mktemp -d)
      trap 'rm -rf "$shim"' EXIT
      ln -s "$(command -v "$candidate")" "$shim/python3"
      PATH="$shim:$PATH"
      break
    fi
  done
fi
if ! python3 -c 'import tomllib' 2>/dev/null; then
  echo "web-build: needs Python 3.11 or newer (found $(python3 --version 2>&1)); install one or put it first on PATH" >&2
  exit 2
fi
if ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "web-build: run 'rustup target add wasm32-unknown-unknown' first" >&2
  exit 2
fi
if [ ! -f web/files.txt ]; then
  echo "web-build: web/files.txt is missing; run 'cargo run --release -- --export-web web' first" >&2
  exit 2
fi

# Rune's build script lives beside the `rune` crate cargo already fetched for the pinned rev.
rune_manifest=$(cargo metadata --format-version 1 | python3 -c '
import json, sys
packages = json.load(sys.stdin)["packages"]
print(next(p["manifest_path"] for p in packages if p["name"] == "rune"))
')
rune_root=$(cd "$(dirname "$rune_manifest")/../.." && pwd)
rune_build="$rune_root/scripts/web-build.sh"
if [ ! -f "$rune_build" ]; then
  echo "web-build: the pinned Rune checkout has no scripts/web-build.sh ($rune_build)" >&2
  exit 1
fi

# A game is built for speed, not the smallest wasm: loading builds every scene on one thread.
# Full LTO, abort-on-panic, single codegen unit, and symbol stripping keep `app_bg.wasm` compact
# without sacrificing `opt-level = 3` inner-loop and SIMD performance.
export CARGO_PROFILE_RELEASE_OPT_LEVEL=${CARGO_PROFILE_RELEASE_OPT_LEVEL:-3}
export CARGO_PROFILE_RELEASE_LTO=${CARGO_PROFILE_RELEASE_LTO:-fat}
export CARGO_PROFILE_RELEASE_PANIC=${CARGO_PROFILE_RELEASE_PANIC:-abort}
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=${CARGO_PROFILE_RELEASE_CODEGEN_UNITS:-1}
export CARGO_PROFILE_RELEASE_STRIP=${CARGO_PROFILE_RELEASE_STRIP:-true}
bash "$rune_build" "$package" --out "$out" --no-html "$@"

# The page is ours: it checks for WebGPU, shows the loading screen and downloads the park.
cp web/index.html "$out/index.html"
# The web app manifest and its icons make the site installable ("Add to Home Screen"), the one
# way to play fullscreen on an iPhone. `--icons web/icons` renders the icons again.
cp web/manifest.webmanifest "$out/manifest.webmanifest"
mkdir -p "$out/icons"
cp web/icons/*.png "$out/icons/"
python3 - "$out" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
manifest = json.loads((out / "manifest.webmanifest").read_text())
html = (out / "index.html").read_text()
linked = [icon["src"] for icon in manifest["icons"]]
linked += ["icons/" + part.split('"')[0] for part in html.split('href="icons/')[1:]]
missing = [src for src in linked if not (out / src).is_file()]
if missing:
    sys.exit(f"web-build: the manifest or the page links icons that are missing: {missing}")
PY
python3 scripts/web-assets.py "$out"
python3 -c 'import json, os, sys; json.dump({"wasm": os.path.getsize(sys.argv[1])}, open(sys.argv[2], "w"))' \
  "$out/app_bg.wasm" "$out/boot.json"
# GitHub Pages runs Jekyll unless told otherwise; none of these files need it.
touch "$out/.nojekyll"
python3 - "$out" <<'PY'
import pathlib, sys
out = pathlib.Path(sys.argv[1])
files = [p for p in out.rglob("*") if p.is_file()]
total = sum(p.stat().st_size for p in files)
largest = max(files, key=lambda p: p.stat().st_size)
print(f"web-build: {len(files)} files, {total / 1e6:.1f} MB in all; largest {largest.relative_to(out)} "
      f"({largest.stat().st_size / 1e6:.1f} MB)")
if total > 1e9 or largest.stat().st_size > 100e6:
    sys.exit("web-build: over GitHub Pages' limits (1 GB per site, 100 MB per file)")
PY
echo "web-build: static site ready in $out"
