#!/usr/bin/env bash
#
# Builds the native remote for Android: the Rust core with its Kotlin bindings, and the APK.
#
#   tools/port/remote-native/android/build.sh                 # arm64 + armv7, debug
#   tools/port/remote-native/android/build.sh --release       # ...release
#   tools/port/remote-native/android/build.sh --arm64-only    # skip armv7
#   tools/port/remote-native/android/build.sh --no-app        # stop at the Rust core
#
# `core.sh` beside this file does the Rust half, and its header has the prerequisites of that half.
# The other half needs the Android SDK, and JAVA_HOME naming a JDK 17 or 21.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
DIST_SCRIPT=build

PORT=ports/remote-native/android

APP=1
variant=debug
core_args=()
gradle_args=()
for arg in "$@"; do
  case "$arg" in
    --release) variant=release; core_args+=(--release) ;;
    # Gradle is told as well: libraries from Maven bring every ABI, and an APK with an armv7 one of
    # those and no armv7 core would install on an old phone and fail there.
    --arm64-only) core_args+=(--arm64-only); gradle_args+=(-Pabis=arm64-v8a) ;;
    --no-app) APP=0 ;;
    *) echo "$DIST_SCRIPT: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

# Before the Rust core, which takes minutes.
[ "$APP" = 0 ] || bash tools/port/gradle.sh --check-java

bash tools/port/remote-native/android/core.sh ${core_args+"${core_args[@]}"}
[ "$APP" = 1 ] || exit 0

dist_step "building the app ($variant)"
case "$variant" in
  release) task=assembleRelease ;;
  *) task=assembleDebug ;;
esac
bash tools/port/gradle.sh "$PORT" "$task" ${gradle_args+"${gradle_args[@]}"}

apk="$PORT/app/build/outputs/apk/$variant/app-$variant.apk"
bash tools/port/apk-pages.sh "$apk"
[ "$variant" = debug ] || bash tools/port/apk-signer.sh "$apk"

echo
echo "built:"
echo "  $(du -h "$apk" | cut -f1)  $apk"
