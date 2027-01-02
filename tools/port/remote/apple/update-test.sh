#!/usr/bin/env bash
#
# Updates a released iOS app on a simulator to the one built here, and looks for everything that somebody had
# in it.
#
#   tools/port/remote/apple/update-test.sh <released .ipa>
#
# The released one is the .ipa of release 1.42.0, the last with the web-based remote. It is for a device, and
# this script changes the one word in a copy of its program that says so: a simulator on this Mac runs the
# same machine code and has the same system libraries. So the app is the released code, and not one that
# was built again.
#
# It uses the released app as somebody does: a machine's address, two folders of favorites, a name and a
# second singer, an access code, another language, and the switch for more controls. Then it installs the
# new app over it, and looks at its screens, and again after another start, which must take nothing over
# again.
#
# The simulator is one that it makes, and deletes again. Both apps see no network but this computer's own:
# the released one would ask each address on it for a machine. Run build.sh --sim-only first.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/remote/common.sh
DIST_SCRIPT='update-test'

if [ $# -ne 1 ] || [ ! -f "$1" ]; then
  echo "usage: $0 <released .ipa>" >&2
  exit 2
fi
PORT=ports/remote/apple
XCODE="${XCODE:-/Applications/Xcode.app}"
export DEVELOPER_DIR="${DEVELOPER_DIR:-$XCODE/Contents/Developer}"
if [ ! -d "$PORT/Frameworks" ] || [ ! -d "$PORT/KaraokeRemote.xcodeproj" ]; then
  echo "$DIST_SCRIPT: no Rust core or no project -- run tools/port/remote/apple/build.sh --sim-only" >&2
  exit 1
fi

work="$PORT/build/update-test"
rm -rf "$work"
mkdir -p "$work/ipa"
work="$(cd "$work" && pwd)"

dist_step "making the released app ready for a simulator"
unzip -q "$1" -d "$work/ipa"
old="$(ls -d "$work"/ipa/Payload/*.app)"
program="$old/$(plutil -extract CFBundleExecutable raw "$old/Info.plist")"
build="$(xcrun vtool -show-build "$program")"
xcrun vtool -set-build-version iossim "$(awk '$1 == "minos" { print $2 }' <<< "$build")" \
  "$(awk '$1 == "sdk" { print $2 }' <<< "$build")" -replace -output "$work/program" "$program" 2>/dev/null
cat "$work/program" > "$program"
plutil -replace CFBundleSupportedPlatforms -json '["iPhoneSimulator"]' "$old/Info.plist"
plutil -replace DTPlatformName -string iphonesimulator "$old/Info.plist"
codesign --force --sign - "$old" 2>/dev/null
echo "  $(plutil -extract CFBundleIdentifier raw "$old/Info.plist") $(plutil -extract CFBundleShortVersionString raw "$old/Info.plist")"
xcrun --sdk iphonesimulator clang -arch arm64 -mios-simulator-version-min=15.0 -dynamiclib \
  -o "$work/loopback-only.dylib" tools/port/remote/apple/loopback-only.c

dist_step "building the new app and its test"
if ! xcodebuild -project "$PORT/KaraokeRemote.xcodeproj" -scheme KaraokeRemote \
     -destination 'generic/platform=iOS Simulator' -derivedDataPath "$PORT/build/dd" \
     build-for-testing > "$work/build.log" 2>&1; then
  grep 'error:' "$work/build.log" >&2 || tail -30 "$work/build.log" >&2
  exit 1
fi
products="$PWD/$PORT/build/dd/Build/Products"
runs="$(ls -t "$products"/KaraokeRemote_*.xctestrun | head -1)"

NATIVE_MACHINE_PID=""
native_test_machine "$work/machine.log" 60
id="$(xcrun simctl create 'KM update test' 'iPhone 17')"
trap 'kill "$NATIVE_MACHINE_PID" 2>/dev/null || true
      xcrun simctl shutdown "$id" 2>/dev/null || true
      xcrun simctl delete "$id"' EXIT

run() { # <app> <test>
  # Xcode installs the app that this file names, over what is on the simulator.
  local file="$products/update-test.xctestrun"
  python3 - "$runs" "$file" "$1" <<'PYTHON'
import plistlib, sys
source, target, app = sys.argv[1:]
with open(source, "rb") as file:
    runs = plistlib.load(file)
test = runs["UITests"]
test["DependentProductPaths"] = [app] + [p for p in test["DependentProductPaths"] if "UITests-Runner.app" in p]
test["UITargetAppPath"] = app
runs = {name: runs[name] for name in ("__xctestrun_metadata__", "UITests")}
with open(target, "wb") as file:
    plistlib.dump(runs, file)
PYTHON
  if ! TEST_RUNNER_MACHINE="$MACHINE" TEST_RUNNER_LOOPBACK_ONLY="$work/loopback-only.dylib" \
       xcodebuild test-without-building -xctestrun "$file" -destination "platform=iOS Simulator,id=$id" \
         -resultBundlePath "$work/$2.xcresult" -parallel-testing-enabled NO \
         -only-testing:"UITests/UpdateFromRelease/$2" > "$work/$2.log" 2>&1; then
    echo "$DIST_SCRIPT: failed. The errors, from $work/$2.log:" >&2
    grep 'error:' "$work/$2.log" >&2 || tail -30 "$work/$2.log" >&2
    return 1
  fi
  # The simulator can be away for a moment after a test run.
  xcrun simctl bootstatus "$id" -b >/dev/null
  xcrun simctl listapps "$id" | plutil -extract "com\.rrgmc\.karaokemachine\.remote" json -o - - \
    | python3 -c 'import json, sys; a = json.load(sys.stdin); print("  installed: build", a["CFBundleVersion"])'
}
dist_step "using the released app"
run "$old" testUseTheReleasedApp
dist_step "installing the new app over it, and looking for what was there"
run "$products/Debug-iphonesimulator/KaraokeRemote.app" testNothingIsLost
dist_step "nothing was lost"
echo "  the pictures are in $work"
