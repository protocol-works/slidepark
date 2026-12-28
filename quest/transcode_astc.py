#!/usr/bin/env python3
"""Transcodes staged Quest textures in `OUT_DIR/assets/` into GPU-compressed ASTC KTX2.

usage: quest/transcode_astc.py OUT_DIR

Reads `OUT_DIR/assets/manifest.txt` (written by `scripts/web-assets.py`), converts eligible
PNG/JPG/WebP textures into full-mipmap ASTC KTX2 files (cached under `cache/quest-astc/`),
and rewrites `manifest.txt` to point to the `.ktx2` files:
- Normal maps (`*_normal*`, `*_nrm*`): ASTC 4x4 UNORM (vkFormat 157), 512x512 texel cap
- Data maps (`*_roughness*`, `*_ao*`, `*_metallic*`, `*_mask*`): ASTC 6x6 UNORM (vkFormat 165), 512x512 cap
- Color / albedo / emissive maps: ASTC 6x6 SRGB (vkFormat 166), 1024x1024 cap

Excluded (kept as-is): `bake/*` lightmaps, `*_height*`, and `*_normalgl*` (CPU-derived).
"""

import hashlib
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
CACHE_DIR = ROOT / "cache" / "quest-astc"

KTX2_MAGIC = b"\xabKTX 20\xbb\r\n\x1a\n"
SCHEME_ZLIB = 3

# (vk_format, block_str, astc_mode, max_texels)
# With resident-window streaming active (`3-4` scenes resident vs `21`), Quest 3 keeps full
# `2048x2048` ASTC 6x6 color maps and `1024x1024` ASTC 4x4 normal maps comfortably in RAM/VRAM.
HI_TEXELS = os.environ.get("ASTC_2K", "1") != "0"
FMT_NORMAL = (157, "4x4", "-cl", (1024 * 1024) if HI_TEXELS else (512 * 512))
FMT_LUT = (157, "4x4", "-cl", 512 * 512)
FMT_GRIME = (165, "6x6", "-cl", 1024 * 1024)
FMT_DATA = (165, "6x6", "-cl", 512 * 512)
FMT_COLOR = (166, "6x6", "-cs", (2048 * 2048) if HI_TEXELS else (1024 * 1024))

IMAGE_EXTS = {".png", ".jpg", ".jpeg", ".webp"}

# Source images whose decoded RGBA8 pixels are sampled or dyed on the CPU during zone/link builds.
CPU_READ_PATHS = {
    "cinema/film_atlas.jpg",
    "greenhouse/sky.jpg",
    "links/hill_sky.jpg",
    "cistern/brick_albedo.jpg",
    "hall/trough_albedo.jpg",
    "hall/casing_albedo.jpg",
    "hall/ceiling_albedo.jpg",
    "hall/ceilingthen_albedo.jpg",
}


def find_astcenc() -> str:
    env = os.environ.get("ASTCENC")
    if env and Path(env).is_file():
        return env
    local = ROOT / "out" / "quest" / "astcenc-bin" / "bin" / "astcenc"
    if local.is_file():
        return str(local)
    found = shutil.which("astcenc")
    if found:
        return found
    sys.exit(
        "transcode_astc: astcenc not found; place ARM astcenc at "
        f"{local} or set ASTCENC=/path/to/astcenc"
    )


def classify(path: str):
    """Returns `(vk_format, block_str, astc_mode, max_texels)` or `None` if ineligible."""
    lower = path.lower()
    if lower.startswith("bake/") or lower in CPU_READ_PATHS or lower.startswith("links/veg_"):
        return None
    p = Path(lower)
    if p.suffix not in IMAGE_EXTS:
        return None
    stem = p.stem
    # `_height` and `_normalgl` are read on the CPU to derive normal/relief maps.
    if stem.endswith(("_height", "_normalgl")):
        return None
    if stem.endswith("_lut"):
        return FMT_LUT
    if stem.endswith("_grime"):
        return FMT_GRIME
    if stem.endswith(("_normal", "_nrm")):
        return FMT_NORMAL
    if stem.endswith(("_roughness", "_ao", "_metallic", "_mask")):
        return FMT_DATA
    return FMT_COLOR


