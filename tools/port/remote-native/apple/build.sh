#!/usr/bin/env bash
#
# Builds the native remote for iOS: the Rust core as an xcframework with its Swift bindings, the
# Xcode project, and the app.
#
#   tools/port/remote-native/apple/build.sh               # device + simulator, debug
#   tools/port/remote-native/apple/build.sh --release     # ...release
#   tools/port/remote-native/apple/build.sh --device-only # skip the simulator slice
#   tools/port/remote-native/apple/build.sh --sim-only    # skip the device slice
#   tools/port/remote-native/apple/build.sh --no-app      # stop at the project; do not compile it
#
# **Nothing here signs.** A simulator needs no signature, and a compile check must not depend on a
# certificate. Xcode signs when somebody presses Run on a device, with the team in `project.yml`.
#
# **The Rust half waits for `crates/remote/km-remote-native`.** While that crate is not in the tree,
# this script builds the Swift alone.
#
# Prerequisites, all of which this script checks before it builds anything:
#   - Xcode, with the iOS platform installed (not just the Command Line Tools)
#   - brew install xcodegen
#   - with the crate: rustup target add aarch64-apple-ios aarch64-apple-ios-sim

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
DIST_SCRIPT=build

PORT=ports/remote-native/apple
CRATE=km-remote-native

# **Must match `deploymentTarget` in project.yml.** `cc` compiles the SQLite that the core bundles
# against these, and Xcode compiles the Swift against its own. A mismatch is a link error in Xcode
# that names object files.
MIN_IOS=17.0
MIN_MACOS=14.0

SLICES=("device" "sim")
APP=1
profile="debug"
for arg in "$@"; do
  case "$arg" in
    --device-only) SLICES=("device") ;;
    --sim-only) SLICES=("sim") ;;
    --no-app) APP=0 ;;
    --release) profile="release" ;;
    *) echo "$DIST_SCRIPT: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

case "$profile" in
  release) configuration=Release ;;
  *)       configuration=Debug   ;;
esac

# -- Xcode ---------------------------------------------------------------------------------------
#
# Exported for this process alone, because `xcode-select` often names the Command Line Tools and
# changing it needs a password. `XCODE` is only a default for `DEVELOPER_DIR`.
XCODE="${XCODE:-/Applications/Xcode.app}"
if [ ! -d "$XCODE" ]; then
  echo "$DIST_SCRIPT: no Xcode at $XCODE -- install it, or set XCODE to its path." >&2
  exit 1
fi
export DEVELOPER_DIR="${DEVELOPER_DIR:-$XCODE/Contents/Developer}"

# Read in full and then searched: an Xcode whose license nobody accepted answers with that sentence,
# and "no iOS platform" would send somebody to a download of several gigabytes.
if ! sdks="$(xcodebuild -showsdks 2>&1)"; then
  echo "$DIST_SCRIPT: xcodebuild does not run:" >&2
  echo "$sdks" >&2
  exit 1
fi
if ! grep -q -- '-sdk iphoneos' <<< "$sdks"; then
  echo "$DIST_SCRIPT: no iOS platform in $XCODE." >&2
  echo "       Run: xcodebuild -downloadPlatform iOS" >&2
  exit 1
fi

XCODEGEN="${XCODEGEN:-$(command -v xcodegen || true)}"
if [ -z "$XCODEGEN" ]; then
  echo "$DIST_SCRIPT: no xcodegen found -- brew install xcodegen, or set XCODEGEN." >&2
  exit 1
fi

# -- The Rust core -------------------------------------------------------------------------------
#
# Three slices when the crate is there: the two for iOS, and macOS for `SharedMac`.

triple_of() {
  case "$1" in
    device) echo "aarch64-apple-ios" ;;
    sim) echo "aarch64-apple-ios-sim" ;;
    mac) echo "aarch64-apple-darwin" ;;
  esac
}

# `-create-xcframework` refuses an output that exists, so everything is cleared, and a checkout that
# lost the crate cannot link last week's archive.
rm -rf "$PORT/Frameworks" "$PORT/Bindings" "$PORT/build/lib"

