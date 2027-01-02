#!/usr/bin/env bash
#
# Tests what the two macOS setup packages do to a Mac that already has an older one, and what their
# uninstallers leave. It builds no product, installs nothing and needs no password.
#
#   tools/platform/macos/installer-test.sh
#
# Two halves:
#
#   1. **Installer itself is asked** what it would offer. Each Distribution goes into a package with empty
#      components, and `installer -showChoicesXML` reads it without installing. This Mac is newer than the
#      minimum of KM Remote, so the older Mac is a package that asks for a macOS nobody has.
#   2. **The scripts run against a folder that stands for the disk**, with an invented older installation
#      in it. The folder's own SystemVersion.plist says which macOS it is.
#
# **What it cannot show is Installer doing the work.** The second half deletes what an older receipt holds
# and the new payload does not, because Installer does, and it does so at both moments Installer could.
# An installation on a Mac of its own is the proof of the rest.

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
. tools/platform/macos/pkg.sh
DIST_SCRIPT=installer-test

[ "$(dist_platform)" = macos ] || { echo "installer-test: this runs on macOS alone." >&2; exit 1; }
pkg_require_tools

WORK="$(mktemp -d)"
WORK="$(cd -P "$WORK" && pwd)"
trap 'rm -rf "${WORK:?}"' EXIT

CHECKS=0
fail() { echo "installer-test: ${CASE:-}: $*" >&2; exit 1; }
ok() { CHECKS=$((CHECKS + 1)); }
present() { if [ -e "$1" ] || [ -L "$1" ]; then ok; else fail "${1#"$WORK"/} is not there"; fi; }
absent() { if [ -e "$1" ] || [ -L "$1" ]; then fail "${1#"$WORK"/} is still there"; else ok; fi; }
says() { if [ "$1" = "$2" ]; then ok; else fail "expected '$2', found '$1'"; fi; }

OLD=1.42.0
NEW=9.0.0
REFUSED=99.0

# -- 1. what Installer offers ------------------------------------------------------------------------

dist_step "asking Installer what each package offers"
mkdir -p "$WORK/pkgs" "$WORK/resources"
printf '<!DOCTYPE html><p>x</p>\n' | tee "$WORK/resources/readme.html" > "$WORK/resources/conclusion.html"
for id in $(sed -n 's/.*<pkg-ref id="\([^"]*\)" version.*/\1/p' tools/platform/macos/pkg{,-remote}/distribution.xml); do
  name="${id#com.rrgmc.}"
  pkgbuild --nopayload --identifier "$id" --version "$NEW" "$WORK/pkgs/${name/./-}.pkg" > /dev/null
done

archive() { # <resource folder> <first macOS of KM Remote> -> prints the package
  local out="$WORK/$1-$2"
  sed -e "s/@VERSION@/$NEW/g" -e "s/@ARCHS@/arm64,x86_64/g" -e "s/@REMOTE_MIN@/$2/g" -e 's/@BANK_[A-Z]*@/x/g' \
    "tools/platform/macos/$1/distribution.xml" > "$out.xml"
  productbuild --distribution "$out.xml" --package-path "$WORK/pkgs" --resources "$WORK/resources" \
    "$out.pkg" > /dev/null
  printf '%s' "$out.pkg"
}
choice() { # <package> <choice> -> prints "visible selected enabled", as 1 or 0
  installer -pkg "$1" -showChoicesXML -target / > "$WORK/choices.plist"
  python3 - "$WORK/choices.plist" "$2" <<'PY'
import plistlib, sys
def walk(items):
    for item in items:
        yield item
        yield from walk(item.get("childItems", []))
with open(sys.argv[1], "rb") as f:
    for item in walk(plistlib.load(f)):
        if item["choiceIdentifier"] == sys.argv[2]:
            print(*(int(item[k]) for k in ("choiceIsVisible", "choiceIsSelected", "choiceIsEnabled")))
PY
}

