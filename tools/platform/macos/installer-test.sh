#!/usr/bin/env bash
#
# Tests what the two macOS setup packages do to a Mac that already has an older one, and what their
# uninstallers leave. It builds no product, installs nothing and needs no password.
#
#   tools/platform/macos/installer-test.sh
#   tools/platform/macos/installer-test.sh --released <folder>
#                     # with the two packages of release 1.42.0 in that folder: is released-1.42.0.txt true?
#
# Two halves:
#
#   1. **Installer itself is asked** what it would offer. Each Distribution goes into a package with empty
#      components, and `installer -showChoicesXML` reads it without installing. This Mac is newer than the
#      minimum of KM Remote, so the older Mac is a package that asks for a macOS nobody has.
#   2. **The scripts run against a folder that stands for the disk**, with an older installation in it. The
#      folder's own SystemVersion.plist says which macOS it is. The older installation has every file, link
#      and receipt of release 1.42.0, which released-1.42.0.txt names, and nothing in the files. After an
#      uninstaller, the disk has to be what it was before the older installation, file by file.
#
# **What it cannot show is Installer doing the work.** The second half deletes what an older receipt holds
# and the new payload does not, because Installer does, and it does so at both moments Installer could.
# An installation on a Mac of its own is the proof of the rest.

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
. tools/platform/macos/pkg.sh
DIST_SCRIPT=installer-test

RELEASED=""
case "${1:-}" in
  "") ;;
  --released) RELEASED="${2:?--released needs the folder with the two packages}" ;;
  *) echo "installer-test: unknown option $1" >&2; exit 2 ;;
esac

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

# What the two packages of the release before the native remote place: receipt, file, and the ID of the
# application whose Info.plist the file is, with tabs between. A receipt without files has a line too.
RELEASED_FILES="tools/platform/macos/released-$OLD.txt"

released_files() { # <folder with the packages>
  python3 - "$1" "$OLD" "$WORK/released" <<'PY'
import pathlib, subprocess, sys
import xml.etree.ElementTree as xml
folder, version, work = sys.argv[1:]
lines = []
for name in ("karaokemachine", "km-remote"):
    package, = pathlib.Path(folder).glob(f"{name}-setup-{version}-macos-*.pkg")
    out = pathlib.Path(work, name)
    out.parent.mkdir(exist_ok=True)
    subprocess.run(["pkgutil", "--expand", package, out], check=True)
    for info in sorted(out.glob("*.pkg/PackageInfo")):
        root = xml.parse(info).getroot()
        receipt, place = root.get("identifier"), root.get("install-location", "")
        apps = {b.get("path")[2:]: b.get("id") for b in root.findall("bundle")}
        bom = info.parent / "Bom"
        files = subprocess.run(["lsbom", "-f", "-l", "-s", bom], check=True, capture_output=True,
                               text=True).stdout.splitlines() if bom.exists() else []
        for file in files or [""]:
            file = file[2:]  # without its "./"
            app = apps.get(file[: -len("/Contents/Info.plist")], "") if file.endswith(".app/Contents/Info.plist") else ""
            lines.append("\t".join([receipt, f"{place}/{file}".lstrip("/") if file else "", app]).rstrip())
print("\n".join(sorted(lines)))
PY
}
if [ -n "$RELEASED" ]; then
  released_files "$RELEASED" > "$WORK/$OLD.txt"
  diff "$RELEASED_FILES" "$WORK/$OLD.txt" || { echo "installer-test: $RELEASED_FILES is not what the packages place." >&2; exit 1; }
  echo "verified: $RELEASED_FILES names what the two packages of $OLD place."
  exit
