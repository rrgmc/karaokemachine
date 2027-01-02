#!/usr/bin/env bash
#
# Updates a released app on a virtual device to the one built here, and looks for everything that somebody
# had in it.
#
#   tools/port/remote/android/update-test.sh <released .apk> <new .apk> <avd...>
#
# The released one is the .apk of release 1.42.0, the last with the web-based remote, and the new one a release
# build, whose unused code is taken out. **The script signs a copy of both with a key that it makes for
# itself**, because Android refuses an update that another key signed.
#
# It uses the released app as somebody does: a machine's address, two folders of favorites, a name and a
# second singer, an access code, another language, the switch for more controls, and the icon on the home
# screen. Then it updates, and looks at the new app's screens:
#
#   - while the released app is on the screen
#   - first without a network and without the permission that Android 17 asks for, then with both
#   - at another start, which must take nothing over again
#   - from a released app that was never opened
#
# The app must not be on the device before, and is not on it afterwards. An icon on the home screen stays as
# long as the app, so Android removes that as well. The pictures of each screen are in the folder that the
# script names at its end.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/ndk.sh
. tools/port/remote/common.sh
DIST_SCRIPT='update-test'
. tools/port/remote/android/device.sh

if [ $# -lt 3 ]; then
  sed -n '3,6s/^# \{0,1\}//p' "$0" >&2
  exit 2
fi
for apk in "$1" "$2"; do [ -f "$apk" ] || { echo "$DIST_SCRIPT: no $apk" >&2; exit 2; }; done
OLD="$1"
NEW="$2"
shift 2

WORK=ports/remote/android/app/build/update-test
rm -rf "$WORK"
mkdir -p "$WORK"
WORK="$(cd "$WORK" && pwd)"

dist_step "signing both apps with a key of this test"
tools="$(ls -d "$(android_sdk)"/build-tools/* | sort -V | tail -1)"
keytool -genkeypair -keystore "$WORK/key" -storepass for-this-test -alias test -keyalg RSA \
  -dname "CN=update test" -validity 2 2>/dev/null
"$tools/apksigner" sign --ks "$WORK/key" --ks-pass pass:for-this-test --out "$WORK/released.apk" "$OLD"
"$tools/apksigner" sign --ks "$WORK/key" --ks-pass pass:for-this-test --out "$WORK/new.apk" "$NEW"
for apk in released new; do
  echo "  $apk  $("$tools/aapt2" dump badging "$WORK/$apk.apk" | sed -n "s/^package: //p")"
done

NATIVE_MACHINE_PID=""
update() { # <avd> -s <serial>
  dist_step "updating on $1"
  # A machine for each device, because the second one would find the first one's singers in the queue.
  native_test_machine "$WORK/machine-$1.log" 60 || return
  trap '[ -z "$NATIVE_MACHINE_PID" ] || kill "$NATIVE_MACHINE_PID" 2>/dev/null || true; stop_device' EXIT
  wake_device -s "$3"
  # `with_device` runs this where `set -e` is off.
  local status=0
  python3 tools/port/remote/android/update-test.py "$ADB" "$3" "$WORK" "${MACHINE#http://}" \
    "$WORK/released.apk" "$WORK/new.apk" || status=$?
  kill "$NATIVE_MACHINE_PID" 2>/dev/null || true
  return "$status"
}
for avd in "$@"; do with_device "$avd" update; done
dist_step "nothing was lost"
echo "  the pictures are in $WORK"