if [ -f "crates/remote/$CRATE/Cargo.toml" ]; then
  slices=("${SLICES[@]}" "mac")
  for slice in "${slices[@]}"; do
    triple="$(triple_of "$slice")"
    if ! rustup target list --installed | grep -qx "$triple"; then
      echo "$DIST_SCRIPT: the $triple target is not installed." >&2
      echo "       Run: rustup target add $triple" >&2
      exit 1
    fi
  done

  dist_step "building the Rust core for ${slices[*]} ($profile)"
  cargo_args=()
  [ "$profile" = "release" ] && cargo_args=(--release)
  for slice in "${slices[@]}"; do
    # For cargo alone: with both exported, `xcodebuild` refuses to start.
    IPHONEOS_DEPLOYMENT_TARGET="$MIN_IOS" MACOSX_DEPLOYMENT_TARGET="$MIN_MACOS" \
      cargo build --locked -p "$CRATE" --lib --target "$(triple_of "$slice")" \
      ${cargo_args+"${cargo_args[@]}"}
  done

  # Asked of cargo rather than spelled `target/`, because a checkout may keep it elsewhere.
  target_dir="$(dist_target_dir)"
  archive_of() { echo "$target_dir/$(triple_of "$1")/$profile/lib${CRATE//-/_}.a"; }

  # **The crate carries its own generator**, so the generator and the library are one version of
  # UniFFI. It reads the bindings out of an archive, and every slice holds the same ones.
  bindgen() {
    cargo run --locked --quiet -p "$CRATE" --features bindgen --bin uniffi-bindgen-swift -- \
      "$(archive_of mac)" "$@"
  }
  dist_step "generating the Swift bindings"
  headers="$PORT/build/lib/headers"
  mkdir -p "$PORT/Bindings" "$headers"
  bindgen "$PORT/Bindings" --swift-sources
  bindgen "$headers" --headers
  # The module's name is said, because the generator would name it after the crate alone. The bindings
  # import it with `canImport`, so a wrong name reads as "cannot find type 'RustBuffer'".
  bindgen "$headers" --modulemap --module-name "${CRATE//-/_}FFI" --modulemap-filename module.modulemap

  dist_step "assembling KmRemoteNative.xcframework"
  mkdir -p "$PORT/Frameworks"
  # One `-library` for each slice and never one fat archive: all are arm64, and a merged one could
  # not be told apart by a linker.
  args=()
  for slice in "${slices[@]}"; do
    args+=(-library "$(archive_of "$slice")" -headers "$headers")
  done
  xcodebuild -create-xcframework "${args[@]}" \
    -output "$PORT/Frameworks/KmRemoteNative.xcframework" >/dev/null

  # The bindings are a module of their own, in the Swift 5 mode; project.yml says why. `-liconv` is
  # for SQLite, as in the current remote.
  cat > "$PORT/rust.yml" <<'YML'
# Written by tools/port/remote-native/apple/build.sh.
targets:
  KmRemoteNative:
    type: library.static
    platform: [iOS, macOS]
    sources: [Bindings]
    dependencies:
      - framework: Frameworks/KmRemoteNative.xcframework
        embed: false
    settings:
      base:
        PRODUCT_NAME: KmRemoteNative
        SWIFT_VERSION: "5.0"
  KaraokeRemoteNative:
    dependencies:
      - target: KmRemoteNative_iOS
      - framework: Frameworks/KmRemoteNative.xcframework
        embed: false
    settings:
      base:
        OTHER_LDFLAGS: -liconv
  SharedMac:
    dependencies:
      - target: KmRemoteNative_macOS
        # Said, because XcodeGen links a static library into an application alone.
        link: true
      - framework: Frameworks/KmRemoteNative.xcframework
        embed: false
    settings:
      base:
        OTHER_LDFLAGS: -liconv
YML
else
  dist_step "no crates/remote/$CRATE yet, so the Swift is built without the Rust core"
  cat > "$PORT/rust.yml" <<'YML'
# Written by tools/port/remote-native/apple/build.sh, with no Rust core in the tree.
targets: {}
YML
fi

# -- The project ---------------------------------------------------------------------------------

dist_step "generating the Xcode project"
# Numeric `X.Y.Z`, which is all Apple takes: a prerelease suffix is dropped.
KM_MARKETING_VERSION="$(dist_manifest_version)"
export KM_MARKETING_VERSION="${KM_MARKETING_VERSION%%-*}"
(cd "$PORT" && "$XCODEGEN" generate --quiet)

# -- The app -------------------------------------------------------------------------------------
#
# **Generating a project reads no Swift**, so the app is compiled here, once for each slice. The
# shared pieces are then compiled for macOS too.
#
# `CODE_SIGNING_ALLOWED=NO` for a device alone. A simulator app is signed to run locally, with no
# certificate, and an unsigned one does not start there.

compile() { # <what> <scheme> <destination> [setting...]
  local what="$1" scheme="$2" destination="$3" log="$PORT/build/xcodebuild-$1.log"
  shift 3
  dist_step "compiling for $what ($configuration)"
  mkdir -p "$PORT/build"
  if ! (cd "$PORT" && xcodebuild \
          -project KaraokeRemoteNative.xcodeproj \
          -scheme "$scheme" \
          -configuration "$configuration" \
          -destination "$destination" \
          -derivedDataPath build/dd \
          "$@" \
          build) > "$log" 2>&1; then
    echo >&2
    echo "$DIST_SCRIPT: $what did not compile. The errors, from $log:" >&2
    grep -E 'error:' "$log" >&2 || tail -30 "$log" >&2
    exit 1
  fi
}

if [ "$APP" = "1" ]; then
  for slice in "${SLICES[@]}"; do
    case "$slice" in
      device) compile device KaraokeRemoteNative 'generic/platform=iOS' CODE_SIGNING_ALLOWED=NO ;;
      sim) compile simulator KaraokeRemoteNative 'generic/platform=iOS Simulator' ;;
    esac
  done
  compile macos SharedMac 'generic/platform=macOS' CODE_SIGNING_ALLOWED=NO

  echo
  echo "built:"
  products="$PORT/build/dd/Build/Products"
  for slice in "${SLICES[@]}"; do
    case "$slice" in
      device) folder="$configuration-iphoneos" note="unsigned; Xcode signs it on Run" ;;
      sim) folder="$configuration-iphonesimulator" note="for the simulator" ;;
    esac
    app="$products/$folder/KaraokeRemoteNative.app"
    printf '  %-10s %s\n' "$slice" "$(du -sh "$app" | cut -f1) $app ($note)"
  done
fi

echo
echo "now:  open $PORT/KaraokeRemoteNative.xcodeproj  and press Run"
