#!/usr/bin/env bash
#
# Tests the native remote's Android app on a device: the pieces, the Rust core, and the path from the
# first start to a song in the queue.
#
#   tools/port/remote/android/app-test.sh                         # on the device that is connected
#   tools/port/remote/android/app-test.sh <avd...>                # on these virtual devices, in turn
#   tools/port/remote/android/app-test.sh --only <class> [avd...] # one class of the tests
#   tools/port/remote/android/app-test.sh --pictures <folder> [avd...]
#                                                       # a picture of each screen in each look instead
#   tools/port/remote/android/app-test.sh --published <folder> [avd...]
#                                                       # the pictures for Google Play instead
#
# It compiles the Kotlin and not the Rust core, so run core.sh first. The machine is `km-api`'s double on
# a loopback port, or the one that MACHINE names as this computer sees it, such as 127.0.0.1:8251.
#
# `--pictures` changes the device's dark mode and text size, and puts both back. `--published` also sets the
# size of the screen and what the status bar shows, and puts them back. tools/port/remote/pictures.sh runs it.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/ndk.sh
. tools/port/remote/common.sh
DIST_SCRIPT='app-test'
. tools/port/remote/android/device.sh

PORT=ports/remote/android
TESTS="$APP"
pictures=""
published=""
only=""
while [ $# -gt 0 ]; do
  case "$1" in
    --pictures)
      [ $# -gt 1 ] || { echo "$DIST_SCRIPT: --pictures needs a folder" >&2; exit 2; }
      mkdir -p "$2"
      pictures="$(cd "$2" && pwd)"
      shift
      ;;
    --published)
      [ $# -gt 1 ] || { echo "$DIST_SCRIPT: --published needs a folder" >&2; exit 2; }
      mkdir -p "$2"
      pictures="$(cd "$2" && pwd)"
      published=1
      shift
      ;;
    --only)
      [ $# -gt 1 ] || { echo "$DIST_SCRIPT: --only needs a class, such as app.FindASongTest" >&2; exit 2; }
      only="$TESTS.$2"
      shift
      ;;
    -*) echo "$DIST_SCRIPT: unknown argument: $1" >&2; exit 2 ;;
    *) break ;;
  esac
  shift
done

if ! compgen -G "$PORT/app/src/main/jniLibs/*/lib$NATIVE_LIB.so" >/dev/null; then
  echo "$DIST_SCRIPT: no Rust core -- run tools/port/remote/android/core.sh" >&2
  exit 1
fi

dist_step "building the app and its tests"
bash tools/port/gradle.sh "$PORT" --quiet assembleDebug assembleDebugAndroidTest -Pabis=arm64-v8a

NATIVE_MACHINE_PID=""
songs=300 # several pages
[ -z "$published" ] || songs=evening
[ -n "${MACHINE:-}" ] || native_test_machine "$PORT/app/build/machine.log" "$songs"
trap '[ -z "$NATIVE_MACHINE_PID" ] || kill "$NATIVE_MACHINE_PID" 2>/dev/null || true; stop_device' EXIT

# Runs tests, and shows what failed.
instrument() { # <log> <adb options...> -- <am options...>
  local log="$1" device=()
  shift
  while [ "$1" != -- ]; do device+=("$1"); shift; done
  shift
  # An emulator's name for this computer.
  "$ADB" ${device+"${device[@]}"} shell am instrument -w -e machine "10.0.2.2:${MACHINE##*:}" "$@" \
    "$APP.test/androidx.test.runner.AndroidJUnitRunner" > "$log" 2>&1
  # `am` ends well whatever the tests did.
  if ! grep -q '^OK (' "$log"; then
    echo "$DIST_SCRIPT: failed. From $log:" >&2
    grep -vE '^\s+at (androidx|java|kotlin|org\.junit|android|dalvik)' "$log" | head -80 >&2
    return 1
  fi
}

prepare() { # [adb option...]
  "$ADB" "$@" install -r "$PORT/app/build/outputs/apk/debug/app-debug.apk" >/dev/null
  "$ADB" "$@" install -r "$PORT/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk" >/dev/null
  wake_device "$@"
}

