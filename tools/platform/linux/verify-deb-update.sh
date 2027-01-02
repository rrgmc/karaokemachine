#!/usr/bin/env bash
#
# Installs the built .deb files over a released version in a clean container, and removes them again.
#
#   tools/platform/linux/verify-deb-update.sh <folder with the released .deb files>
#
# The folder holds the released karaokemachine_*.deb and karaokemachine-tools_*.deb of this computer's
# processor, such as from `gh release download`. The new ones are what tools/platform/linux/deb.sh and
# `deb.sh --tools` left in `dist/`.
#
# It starts as somebody who uses the released version: favorites that its own remote wrote, and a service
# that is turned on. What has to be true after the update:
#
#   - dpkg has no conflict and no package that is half installed
#   - each path of the new packages is there, and no path that only the released ones had
#   - the commands, the menu entry and the service are where they were, and the service is still turned on
#   - the favorites are there, for the new remote too
#
# After `apt-get purge`, nothing of the packages is left, and the favorites are.
#
# tools/platform/linux/verify-deb.sh tests a first installation, which is another question.

set -euo pipefail

cd "$(dirname "$0")/../../.."

. tools/dist/common.sh
DIST_SCRIPT=verify-deb-update

export MSYS2_ARG_CONV_EXCL='*'

[ $# -eq 1 ] && [ -d "$1" ] || { echo "usage: $0 <folder with the released .deb files>" >&2; exit 2; }
OLD="$(cd "$1" && pwd)"

STAGE="$(mktemp -d)"
trap 'rm -rf "${STAGE:?}"' EXIT
mkdir "$STAGE/old" "$STAGE/new"
take() { # <folder> <package> <old|new>
  local deb
  deb="$(ls -t "$1/$2"_*.deb 2>/dev/null | head -1 || true)"
  [ -n "$deb" ] || { echo "verify-deb-update: no $2 package in $1" >&2; exit 1; }
  cp "$deb" "$STAGE/$3/"
  dist_detail "$3  $(basename "$deb")"
}
dist_step "updating a released .deb"
for package in karaokemachine karaokemachine-tools; do
  take "$OLD" "$package" old
  take "$(dist_dir "$package" linux)" "$package" new
done

# An argument and not `bash -s`, for the reason in verify-deb.sh.
script=$(cat <<'SCRIPT'
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
fail() { echo "FAIL: $*" >&2; exit 1; }
quietly() { "$@" > /tmp/log 2>&1 || { cat /tmp/log >&2; fail "$*"; }; }
# What a package's own list says, without its directories.
files() { while IFS= read -r path; do [ -d "$path" ] || echo "$path"; done < <(dpkg -L karaokemachine karaokemachine-tools | grep . | sort -u); }
state() { dpkg-query -W -f '${db:Status-Abbrev}${Version}\n' karaokemachine karaokemachine-tools; }
TOOLS="km-package-builder km-package-simple km-song-sync km-remote km-admin"
WANTED=/etc/systemd/system/multi-user.target.wants/karaokemachine.service

quietly apt-get update
find / -xdev \( -path /proc -o -path /sys -o -path /tmp -o -path /var -o -path /run \) -prune -o -print | sort > /tmp/clean
echo "== the released version"
quietly apt-get install -y --no-install-recommends /old/*.deb curl procps
state
files > /tmp/old-files

useradd --create-home singer
remote() { # <command...> -- runs it while the installed remote serves
  setpriv --reuid=singer --regid=singer --init-groups env HOME=/home/singer KM_NO_MDNS=1 \
    km-remote --machine 127.0.0.1:9 --port 8179 > /tmp/remote.log 2>&1 &
  local pid=$!
  for _ in $(seq 100); do curl -fs -o /dev/null http://127.0.0.1:8179/ && break; sleep 0.1; done
  "$@" || { cat /tmp/remote.log >&2; fail "$*"; }
  kill "$pid"; wait "$pid" 2>/dev/null || true
}
folders_are() { # <name...>
  local page name
  page="$(curl -fs 'http://127.0.0.1:8179/?mode=favorites')"
  for name in "$@"; do
    case "$page" in *"$name"*) ;; *) echo "no folder $name" >&2; return 1 ;; esac
  done
}
make_folders() {
  curl -fs -o /dev/null -d 'name=Duets' http://127.0.0.1:8179/favorites/folders
  curl -fs -o /dev/null -d 'name=Slow+songs' http://127.0.0.1:8179/favorites/folders
  folders_are Duets 'Slow songs'
}
remote make_folders
mkdir -p "$(dirname "$WANTED")"
ln -s /lib/systemd/system/karaokemachine.service "$WANTED"

echo "== the update"
quietly apt-get install -y --no-install-recommends /new/*.deb
state
[ -z "$(state | grep -v '^ii ' || true)" ] || fail "a package is not installed"
[ -z "$(dpkg --audit)" ] || fail "$(dpkg --audit)"
files > /tmp/new-files
while IFS= read -r path; do [ -e "$path" ] || fail "$path is not there"; done < /tmp/new-files
while IFS= read -r path; do
  grep -qxF "$path" /tmp/new-files || [ ! -e "$path" ] || fail "$path is left over"
done < /tmp/old-files
if changed="$(diff /tmp/old-files /tmp/new-files)"; then
  echo "the same $(wc -l < /tmp/new-files) files"
else
  echo "the files that changed:"; echo "$changed"
fi
for tool in $TOOLS; do
  [ "$(readlink "/usr/bin/$tool")" = "/opt/karaokemachine/tools/$tool" ] || fail "$tool is not a command"
done
[ -f /usr/share/applications/karaokemachine.desktop ] || fail "no menu entry"
[ -f "$(readlink -f "$WANTED")" ] || fail "the service is turned off"
echo "commands, menu entry and service are as they were"
if [ "$(head -c 4 /opt/karaokemachine/tools/km-remote | tail -c 3)" = ELF ]; then
  remote folders_are Duets 'Slow songs'
  echo "the new remote shows the favorites"
else
  echo "NOT TESTED: the new packages hold a stand-in for km-remote"
fi

echo "== the removal"
rm "$WANTED"
quietly apt-get purge -y karaokemachine karaokemachine-tools
quietly apt-get autoremove --purge -y
while IFS= read -r path; do [ ! -e "$path" ] || fail "$path is left over"; done < /tmp/new-files
for tool in karaokemachine $TOOLS; do
  [ ! -L "/usr/bin/$tool" ] || fail "/usr/bin/$tool is left over"
done
[ ! -e /opt/karaokemachine ] || fail "/opt/karaokemachine is left over"
left="$(find / -xdev \( -path /proc -o -path /sys -o -path /tmp -o -path /var -o -path /run -o -path /home \) -prune -o -print \
  | sort | comm -13 /tmp/clean - | grep -i 'karaoke\|/km-' || true)"
[ -z "$left" ] || fail "left over: $left"
[ -f "$(find /home/singer -name favorites.sqlite)" ] || fail "the favorites are gone"
echo "nothing of the packages is left, and the favorites are there"
SCRIPT
)
docker run --rm -v "$(host_path "$STAGE/old")":/old:ro \
  -v "$(host_path "$STAGE/new")":/new:ro debian:13 bash -c "$script"
