#!/bin/sh
#
# What an update does with the `km-remote` command, which packages up to 1.42.0 placed and this one does
# not have. Installer runs it as root, from the scripts of the `tools` and `docs` components.
#
#   web-remote.sh before <volume> <first macOS of KM Remote> <file>   # before the files are replaced
#   web-remote.sh after  <volume> <first macOS of KM Remote>          # when they are in place
#
# **Where KM Remote runs, the command goes**: its file, its README and its link. Nothing else takes the
# link, because a script made it and no receipt names it.
#
# **On an older macOS the web-based remote stays, and its command goes on working.** Installer deletes
# what an older receipt of a component holds and the new payload does not, so `before` copies the file
# first. The copy is in a folder that no receipt names, and the link then points there. Whether
# Installer deletes before or after the scripts run is therefore not a question here.
#
# **The macOS version is read from the volume that is installed on**, so a test gives a folder with the
# version it wants in it.
#
# It always succeeds. The Distribution makes a failed script a failed installation, and an old command
# is not worth that.

set -u

PHASE="${1:-}"
ROOT="${2:-/}"
ROOT="${ROOT%/}"
FIRST="${3:-}"
FILE="${4:-}"

INSTALLED=/usr/local/karaokemachine      # as a link on the volume says it
PREFIX="$ROOT$INSTALLED"
KEPT="web-remote"
LINK="$ROOT/usr/local/bin/km-remote"

number() { # <version> -> major * 1000 + minor, or nothing
  printf '%s\n' "$1" | awk -F. '/^[0-9]+(\.[0-9]+)*$/ { print $1 * 1000 + $2 }'
}

have="$(number "$(plutil -extract ProductVersion raw -o - \
  "$ROOT/System/Library/CoreServices/SystemVersion.plist" 2>/dev/null)")"
need="$(number "$FIRST")"
# No answer is no reason to delete anything.
[ -n "$have" ] && [ -n "$need" ] || exit 0

link_is_ours() {
  [ -L "$LINK" ] || return 1
  case "$(readlink "$LINK")" in "$INSTALLED"/*) return 0 ;; *) return 1 ;; esac
}

case "$PHASE" in
  before)
    [ "$have" -lt "$need" ] && [ -n "$FILE" ] || exit 0
    [ -f "$PREFIX/$FILE" ] && [ ! -L "$PREFIX/$FILE" ] || exit 0
    mkdir -p "$PREFIX/$KEPT" && cp -p "$PREFIX/$FILE" "$PREFIX/$KEPT/$FILE"
    ;;
  after)
    if [ "$have" -lt "$need" ]; then
      if [ -x "$PREFIX/$KEPT/km-remote" ] && link_is_ours; then
        ln -sfn "$INSTALLED/$KEPT/km-remote" "$LINK"
      fi
    else
      if link_is_ours; then rm -f "$LINK"; fi
      rm -f "${PREFIX:?}/km-remote" "${PREFIX:?}/README-km-remote.txt"
      rm -rf "${PREFIX:?}/${KEPT:?}"
    fi
    ;;
esac
exit 0