run_tests() { # <name> [adb option...]
  local name="$1" log="$PORT/app/build/test-$1.log" what=()
  shift
  dist_step "testing the app on $name"
  prepare "$@"
  if [ -n "$only" ]; then what=(-e class "$only"); else what=(-e notClass "$TESTS.app.ScreenPictures,$TESTS.app.PublishedPictures"); fi
  instrument "$log" "$@" -- "${what[@]}"
  grep '^OK (' "$log"
}

take_pictures() { # <name> [adb option...]
  local name="$1" night scale look
  shift
  dist_step "taking pictures on $name"
  prepare "$@"
  night="$("$ADB" "$@" shell cmd uimode night | tr -d '\r' | sed 's/.*: *//')"
  scale="$("$ADB" "$@" shell settings get system font_scale | tr -d '\r')"
  local status=0
  for look in light dark largest; do
    "$ADB" "$@" shell cmd uimode night "$([ "$look" = dark ] && echo yes || echo no)" >/dev/null
    "$ADB" "$@" shell settings put system font_scale "$([ "$look" = largest ] && echo 2.0 || echo 1.0)"
    instrument "$PORT/app/build/pictures-$name-$look.log" "$@" -- -e class "$TESTS.app.ScreenPictures" \
      -e look "$look" -e language "$([ "$look" = dark ] && echo pt-BR || echo en)" || { status=1; break; }
  done
  "$ADB" "$@" shell cmd uimode night "$night" >/dev/null
  if [ "$scale" = null ]; then
    "$ADB" "$@" shell settings delete system font_scale >/dev/null
  else
    "$ADB" "$@" shell settings put system font_scale "$scale"
  fi
  fetch_pictures "$name" "$@"
  return "$status"
}

fetch_pictures() { # <name> [adb option...]
  local name="$1"
  shift
  mkdir -p "$pictures/$name"
  "$ADB" "$@" exec-out "run-as $APP tar -c -C files/screens ." | tar -x -C "$pictures/$name"
  "$ADB" "$@" shell "run-as $APP rm -rf files/screens"
  find "$pictures/$name" -name '*.png' | wc -l | xargs printf '  %s pictures\n'
}

status_bar() { # <command and its values> [adb option...]
  local what="$1"
  shift
  "$ADB" "$@" shell am broadcast -a com.android.systemui.demo -e command $what >/dev/null
}

# The pictures that are published: in light and in English, at a size that Google Play takes, with a status
# bar that shows a full battery and no notice. A phone is 1080 by 2160 pixels, and a tablet 2560 by 1440.
take_published() { # <name> [adb option...]
  local name="$1" night size status=0
  shift
  dist_step "taking the published pictures on $name"
  prepare "$@"
  night="$("$ADB" "$@" shell cmd uimode night | tr -d '\r' | sed 's/.*: *//')"
  size="$("$ADB" "$@" shell wm size | sed -n 's/^Physical size: //p' | tr -d '\r')"
  if [ "${size%x*}" -gt "${size#*x}" ]; then size=2560x1440; else size=1080x2160; fi
  "$ADB" "$@" shell wm size "$size"
  "$ADB" "$@" shell cmd uimode night no >/dev/null
  "$ADB" "$@" shell settings put global sysui_demo_allowed 1
  status_bar enter "$@"
  status_bar 'clock -e hhmm 0941' "$@"
  # The demo mode's own way to hide the notices leaves them on Android 17. No mobile network is asked for, so
  # none is drawn.
  "$ADB" "$@" shell cmd statusbar send-disable-flag notification-icons
  status_bar 'battery -e level 100 -e plugged false' "$@"
  status_bar 'network -e wifi show -e level 4 -e fully true' "$@"
  sleep 3 # The system draws the new size.
  instrument "$PORT/app/build/published-$name.log" "$@" -- -e class "$TESTS.app.PublishedPictures" || status=1
  status_bar exit "$@"
  "$ADB" "$@" shell cmd statusbar send-disable-flag none
  "$ADB" "$@" shell settings delete global sysui_demo_allowed >/dev/null
  "$ADB" "$@" shell cmd uimode night "$night" >/dev/null
  "$ADB" "$@" shell wm size reset
  fetch_pictures "$name" "$@"
  return "$status"
}

work=run_tests
[ -z "$pictures" ] || work=take_pictures
[ -z "$published" ] || work=take_published
if [ $# -eq 0 ]; then
  "$work" device
  exit
fi
for avd in "$@"; do with_device "$avd" "$work"; done
