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
# Prerequisites, all of which this script checks before it builds anything:
#   - Xcode, with the iOS platform installed (not just the Command Line Tools)
#   - brew install xcodegen
#   - rustup target add aarch64-apple-ios aarch64-apple-ios-sim aarch64-apple-darwin

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
DIST_SCRIPT=build

PORT=ports/remote-native/apple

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
# The slices for iOS, and macOS for `SharedMac`. `core.sh` clears the output of an earlier run.

core_args=("${SLICES[@]}" mac)
[ "$profile" = "release" ] && core_args+=(--release)
bash tools/port/remote-native/apple/core.sh "${core_args[@]}"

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