CASE="the all-in-one where KM Remote runs"
pkg="$(archive pkg "$DIST_REMOTE_MIN_MACOS")"
says "$(choice "$pkg" remote)" "1 1 1"
says "$(choice "$pkg" machine)" "1 1 1"

CASE="the all-in-one where KM Remote does not run"
pkg="$(archive pkg "$REFUSED")"
says "$(choice "$pkg" remote)" "0 0 0"
for other in machine builder simple sync admin library tools soundfont; do
  says "$(choice "$pkg" "$other")" "1 1 1"
done
says "$(choice "$pkg" docs)" "0 1 0"

CASE="the remote alone where it runs"
pkg="$(archive pkg-remote "$DIST_REMOTE_MIN_MACOS")"
says "$(choice "$pkg" app)" "0 1 0"

CASE="the remote alone where it does not run"
pkg="$(archive pkg-remote "$REFUSED")"
if said="$(installer -pkg "$pkg" -showChoicesXML -target / 2>&1)"; then
  fail "Installer accepts it"
fi
case "$said" in
  *"KM Remote needs macOS $REFUSED or later"*) ok ;;
  *) fail "Installer refuses it without saying why: $said" ;;
esac

# -- 2. the scripts ------------------------------------------------------------------------------------

dist_step "updating and removing invented installations"

PREFIX=usr/local/karaokemachine
PAPERS=usr/local/km-remote
APP_IN="Applications/$DIST_REMOTE_NAME.app"
ACCOUNT=somebody

