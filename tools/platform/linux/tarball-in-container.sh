#!/usr/bin/env bash
#
# The half of tools/platform/linux/tarball.sh that runs inside the build image. Not meant to be run directly.
#
# Expects /src (the source tree), /build (the cargo target dir and the ffmpeg prefix) and /out (where
# the folder and the tarball go). KM_VIDEO selects the optional video feature; tarball.sh always sets
# it, and the default here is 0 for the same reason deb-in-container.sh gives -- an unset variable means
# somebody is running this by hand, and the smaller build is the safer thing to give them.
#
# The staged layout is the Windows one, and that is the point:
#
#   karaokemachine-<version>-<triple>/
#     karaokemachine            the binary, RPATH $ORIGIN/lib
#     km-library                the song library, headless, linking no ffmpeg
#     lib/                      ffmpeg and openh264, RPATH $ORIGIN          (video build only)
#     assets/                   soundfont, wallpapers, and a font
#     install.sh                menus and the .kmpkg type for this user; --uninstall takes it out
#     README.txt
#     LICENSES/
#
# `Paths::discover_asset_dir` takes the directory beside the executable when it has an `assets`
# child, so this needs no code change -- it is the layout that function was written for, which is
# what "Shipping a desktop build" in docs/ARCHITECTURE.md says about the Windows folder. Everything
# sits at the top level rather than under bin/ and lib/ for that one reason: put the binary in bin/
# and the assets have to follow it there, which is a stranger tree than this one.

set -euo pipefail

cd /src

. tools/dist/common.sh
DIST_SCRIPT=tarball

# The ffmpeg pin, for the license note staged below: the release it points at and the exact configure
# line, taken from the one file that decides them rather than retyped into a heredoc where nobody
# would notice them going stale.
. tools/setup/ffmpeg-pin.sh

# The runtime dependency lists README.txt tells the user to install, taken from the one file that
# also drives tools/platform/linux/verify-tarball.sh -- so the README cannot promise a list the verifier does
# not actually test.
. tools/platform/linux/runtime-deps.sh

VIDEO="${KM_VIDEO:-0}"

# **The prefix carries the build's identity**, so this volume can hold more than one and every
# checkout sharing it gets the right one. `$FF_SRC_ID` is a hash of the release and the configure
# flags, from the pin sourced above: the same pin resolves to the same directory and is reused, a
# different pin resolves to a different one, and neither run has any reason to delete the other's.
# One fixed path plus a stamp is what makes two worktrees on different pins delete and rebuild each
# other's ffmpeg in turn -- see the header of tools/platform/linux/ffmpeg-lgpl.sh.
FFPREFIX="/build/ffmpeg-lgpl/$FF_SRC_ID"

# -- the assets ----------------------------------------------------------------------------------

