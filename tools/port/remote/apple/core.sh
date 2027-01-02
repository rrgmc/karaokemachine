#!/usr/bin/env bash
#
# Builds the Rust core of the native remote for Apple's platforms: one xcframework, and the Swift
# that calls it.
#
#   tools/port/remote-native/apple/core.sh                  # iOS device and simulator, and macOS; debug
#   tools/port/remote-native/apple/core.sh --release        # ...release
#   tools/port/remote-native/apple/core.sh device mac       # the slices named, of device, sim and mac
#
#   ports/remote-native/apple/Frameworks/KmRemoteNative.xcframework
#   ports/remote-native/apple/Bindings/KmRemoteNative.swift
#
# Both are generated and git-ignored. Prerequisites: Xcode with its iOS platform, and
# rustup target add aarch64-apple-ios aarch64-apple-ios-sim aarch64-apple-darwin

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/remote-native/common.sh
DIST_SCRIPT=core

PORT=ports/remote-native/apple

# **Must match `deploymentTarget` in the port's project.yml.** `cc` compiles the SQLite that the core
# bundles against these, and Xcode compiles the Swift against its own. A mismatch is a link error in
# Xcode that names object files.
MIN_IOS=17.0
MIN_MACOS=14.0

slices=()
profile=debug
for arg in "$@"; do
  case "$arg" in
    device | sim | mac) slices+=("$arg") ;;
    --release) profile=release ;;
    *) echo "$DIST_SCRIPT: unknown argument: $arg" >&2; exit 2 ;;
  esac
done
[ ${#slices[@]} -gt 0 ] || slices=(device sim mac)

triple_of() {
  case "$1" in
    device) echo aarch64-apple-ios ;;
    sim) echo aarch64-apple-ios-sim ;;
    mac) echo aarch64-apple-darwin ;;
  esac
}

# **An app on iOS may not multicast**, so it sweeps the subnet. A Mac listens for mDNS.
finder_of() {
  case "$1" in
    device | sim) echo sweep ;;
    mac) echo mdns ;;
  esac
}

XCODE="${XCODE:-/Applications/Xcode.app}"
if [ ! -d "$XCODE" ]; then
  echo "$DIST_SCRIPT: no Xcode at $XCODE -- install it, or set XCODE to its path." >&2
  exit 1
fi
export DEVELOPER_DIR="${DEVELOPER_DIR:-$XCODE/Contents/Developer}"

for slice in "${slices[@]}"; do
  triple="$(triple_of "$slice")"
  if ! rustup target list --installed | grep -qx "$triple"; then
    echo "$DIST_SCRIPT: the $triple target is not installed." >&2
    echo "       Run: rustup target add $triple" >&2
    exit 1
  fi
done

cargo_args=()
[ "$profile" = release ] && cargo_args=(--release)
for slice in "${slices[@]}"; do
  dist_step "building the Rust core for $slice ($profile)"
  # For cargo alone: with both exported, `xcodebuild` refuses to start.
  IPHONEOS_DEPLOYMENT_TARGET="$MIN_IOS" MACOSX_DEPLOYMENT_TARGET="$MIN_MACOS" \
    cargo rustc --locked -p "$NATIVE_CRATE" --lib --crate-type staticlib \
    --features "$(finder_of "$slice")" --target "$(triple_of "$slice")" \
    ${cargo_args+"${cargo_args[@]}"}
done

target_dir="$(dist_target_dir)"
archive_of() { echo "$target_dir/$(triple_of "$1")/$profile/lib$NATIVE_LIB.a"; }

# `-create-xcframework` refuses an output that exists.
work="$PORT/build/lib"
rm -rf "$PORT/Frameworks" "$PORT/Bindings" "$work"
mkdir -p "$PORT/Frameworks" "$PORT/Bindings" "$work/headers"

dist_step "generating the Swift bindings"
from="$(archive_of "${slices[0]}")"
native_bindgen uniffi-bindgen-swift "$from" "$PORT/Bindings" --swift-sources
native_bindgen uniffi-bindgen-swift "$from" "$work/headers" --headers
native_bindgen uniffi-bindgen-swift "$from" "$work/headers" \
  --modulemap --module-name KmRemoteNativeFFI --modulemap-filename module.modulemap

dist_step "assembling KmRemoteNative.xcframework"
# One `-library` for each slice and never one fat archive: all are arm64, and a linker could not tell
# them apart in a merged one.
args=()
for slice in "${slices[@]}"; do
  args+=(-library "$(archive_of "$slice")" -headers "$work/headers")
done
xcodebuild -create-xcframework "${args[@]}" \
  -output "$PORT/Frameworks/KmRemoteNative.xcframework" > /dev/null

echo
echo "built:"
for slice in "${slices[@]}"; do
  printf '  %-6s %s\n' "$slice" "$(du -h "$(archive_of "$slice")" | cut -f1) archive"
done
echo "  $PORT/Frameworks/KmRemoteNative.xcframework"
echo "  $PORT/Bindings/KmRemoteNative.swift"
