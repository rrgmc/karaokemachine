#!/usr/bin/env bash
#
# Checks that every 64-bit library in an APK or an App Bundle runs on a device with 16 KB memory pages.
#
#   bash tools/port/apk-pages.sh <apk or aab>
#
# Two things have to be right, and a library from Maven can get the first one wrong as easily as one
# of our own: the segments inside each library, and the place of the library inside the APK, which
# Android maps without unpacking it. A device with such pages refuses to load a library that fails
# either. All of these devices are 64-bit, so a 32-bit library is not checked.
#
# **In a bundle, only the segments are checked.** Google Play makes the APKs from it, and places the
# libraries then.

set -euo pipefail

. "$(dirname "$0")/ndk.sh"

[ $# -eq 1 ] || { echo "usage: bash tools/port/apk-pages.sh <apk or aab>" >&2; exit 2; }
apk="$1"
[ -f "$apk" ] || { echo "apk-pages: no such file: $apk" >&2; exit 2; }

ndk_require

case "$apk" in
  *.aab) base=base/ ;;
  *)
    base=""
    zipalign="$(find "$(android_sdk)/build-tools" -maxdepth 2 \( -name zipalign -o -name zipalign.exe \) | sort -V | tail -1)"
    if [ -z "$zipalign" ]; then
      echo "apk-pages: no zipalign in the Android SDK's build-tools" >&2
      exit 1
    fi
    ;;
esac

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
libraries="$(unzip -Z1 "$apk" "${base}lib/*.so" 2>/dev/null | grep -E "^${base}lib/(arm64-v8a|x86_64)/" || true)"
if [ -z "$libraries" ]; then
  echo "   pages   no 64-bit library in $(basename "$apk")"
  exit 0
fi

failed=0
while IFS= read -r library; do
  unzip -p "$apk" "$library" > "$work/library.so"
  # The last column of each LOAD segment is its alignment.
  segments="$("$NDK_BIN/llvm-readelf" -lW "$work/library.so" | awk '$1 == "LOAD" { print $NF }')"
  [ -n "$segments" ] || { echo "apk-pages: cannot read $library" >&2; exit 1; }
  while IFS= read -r alignment; do
    if [ $((alignment)) -lt 16384 ]; then
      echo "apk-pages: $library has a segment aligned to $((alignment)) bytes, and 16384 are needed" >&2
      failed=1
      break
    fi
  done <<< "$segments"
done <<< "$libraries"

if [ -z "$base" ] && ! "$zipalign" -c -P 16 4 "$apk"; then
  echo "apk-pages: a library does not start on a 16 KB boundary inside the APK" >&2
  failed=1
fi

[ "$failed" = 0 ] || exit 1
echo "   pages   $(wc -l <<< "$libraries" | tr -d ' ') 64-bit libraries, all aligned to 16 KB"
