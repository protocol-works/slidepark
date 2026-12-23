#!/usr/bin/env bash
# Builds slidepark for Meta Quest, installs it on the headset connected over USB and starts it.
#
# usage: quest/run.sh [--build-only] [--no-log] [NAME=VALUE...]
#   NAME=VALUE sets one of the app's settings for this run (see quest/src/settings.rs):
#   zone=pier then=1 scale=0.8 msaa=1 finish=direct script=1 mute=1 still=1 without=shadows,lamps. Those not named are cleared.
#
# needs: the Android SDK and NDK (see quest/env.sh), `rustup target add aarch64-linux-android`,
# and a headset with developer mode on. The APK is signed with a debug key kept in out/quest.
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
root="$(dirname "$quest")"
out="$root/out/quest"
app=dev.slidepark.quest
loader_version=1.1.65
loader_sha256=a298c326085b09181c85235fb04d37510939bd30938ed4322c093c09780e8643

build_only=0 log=1 values=()
for arg in "$@"; do
    case "$arg" in
        --build-only) build_only=1 ;;
        --no-log) log=0 ;;
        zone=* | link=* | lap_two=* | pick=* | reels=* | then=* | film=* | lamps=* | clusters=* | occlusion=* | sharpen=* | thin=* | preset=* | scale=* | msaa=* | finish=* | prepass=* | multiview=* | space_warp=* | ffr=* | drs=* | lod_bias=* | refresh=* | aniso=* | mirrors=* | water=* | csm=* | sunbeam=* | dust=* | translucency=* | decals=* | shadow_quality=* | shadow_atlas=* | foliage=* | foliage_shadows=* | turn=* | move=* | comfort=* | streaming=* | script=* | mute=* | still=* | flip=* | without=*) values+=("$arg") ;;
        *) echo "quest: unknown argument '$arg'" >&2; exit 2 ;;
    esac
done
mkdir -p "$out"

(cd "$quest" && cargo build --release --target aarch64-linux-android ${relic_patch[@]+"${relic_patch[@]}"})
python3 "$root/scripts/web-assets.py" "$out"
if [ "${ASTC:-1}" != "0" ]; then
    RELIC_DIR="${RELIC_DIR:-}" python3 "$quest/bake_vr.py" "$out"
    python3 "$quest/transcode_astc.py" "$out"
fi

# Khronos's loader, which finds the headset's OpenXR runtime (Apache-2.0 OR MIT).
aar="$out/openxr_loader_for_android-$loader_version.aar"
if [ ! -f "$aar" ]; then
    curl -fsSL -o "$aar.part" "https://repo1.maven.org/maven2/org/khronos/openxr/openxr_loader_for_android/$loader_version/$(basename "$aar")"
    mv "$aar.part" "$aar"
fi
if ! echo "$loader_sha256  $aar" | shasum -a 256 -c - >/dev/null; then
    echo "quest: $aar is not the file expected; delete it and run again" >&2
    exit 1
fi

libs="$out/stage/lib/arm64-v8a"
rm -rf "$out/stage"
mkdir -p "$libs"
"$llvm/llvm-strip" -o "$libs/libslidepark_quest.so" \
    "${CARGO_TARGET_DIR:-$quest/target}/aarch64-linux-android/release/libslidepark_quest.so"
unzip -q -p "$aar" jni/arm64-v8a/libopenxr_loader.so >"$libs/libopenxr_loader.so"

apk="$out/slidepark.apk"
"$tools/aapt2" link --manifest "$quest/AndroidManifest.xml" -I "$platform" -A "$out/assets" \
    -o "$out/stage/base.apk"
# Uncompressed, so that Android maps the libraries straight from the APK.
(cd "$out/stage" && zip -q -0 -r base.apk lib)
"$tools/zipalign" -f -P 16 4 "$out/stage/base.apk" "$out/stage/aligned.apk"
key="$out/debug.keystore"
if [ ! -f "$key" ]; then
    "${JAVA_HOME:+$JAVA_HOME/bin/}keytool" -genkeypair -noprompt -keystore "$key" \
        -storepass android -keypass android -alias debug -keyalg RSA -keysize 2048 \
        -validity 10000 -dname "CN=slidepark debug" >/dev/null 2>&1
fi
"$tools/apksigner" sign --ks "$key" --ks-pass pass:android --out "$apk" "$out/stage/aligned.apk"
rm -rf "$out/stage"
echo "quest: built $apk ($(du -h "$apk" | cut -f1 | tr -d ' '))"
[ "$build_only" = 1 ] && exit 0

adb="$sdk/platform-tools/adb"
"$adb" install -r "$apk"
"$adb" shell am force-stop "$app"
for name in zone link lap_two pick reels then film lamps clusters occlusion sharpen preset scale msaa finish prepass multiview space_warp ffr drs lod_bias refresh aniso mirrors water csm sunbeam dust translucency decals shadow_quality shadow_atlas foliage foliage_shadows turn move comfort streaming script mute still flip thin without; do
    value=""
    for pair in ${values[@]+"${values[@]}"}; do
        [ "${pair%%=*}" = "$name" ] && value="${pair#*=}"
    done
    "$adb" shell setprop "debug.slidepark.$name" "'$value'"
done
"$adb" logcat -c
"$adb" shell am start -n "$app/android.app.NativeActivity"
# The app's own lines, and what Android says if it crashes. Ctrl-C ends the log, not the app.
[ "$log" = 0 ] || exec "$adb" logcat -v time RustStdoutStderr:V DEBUG:V AndroidRuntime:E OpenXR_Loader:V '*:S'
