#!/usr/bin/env bash
#
# Tests the Kotlin bindings of the native remote on this computer: loads the library, calls it, and
# receives updates. The test is in crates/remote/km-remote-native/tests/kotlin.
#
#   tools/port/remote-native/android/test.sh
#
# It needs a JDK 17 or newer, and neither the Android SDK nor the NDK. Gradle downloads the Kotlin
# compiler, at the version the app uses. The machine it talks to is `km-api`'s double, on a loopback
# port.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/remote-native/common.sh
DIST_SCRIPT=test

native_host_library
library="$(native_host_library_path)"

root="$PWD"
work="$(dist_target_dir)/native-kotlin-test"
rm -rf "$work"
mkdir -p "$work/bindings"
native_bindgen uniffi-bindgen generate "$library" --language kotlin --no-format \
  --out-dir "$work/bindings"

native_test_machine "$work/machine.log"
dist_step "running the test"
KM_TEST_MACHINE="$MACHINE" bash ports/remote-native/android/gradlew \
  -p "$root/crates/remote/km-remote-native/tests/kotlin" --quiet \
  -Pbindings="$work/bindings" -Plibrary="$(dirname "$library")" test
echo "the Kotlin bindings work"
