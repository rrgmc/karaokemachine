#!/usr/bin/env bash
#
# Takes the published pictures of KM Remote again, and puts each in its place.
#
#   tools/port/remote/pictures.sh android [phone-avd] [tablet-avd]  # Google Play's, from virtual devices
#   tools/port/remote/pictures.sh ios [iphone] [ipad]               # the manual's, from simulators
#   tools/port/remote/pictures.sh macos                             # the manual's, drawn in memory
#
#   ports/remote/android/play/screenshots/   docs/images/remote-phone-*.png
#   docs/images/remote-ipad.png              docs/images/remote-mac.png
#
# **The machine in them is an evening that never was**, `dev_server --evening`: invented songs, artists and
# singers, a song that plays, and a queue. The list is crates/machine/km-api/src/testing/evening.rs. All of them
# show the same time.
#
# It compiles the app and not the Rust core, so run core.sh or build.sh of the platform first. It needs ffmpeg,
# which makes the pictures smaller. **Look at each picture before you commit it.**

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
DIST_SCRIPT=pictures

command -v ffmpeg >/dev/null 2>&1 || { echo "$DIST_SCRIPT: need ffmpeg on PATH" >&2; exit 1; }

platform="${1:-}"
[ $# -eq 0 ] || shift
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# Writes a picture with no alpha channel, which Google Play refuses, and as small as PNG gets.
publish() { # <from> <to> [width]
  local filter="format=rgb24"
  [ -z "${3:-}" ] || filter="scale=$3:-1:flags=lanczos,$filter"
  ffmpeg -hide_banner -loglevel error -y -i "$1" -vf "$filter" -compression_level 9 -pred mixed "$2"
  dist_detail "$2"
}

case "$platform" in
  android)
    phone="${1:-phone-android17}" tablet="${2:-tablet-android17}"
    bash tools/port/remote/android/app-test.sh --published "$work" "$phone" "$tablet"
    place=ports/remote/android/play/screenshots
    publish "$work/$phone/songs.png" "$place/1-songs.png"
    publish "$work/$phone/queue.png" "$place/2-queue.png"
    publish "$work/$phone/now.png" "$place/3-now.png"
    publish "$work/$phone/favorites.png" "$place/4-favorites.png"
    publish "$work/$phone/share.png" "$place/5-share.png"
    publish "$work/$tablet/songs.png" "$place/tablet-1-songs.png"
    publish "$work/$tablet/queue.png" "$place/tablet-2-queue.png"
    ;;
  ios)
    phone="${1:-iPhone 17}" pad="${2:-iPad (A16)}"
    for device in "$phone" "$pad"; do
      bash tools/port/remote/apple/app-test.sh --published "$work" "$device"
    done
    for screen in songs queue now favorites share; do
      publish "$work/$phone/$screen.png" "docs/images/remote-phone-$screen.png" 600
    done
    publish "$work/$pad/songs.png" docs/images/remote-ipad.png 1400
    ;;
  macos)
    bash tools/port/remote/apple/mac-test.sh --published "$work"
    publish "$work/songs.png" docs/images/remote-mac.png 1400
    ;;
  *)
    echo "$DIST_SCRIPT: say android, ios or macos" >&2
    exit 2
    ;;
esac
