#!/usr/bin/env bash
#
# Tests the native remote's macOS app: the unit tests that it shares with iOS, its menu bar, its
# folder, and a song that is found and queued on a machine.
#
#   tools/port/remote/apple/mac-test.sh                       # every test
#   tools/port/remote/apple/mac-test.sh --no-machine          # without the one that needs a machine
#   tools/port/remote/apple/mac-test.sh --pictures <folder>   # and a picture of each screen
#   tools/port/remote/apple/mac-test.sh --published <folder>  # the picture of the manual instead
#
# **No window comes to the screen, and nothing takes the mouse or the keyboard**, so somebody can go on
# using this Mac. The windows of the tests are laid out and drawn in memory.
#
# It compiles the Swift and not the Rust core, so run build.sh first. The machine is `km-api`'s double
# on a loopback port, or the one that MACHINE names.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/remote/common.sh
DIST_SCRIPT='mac-test'

PORT=ports/remote/apple
machine=1
pictures=""
published=""
tests=()
songs=300 # several pages
while [ $# -gt 0 ]; do
  case "$1" in
    --no-machine) machine=0 ;;
    --pictures)
      [ $# -gt 1 ] || { echo "$DIST_SCRIPT: --pictures needs a folder" >&2; exit 2; }
      mkdir -p "$2"
      pictures="$(cd "$2" && pwd)"
      shift
      ;;
    --published)
      [ $# -gt 1 ] || { echo "$DIST_SCRIPT: --published needs a folder" >&2; exit 2; }
      mkdir -p "$2"
      published="$(cd "$2" && pwd)"
      tests=(-only-testing:MacTests/PublishedPictures)
      songs=evening
      shift
      ;;
    *) echo "$DIST_SCRIPT: unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

XCODE="${XCODE:-/Applications/Xcode.app}"
export DEVELOPER_DIR="${DEVELOPER_DIR:-$XCODE/Contents/Developer}"

if [ ! -d "$PORT/Frameworks" ] || [ ! -d "$PORT/KaraokeRemote.xcodeproj" ]; then
  echo "$DIST_SCRIPT: no Rust core or no project -- run tools/port/remote/apple/build.sh --mac-only" >&2
  exit 1
fi

mkdir -p "$PORT/build"
NATIVE_MACHINE_PID=""
if [ "$machine" = 1 ] && [ -z "${MACHINE:-}" ]; then
  native_test_machine "$PORT/build/machine.log" "$songs"
fi

dist_step "testing the app on this Mac"
log="$PORT/build/xcodebuild-mac-test.log"
# `TEST_RUNNER_` is how xcodebuild passes a variable to the tests.
if ! TEST_RUNNER_MACHINE="${MACHINE:-}" TEST_RUNNER_PICTURES="$pictures" \
     TEST_RUNNER_PUBLISHED="$published" xcodebuild \
      -project "$PORT/KaraokeRemote.xcodeproj" \
      -scheme KaraokeRemoteMac \
      -destination 'platform=macOS,arch=arm64' \
      -derivedDataPath "$PORT/build/dd" \
      -parallel-testing-enabled NO \
      ${tests+"${tests[@]}"} \
      test > "$log" 2>&1; then
  echo "$DIST_SCRIPT: failed. The errors, from $log:" >&2
  grep -E 'error:' "$log" >&2 || tail -30 "$log" >&2
  exit 1
fi
grep -E "^Test Case .* (passed|skipped)" "$log" | sed -E "s/^Test Case '-\[(.*)\]' passed/  ok  \1/"