fi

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
  everything > "$WORK/disks/$DISKS.before"
}
everything() { (cd "$ROOT" && find . | sort); }
as_before() { # -- nothing of ours is left, and nothing else is gone
  local changed
  if changed="$(everything | diff "$WORK/disks/$DISKS.before" -)"; then ok; else fail "the disk is not what it was:
$changed"; fi
}
macos() { # <version>
  printf '{"ProductVersion":"%s"}' "$1" \
    | plutil -convert xml1 -o "$ROOT/System/Library/CoreServices/SystemVersion.plist" -
}
app() { # <name> <bundle id> <version>
  mkdir -p "$ROOT/Applications/$1.app/Contents"
  cat > "$ROOT/Applications/$1.app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>$2</string>
<key>CFBundleShortVersionString</key><string>$3</string>
</dict></plist>
PLIST
}
receipt() { # <package id> <version>
  [ -f "$WORK/nothing.bom" ] || { mkdir -p "$WORK/nothing"; mkbom "$WORK/nothing" "$WORK/nothing.bom"; }
  cp "$WORK/nothing.bom" "$RECEIPTS/$1.bom"
  cat > "$RECEIPTS/$1.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>PackageIdentifier</key><string>$1</string>
<key>PackageVersion</key><string>$2</string>
<key>PackageFileName</key><string>x.pkg</string>
<key>InstallPrefixPath</key><string>/</string>
<key>InstallProcessName</key><string>installer</string>
<key>InstallDate</key><date>2026-01-01T00:00:00Z</date>
</dict></plist>
PLIST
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

files_of() { # <receipt> -- what the released 1.42.0 placed for it
  awk -F '\t' -v id="$1" '$1 == id && $2 != "" { print $2 }' "$RELEASED_FILES"
}
place() { # <file on the disk> [what is in it]
  mkdir -p "$(dirname "$ROOT/$1")"
  printf '%s\n' "${2:-}" > "$ROOT/$1"
}
machine_command() { # -- the one command that is no link, with the text the package writes
  sed -n "/<<'SHIM'/,/^SHIM$/p" tools/platform/macos/installer.sh | sed -e 1d -e '$d' > "$ROOT/usr/local/bin/karaokemachine"
  grep -q 'Installed by the KaraokeMachine setup package' "$ROOT/usr/local/bin/karaokemachine" || fail "no shim"
}
released() { # <all|remote> <receipt prefix> -- makes that installation once, for `old` to copy
  local id file bundle
  use "released-$1"
  mkdir -p "$RECEIPTS"
  while IFS=$'\t' read -r id file bundle; do
    case "$id" in "$2".*) ;; *) continue ;; esac
    [ -f "$RECEIPTS/$id.plist" ] || receipt "$id" "$OLD"
    case "$file" in
      "") ;;
      */Contents/Info.plist) file="${file#Applications/}"; app "${file%.app/*}" "$bundle" "$OLD" ;;
      */lib/*|*.txt|*.sh|*.command|*.app/*) place "$file" ;;
      *) place "$file"; program "$ROOT/$file" "${file##*/} $OLD" ;;
    esac
  done < "$RELEASED_FILES"
}
released all com.rrgmc.karaokemachine
released remote com.rrgmc.km-remote

old_all() { # -- the released all-in-one, with everything ticked, and what its scripts wrote
  local file
  cp -Rp "$WORK/disks/released-all/." "$ROOT"
  for file in $(files_of com.rrgmc.karaokemachine.tools); do
    case "$file" in */lib/*) ;; *) ln -s "/$file" "$ROOT/usr/local/bin/${file##*/}" ;; esac
  done
  machine_command
}
old_remote() { # -- and the released package of the remote alone, which places no command
  cp -Rp "$WORK/disks/released-remote/." "$ROOT"
}
old_app_whole() { # -- every file of the older application, for a Mac that keeps it
  local file
  while IFS= read -r file; do present "$ROOT/$file"; done < <(files_of com.rrgmc.karaokemachine.remote)
}

