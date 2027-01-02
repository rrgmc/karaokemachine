#!/usr/bin/env bash
#
# Tests the native remote's iOS app on a simulator: the store and the lists, the path from the
# first start to a found song, a song that is queued, moved and removed, the host's evening, and the end
# of Setup.
#
#   tools/port/remote-native/apple/app-test.sh                       # on an iPhone
#   tools/port/remote-native/apple/app-test.sh 'iPad (A16)'          # ...or the simulator named
#   tools/port/remote-native/apple/app-test.sh --audit [simulator]   # and the accessibility audit
#   tools/port/remote-native/apple/app-test.sh --pictures <folder> [simulator]
#                                                                    # a picture of each screen instead
#
# LOOKS="largest side" takes those pictures alone, of light, dark, largest and side.
#
# It compiles the Swift and not the Rust core, so run build.sh first. The machine it talks to is
# `km-api`'s double on a loopback port, or the one that MACHINE names. A simulator that was off is
# turned off again.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/remote-native/common.sh
DIST_SCRIPT='app-test'

PORT=ports/remote-native/apple
tests=(-only-testing:UnitTests -only-testing:UITests/FindASong -only-testing:UITests/SingASong
       -only-testing:UITests/KeepASong -only-testing:UITests/HostAnEvening
       -only-testing:UITests/NarrowWindow -only-testing:UITests/ChangeTheLanguage
       -only-testing:UITests/EndOfSetup)
name=""
pictures=""
while [ $# -gt 0 ]; do
  case "$1" in
    --audit) tests+=(-only-testing:UITests/GalleryAudit -only-testing:UITests/ScreenAudit) ;;
    --pictures)
      [ $# -gt 1 ] || { echo "$DIST_SCRIPT: --pictures needs a folder" >&2; exit 2; }
      mkdir -p "$2"
      pictures="$(cd "$2" && pwd)"
      tests=(-only-testing:UITests/ScreenPictures)
      shift
      ;;
    -*) echo "$DIST_SCRIPT: unknown argument: $1" >&2; exit 2 ;;
    *) name="$1" ;;
  esac
  shift
done
name="${name:-iPhone 17}"
[ -z "$pictures" ] || pictures="$pictures/$name"

XCODE="${XCODE:-/Applications/Xcode.app}"
export DEVELOPER_DIR="${DEVELOPER_DIR:-$XCODE/Contents/Developer}"

if [ ! -d "$PORT/Frameworks" ] || [ ! -d "$PORT/KaraokeRemoteNative.xcodeproj" ]; then
  echo "$DIST_SCRIPT: no Rust core or no project -- run tools/port/remote-native/apple/build.sh --sim-only" >&2
  exit 1
fi
# The id is what is in brackets before the state, because a name can hold brackets of its own.
line="$(xcrun simctl list devices available | grep -F "    $name (" | head -1 || true)"
id="$(sed -E 's/.*\(([0-9A-F-]{36})\) \(.*/\1/' <<< "$line")"
if [ -z "$id" ]; then
  echo "$DIST_SCRIPT: no simulator called $name -- see: xcrun simctl list devices available" >&2
  exit 1
fi

mkdir -p "$PORT/build"
NATIVE_MACHINE_PID=""
[ -n "${MACHINE:-}" ] || native_test_machine "$PORT/build/machine.log" 300 # several pages
if [[ "$line" != *"(Booted)"* ]]; then
  trap '[ -z "$NATIVE_MACHINE_PID" ] || kill "$NATIVE_MACHINE_PID" 2>/dev/null || true; xcrun simctl shutdown "$id" 2>/dev/null || true' EXIT
fi

dist_step "testing the app on $name"
log="$PORT/build/xcodebuild-test.log"
# `TEST_RUNNER_` is how xcodebuild passes a variable to the tests.
if ! TEST_RUNNER_MACHINE="$MACHINE" TEST_RUNNER_PICTURES="$pictures" \
     TEST_RUNNER_LOOKS="${LOOKS:-}" xcodebuild \
      -project "$PORT/KaraokeRemoteNative.xcodeproj" \
      -scheme KaraokeRemoteNative \
      -destination "platform=iOS Simulator,id=$id" \
      -derivedDataPath "$PORT/build/dd" \
      -parallel-testing-enabled NO \
      "${tests[@]}" \
      test > "$log" 2>&1; then
  echo "$DIST_SCRIPT: failed. The errors, from $log:" >&2
  grep -E 'error:|audit:' "$log" >&2 || tail -30 "$log" >&2
  exit 1
fi
grep -E "^Test Case .* passed" "$log" | sed -E "s/^Test Case '-\[(.*)\]' passed/  ok  \1/"
