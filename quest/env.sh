# Sourced by the scripts here: the Android toolchain, and where the engine comes from.
#
# ANDROID_HOME   the Android SDK, with an NDK, build-tools and a platform installed
# JAVA_HOME      a JDK 17 or later (the one in Android Studio is found by itself)
# RELIC_DIR      optional: a local Relic checkout to build against instead of the pinned revision

quest="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
sdk="${ANDROID_HOME:-$HOME/Library/Android/sdk}"
newest() { find "$1" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort -V | tail -1; }
ndk="${ANDROID_NDK_HOME:-$(newest "$sdk/ndk")}"
tools="$(newest "$sdk/build-tools")"
platform="$(newest "$sdk/platforms")/android.jar"
llvm="$(newest "$ndk/toolchains/llvm/prebuilt")/bin"
for needed in "$llvm/llvm-ar" "$tools/aapt2" "$platform"; do
    [ -e "$needed" ] || { echo "missing $needed: set ANDROID_HOME (see quest/env.sh)" >&2; exit 1; }
done

export ANDROID_NDK_HOME="$ndk"
export CC_aarch64_linux_android="$llvm/aarch64-linux-android29-clang"
export CXX_aarch64_linux_android="$llvm/aarch64-linux-android29-clang++"
export AR_aarch64_linux_android="$llvm/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"

studio="/Applications/Android Studio.app/Contents/jbr/Contents/Home"
if [ -z "${JAVA_HOME:-}" ] && [ -d "$studio" ]; then export JAVA_HOME="$studio"; fi

relic_patch=()
if [ -n "${RELIC_DIR:-}" ]; then
    for crate in relic relic-rune relic-xr; do
        relic_patch+=(--config "patch.'https://github.com/protocol-works/relic'.$crate.path='$RELIC_DIR/crates/$crate'")
    done
fi

# Provision the local wgpu-hal checkout with `VK_EXT_fragment_density_map` (FFR) patch if missing or updated.
ffr_hal="$(dirname "$quest")/out/quest/wgpu-hal-ffr"
ffr_patch="$quest/patches/wgpu-hal-fdm.patch"
if [ -f "$ffr_patch" ]; then
    patch_sha="$(shasum -a 256 "$ffr_patch" | awk '{print $1}')"
    if [ ! -f "$ffr_hal/Cargo.toml" ] || [ "$(cat "$ffr_hal/.patch-sha" 2>/dev/null)" != "$patch_sha" ]; then
        cached_hal="$(find "${CARGO_HOME:-$HOME/.cargo}/git/checkouts" -path '*rune-*/6f892d4*/wgpu-hal/Cargo.toml' -o -path '*rune-*/6f892d4*/*/wgpu-hal/Cargo.toml' 2>/dev/null | head -1)"
        if [ -n "$cached_hal" ]; then
            rm -rf "$ffr_hal"
            mkdir -p "$(dirname "$ffr_hal")"
            cp -R "$(dirname "$cached_hal")" "$ffr_hal"
            patch -d "$ffr_hal" -p1 -s <"$ffr_patch"
            printf '%s\n' "$patch_sha" >"$ffr_hal/.patch-sha"
        fi
    fi
fi
if [ -f "$ffr_hal/Cargo.toml" ]; then
    relic_patch+=(--offline --config "patch.crates-io.wgpu-hal.path='$ffr_hal'")
fi
