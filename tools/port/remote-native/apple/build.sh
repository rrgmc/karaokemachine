#!/usr/bin/env bash
#
# Builds the native remote for iOS and for macOS: the Rust core as an xcframework with its Swift
# bindings, the Xcode project, and the two apps.
#
#   tools/port/remote-native/apple/build.sh               # device, simulator and Mac, debug
#   tools/port/remote-native/apple/build.sh --release     # ...release
#   tools/port/remote-native/apple/build.sh --device-only # the device and the Mac, without the simulator
#   tools/port/remote-native/apple/build.sh --sim-only    # the simulator and the Mac, without the device
#   tools/port/remote-native/apple/build.sh --mac-only    # the Mac alone, which needs no iOS platform
#   tools/port/remote-native/apple/build.sh --no-app      # stop at the project; do not compile it
#   tools/port/remote-native/apple/build.sh --package     # the Mac app as the setup packages carry it
#
# `--package` is `--mac-only --release` with the released app's name, executable, ID and version, and
# tools/platform/macos/remote-app.sh is what runs it. **That app opens the real favorites of the person
# whose Mac it is**, so start the other forms to try something.
#
# **Nothing here signs with a certificate**, because a compile check must not depend on one. Xcode signs
# when somebody presses Run on a device, with the team in `project.yml`. The Mac app is signed ad hoc:
# it runs on the Mac that built it, and is not a thing to give away.
#
# Prerequisites, all of which this script checks before it builds anything:
#   - Xcode, not just the Command Line Tools, with the iOS platform except for --mac-only
#   - brew install xcodegen
#   - rustup target add aarch64-apple-ios aarch64-apple-ios-sim aarch64-apple-darwin, or the
#     last alone for --mac-only

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
DIST_SCRIPT=build

PORT=ports/remote-native/apple

SLICES=("device" "sim")
APP=1
PACKAGE=0
profile="debug"
for arg in "$@"; do
  case "$arg" in
    --device-only) SLICES=("device") ;;
    --sim-only) SLICES=("sim") ;;
    --mac-only) SLICES=() ;;
    --no-app) APP=0 ;;
    --release) profile="release" ;;
    --package) PACKAGE=1 SLICES=() profile="release" ;;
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
if [ ${#SLICES[@]} -gt 0 ] && ! grep -q -- '-sdk iphoneos' <<< "$sdks"; then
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
# `core.sh` clears the output of an earlier run. **The Mac is in every run**, because one project holds
# both apps, and a change of the shared screens breaks either.

SLICES+=(mac)
core_args=("${SLICES[@]}")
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
# **Generating a project reads no Swift**, so the app is compiled here, once for each slice.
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

# What the setup packages need the Mac app to be called, which `project.yml` does not say. An update in
# place replaces an app of this name, this ID and this executable. The build number is the version: an
# older app in /Applications has one, and a smaller number would read as the older of the two.
mac_settings=()
mac_name='KM Native'
if [ "$PACKAGE" = "1" ]; then
  mac_name="$DIST_REMOTE_NAME"
  mac_settings=(
    "PRODUCT_BUNDLE_IDENTIFIER=$DIST_REMOTE_ID"
    "KM_APP_NAME=$DIST_REMOTE_NAME"
    "KM_APP_EXECUTABLE=$DIST_REMOTE_EXE"
    "CURRENT_PROJECT_VERSION=$KM_MARKETING_VERSION"
  )
fi

if [ "$APP" = "1" ]; then
  for slice in "${SLICES[@]}"; do
    case "$slice" in
      device) compile device KaraokeRemoteNative 'generic/platform=iOS' CODE_SIGNING_ALLOWED=NO ;;
      sim) compile simulator KaraokeRemoteNative 'generic/platform=iOS Simulator' ;;
      mac) compile macos KaraokeRemoteNativeMac 'platform=macOS,arch=arm64' \
             ${mac_settings[@]+"${mac_settings[@]}"} ;;
    esac
  done

  echo
  echo "built:"
  products="$PORT/build/dd/Build/Products"
  for slice in "${SLICES[@]}"; do
    name=KaraokeRemoteNative
    case "$slice" in
      device) folder="$configuration-iphoneos" note="unsigned; Xcode signs it on Run" ;;
      sim) folder="$configuration-iphonesimulator" note="for the simulator" ;;
      mac) folder="$configuration" name="$mac_name" note="signed ad hoc, for this Mac" ;;
    esac
    app="$products/$folder/$name.app"
    printf '  %-10s %s\n' "$slice" "$(du -sh "$app" | cut -f1) $app ($note)"
  done
fi

# A package's app is not for starting here, so there is nothing to press Run on.
[ "$PACKAGE" = "0" ] || exit 0

echo
echo "now:  open $PORT/KaraokeRemoteNative.xcodeproj  and press Run"
