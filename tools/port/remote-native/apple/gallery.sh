#!/usr/bin/env bash
#
# Saves a picture of every shared SwiftUI piece, in light, in dark and with the largest text.
#
#   tools/port/remote-native/apple/gallery.sh <folder> [simulator...]
#   tools/port/remote-native/apple/gallery.sh /tmp/pieces 'iPhone 17' 'iPad (A16)'
#
# The pictures go to `<folder>/<simulator>/`, one for each page of the gallery and each look. The
# default is one iPhone and one iPad. A simulator that was off is turned off again.
#
# It installs the debug app that `build.sh` built, so build first.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

if [ $# -lt 1 ]; then
  echo "usage: ${0##*/} <folder> [simulator...]" >&2
  exit 2
fi
mkdir -p "$1"
out="$(cd "$1" && pwd)"
shift
[ $# -gt 0 ] || set -- 'iPhone 17' 'iPad (A16)'

XCODE="${XCODE:-/Applications/Xcode.app}"
export DEVELOPER_DIR="${DEVELOPER_DIR:-$XCODE/Contents/Developer}"

BUNDLE=com.rrgmc.karaokemachine.remotenative
APP=ports/remote-native/apple/build/dd/Build/Products/Debug-iphonesimulator/KaraokeRemoteNative.app
if [ ! -d "$APP" ]; then
  echo "gallery: no debug app for the simulator -- run tools/port/remote-native/apple/build.sh --sim-only" >&2
  exit 1
fi

for name in "$@"; do
  # The id is what is in brackets before the state, because a name can hold brackets of its own.
  line="$(xcrun simctl list devices available | grep -F "    $name (" | head -1 || true)"
  id="$(sed -E 's/.*\(([0-9A-F-]{36})\) \(.*/\1/' <<< "$line")"
  if [ -z "$id" ]; then
    echo "gallery: no simulator called $name -- see: xcrun simctl list devices available" >&2
    exit 1
  fi
  booted=0
  if [[ "$line" != *"(Booted)"* ]]; then
    xcrun simctl boot "$id"
    booted=1
  fi
  xcrun simctl bootstatus "$id" >/dev/null
  xcrun simctl install "$id" "$APP"
  echo "== $name"
  # `--console` waits for the app, which ends itself when the last picture is saved.
  failed=0
  xcrun simctl launch --console --terminate-running-process "$id" "$BUNDLE" \
    -gallery-pictures "$out/$name" || failed=1
  [ "$booted" = 1 ] && xcrun simctl shutdown "$id"
  [ "$failed" = 0 ] || exit 1
  find "$out/$name" -name '*.png' | wc -l | xargs printf '  %s pictures\n'
done