# The same release-step rule as everywhere else: the tarball ships the instrument bank because the
# build put it there, not because somebody remembered to fetch it.
if ! ls assets/soundfont/*.sf2 >/dev/null 2>&1; then
  dist_step "assets (none found; fetching)"
  dist_run "fetch-assets" tools/setup/fetch-assets.sh
  echo
fi

# -- ffmpeg --------------------------------------------------------------------------------------

# Built rather than borrowed, and the whole argument is in tools/platform/linux/ffmpeg-lgpl.sh: Debian's is
# GPL-2+ and this workspace is MIT OR Apache-2.0.
#
# PKG_CONFIG_PATH points ffmpeg-sys-next at that prefix, so the binary is compiled against exactly
# the headers of the libraries it will be shipped with. Building against Debian's and shipping ours
# would *probably* work -- same upstream version, same soname -- but "probably" is doing real work in
# that sentence, and the failure would be an undefined symbol at load time on somebody else's
# machine.
FEATURES=()
if [ "$VIDEO" -eq 1 ]; then
  tools/platform/linux/ffmpeg-lgpl.sh "$FFPREFIX"
  export PKG_CONFIG_PATH="$FFPREFIX/lib/pkgconfig"
  FEATURES+=(--features video)
  echo
fi

# -- the build -----------------------------------------------------------------------------------

# **The workspace's own crates are cleaned first, and that is not paranoia**: the shared build volume
# cannot tell two checkouts apart, and a release artifact built from another one's source is a failure
# nothing downstream would catch. The whole argument, and the crate list, live in one place now --
# deb-in-container.sh does exactly the same before building the .deb.
tools/platform/linux/clean-checkout.sh

# --locked so a release build cannot silently resolve a different dependency tree than the one
# committed in Cargo.lock, which is the same reason deb-in-container.sh passes it to cargo-deb.
dist_step "build$( [ "$VIDEO" -eq 1 ] && printf ' (video)' )"
build_started=$SECONDS
# shellcheck disable=SC2046  # dist_cargo_quiet prints one flag or nothing at all
cargo build --release --locked $(dist_cargo_quiet) -p karaokemachine "${FEATURES[@]+"${FEATURES[@]}"}"
printf '   built in %s\n' "$(dist_elapsed "$build_started")"

# Named explicitly, which is what keeps `karaokemachine-console` out of the tarball. That binary is
# built on every platform and wanted on one: Linux has no subsystem to choose, so it is the same
# program under a second name here. See the `The machine's console window` decision in docs/decisions/.
EXE="${CARGO_TARGET_DIR:-/build/target}/release/karaokemachine"
if [ ! -x "$EXE" ]; then
  echo "tarball: the build produced no $EXE" >&2
  exit 1
fi

# **The song library rides in every carrier that holds the desktop programs**, and this folder is
# the Linux one somebody unpacks on a desktop. See `The song library ships wherever the desktop
# programs do` in docs/decisions/distribution.md. A build of its own rather than a second `-p`
# above, because `--features video` is the machine's and km-library has no such feature. No
# `desktop` feature either: on Linux the library is headless, as its manifest says, so it links no
# webkit and no ffmpeg and needs no RPATH.
dist_step "build km-library"
library_started=$SECONDS
# shellcheck disable=SC2046  # dist_cargo_quiet prints one flag or nothing at all
cargo build --release --locked $(dist_cargo_quiet) -p km-library
printf '   built in %s\n' "$(dist_elapsed "$library_started")"
LIBRARY_EXE="${CARGO_TARGET_DIR:-/build/target}/release/km-library"
if [ ! -x "$LIBRARY_EXE" ]; then
  echo "tarball: the build produced no $LIBRARY_EXE" >&2
  exit 1
fi

# -- the folder ----------------------------------------------------------------------------------

# The version comes out of the binary, which for a video build has to be able to find its libraries
# to start at all -- they are not staged yet, so this is the one moment LD_LIBRARY_PATH is legitimate.
# It is unset again immediately, because everything after this point is meant to prove the staged
# tree stands on its own and a leftover variable would prove it while helping.
if [ "$VIDEO" -eq 1 ]; then
  export LD_LIBRARY_PATH="$FFPREFIX/lib"
fi
VERSION="$(dist_version "$EXE")"
unset LD_LIBRARY_PATH

TARGET="$(dist_host_triple)"
NAME="karaokemachine-$VERSION-$TARGET"
# The marker goes on the declined build, exactly as it does in the Windows folder name: the plain
# name should name what the plain command produces. Unlike the .deb this needs no subfolder, because
# the name is ours to choose and two tarballs can differ in it.
if [ "$VIDEO" -eq 0 ]; then
  NAME="$NAME-no-video"
fi
DEST="/out/$NAME"

echo
dist_step "stage $NAME"
dist_clear "$DEST"

cp "$EXE" "$DEST/karaokemachine"
chmod 755 "$DEST/karaokemachine"
# cargo-deb strips the binary itself, so the .deb has always shipped a stripped one; nothing does
# that here. It is worth about two thirds of the file.
strip --strip-unneeded "$DEST/karaokemachine"

cp "$LIBRARY_EXE" "$DEST/km-library"
chmod 755 "$DEST/km-library"
strip --strip-unneeded "$DEST/km-library"

# -- the libraries -------------------------------------------------------------------------------

libs=0
if [ "$VIDEO" -eq 1 ]; then
  mkdir -p "$DEST/lib"
  # Copied under their sonames as real files rather than as the versioned file plus a symlink chain.
  # DT_NEEDED records the soname and nothing looks for the longer name, so the chain would be two
  # more things in the tarball that only exist to point at the third -- and a symlink is the one kind
  # of file an unpacking tool on a strange filesystem can get wrong.
  for lib in avcodec avformat avutil swresample; do
    real="$(readlink -f "$FFPREFIX/lib/lib$lib.so")"
    soname="$(patchelf --print-soname "$real")"
    cp "$real" "$DEST/lib/$soname"
    chmod 644 "$DEST/lib/$soname"
    libs=$((libs + 1))
  done

  # libopenh264, which libavcodec links for the one thing ffmpeg cannot do itself: encode H.264.
  # Taken by soname from the prefix rather than from the system, because ffmpeg-lgpl.sh put it
  # there and that is what makes the prefix the single description of what a video build carries.
  # Named separately because it is the one library here whose name is not libav*.
  for real in "$FFPREFIX"/lib/libopenh264.so.*; do
    soname="$(patchelf --print-soname "$real")"
    cp "$real" "$DEST/lib/$soname"
    chmod 644 "$DEST/lib/$soname"
    libs=$((libs + 1))
  done

  # $ORIGIN is resolved by the loader against the object's own directory, so both of these are
  # relative and the folder can be unpacked anywhere. Two separate rewrites because RUNPATH -- which
  # is what a modern linker emits -- is *not* inherited by an object's own dependencies: the binary
  # finding lib/ says nothing about libavformat finding libavcodec beside it. The alternative is the
  # deprecated DT_RPATH, which is inherited, or a launcher script setting LD_LIBRARY_PATH; this is
  # the version with no wrapper and nothing deprecated in it.
  patchelf --set-rpath '$ORIGIN/lib' "$DEST/karaokemachine"
  for so in "$DEST"/lib/*.so.*; do
    patchelf --set-rpath '$ORIGIN' "$so"
  done
fi

# -- the assets ----------------------------------------------------------------------------------

assets="$(dist_stage_assets "$DEST")"

# The font, which the .deb gets by naming fonts-dejavu-core in Depends and a tarball cannot. Without
# it km-display walks a hard-coded list of system paths (crates/playback/km-display/src/text.rs) that is
# Debian- and Arch-shaped: on Fedora, DejaVu is at /usr/share/fonts/dejavu-sans-fonts/ and none of
# the four candidates match, so `find_font` returns None, km-app treats a display that will not start
# as non-fatal, and the television stays black with the reason in the log. `fonts/karaoke.ttf` is the
# bundled path km-app already passes as `bundled_font` -- so this is the file the code has been
# looking for since M4, finally present.
#
# `mkdir` first because the directory will not be there: `assets/fonts/` in the repository holds
# nothing but a `.gitkeep`, which dist_stage_assets skips by design, so nothing has created it.
mkdir -p "$DEST/assets/fonts"
cp /usr/share/fonts/truetype/dejavu/DejaVuSans.ttf "$DEST/assets/fonts/karaoke.ttf"
chmod 644 "$DEST/assets/fonts/karaoke.ttf"
assets=$((assets + 1))

# -- desktop integration -------------------------------------------------------------------------
#
# Nothing is staged for it. The desktop entry, the type definition and the seven icons are compiled
# into the binary -- `register.rs` embeds the same files this repository gives the `.deb` -- so
# install.sh has nothing to copy and the folder has no `share/` for a move to leave behind.
# Unpacking still writes nothing outside the folder: `--register` is what writes, and running it is
# the user's choice.

# -- licenses ------------------------------------------------------------------------------------

mkdir -p "$DEST/LICENSES"
# The application's own terms, carried rather than merely named. README.txt below has always said
# "MIT OR Apache-2.0. See LICENSES/", and until these two files existed in the tree that sentence
# pointed at a folder holding everybody's license but ours.
dist_stage_app_licenses "$DEST/LICENSES" karaokemachine-
if [ "$VIDEO" -eq 1 ]; then
  # Both written by ffmpeg-lgpl.sh into the prefix, so the license text and the version cannot drift
  # from the libraries they describe.
  ffversion="$FF_SRC_VER"
  cp "$FFPREFIX/COPYING.LGPLv2.1" "$DEST/LICENSES/ffmpeg-COPYING.LGPLv2.1.txt"
  cat > "$DEST/LICENSES/ffmpeg-README.txt" <<LGPL
The four libav* libraries in ../lib are FFmpeg, used under the GNU Lesser General
Public License version 2.1 or later. The full text is beside this file.
libopenh264.so beside them is not FFmpeg and has terms of its own, in
openh264-LICENSE.txt.

They are not the FFmpeg your distribution ships. This is a build made from the
unmodified FFmpeg $ffversion release, configured with GPL components switched off
and autodetection of external libraries disabled:

$(printf '    %s\n' "${FF_SRC_CONFIGURE[@]}")

so it contains no x264 and no x265 -- every decoder in it is one FFmpeg
implements itself. Two external libraries are asked for by name: zlib, which
several demuxers need, and openh264, which is the H.264 encoder a machine
streaming its screen uses and the only one an LGPL build may have. The same line
builds the FFmpeg inside this project's macOS release; it lives in
tools/setup/ffmpeg-pin.sh, with the source URL and its checksum.

Your LGPL rights, concretely: the source is the unmodified release at

    $FF_SRC_URL

and because these libraries are dynamically linked and sit in a directory of
their own, replacing them with your own build of FFmpeg 7.1 is a matter of
overwriting the files in ../lib. Nothing here is statically linked to them.
LGPL
  cp "$FFPREFIX/openh264-COPYRIGHT" "$DEST/LICENSES/openh264-LICENSE.txt"
fi
cat > "$DEST/LICENSES/font-README.txt" <<'FONT'
assets/fonts/karaoke.ttf is DejaVu Sans, unmodified and renamed. DejaVu is in the
public domain in part and licensed under the Bitstream Vera Fonts Copyright in
part; both permit redistribution, with or without modification, including as part
of a software distribution.

It is bundled because this is a tarball: the Debian package of this application
names fonts-dejavu-core as a dependency instead, and a folder cannot name
anything. Setting `display.font` in settings.json to any other TTF overrides it.
FONT

# -- install.sh ----------------------------------------------------------------------------------

cat > "$DEST/install.sh" <<'INSTALL'
#!/bin/sh
#
# Puts this folder in the desktop's menus and makes .kmpkg files open with it -- for this user,
# without root, and without moving anything. The application keeps running from where you unpacked
# it; what this writes is a desktop entry pointing at it, the icons a menu draws beside the name,
# and the definition that tells the desktop what a song package is.
#
#   ./install.sh              add the menu entry, the icons and the file type
#   ./install.sh --uninstall  take them away again; the folder is untouched
#
# There is no system-wide mode on purpose. Installing to /usr or /opt as root is what the .deb is
# for, and it does it properly -- with a symlink in /usr/bin, a systemd unit and an uninstall that
# dpkg remembers. A tarball that wrote into /usr would be a package manager with no records.
#
# The work is the machine's own --register, which this passes straight to. Doing it here as well
# would be a second copy of the desktop entry and the type definition, and the copy that lived here
# had one of the two: it wrote the entry claiming the type without ever declaring the type, so a
# file manager had no idea what a .kmpkg was and never read the line that would have told it.

set -eu

here=$(cd "$(dirname "$0")" && pwd)

if [ ! -x "$here/karaokemachine" ]; then
  echo "install: $here/karaokemachine is missing or not executable" >&2
  exit 1
fi

if [ "${1:-}" = "--uninstall" ]; then
  "$here/karaokemachine" --unregister
  echo
  echo "The folder itself is still here. Delete it to finish, and note that your songs and"
  echo "settings are not in it -- run ./karaokemachine --show-paths to see where they are."
  exit 0
fi

"$here/karaokemachine" --register

echo
echo "KaraokeMachine should now be in your menus, and a .kmpkg should open with it. If it is"
echo "not there, log out and back in -- some desktops only read that directory at session start."
INSTALL
chmod 755 "$DEST/install.sh"

# -- README.txt ----------------------------------------------------------------------------------

{
  printf 'KaraokeMachine %s\n' "$VERSION"
  printf '================%s\n\n' "$(printf '%*s' ${#VERSION} '' | tr ' ' '=')"
  if [ "$VIDEO" -eq 1 ]; then
    printf 'A portable build for Linux, with video songs. Unpack it anywhere and run it. Nothing needs\n'
    printf 'to be installed.\n\n'
  else
    printf 'A portable build for Linux, without video support (MIDI and KAR songs only). Unpack it\n'
    printf 'anywhere and run it. Nothing needs to be installed.\n\n'
  fi
} > "$DEST/README.txt"

cat >> "$DEST/README.txt" <<'README'
Running it
----------

    ./karaokemachine                    start the machine in a window
    ./karaokemachine --fullscreen       start it in fullscreen, for this run
    ./karaokemachine --show-paths       show where settings, songs and assets are stored
    ./karaokemachine --headless         run without a window: only the API and the player
    ./karaokemachine --set-password s   set the admin password (or POST /api/v1/admin/password)
    ./karaokemachine --song-book b.pdf  save a PDF list of every installed song, for printing
    ./karaokemachine --song-book b.pdf --book-name "Sitting room"   ...with a title on it

F switches fullscreen on and off. Esc leaves fullscreen, or quits if the app is in a window. To
always start in fullscreen, set "fullscreen": true under "display" in settings.json (--show-paths
shows where it is). The .deb package sets this for you; this folder cannot, because it does not
know whether it is running on the machine connected to your television or on a computer where you
are trying it out.

The screen shows an address to open on a phone. Searching, queueing, changing the key and skipping
are all done there, at http://<this machine>:8177.

The machine creates a six-digit password the first time it starts, and shows it on its screen next
to the address. Changing the machine's setup needs it: adding and removing songs, choosing the
sound output, renaming the machine, adding pictures. Singers do not need it, so anyone in the room
can queue a song.

Change it at http://<this machine>:8177/admin/, or with --set-password. Until you do, that page
shows a reminder on every tab. The generated PIN is fine inside your home, but it is not secure on
the internet, so change it before this machine can be reached from outside. To block all access
from other devices, set api.bind to 127.0.0.1:8177 in settings.json.

Songs
-----

Songs come in packages built with km-pack. Copy a .kmpkg file into the packages folder shown by
--show-paths and restart; the folder is scanned every time the machine starts. A package is a
single file that also contains its video and MP3+G songs, so there is nothing else to copy.

Your settings, catalog and packages are stored in your home directory, not in this folder, so
deleting this folder only removes the application. Use --data-dir DIR to store all of them
somewhere else, for example to keep a test run separate.

Adding it to the menus
----------------------

    ./install.sh                add a menu entry and icons, and open .kmpkg files with this app
    ./install.sh --uninstall    remove all of these again

After you run it, double-clicking a package installs it. The application still runs from this
folder, and the menu entry points to it, so if you move the folder, run install.sh again. For a
full system-wide install (in /usr/bin, with a systemd service for a dedicated machine connected
to a television, and a normal uninstall), use the Debian package instead of this tarball.

install.sh runs the machine's own --register option, which you can also run directly. Neither
needs root.

The song library
----------------

    ./km-library                        run the song library in this terminal
    ./km-library --data-dir DIR         ...storing its settings and packages in DIR

km-library is the second program in this folder. If you have more than one machine, it stores the
song packages and wallpaper packs on one computer, and every machine set to use it shows the same
songs. Each machine is set to use it on its own setup page. It needs no screen or speakers, so it
can run on any computer on the network. With only one machine you do not need it.

It accepts connections on port 8183 on every network interface. Its admin page is at
http://<this computer>:8183/admin/, and it prints the PIN for that page when it starts.

It does not start automatically, and install.sh does not set it up. To start it with the computer,
install the Debian package karaokemachine-library instead. It includes a system service that is
off until you run `sudo systemctl enable --now km-library`. From this folder, start ./km-library
with your usual way of starting programs at boot.

What this needs from your system
--------------------------------

Very little. SDL3, SDL3_ttf and SQLite are built into the program, the instrument bank and the
wallpapers are in assets/, and a font is included, so none of these need to be installed. The only
other requirements are the graphics, input and sound libraries that SDL loads when it runs, which
every desktop Linux install already has:

README

# The lists come from tools/platform/linux/runtime-deps.sh, which is also what verify-tarball.sh installs to
# prove this README is true. Writing them out here as well makes "the README and the verifier can be
# compared line by line" a claim discharged by a human comparing two heredocs.
# The heredoc is split around this call rather than made interpolating: the rest of the text is
# literal and should stay that way.
runtime_deps_readme_block >> "$DEST/README.txt"

cat >> "$DEST/README.txt" <<'README'

Each list was tested by installing exactly those packages in a clean container of that
distribution and starting this application there.

If a library is missing, the application does not start and names the library it could not find.
It needs glibc 2.38 or newer: Debian 13, Ubuntu 24.04, Fedora 39 or anything more recent.

Licenses
--------

The application is MIT OR Apache-2.0, at your option; both texts are in LICENSES/. That folder also
covers the components included with it: the instrument bank in assets/soundfont/ under the
GeneralUser GS license, DejaVu Sans as assets/fonts/karaoke.ttf, and, in a video build, FFmpeg
under the LGPL v2.1 (built without any GPL components) with openh264 under the BSD 2-clause
license. LICENSES/ has the details, including what your LGPL rights mean in practice for FFmpeg.
README

# -- the proof -----------------------------------------------------------------------------------

# The Linux half of the check tools/platform/windows/dist.sh does by starting the exe with ffmpeg off PATH:
# does this folder stand on its own? `env -i` is stronger than a stripped PATH -- no LD_LIBRARY_PATH,
# no LD_PRELOAD, nothing inherited from a shell that has the build's prefix in it. If the RPATH
# rewrites above had not taken, this is where it shows, here, rather than on somebody's Fedora box.
echo
echo "-- self-contained? --"
if ( cd "$DEST" && env -i HOME=/tmp PATH=/usr/bin:/bin ./karaokemachine --version >/dev/null 2>&1 ); then
  echo "yes: it starts with nothing inherited from this shell."
else
  echo >&2
  echo "tarball: the staged binary would not start in an empty environment." >&2
  echo "         Something it links is not in the folder; it will fail on another machine." >&2
  ( cd "$DEST" && env -i PATH=/usr/bin:/bin ldd ./karaokemachine | grep -i 'not found' >&2 ) || true
  exit 1
fi
if ( cd "$DEST" && env -i HOME=/tmp PATH=/usr/bin:/bin ./km-library --version >/dev/null 2>&1 ); then
  echo "yes: km-library starts the same way."
else
  echo >&2
  echo "tarball: the staged km-library would not start in an empty environment." >&2
  ( cd "$DEST" && env -i PATH=/usr/bin:/bin ldd ./km-library | grep -i 'not found' >&2 ) || true
  exit 1
fi
# The library is headless here. A `desktop` build would link webkit and the tray, which the README
# never asks anybody to install, and it links no ffmpeg -- which deb-in-container.sh asserts of the
# library's own package too.
desktop_links="$( cd "$DEST" && env -i PATH=/usr/bin:/bin ldd ./km-library | grep -E 'webkit|appindicator|libav' || true )"
if [ -n "$desktop_links" ]; then
  echo >&2
  echo "tarball: km-library links a desktop or video library it should not:" >&2
  printf '%s\n' "$desktop_links" >&2
  exit 1
fi

# Asserted rather than eyeballed, the same way deb-in-container.sh asserts the .deb's Depends and for the
# same reason: a video tarball and a plain one differ in almost nothing you can see from outside.
# Both directions, because the unusual build is the one somebody asked for specially.
if [ "$VIDEO" -eq 1 ]; then
  # **Each of the three matches below captures its producer's output and searches it afterwards**,
  # which is what `dist_verify_macho_portable` in tools/dist/common.sh spells out and why: these
  # scripts run under `pipefail`, and a `grep -q` that matches kills its producer with SIGPIPE, so
  # the pipeline's 141 makes the `if` read a match as no match. Over a short `ldd` listing that is a
  # race the producer usually wins; over `strings` of a ten-megabyte library it loses every time.
  # The direction is the danger: every check here would wave through exactly what it exists to stop.
  loads="$( cd "$DEST" && env -i PATH=/usr/bin:/bin ldd ./karaokemachine | grep -F 'lib/libavcodec' || true )"
  if [ -n "$loads" ]; then
    echo "video: the binary resolves libavcodec out of ./lib, so it really is bundled."
  else
    echo >&2
    echo "tarball: KM_VIDEO=1 but the binary does not load libavcodec from ./lib." >&2
    echo "         Either the feature did not reach it or the RPATH did. Refusing to ship it." >&2
    exit 1
  fi
  # The license claim, checked rather than trusted. x264 and x265 are what make Debian's ffmpeg
  # GPL-2+, and a stray -dev package in the image plus a configure that quietly autodetected it is
  # the one plausible way they could appear here.
  gpl="$( cd "$DEST" && ldd lib/*.so.* 2>/dev/null | grep -E 'libx26[45]|librav1e|libjxl' || true )"
  if [ -n "$gpl" ]; then
    echo >&2
    echo "tarball: a bundled library links a GPL codec. This is not the build ffmpeg-lgpl.sh" >&2
    echo "         describes, and it cannot be redistributed with an Apache-2.0 binary." >&2
    exit 1
  fi
  echo "video: no GPL codec library is linked, so the LGPL claim in LICENSES/ holds."
  # The H.264 encoder, asserted the same way and for the same reason. `--enable-libopenh264` is one
  # flag in a shared list, and a configure that dropped it would leave a tarball that decodes and
  # plays perfectly and cannot stream -- discovered by whoever first ran --stream out of a folder,
  # as a machine that starts and then says it has no encoder.
  h264="$( cd "$DEST" && strings lib/libavcodec.so.* | grep -x libopenh264 || true )"
  if [ -n "$h264" ]; then
    echo "video: libavcodec carries the H.264 encoder, so --stream works out of this folder."
  else
    echo >&2
    echo "tarball: the bundled libavcodec has no libopenh264 encoder in it." >&2
    echo "         --stream would start and then fail. Refusing to ship it." >&2
    exit 1
  fi
else
  if [ -d "$DEST/lib" ]; then
    echo >&2
    echo "tarball: KM_VIDEO=0 but a lib/ folder was staged. Refusing to ship it." >&2
    exit 1
  fi
  echo "no video: nothing is bundled and nothing links ffmpeg."
fi

# -- the tarball ---------------------------------------------------------------------------------

echo
dist_step tar
rm -f "/out/$NAME.tar.gz"
# --owner/--group so the archive does not carry this container's root, --sort=name so two builds of
# the same tree produce the same bytes in the same order.
tar -czf "/out/$NAME.tar.gz" -C /out \
    --owner=0 --group=0 --numeric-owner --sort=name \
    "$NAME"

# -- report --------------------------------------------------------------------------------------

folder_bytes="$(dist_bytes "$DEST")"
tar_bytes="$(wc -c < "/out/$NAME.tar.gz" | tr -d ' ')"

echo
echo "-- $NAME --"
printf '   version   %s\n' "$VERSION"
printf '   target    %s\n' "$TARGET"
printf '   library   km-library, headless\n'
printf '   assets    %s files\n' "$assets"
printf '   ffmpeg    %s libraries%s\n' "$libs" "$( [ "$libs" -eq 0 ] && printf ' (no video)' || printf ' in lib/, LGPL and BSD' )"
printf '   folder    %s bytes (~%s MiB)\n' "$folder_bytes" "$((folder_bytes / 1024 / 1024))"
printf '   tarball   %s bytes (~%s MiB)\n' "$tar_bytes" "$((tar_bytes / 1024 / 1024))"

if ! find "$DEST/assets" -name '*.sf2' | grep -q .; then
  echo
  echo "warning: no SoundFont in the staged assets. The machine will come up on its sine test" >&2
  echo "         tone, which sounds broken to anybody who does not know it is the fallback." >&2
fi

echo
echo "unpack with:  tar -xzf $NAME.tar.gz && cd $NAME && ./karaokemachine"
