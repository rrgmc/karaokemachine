#!/usr/bin/env bash
#
# Tests the Swift bindings of the native remote on this Mac: loads the library, calls it, and
# receives updates. The test is crates/remote/km-remote-native/tests/swift/main.swift.
#
#   tools/port/remote-native/apple/test.sh
#
# It needs Xcode or its Command Line Tools. The machine it talks to is `km-api`'s double, on a
# loopback port.

set -euo pipefail

cd "$(dirname "$0")/../../../.."

. tools/dist/common.sh
. tools/port/remote-native/common.sh
DIST_SCRIPT=test

native_host_library
library="$(native_host_library_path)"

work="$(dist_target_dir)/native-swift-test"
rm -rf "$work"
mkdir -p "$work"
native_bindgen uniffi-bindgen-swift "$library" "$work" --swift-sources --headers \
  --modulemap --module-name KmRemoteNativeFFI --modulemap-filename module.modulemap

dist_step "compiling the test"
# The bindings are a module of their own in the Swift 5 mode, as in the app: UniFFI's generated async
# code does not conform to the Swift 6 mode. The test does.
swiftc -swift-version 5 -parse-as-library -emit-library -static -emit-module \
  -module-name KmRemoteNative -I "$work" -Xcc -fmodule-map-file="$work/module.modulemap" \
  "$work/KmRemoteNative.swift" -o "$work/libKmRemoteNativeSwift.a" \
  -emit-module-path "$work/KmRemoteNative.swiftmodule"
swiftc -swift-version 6 -warnings-as-errors -I "$work" \
  -Xcc -fmodule-map-file="$work/module.modulemap" \
  crates/remote/km-remote-native/tests/swift/main.swift \
  -L "$work" -lKmRemoteNativeSwift "$library" -o "$work/test"

native_test_machine "$work/machine.log"
dist_step "running the test"
# The library names itself by the path cargo built it at, so nothing has to say where it is.
"$work/test" "$MACHINE"
echo "the Swift bindings work"