mkdir -p "$WORK/scripts/tools" "$WORK/scripts/docs" "$WORK/scripts/remote" "$WORK/bundle/$DIST_REMOTE_NAME.app"
pkg_command_scripts "$WORK/scripts/tools" "$WORK/scripts/docs"
pkg_bundle_refresh_prelude "$WORK/bundle" "$WORK/scripts/remote/postinstall"
chmod 755 "$WORK/scripts/remote/postinstall"
for script in "$WORK"/scripts/*/*; do sh -n "$script"; done

use() { # <name> -- makes that folder the disk of the next steps
  ROOT="$WORK/disks/$1"
  RECEIPTS="$ROOT/private/var/db/receipts"
}
disk() { # <macOS version> -- a new disk, with what is somebody else's already on it
  DISKS=$((${DISKS:-0} + 1))
  use "$DISKS"
  mkdir -p "$ROOT/Applications" "$ROOT/usr/local/bin" "$RECEIPTS" "$ROOT/System/Library/CoreServices" \
           "$ROOT/Users/$ACCOUNT/Library/Application Support/km-remote"
  ln -s private/var "$ROOT/var"
  echo favorites > "$ROOT/Users/$ACCOUNT/Library/Application Support/km-remote/favorites.sqlite"
  macos "$1"
  app "Another App" org.example.another 1.0
  ln -s /usr/local/another/km-video-fetch "$ROOT/usr/local/bin/km-video-fetch"
  receipt com.rrgmc.km-video-tools 1.0
}
macos() { # <version>
  printf '{"ProductVersion":"%s"}' "$1" \
    | plutil -convert xml1 -o "$ROOT/System/Library/CoreServices/SystemVersion.plist" -
}
app() { # <name> <bundle id> <version>
  mkdir -p "$ROOT/Applications/$1.app/Contents"
  printf '{"CFBundleIdentifier":"%s","CFBundleShortVersionString":"%s"}' "$2" "$3" \
    | plutil -convert xml1 -o "$ROOT/Applications/$1.app/Contents/Info.plist" -
}
receipt() { # <package id> <version>
  mkdir -p "$WORK/nothing"
  mkbom "$WORK/nothing" "$RECEIPTS/$1.bom"
  printf '{"PackageIdentifier":"%s","PackageVersion":"%s","InstallPrefixPath":"/","InstallProcessName":"installer","PackageFileName":"x.pkg"}' "$1" "$2" \
    | plutil -convert xml1 -o "$RECEIPTS/$1.plist" -
  plutil -insert InstallDate -date 2026-01-01T00:00:00Z "$RECEIPTS/$1.plist"
}
receipt_version() { pkgutil --volume "$ROOT" --pkg-info "$1" 2>/dev/null | sed -n 's/^version: //p'; }
receipts_of() { pkgutil --volume "$ROOT" --pkgs | grep -c "^com\.rrgmc\.$1\." || true; }
app_version() {
  plutil -extract CFBundleShortVersionString raw -o - "$ROOT/$APP_IN/Contents/Info.plist" 2>/dev/null || true
}
command_says() { # -- what the km-remote of this disk prints; its link is absolute, as on a real one
  local target
  target="$(readlink "$ROOT/usr/local/bin/km-remote" || true)"
  if [ -n "$target" ] && [ -x "$ROOT$target" ]; then "$ROOT$target"; fi
}
program() { # <path> <what it prints>
  printf '#!/bin/sh\necho "%s"\n' "$2" > "$1"
  chmod 755 "$1"
}
uninstaller() { # <template> <resource folder> <folder on the disk>
  pkg_fill_uninstaller "$1" "tools/platform/macos/$2/data-locations.txt" "$NEW" "$ROOT/$3/uninstall.sh"
  chmod 755 "$ROOT/$3/uninstall.sh"
}

old_all() { # -- what the released 1.42.0 all-in-one places, as far as this is about it
  local t c
  mkdir -p "$ROOT/$PREFIX/lib"
  for t in "${PKG_TOOL_COMMANDS[@]}" km-remote; do
    program "$ROOT/$PREFIX/$t" "$t $OLD"
    echo "$t" > "$ROOT/$PREFIX/README-$t.txt"
    ln -s "/$PREFIX/$t" "$ROOT/usr/local/bin/$t"
  done
  app "$DIST_REMOTE_NAME" "$DIST_REMOTE_ID" "$OLD"
  app "KM Admin" com.karaokemachine.admin "$OLD"
  for c in remote admin tools docs; do receipt "com.rrgmc.karaokemachine.$c" "$OLD"; done
}
old_remote() { # -- and the released 1.42.0 package of the remote alone, which places no command
  local c
  mkdir -p "$ROOT/$PAPERS"
  echo old > "$ROOT/$PAPERS/README.txt"
  app "$DIST_REMOTE_NAME" "$DIST_REMOTE_ID" "$OLD"
  for c in app docs; do receipt "com.rrgmc.km-remote.$c" "$OLD"; done
}

script() { # <component> <preinstall|postinstall> <install location>
  if [ -f "$WORK/scripts/$1/$2" ]; then
    "$WORK/scripts/$1/$2" /x.pkg "$ROOT/$3" "$ROOT" || fail "the $2 of $1 failed"
  fi
}
obsolete() { # -- Installer deletes what an older receipt holds and the new payload does not
  rm -f "${ROOT:?}/${PREFIX:?}/km-remote" "${ROOT:?}/${PREFIX:?}/README-km-remote.txt"
}
new_all() { # <before|after: when Installer deletes> <0 or 1: is the remote offered here>
  local t c
  script tools preinstall "$PREFIX"
  script docs preinstall "$PREFIX"
  if [ "$1" = before ]; then obsolete; fi
  if [ "$2" -eq 1 ]; then
    app "$DIST_REMOTE_NAME" "$DIST_REMOTE_ID" "$NEW"
    script remote postinstall Applications
  fi
  app "KM Admin" com.karaokemachine.admin "$NEW"
  mkdir -p "$ROOT/$PREFIX"
  for t in "${PKG_TOOL_COMMANDS[@]}"; do program "$ROOT/$PREFIX/$t" "$t $NEW"; done
  uninstaller tools/platform/macos/uninstall.sh pkg "$PREFIX"
  script tools postinstall "$PREFIX"
  script docs postinstall "$PREFIX"
  if [ "$1" = after ]; then obsolete; fi
  for c in admin tools docs; do receipt "com.rrgmc.karaokemachine.$c" "$NEW"; done
  if [ "$2" -eq 1 ]; then receipt com.rrgmc.karaokemachine.remote "$NEW"; fi
}
new_remote() {
  local c
  app "$DIST_REMOTE_NAME" "$DIST_REMOTE_ID" "$NEW"
  script remote postinstall Applications
  mkdir -p "$ROOT/$PAPERS"
  uninstaller tools/platform/macos/uninstall-remote.sh pkg-remote "$PAPERS"
  for c in app docs; do receipt "com.rrgmc.km-remote.$c" "$NEW"; done
}

no_command() {
  absent "$ROOT/usr/local/bin/km-remote"
  absent "$ROOT/$PREFIX/km-remote"
  absent "$ROOT/$PREFIX/README-km-remote.txt"
  absent "$ROOT/$PREFIX/web-remote"
}
others_untouched() {
  present "$ROOT/Applications/Another App.app"
  says "$(readlink "$ROOT/usr/local/bin/km-video-fetch")" /usr/local/another/km-video-fetch
  says "$(receipt_version com.rrgmc.km-video-tools)" 1.0
  says "$(cat "$ROOT/Users/$ACCOUNT/Library/Application Support/km-remote/favorites.sqlite")" favorites
}
names_the_data() { # <what the uninstaller printed>
  case "$1" in
    *"Library/Application Support/km-remote "*) ok ;;
    *) fail "the uninstaller does not name the remote's folder" ;;
  esac
}
remove_all() {
  local before t
  before="$(cd "$ROOT" && find . | sort)"
  "$ROOT/$PREFIX/uninstall.sh" --dry-run --root="$ROOT" > /dev/null
  says "$(cd "$ROOT" && find . | sort)" "$before"
  names_the_data "$("$ROOT/$PREFIX/uninstall.sh" --root="$ROOT")"
  absent "$ROOT/$PREFIX"
  absent "$ROOT/Applications/KM Admin.app"
  for t in "${PKG_TOOL_COMMANDS[@]}"; do absent "$ROOT/usr/local/bin/$t"; done
  says "$(receipts_of karaokemachine)" 0
  others_untouched
}
remove_remote() {
  names_the_data "$("$ROOT/$PAPERS/uninstall.sh" --root="$ROOT")"
  absent "$ROOT/$PAPERS"
  says "$(receipts_of km-remote)" 0
  others_untouched
}

for version in 14.0 15.6.1 "$(sw_vers -productVersion)"; do
  for when in before after; do
    CASE="macOS $version, over the 1.42.0 all-in-one, deleting $when the scripts"
    disk "$version"; old_all; new_all "$when" 1
    says "$(app_version)" "$NEW"
    says "$(receipt_version com.rrgmc.karaokemachine.remote)" "$NEW"
    no_command
    says "$(readlink "$ROOT/usr/local/bin/km-pack")" "/$PREFIX/km-pack"
    others_untouched
    remove_all
    absent "$ROOT/$APP_IN"
  done

  CASE="macOS $version, the remote alone over its 1.42.0"
  disk "$version"; old_remote; new_remote
  says "$(app_version)" "$NEW"
  says "$(receipt_version com.rrgmc.km-remote.app)" "$NEW"
  absent "$ROOT/usr/local/bin/km-remote"
  remove_remote
  absent "$ROOT/$APP_IN"

  CASE="macOS $version, both over both, the all-in-one removed first"
  disk "$version"; old_all; old_remote; new_all before 1; new_remote
  no_command
  remove_all
  says "$(app_version)" "$NEW"
  remove_remote
  absent "$ROOT/$APP_IN"

  CASE="macOS $version, both over both, the remote removed first"
  disk "$version"; old_all; old_remote; new_remote; new_all after 1
  remove_remote
  says "$(app_version)" "$NEW"
  remove_all
  absent "$ROOT/$APP_IN"

  CASE="macOS $version, the remote alone beside a 1.42.0 all-in-one"
  disk "$version"; old_all; new_remote
  says "$(app_version)" "$NEW"
  says "$(command_says)" "km-remote $OLD"

  CASE="macOS $version, the all-in-one over nothing"
  disk "$version"; new_all before 1
  says "$(app_version)" "$NEW"
  no_command
  remove_all
  absent "$ROOT/$APP_IN"
done

for version in 11.0 13.7.8; do
  for when in before after; do
    CASE="macOS $version, over the 1.42.0 all-in-one, deleting $when the scripts"
    disk "$version"; old_all; new_all "$when" 0
    says "$(app_version)" "$OLD"
    says "$(receipt_version com.rrgmc.karaokemachine.remote)" "$OLD"
    says "$(command_says)" "km-remote $OLD"
    present "$ROOT/$PREFIX/web-remote/README-km-remote.txt"
    says "$("$ROOT/$PREFIX/km-pack")" "km-pack $NEW"

    CASE="macOS $version, a second update, deleting $when the scripts"
    new_all "$when" 0
    says "$(app_version)" "$OLD"
    says "$(command_says)" "km-remote $OLD"

    CASE="macOS $version, then macOS 14 and another update, deleting $when the scripts"
    updated="$DISKS"
    cp -Rp "$ROOT" "$WORK/disks/$updated-later"
    use "$updated-later"
    macos 14.0; new_all "$when" 1
    says "$(app_version)" "$NEW"
    no_command

    CASE="macOS $version, removing what two updates left"
    use "$updated"
    remove_all
    absent "$ROOT/$APP_IN"
    absent "$ROOT/usr/local/bin/km-remote"
  done

  CASE="macOS $version, the all-in-one over both"
  disk "$version"; old_all; old_remote; new_all before 0
  says "$(app_version)" "$OLD"
  says "$(command_says)" "km-remote $OLD"
  remove_all
  says "$(app_version)" "$OLD"
  says "$(receipt_version com.rrgmc.km-remote.app)" "$OLD"

  CASE="macOS $version, the all-in-one beside a 1.42.0 remote alone"
  disk "$version"; old_remote; new_all before 0
  says "$(app_version)" "$OLD"
  no_command

  CASE="macOS $version, the all-in-one over nothing"
  disk "$version"; new_all before 0
  absent "$ROOT/$APP_IN"
  no_command
done

for record in "13.7.8 0" "15.6.1 1"; do
  version="${record% *}"
  CASE="macOS $version, a km-remote link that is somebody else's"
  disk "$version"; old_all
  ln -sfn /usr/local/another/km-remote "$ROOT/usr/local/bin/km-remote"
  new_all before "${record#* }"
  says "$(readlink "$ROOT/usr/local/bin/km-remote")" /usr/local/another/km-remote
  remove_all
  says "$(readlink "$ROOT/usr/local/bin/km-remote")" /usr/local/another/km-remote

  CASE="macOS $version, a km-remote program that is somebody else's"
  disk "$version"; old_all
  ln -sfn /dev/null "$ROOT/usr/local/bin/km-remote"
  program "$WORK/mine" mine
  mv "$WORK/mine" "$ROOT/usr/local/bin/km-remote"
  new_all after "${record#* }"
  says "$("$ROOT/usr/local/bin/km-remote")" mine
  remove_all
  says "$("$ROOT/usr/local/bin/km-remote")" mine
done

CASE="a disk that does not say its macOS"
disk 15.0; old_all
echo damaged > "$ROOT/System/Library/CoreServices/SystemVersion.plist"
script tools preinstall "$PREFIX"
script docs postinstall "$PREFIX"
says "$(command_says)" "km-remote $OLD"

echo "verified: $CHECKS checks. Installer offers KM Remote from macOS $DIST_REMOTE_MIN_MACOS and refuses the package of"
echo "          the remote alone before it. An update takes the km-remote command where KM Remote runs"
echo "          and keeps it where it does not. Both uninstallers leave what is not theirs."
