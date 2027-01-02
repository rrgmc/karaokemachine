#!/usr/bin/env bash
#
# Builds and stages the remote that both macOS setup programs install: the native app, signed.
#
#   tools/platform/macos/remote-app.sh       # build it in release, sign it, stage it
#   tools/platform/macos/remote-app.sh -v    # ...watching the build
#
#   -> dist/km-remote/macos/KM Remote.app
#
# **Do not start what this makes on a Mac whose remote you use.** It has the released app's ID, so it
# opens that remote's favorites. A debug build of tools/port/remote/apple/build.sh is the one to try
# things in.
#
# **It signs the app again after Xcode did**, for two reasons. Xcode adds `get-task-allow` to an app that
# it does not archive, and notarization refuses that entitlement. And the two license texts go into the
# bundle here, which breaks a seal made before.
#
# **The hardened runtime is on in an ad-hoc build too**, where `dist_codesign` leaves it off for the rest.
# This is the one application here with an entitlement, and a build without the runtime would read the
# camera with or without it.
#
# Prerequisites: Xcode, xcodegen and the Rust target, which the build script checks.

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
. tools/platform/macos/pkg.sh
DIST_SCRIPT=remote-app

for arg in "$@"; do
  case "$arg" in
    -v|--verbose) DIST_VERBOSE=1 ;;
    -h|--help) echo "usage: tools/platform/macos/remote-app.sh [-v]"; exit 0 ;;
    *) echo "remote-app: unknown option $arg" >&2; exit 2 ;;
  esac
done

if [ "$(dist_host_triple)" != aarch64-apple-darwin ]; then
  echo "remote-app: the native remote is built for Apple silicon, on Apple silicon; this is" >&2
  echo "            $(dist_host_triple)." >&2
  exit 1
fi

dist_step "building the native remote"
dist_run "$(basename "$DIST_REMOTE_BUILD")" bash "$DIST_REMOTE_BUILD" --package

BUILT="$DIST_REMOTE_PORT/build/dd/Build/Products/Release/$DIST_REMOTE_NAME.app"
if [ ! -d "$BUILT" ]; then
  echo "remote-app: $DIST_REMOTE_BUILD --package made no $BUILT." >&2
  exit 1
fi

dist_macos_bundle_writable "$DIST_REMOTE_STAGED"
rm -rf "${DIST_REMOTE_STAGED:?}"
mkdir -p "$(dirname "$DIST_REMOTE_STAGED")"
ditto "$BUILT" "$DIST_REMOTE_STAGED"
# Xcode's own copy goes, and Launch Services forgets it: it is a second application with the released
# app's ID, in a folder where nobody would look for it.
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister \
  -u "$PWD/$BUILT" >/dev/null 2>&1 || true
rm -rf "${BUILT:?}"
dist_stage_app_licenses "$DIST_REMOTE_STAGED/Contents/Resources"
dist_codesign --options runtime --entitlements "$PKG_REMOTE_ENTITLEMENTS" "$DIST_REMOTE_STAGED"
pkg_verify_remote_app "$DIST_REMOTE_STAGED" "$(dist_manifest_version)"
# The Finder caches an icon for each path, and a touched bundle is one it reads again.
touch "$DIST_REMOTE_STAGED"

echo "staged $DIST_REMOTE_STAGED"
printf '  signing   %s, hardened runtime\n' "$(dist_signing_note)"
