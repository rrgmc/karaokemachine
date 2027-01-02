# shellcheck shell=bash
#
# Finds or starts the Android device that a script works with. Sourced from the repository root, after
# tools/port/ndk.sh.

APP=com.rrgmc.karaokemachine.remotenative
ADB="$(sdk_adb)"
[ -n "$ADB" ] || { echo "${0##*/}: no adb in the Android SDK or on PATH" >&2; exit 1; }

# The virtual device that `with_device` started, until it stopped it.
DEVICE_STARTED=""

# The serial of a running virtual device, or nothing.
serial_of() { # <avd>
  local serial
  for serial in $("$ADB" devices | awk '/^emulator-.*device$/ { print $1 }'); do
    if [ "$("$ADB" -s "$serial" emu avd name 2>/dev/null | head -1 | tr -d '\r')" = "$1" ]; then
      echo "$serial"
      return
    fi
  done
}

# Runs a function on a virtual device: `<function> <avd> -s <serial>`. A device that was off is started
# without a window and stopped again.
with_device() { # <avd> <function>
  local avd="$1" serial status=0
  serial="$(serial_of "$avd")"
  if [ -z "$serial" ]; then
    # `-gpu host`: without it, Android is drawn in software and can show black.
    "$(android_sdk)/emulator/emulator" -avd "$avd" -no-window -no-audio -no-boot-anim -gpu host >/dev/null 2>&1 &
    for _ in $(seq 180); do
      serial="$(serial_of "$avd")"
      [ -n "$serial" ] && [ "$("$ADB" -s "$serial" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break
      sleep 1
    done
    [ -n "$serial" ] || { echo "${0##*/}: $avd did not start" >&2; return 1; }
    DEVICE_STARTED="$serial"
  fi
  "$2" "$avd" -s "$serial" || status=$?
  stop_device
  return "$status"
}

# Stops what `with_device` started. A script calls it from its EXIT trap as well.
stop_device() {
  [ -n "$DEVICE_STARTED" ] || return 0
  "$ADB" -s "$DEVICE_STARTED" emu kill >/dev/null 2>&1 || true
  # The next one would find this one still listed.
  while "$ADB" devices | grep -q "^$DEVICE_STARTED"; do sleep 1; done
  DEVICE_STARTED=""
}

# Awake and unlocked, or nothing is drawn.
wake_device() { # [adb option...]
  "$ADB" "$@" shell "input keyevent KEYCODE_WAKEUP; wm dismiss-keyguard"
}
