#!/usr/bin/env bash
#
# Builds the Rust core of the native remote for Android: one library for each ABI, and the Kotlin
# that calls it.
#
#   tools/port/remote-native/android/core.sh                 # arm64 and armv7, debug
#   tools/port/remote-native/android/core.sh --release       # ...release
#   tools/port/remote-native/android/core.sh --arm64-only    # skip armv7
#
#   ports/remote-native/android/app/src/main/jniLibs/<abi>/libkm_remote_native.so
#   ports/remote-native/android/app/build/generated/km/com/rrgmc/karaokemachine/remotenative/core/
#
# Both are generated and git-ignored. Prerequisites: the Android NDK, `cargo install cargo-ndk`, and
# rustup target add aarch64-linux-android armv7-linux-androideabi

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/ndk.sh
. tools/port/remote-native/common.sh
DIST_SCRIPT=core

APP=ports/remote-native/android/app
KOTLIN="$APP/build/generated/km"

# armv7 first: the 32-bit failures are the likely ones, and they then arrive early.
abis=(armeabi-v7a arm64-v8a)
profile=debug
cargo_args=()
for arg in "$@"; do
  case "$arg" in
    --arm64-only) abis=(arm64-v8a) ;;
    --release) profile=release; cargo_args=(--release) ;;
    *) echo "$DIST_SCRIPT: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

ndk_require

# An ABI that this run leaves out must not stay behind from an earlier one.
rm -rf "$APP/src/main/jniLibs" "$KOTLIN"
mkdir -p "$KOTLIN"

target_dir="$(dist_target_dir)"
for abi in "${abis[@]}"; do
  dist_step "building the Rust core for $abi ($profile)"
  cargo ndk -t "$abi" -P "$ANDROID_PLATFORM" rustc --locked -p "$NATIVE_CRATE" --lib \
    --crate-type cdylib --features mdns ${cargo_args+"${cargo_args[@]}"}
  library="$target_dir/$(ndk_triple "$abi")/$profile/lib$NATIVE_LIB.so"
  # Android 15 and newer refuse a library whose segments are aligned to less than 16 KB, on a device
  # whose memory pages are that large. Only 64-bit ABIs run there.
  if [ "$abi" = arm64-v8a ]; then
    if "$NDK_BIN/llvm-readelf" -lW "$library" | awk '$1 == "LOAD" && $NF != "0x4000" && $NF != "0x10000" { bad = 1 } END { exit !bad }'; then
      echo "$DIST_SCRIPT: $library is not aligned to 16 KB pages" >&2
      exit 1
    fi
  fi
  mkdir -p "$APP/src/main/jniLibs/$abi"
  cp "$library" "$APP/src/main/jniLibs/$abi/"
done

dist_step "generating the Kotlin bindings"
native_bindgen uniffi-bindgen generate "$library" --language kotlin --no-format --out-dir "$KOTLIN"

echo
echo "built:"
for abi in "${abis[@]}"; do
  echo "  $APP/src/main/jniLibs/$abi/lib$NATIVE_LIB.so"
done
echo "  $KOTLIN"