def shrink_to_budget(img: Image.Image, max_texels: int) -> Image.Image:
    w, h = img.size
    while w * h > max_texels and w > 1 and h > 1:
        w = max(1, w // 2)
        h = max(1, h // 2)
    if (w, h) != img.size:
        return img.resize((w, h), Image.Resampling.LANCZOS)
    return img


def mip_sizes(w: int, h: int) -> list[tuple[int, int]]:
    levels = [(w, h)]
    while w > 1 or h > 1:
        w = max(1, w // 2)
        h = max(1, h // 2)
        levels.append((w, h))
    return levels


def encode_mip_astc(astcenc: str, img: Image.Image, block: str, mode: str, tmp: Path) -> bytes:
    png_path = tmp / "mip.png"
    astc_path = tmp / "mip.astc"
    img.save(png_path, format="PNG")
    subprocess.run(
        [astcenc, mode, str(png_path), str(astc_path), block, "-medium", "-silent"],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
    )
    raw = astc_path.read_bytes()
    if len(raw) < 16 or raw[:4] != b"\x13\xab\xa1\x5c":
        raise RuntimeError(f"invalid .astc output ({len(raw)} bytes)")
    return raw[16:]


def pack_ktx2(vk_format: int, width: int, height: int, raw_levels: list[bytes]) -> bytes:
    """Packs ASTC mip levels (largest first) into a Zlib-supercompressed KTX2 container."""
    level_count = len(raw_levels)
    compressed = [zlib.compress(lvl, level=6) for lvl in raw_levels]

    # Header (80 B) + Level Index (24 B * level_count)
    header_and_index_len = 80 + 24 * level_count
    # Store smallest mip first in body (standard KTX2 layout), aligned to 16 bytes.
    offsets = [0] * level_count
    body = bytearray()
    cursor = header_and_index_len
    for i in range(level_count - 1, -1, -1):
        pad = (-cursor) & 15
        if pad:
            body.extend(b"\x00" * pad)
            cursor += pad
        offsets[i] = cursor
        body.extend(compressed[i])
        cursor += len(compressed[i])

    header = KTX2_MAGIC + struct.pack(
        "<9I2I2I2Q",
        vk_format,
        1,  # typeSize
        width,
        height,
        0,  # pixelDepth
        0,  # layerCount
        1,  # faceCount
        level_count,
        SCHEME_ZLIB,
        0,  # dfdByteOffset
        0,  # dfdByteLength
        0,  # kvdByteOffset
        0,  # kvdByteLength
        0,  # sgdByteOffset
        0,  # sgdByteLength
    )
    assert len(header) == 80
    index = bytearray()
    for i in range(level_count):
        index.extend(struct.pack("<3Q", offsets[i], len(compressed[i]), len(raw_levels[i])))
    return bytes(header) + bytes(index) + bytes(body)


def transcode_one(astcenc: str, assets_dir: Path, entry: tuple[str, str, str, int]):
    group, path, url, orig_bytes = entry
    spec = classify(path)
    src_file = assets_dir / url
    if spec is None:
        return (group, path, url, orig_bytes, 0, 0, False)

    vk_format, block, mode, max_texels = spec
    # By content: a fresh checkout or a WebP written again finds what was encoded before.
    content = hashlib.sha256(src_file.read_bytes()).hexdigest()
    key = hashlib.sha256(
        f"v3|{content}|{vk_format}|{block}|{max_texels}".encode()
    ).hexdigest()[:24]
    cached = CACHE_DIR / f"{key}.ktx2"

    # Compute VRAM before (RGBA8 + mip at MOBILE_TEXELS) & after (ASTC + mip) for reporting.
    bw, bh = (int(x) for x in block.split("x"))
    with Image.open(src_file) as im:
        im = im.convert("RGBA")
        w0, h0 = shrink_to_budget(im, max_texels).size
        levels = mip_sizes(w0, h0)
        vram_before = sum(mw * mh * 4 for mw, mh in mip_sizes(*shrink_to_budget(im, 512 * 512).size))
        vram_after = sum(
            ((mw + bw - 1) // bw) * ((mh + bh - 1) // bh) * 16 for mw, mh in levels
        )

        if not cached.is_file():
            base = shrink_to_budget(im, max_texels)
            raw_levels: list[bytes] = []
            with tempfile.TemporaryDirectory(prefix="astc-") as td:
                tmp = Path(td)
                for mw, mh in levels:
                    mip_img = base if (mw, mh) == base.size else base.resize((mw, mh), Image.Resampling.LANCZOS)
                    raw_levels.append(encode_mip_astc(astcenc, mip_img, block, mode, tmp))
            ktx2_bytes = pack_ktx2(vk_format, w0, h0, raw_levels)
            CACHE_DIR.mkdir(parents=True, exist_ok=True)
            tmp_cache = cached.with_suffix(".tmp")
            tmp_cache.write_bytes(ktx2_bytes)
            tmp_cache.replace(cached)

    new_url = str(Path(path).with_suffix(".ktx2"))
    dst_file = assets_dir / new_url
    dst_file.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(cached, dst_file)
    if src_file != dst_file and src_file.exists():
        src_file.unlink()
    new_bytes = dst_file.stat().st_size
    return (group, path, new_url, new_bytes, vram_before, vram_after, True)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    assets_dir = Path(sys.argv[1]) / "assets"
    manifest_path = assets_dir / "manifest.txt"
    if not manifest_path.is_file():
        sys.exit(f"transcode_astc: missing {manifest_path}")

    astcenc = find_astcenc()
    raw_entries: list[tuple[str, str, str, int]] = []
    seen_paths: set[str] = set()
    for line in manifest_path.read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        group, path, url, size_str = line.split("\t")
        raw_entries.append((group, path, url, int(size_str)))
        seen_paths.add(path)

    # Stage Quest-only VR textures from `assets/vr/` and pre-baked `OUT_DIR/assets/vr/` PNGs so
    # they get ASTC-transcoded into the APK without adding VR assets to desktop/web `web/files.txt`.
    for vr_src_dir in (ROOT / "assets" / "vr", assets_dir / "vr"):
        if vr_src_dir.is_dir():
            for src_img in sorted(vr_src_dir.iterdir()):
                if src_img.is_file() and src_img.suffix.lower() in IMAGE_EXTS:
                    rel = f"vr/{src_img.name}"
                    if rel not in seen_paths:
                        dst = assets_dir / rel
                        dst.parent.mkdir(parents=True, exist_ok=True)
                        if src_img.resolve() != dst.resolve():
                            shutil.copy2(src_img, dst)
                        raw_entries.append(("vr", rel, rel, dst.stat().st_size))
                        seen_paths.add(rel)

    orig_disk = sum(e[3] for e in raw_entries)
    workers = max(1, os.cpu_count() or 4)
    with ThreadPoolExecutor(max_workers=workers) as pool:
        results = list(pool.map(lambda e: transcode_one(astcenc, assets_dir, e), raw_entries))

    lines = ["# group\tpath\turl\tbytes"]
    new_disk = 0
    vram_before = 0
    vram_after = 0
    converted = 0
    for group, path, url, size, vb, va, did in results:
        lines.append(f"{group}\t{path}\t{url}\t{size}")
        new_disk += size
        vram_before += vb
        vram_after += va
        converted += int(did)

    manifest_path.write_text("\n".join(lines) + "\n")
    ratio = (vram_before / vram_after) if vram_after else 1.0
    print(
        f"quest-astc: transcoded {converted}/{len(results)} files | "
        f"disk {orig_disk / 1e6:.1f} -> {new_disk / 1e6:.1f} MB | "
        f"GPU VRAM {vram_before / 1e6:.1f} -> {vram_after / 1e6:.1f} MB ({ratio:.1f}x reduction)"
    )


if __name__ == "__main__":
    main()