script() { # <component> <preinstall|postinstall> <install location>
  if [ -f "$WORK/scripts/$1/$2" ]; then
    "$WORK/scripts/$1/$2" /x.pkg "$ROOT/$3" "$ROOT" || fail "the $2 of $1 failed"
  fi
}
replace_app() { # <name> <bundle id> -- a new version of it; nothing of the older one stays inside
  rm -rf "${ROOT:?}/Applications/$1.app"
  app "$1" "$2" "$NEW"
}
new_files() { # <tools|docs> -- what the component places now: the commands it knows, and what never was one
  local file command
  while IFS= read -r file; do
    command="${file##*/}"; command="${command#README-}"; command="${command%.txt}"
    case "$file" in
      */km-*|*/README-*) case " ${PKG_TOOL_COMMANDS[*]} " in *" $command "*) ;; *) continue ;; esac ;;
    esac
    printf '%s\n' "$file"
  done < <(files_of "com.rrgmc.karaokemachine.$1")
}
obsolete() { # -- Installer deletes what an older receipt holds and the new payload does not
  local component file
  for component in tools docs; do
    while IFS= read -r file; do
      rm -f "${ROOT:?}/$file"
    done < <(files_of "com.rrgmc.karaokemachine.$component" | grep -vxF "$(new_files "$component")")
  done
}
new_all() { # <before|after: when Installer deletes> <0 or 1: is the remote offered here>
  local id file bundle component
  script tools preinstall "$PREFIX"
  script docs preinstall "$PREFIX"
  if [ "$1" = before ]; then obsolete; fi
  while IFS=$'\t' read -r id file bundle; do
    case "$id" in com.rrgmc.karaokemachine.*) ;; *) continue ;; esac
    [ -n "$bundle" ] || continue
    if [ "$id" = com.rrgmc.karaokemachine.remote ] && [ "$2" -eq 0 ]; then continue; fi
    file="${file#Applications/}"
    replace_app "${file%.app/*}" "$bundle"
  done < "$RELEASED_FILES"
  if [ "$2" -eq 1 ]; then script remote postinstall Applications; fi
  for component in tools docs; do
    while IFS= read -r file; do
      place "$file"
      case "$file" in */km-*) program "$ROOT/$file" "${file##*/} $NEW" ;; esac
    done < <(new_files "$component")
  done
  uninstaller tools/platform/macos/uninstall.sh pkg "$PREFIX"
  machine_command
  script tools postinstall "$PREFIX"
  script docs postinstall "$PREFIX"
  if [ "$1" = after ]; then obsolete; fi
  for id in $(cut -f 1 "$RELEASED_FILES" | grep '^com\.rrgmc\.karaokemachine\.' | sort -u); do
    if [ "$id" = com.rrgmc.karaokemachine.remote ] && [ "$2" -eq 0 ]; then continue; fi
    receipt "$id" "$NEW"
  done
}
new_remote() {
  local file
  replace_app "$DIST_REMOTE_NAME" "$DIST_REMOTE_ID"
  script remote postinstall Applications
  while IFS= read -r file; do place "$file"; done < <(files_of com.rrgmc.km-remote.docs)
  uninstaller tools/platform/macos/uninstall-remote.sh pkg-remote "$PAPERS"
  for file in app docs; do receipt "com.rrgmc.km-remote.$file" "$NEW"; done
}

no_command() {
  absent "$ROOT/usr/local/bin/km-remote"
  absent "$ROOT/$PREFIX/km-remote"
  absent "$ROOT/$PREFIX/README-km-remote.txt"
  absent "$ROOT/$PREFIX/web-remote"
}
commands_are_new() {
  local t
  for t in "${PKG_TOOL_COMMANDS[@]}"; do
    says "$("$ROOT/$PREFIX/$t")" "$t $NEW"
    says "$(readlink "$ROOT/usr/local/bin/$t")" "/$PREFIX/$t"
  done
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
    commands_are_new
    others_untouched
    remove_all
    absent "$ROOT/$APP_IN"
    as_before
  done

  CASE="macOS $version, the remote alone over its 1.42.0"
  disk "$version"; old_remote; new_remote
  says "$(app_version)" "$NEW"
  says "$(receipt_version com.rrgmc.km-remote.app)" "$NEW"
  absent "$ROOT/usr/local/bin/km-remote"
  remove_remote
  absent "$ROOT/$APP_IN"
  as_before

  CASE="macOS $version, both over both, the all-in-one removed first"
  disk "$version"; old_all; old_remote; new_all before 1; new_remote
  no_command
  remove_all
  says "$(app_version)" "$NEW"
  remove_remote
  absent "$ROOT/$APP_IN"
  as_before

  CASE="macOS $version, both over both, the remote removed first"
  disk "$version"; old_all; old_remote; new_remote; new_all after 1
  remove_remote
  says "$(app_version)" "$NEW"
  remove_all
  absent "$ROOT/$APP_IN"
  as_before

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
  as_before
done

for version in 11.0 13.7.8; do
  for when in before after; do
    CASE="macOS $version, over the 1.42.0 all-in-one, deleting $when the scripts"
    disk "$version"; old_all; new_all "$when" 0
    says "$(app_version)" "$OLD"
    old_app_whole
    says "$(receipt_version com.rrgmc.karaokemachine.remote)" "$OLD"
    says "$(command_says)" "km-remote $OLD"
    present "$ROOT/$PREFIX/web-remote/README-km-remote.txt"
    commands_are_new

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
    as_before
  done

  CASE="macOS $version, the all-in-one over both"
  disk "$version"; old_all; old_remote; new_all before 0
  says "$(app_version)" "$OLD"
  says "$(command_says)" "km-remote $OLD"
  remove_all
  says "$(app_version)" "$OLD"
  says "$(receipt_version com.rrgmc.km-remote.app)" "$OLD"
  old_app_whole
  present "$ROOT/$PAPERS/uninstall.sh"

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
