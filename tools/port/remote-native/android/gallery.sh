#!/usr/bin/env bash
#
# Saves a picture of every shared Compose piece, in light, in dark and with the largest text.
#
#   tools/port/remote-native/android/gallery.sh <folder>              # on the device that is connected
#   tools/port/remote-native/android/gallery.sh <folder> <avd...>     # on these virtual devices, in turn
#
# The pictures go to `<folder>/<device>/`, one for each page of the gallery and each look. A virtual
# device that was off is started without a window and stopped again.
#
# It installs the debug app that `build.sh` built, so build first.

set -euo pipefail

cd "$(dirname "$0")/../../../.."
. tools/port/ndk.sh

if [ $# -lt 1 ]; then
  echo "usage: ${0##*/} <folder> [avd...]" >&2
  exit 2
fi
mkdir -p "$1"
out="$(cd "$1" && pwd)"
shift

. tools/port/remote-native/android/device.sh

APK=ports/remote-native/android/app/build/outputs/apk/debug/app-debug.apk
if [ ! -f "$APK" ]; then
  echo "gallery: no debug app -- run tools/port/remote-native/android/build.sh" >&2
  exit 1
fi

pictures() { # <name> [adb option...]
  local name="$1" folder="$out/$1"
  shift
  echo "== $name"
  "$ADB" "$@" install -r "$APK" >/dev/null
  wake_device "$@"
  "$ADB" "$@" shell "run-as $APP rm -rf files/pictures"
  "$ADB" "$@" shell "am start -W -S -n $APP/.gallery.GalleryActivity --ez pictures true" >/dev/null
  local tries=0
  until "$ADB" "$@" shell "run-as $APP ls files/pictures/done" >/dev/null 2>&1; do
    tries=$((tries + 1))
    if [ "$tries" -gt 180 ]; then
      echo "gallery: the pictures were not finished in three minutes" >&2
      return 1
    fi
    sleep 1
  done
  mkdir -p "$folder"
  "$ADB" "$@" exec-out "run-as $APP tar -c -C files/pictures ." | tar -x -C "$folder"
  rm -f "$folder/done"
  find "$folder" -name '*.png' | wc -l | xargs printf '  %s pictures\n'
}

if [ $# -eq 0 ]; then
  pictures device
  exit
fi

trap stop_device EXIT
for avd in "$@"; do with_device "$avd" pictures; done
