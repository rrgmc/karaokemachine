#!/usr/bin/env bash
#
# Stages portable builds of the command-line tools.
#
#   tools/dist/cmd.sh                    # all ten, and nine on macOS
#   tools/dist/cmd.sh km-pack            # just one, or any subset
#   tools/dist/cmd.sh --zip              # also produce a .zip beside each folder
#   tools/dist/cmd.sh --no-video         # build the video-capable tools without the `video` feature
#   tools/dist/cmd.sh --no-console       # build no Windows console twin, only each tool's own program
#   tools/dist/cmd.sh -v                 # watch the builds; quiet is the default
#
# **Quiet by default**, and this is the script it matters most in: with no arguments it runs
# `cargo build --release` nine times. The phases, the per-tool reports and every warning are printed;
# the compile streams are not. A step that fails replays everything it held back, so `-v` is for
# watching a build rather than for diagnosing one afterwards.
#
# **Video is on by default**, for the tools that have such a feature. A staged km-package-builder
# pointed at a folder of MP4s used to index every one as "a video, and this build has no `video`
# feature to read it with" -- correct behavior for a build somebody asked for, and the wrong
# product to get from the easy command. So the easy command now produces the tool that can read
# them, and `--no-video` is how you ask for the smaller one. Note that this is a *release* default
# and nothing else: the cargo feature is still off by default, so `cargo build --workspace` needs
# neither ffmpeg nor libclang.
#
# The output follows the layout rule in tools/dist/common.sh -- app, then platform, then the folder:
#
#   dist/km-pack/windows/km-pack-1.1.0-x86_64-pc-windows-msvc/
#     km-pack.exe
#     README.txt
#   dist/km-lyrics/windows/km-lyrics-1.1.0-x86_64-pc-windows-msvc/
#   dist/km-package-builder/windows/km-package-builder-1.1.0-x86_64-pc-windows-msvc/
#     km-package-builder.exe            <- double-click this: a window, and no console flashing past
#     km-package-builder-console.exe    <- type this: it prints, so --help and --version work
#     README.txt
#   dist/km-admin/windows/km-admin-1.1.0-x86_64-pc-windows-msvc/
#   dist/km-wallpaper-pack/windows/km-wallpaper-pack-1.1.0-x86_64-pc-windows-msvc/
#
# Each tool gets a folder of its own rather than the six sharing one. They are six separate
# things -- a packager, a parser you point at a file when something looks wrong, a web server you
# leave running for an afternoon, the singer's remote, a finder of pictures and instrument banks,
# and a wallpaper builder -- and somebody who wants the curation tool has no use for the other
# five. A folder per tool also means the app-name level of the path always names a real product.
#
# Every executable here is self-contained. There is no asset-fetching step, because none of them has
# a SoundFont, a wallpaper or a font; km-package-builder's page, script and stylesheet are compiled
# into it. The folder exists to carry the README. That is the difference from tools/platform/windows/dist.sh,
# which stages 31 MiB of instrument bank beside the machine because `Paths::discover_asset_dir` goes
# looking for it.
#
# **km-wallpaper-pack is the one exception to "the exe alone is a working install"**, and its README
# says so first rather than last: it needs a config file beside it and two API keys in the
# environment, and what it produces -- a zip of photographs -- is the deliverable rather than the
# executable. It is staged anyway because a release build of it is worth having: `analyze` is a few
# thousand JPEG decodes and blurs, and an unoptimized one over a full cache took 78 minutes against
# single-digit ones optimized.
#
# This script is not under tools/platform/windows/ because, unlike the machine, these all build and run the
# same way on all three desktops -- no SDL, no CMake, no C toolchain beyond the bundled SQLite that
# cargo handles itself. The one exception is video, and it is handled per platform below.
#
# Replaces tools/dist-curate.sh, which did exactly this for one of the three.

set -euo pipefail

cd "$(dirname "$0")/../.."

. tools/dist/common.sh
DIST_SCRIPT=dist-tools

TARGET="$(dist_host_triple)"
PLATFORM="$(dist_platform "$TARGET")"
EXT="$(dist_exe_ext "$TARGET")"

# **On macOS the web-based remote is `km-remote-web`, and a run that names no tool leaves it out.** The
# remote there is the native app, which tools/platform/macos/remote-app.sh stages as `km-remote`, and no
# carrier holds the web-based one. On Windows and Linux the web-based remote *is* `km-remote`. See `Two
# remotes, and which one is called what` in docs/decisions/remotes.md.
REMOTE=km-remote
if [ "$PLATFORM" = macos ]; then REMOTE=km-remote-web; fi
ALL_TOOLS=(km-pack km-lyrics km-site-pack km-package-builder km-package-simple km-song-sync "$REMOTE" km-admin km-library km-wallpaper-pack)

# Which tools can be built with video, and which simply have no such feature. km-lyrics parses MIDI
# text and never touches a container, so asking for `--features video` there is not a smaller build --
# it is a cargo error. Naming the fact here means video can stay a whole-run default rather than
# something the caller has to remember to apply per tool. It is also what keeps the ffmpeg
# precondition off a run that cannot use one: `tools/dist/cmd.sh km-lyrics` stages on a machine
# with no ffmpeg at all, because nothing it was asked for could have taken the feature.
video_capable() { case "$1" in km-pack|km-package-builder|km-package-simple) return 0 ;; *) return 1 ;; esac; }

# Which tools have a window to build, and on which platforms it is a good idea.
#
# **Two of them: km-package-builder and the web-based remote.** Both are local web servers whose page is the
# whole interface, which is exactly the shape a webview frames well; the other four are commands that
# run and exit, and have nothing to put in a window.
#
# Linux is deliberately excluded for both, rather than merely untested. `wry` links libwebkit2gtk at
# load time, so a Linux build carrying the feature does not *start* on a machine that lacks it -- and
# `--browser` cannot rescue that, because the failure is in the dynamic loader before `main` runs.
# That would trade these tools' best property, the one the READMEs below promise ("copy it anywhere
# and it works"), for a window, on the one platform where opening a browser is universal. It is the
# same reasoning that makes tools/platform/linux/tarball.sh build its own ffmpeg rather than depend on
# Debian's. See the `The package builder's window` and `The remote's window` rows in docs/decisions/.
#
# So a Linux build of either serves its page to the default browser, exactly as it always has, and
# stays one file with no runtime dependency beyond libc.
desktop_capable() {
  case "$1" in
    km-package-builder|km-package-simple|km-song-sync|km-remote|km-remote-web|km-admin|km-library) [ "$PLATFORM" != "linux" ] ;;
    *) return 1 ;;
  esac
}

# Which tools are additionally staged as a macOS application bundle, beside the folder.
#
# **Beside, and not instead of.** The folder is still the CLI -- `--help`, `--init`, `--scan`,
# `--register` -- and a `.app` cannot be typed. What the bundle adds is the half a folder cannot have
# on that platform: a Dock icon and a double-click, and for the builder a declared document type,
# which is what makes a `.kmbuild` open its corpus. See `tools/platform/macos/Info.package-builder.plist`,
# which has existed and been read by nothing since M17.
#
# macOS only, because a bundle is a macOS thing; Windows gets the same double-click from the exe's own
# resource and Linux from the `.desktop` entry `--register` writes.
#
# **km-remote-web is here for a build by hand.** The setup programs install the native remote instead. This
# one declares no document type, because it opens no files, so its
# `tools/platform/macos/Info.remote-web.plist` is the short kind.
#
# **`--no-desktop` takes the bundle with it, and that is not tidiness.** For the builder the reason is
# sharp: a document double-clicked on macOS arrives as an Apple Event, which needs an event loop to
# receive it -- so a bundle around a build with no window would declare the `.kmbuild` type, be handed
# a corpus, and have nowhere for it to land, and declaring a type you cannot then open is worse than
# not declaring it. The remote declares no type, so that argument does not reach it; the conclusion
# does, for a duller reason. A `.app` whose double-click opens a browser tab rather than a window is
# a Dock icon that lies about what it is, and the folder beside it is the honest form of that build.
# See `bundle=` in the staging loop, which is where the two are actually combined.
bundle_capable() {
  case "$1" in
    km-package-builder|km-package-simple|km-song-sync|km-remote|km-remote-web|km-admin|km-library) [ "$PLATFORM" = "macos" ] ;;
    *) return 1 ;;
  esac
}

# What the staged bundle is called, and what goes in it. Kept beside `bundle_capable` so that adding a
# tool means editing one place; the plist's `CFBundleExecutable` must name the tool, and its
# `CFBundleIconFile` the icon here without its extension.
#
# **Each has a default arm because an unmatched `case` prints nothing and says nothing.** A tool
# `bundle_capable` admits and these have never heard of would otherwise stage `.app` from an empty
# name, against a plist that is not there -- a release with a bundle nobody can name rather than a
# build that stopped. The arm is a diagnostic rather than the guard: two of the three are read in
# argument position, where a subshell's `exit` does not reach the script. `tool_preconditions` below
# is what actually stops the run, and it does it before anything is built.
bundle_name()  {
  case "$1" in
    km-package-builder) printf 'KM Package Builder' ;;
    km-package-simple)  printf 'KM Simple Package' ;;
    km-song-sync)       printf 'KM Song Sync' ;;
    km-remote-web)      printf 'KM Remote Web' ;;
    km-admin)           printf 'KM Admin' ;;
    km-library)         printf 'KM Library' ;;
    *) echo "dist-tools: no bundle name for $1" >&2; exit 1 ;;
  esac
}
bundle_plist() {
  case "$1" in
    km-package-builder) printf 'tools/platform/macos/Info.package-builder.plist' ;;
    km-package-simple)  printf 'tools/platform/macos/Info.package-simple.plist' ;;
    km-song-sync)       printf 'tools/platform/macos/Info.song-sync.plist' ;;
    km-remote-web)      printf 'tools/platform/macos/Info.remote-web.plist' ;;
    km-admin)           printf 'tools/platform/macos/Info.admin.plist' ;;
    km-library)         printf 'tools/platform/macos/Info.library.plist' ;;
    *) echo "dist-tools: no bundle plist for $1" >&2; exit 1 ;;
  esac
}
bundle_icns()  {
  case "$1" in
    km-package-builder) printf 'icon/km-package-builder.icns' ;;
    km-package-simple)  printf 'icon/km-package-simple.icns' ;;
    km-song-sync)       printf 'icon/km-song-sync.icns' ;;
    km-remote-web)      printf 'icon/km-remote.icns' ;;
    km-admin)           printf 'icon/km-admin.icns' ;;
    km-library)         printf 'icon/km-library.icns' ;;
    *) echo "dist-tools: no bundle icon for $1" >&2; exit 1 ;;
  esac
}

# `km-wallpaper-pack` and `km-admin` are in the second workspace, `tools/cmd/assets` -- see the
# `exclude` note in the root Cargo.toml -- so a bare `-p` cannot reach them and a manifest has to be
# named. That one fact is recorded here, once, so the staging loop below is identical for all of them.
#
# **The manifest named is the workspace root and `-p` picks the member**, which is what keeps this a
# two-line table as members are added rather than one line per program.
#
# **Where that member's executable lands is deliberately not written down here.** "Its own `target/`
# rather than the workspace's" is true only when nothing has moved the target directory, and
# something usually has: `dist_target_dir` asks cargo per manifest instead. See its comment in
# tools/dist/common.sh.
#
# It is staged as a release build for a reason beyond tidiness: its `analyze` phase is a few thousand
# JPEG decodes, resizes and blurs, and an unoptimized one over a full cache took 78 minutes against
# single-digit ones here. A `cargo run` of it is a development convenience; this is the build to use.
tool_manifest() { # <tool>  -> prints the manifest that defines it
  # **The `-console` spellings are here on purpose.** `tool_exe` asks this about `<tool>-console`
  # when it goes looking for the Windows twin, and a case that named only the plain tool sent it to
  # the main workspace's `target/` — where `km-admin-console.exe` is not, and never will be. It
  # went unnoticed for `km-package-builder-console` because that one really is in the main
  # workspace, so the fall-through happened to be right.
  case "$1" in
    km-wallpaper-pack|km-admin|km-admin-console) printf 'tools/cmd/assets/Cargo.toml' ;;
    *)                                          printf 'Cargo.toml' ;;
  esac
}
tool_build_args() { # <tool>  -> prints the cargo arguments that select it
  case "$1" in
    km-wallpaper-pack|km-admin)
      printf -- '--manifest-path tools/cmd/assets/Cargo.toml -p %s' "$1" ;;
    # The crate has the longer name on every platform.
    km-remote|km-remote-web) printf -- '-p km-remote-web' ;;
    *) printf -- '-p %s' "$1" ;;
  esac
}
# What cargo calls the executable: the tool's own name, except that the web-based remote's is `km-remote`
# on macOS too. Staging gives it the tool's name.
tool_bin() { # <tool>
  case "$1" in
    km-remote-web) printf 'km-remote' ;;
    *) printf '%s' "$1" ;;
  esac
}
tool_exe() { # <tool> <exe extension>  -> prints where cargo will have put it
  printf '%s/release/%s%s' "$(dist_target_dir "$(tool_manifest "$1")")" "$1" "$2"
}

ZIP=0
VIDEO=1
DESKTOP=1
CONSOLE=1
TOOLS=()
for arg in "$@"; do
  case "$arg" in
    --zip) ZIP=1 ;;
    --no-video) VIDEO=0 ;;
    # Declines the window on km-package-builder and the web-based remote, leaving each the browser-served
    # tool it has always been. Nothing else has one. Named on the declined build below, as
    # `-no-video` is, because the plain name should name what the plain command produces.
    --no-desktop) DESKTOP=0 ;;
    # Builds and stages each tool's own executable without its Windows console twin. No release
    # carrier holds a twin, and building one repeats the link-time optimization pass.
    --no-console) CONSOLE=0 ;;
    # The build logs, which are quiet by default. This one matters most here: a run with no arguments
    # builds six tools, so it is six cargo compile streams that are being held back rather than one.
    # A failure replays whatever was suppressed, so `-v` is for watching rather than diagnosing.
    -v|--verbose) DIST_VERBOSE=1 ;;
    -*) echo "dist-tools: unknown option $arg" >&2; exit 2 ;;
    *)
      known=0
      for t in "${ALL_TOOLS[@]}"; do [ "$arg" = "$t" ] && known=1; done
      if [ "$known" -eq 0 ]; then
        echo "dist-tools: unknown tool $arg (known: ${ALL_TOOLS[*]})" >&2
        exit 2
      fi
      TOOLS+=("$arg")
      ;;
  esac
done

if [ "${#TOOLS[@]}" -eq 0 ]; then
  for t in "${ALL_TOOLS[@]}"; do
    if [ "$t" = km-remote-web ]; then continue; fi
    TOOLS+=("$t")
  done
fi

# -- video, unless it was declined -------------------------------------------------------------------

# Resolved before anything is built, so a missing install costs a second rather than a release build.
#
# Gated on `video_wanted` rather than on `$VIDEO` alone, and that is the difference between a default
# and a demand: `tools/dist/cmd.sh km-lyrics` asks for nothing that could take the feature, so it
# must go on working on a machine that has never seen ffmpeg. Only a run that would actually build
# something with video has to have one.
#
# Two questions, not one, and which one gets asked is now a two-to-one split rather than a
# Windows-and-everyone-else one. **Windows and macOS both ask *where* ffmpeg is**, because both are
# about to copy libraries out of it: Windows because its loader searches the executable's own
# directory, macOS because the install names in the copies get rewritten to `@rpath` (see
# `dist_stage_ffmpeg_macos`). Linux asks only *whether* there is one to build against -- there the
# libraries are a package dependency, which is what the .deb declares and what a bare folder cannot.
#
# **The *shape* of the two questions differs, and asking the Windows one everywhere is what breaks
# this script off Windows:** it rejects Homebrew's ffmpeg for having no `bin/avcodec-61.dll` in it
# and blames the ffmpeg, and on Linux reports an install missing that pkg-config can see. So macOS
# asks `dist_ffmpeg_check` first, as Linux does, and only then looks for the prefix.
video_wanted() { # -> true when at least one selected tool would be built with the feature
  local t
  [ "$VIDEO" -eq 1 ] || return 1
  for t in "${TOOLS[@]}"; do video_capable "$t" && return 0; done
  return 1
}

FFMPEG_DIR=""
if video_wanted; then
  dist_step video
  if [ "$PLATFORM" = "windows" ]; then
    FFMPEG_DIR="$(dist_ffmpeg_dir)"
    dist_ffmpeg_on_path "$FFMPEG_DIR"
    dist_detail "ffmpeg  $FFMPEG_DIR"
  elif [ "$PLATFORM" = "macos" ]; then
    # macOS needs the *where* too now, not only the *whether*: the libraries are copied into the
    # folder and their load commands rewritten, exactly as on Windows. Resolved through the same one
    # place tools/platform/macos/app-bundle.sh uses, so the two cannot disagree about which ffmpeg -- and
    # therefore which license -- a release was built against.
    FFMPEG_DIR="$(dist_ffmpeg_dir_macos)"
    dist_detail "ffmpeg  $FFMPEG_DIR"
  else
    dist_ffmpeg_check
    # Said once, here, rather than discovered on the receiving machine. Linux is now the only platform
    # where this is true: its ffmpeg is a package dependency, which is what the .deb declares and what
    # a bare folder cannot.
    #
    # **Printed at every verbosity, unlike the two `ffmpeg <dir>` lines above.** Those say which build
    # this one linked, which is a question you go looking for; this one says the folder about to be
    # produced will not start elsewhere, which is a thing to be told.
    echo "   note    on $PLATFORM these folders are not self-contained: the machine you copy them"
    echo "           to needs ffmpeg's shared libraries installed."
  fi
fi

# -- the notes for whoever receives a folder ---------------------------------------------------------
#
# One function per tool, each taking the file to write and the `-video` suffix (empty for a plain
# build). Kept here rather than in tools/dist/common.sh because these are the part a person actually
# reads: a shared template with three substitutions would be worse than three honest notes.
#
# Quoted heredocs throughout -- they contain Windows paths full of backslashes, which an unquoted one
# would be at liberty to eat.
#
# The paragraph below is the one exception on both counts -- shared, and unquoted. Shared because what
# a video build needs at run time is a different sentence on Windows than anywhere else and both
# km-pack and km-package-builder need whichever one applies: two folders disagreeing about where
# their ffmpeg comes from is exactly the kind of thing nobody notices until a folder has been
# copied to another machine and will not start. Unquoted because the tool's name has to be
# substituted into it, which is safe here for the reason the rule exists -- there is not a backslash
# in either version.
video_runtime_note() { # <file> <tool name>
  if [ "$PLATFORM" = "windows" ]; then
    cat >> "$1" <<NOTE

The four avcodec/avformat/avutil/swresample DLLs next to $2.exe are needed to read them. Keep
them in this folder. Without them the tool does not start, and the error names one of the files
without mentioning video.
NOTE
  elif [ "$PLATFORM" = "macos" ]; then
    cat >> "$1" <<NOTE

The libraries needed to read them are in the lib/ folder next to $2, so the computer you copy
this folder to does not need ffmpeg installed. Keep lib/ where it is. Without it $2 does not
start, and the error names one of the libraries without mentioning video.
NOTE
  else
    cat >> "$1" <<NOTE

Reading them needs ffmpeg's shared libraries, which are not included in this folder. Install
ffmpeg (with Homebrew on macOS, or your distribution's packages on Linux). Without it $2 does not
start, and the error names one of the libraries without mentioning video.
NOTE
  fi
}

readme_km_pack() { # <file> <video: 1 or 0>
  cat > "$1" <<'README'
km-pack
=======

Build, inspect and validate .kmpkg song packages for karaokemachine. A package is one file that
holds the songs, their numbers and all the information the machine needs about them. You install
a package on a machine instead of copying a folder of MIDI files.

Running it
----------

Creating a package takes two steps. The first writes a description file that you can edit.

    km-pack spec <folder> --out vol1.kmspec.yaml
    km-pack build vol1.kmspec.yaml

km-pack searches <folder> and its subfolders for .mid, .kar, video and MP3+G files. Each song is
read, analyzed and given a number, and the results are saved in vol1.kmspec.yaml, a plain YAML
list of the songs with their titles, artists, languages and numbers. Open it, fix anything that is
wrong, and build it. The result is one .kmpkg file that you can install with the control API.

To fix a title, just change it in that file. The build compares your text with the song file and
saves the difference as a correction, so later rebuilds keep it.

`build` only takes a description file. Keep the description with the songs as a record of what is
in the package.

    km-pack check vol1.kmpkg

checks a package and reports any problems, such as songs that cannot be read, songs with no lyrics
or songs with a low suitability rating. Run it before you give a package to anyone.

Commands
--------

    spec <folder> --out FILE      write a description of a folder, to edit and then build
    build <description>           build the package described in a description file
    inspect <package>             list what a package contains
    check <package>               check a package and report any problems
    reanalyze <package>           analyze the songs again and write a new package
    export <package>              write the song metadata to a CSV for editing
    apply <package> --index CSV   apply an edited CSV back to a package
    edit <package> --number N     correct one song's title, artist, encoding or transposition
    --version

Options on `build`
------------------

    --out FILE              save the package here instead of where the description says
    --dry-run               show what would be built without writing anything

Options on `spec`
-----------------

    --out FILE              where to save the description; default <folder>/<id>.kmspec.yaml
    --id ID                 package ID. Installing a package with the same ID replaces the old
                            one, so keep it the same when you rebuild. The default is the
                            folder's name
    --name NAME             display name
    --package-version V     the package version; default 1.0.0
    --publisher NAME        who made the package
    --start-number N        first song number to assign, default 1
    --package-out FILE      the package file name to put in the description; default <id>.kmpkg
    --default-language CODE the language to use for songs whose language cannot be detected.
                            Every song in a package needs a language. Use `und` (undetermined)
                            for a folder with songs in several languages
    --index CSV             a CSV with a `file` column plus any of number, title, artist and
                            encoding, to override what is read from the files. You can usually
                            edit the description file instead
    --from OLD.kmpkg        copy edited titles, artists and numbers from an existing package,
                            matching songs by content
    --min-suitability N     leave out songs with a suitability rating below N out of 10
    --require-lyrics        leave out files that have no lyrics
    --encoding NAME         use this lyric encoding instead of detecting it
    --limit N               stop after N songs
    --dry-run               scan the folder and report, without writing the description

Every command that writes a file accepts `--dry-run`: `spec`, `build`, `apply`, `edit` and
`reanalyze`. With `--dry-run`, `reanalyze` does not need `--out`.

The 0-10 suitability rating describes the MIDI file: whether it has lyrics, whether they are
timed, and whether there is a melody to follow. It does not rate anyone's singing.
README
  if [ "$2" -eq 1 ]; then
    cat >> "$1" <<'README'

Video songs
-----------

This build packages video songs (.mp4) as well as MIDI songs. In a video song the lyrics are part
of the picture, so the machine plays the video as it is and highlights nothing.

Each video is checked against one format (H.264 in 8-bit 4:2:0, up to 1080p30, AAC, MP4). A video
that already matches, as most downloads do, is copied unchanged. Any other video is re-encoded,
which needs the `ffmpeg` command on your PATH, because this tool can decode video but not encode
it.

    km-pack build vol1.kmspec.yaml

writes vol1.kmpkg with every video from the description stored inside it, so there is only one
file to copy or share.

Re-encoding is on unless the description turns it off. To turn it off, run `spec` like this:

    km-pack spec <folder> --out vol1.kmspec.yaml --no-transcode

Videos in other formats are then stored as they are. A file the machine cannot play at all is
still left out. To change this later, set `transcode:` in the description's `package` section
instead of running `spec` again.
README
    video_runtime_note "$1" km-pack
  else
    cat >> "$1" <<'README'

No video songs
--------------

This is the --no-video build. It packages MIDI songs only, and `build` lists any video files it
finds as skipped. The standard build of this tool packages them.
README
  fi
  cat >> "$1" <<'README'

Licenses
--------

km-pack is MIT OR Apache-2.0, at your option; both texts are next to this file.
README
}

readme_km_lyrics() { # <file> <video: 1 or 0>
  cat > "$1" <<'README'
km-lyrics
=========

Show how karaokemachine reads a karaoke MIDI file: the lyric timeline, the detected text encoding,
the melody and the file's suitability rating. Use it to troubleshoot a song whose lyrics show the
wrong characters, appear at the wrong time, or do not appear at all.

Running it
----------

    km-lyrics dump song.kar

shows the lyric timeline and the file's analysis in readable form.

    km-lyrics scan <folder>

reads every file in a folder and its subfolders and summarizes which files could be read, which
could not, and why. Use it to check a collection before you package it.

Commands and options
--------------------

    dump <file>             show the details of one file
      --json                output JSON instead of readable text
      --encoding NAME       read the lyrics with this encoding, as a package can specify (for
                            example windows-1252). Use it to test a fix before you save it in a
                            package.
      --events              include the list of channel events, which is usually very long
      --raw                 list every text event exactly as it appears in the file. Use it when
                            the normal view does not match the file

    scan <folder>           read every file in a folder and show a summary
      --limit N             stop after N files
      --ext mid,midi,kar    the file extensions to include
      --jobs N              worker threads, default 8
      --failures FILE       save the path of every file that could not be read to FILE
      --examples N          show N example paths for each kind of failure, default 3

    --version               show the version number

Lyrics in the wrong character set
---------------------------------

A karaoke MIDI file does not say how its text is encoded, so the encoding has to be detected. When
the detection is wrong, the lyrics show the wrong characters. `dump --encoding <name>` reads the
file again with the encoding you name, so you can find the right one. Then use
`km-pack edit --encoding` to save it in the package.

Licenses
--------

km-lyrics is MIT OR Apache-2.0, at your option; both texts are next to this file.
README
}

readme_km_site_pack() { # <file> <video: 1 or 0>
  cat > "$1" <<'README'
km-site-pack
============

Download the song files a site links to, and build a package from them. It reads the pages of one
site, downloads every .kar, .mid and .midi file they link to, extracts any .zip archives among
them, and builds a .kmpkg from the songs that have lyrics.

Running it
----------

    km-site-pack <address> <folder>

reads the site at that address, downloads the files into the folder, and saves the package next
to the folder. If the address is a folder on the site, only the pages inside that folder are read.

    km-site-pack <address> <folder> --dry-run

lists what would be downloaded, without saving anything.

    km-site-pack --from-folder <folder>

does not connect to any site. It extracts the archives in a folder you filled yourself and builds
the package.

How it works
------------

It runs only when you start it, and reads only the site you name. It follows the site's
robots.txt, including any delay the site asks for between requests, and this cannot be turned
off. It identifies itself to the site by name. If a site only works in a web browser, it says so
and stops. In that case, save the files with a browser and use --from-folder.

Files that are already in the folder are not downloaded again, so you can resume a run that was
stopped.

Files without lyrics stay in the folder but are not added to the package. Some sites use the .mid
extension for karaoke files, so it checks each file for lyrics instead of relying on the
extension.

It does not record where a file came from. Packages made with it are marked as uncurated, because
nobody has reviewed their titles.

You are responsible for deciding whether you are allowed to download and keep the files a site
offers. This program cannot check that for you.

Options
-------

    --depth N               how many links away from the address to follow, default 2
    --max-pages N           the maximum number of pages to read in one run, default 2000
    --ext kar,mid,midi      song file extensions to download
    --delay-ms MS           milliseconds to wait between requests, default 500. Increase it to
                            reduce the load on a small site.

    --name NAME             the package name, default the folder's name
    --publisher NAME        who publishes the package
    --package-version V     the package version, default 1.0.0
    --default-language CODE the language for songs whose file does not specify one, default und
    --min-suitability N     leave out songs with a suitability rating below N, from 0 to 10
    --keep-wordless         also add files without lyrics to the package
    --out-dir DIR           where to save the package, default the folder's parent

    --no-package            download and extract the files, but do not build a package
    --dry-run               list what would be downloaded, without saving anything
    --version               show the version number

More than 999 songs
-------------------

A package holds up to 999 songs. A folder with more is split into volumes: <name>-vol1,
<name>-vol2 and so on.

Next to each package it saves <name>.kmspec.yaml, the description the package was built from. To
rebuild the package, edit the titles and artists in it and run `km-pack build <name>.kmspec.yaml`.

Licenses
--------

km-site-pack is MIT OR Apache-2.0, at your option; both texts are next to this file.
README
}

readme_km_package_simple() { # <file> <video: 1 or 0> <console twin: 1 or 0> <macOS bundle: 1 or 0>
  cat > "$1" <<'README'
km-package-simple
=================

Create a karaoke package directly from a folder, without KM Package Builder.

Choose a folder of karaoke files. Every MIDI file, video, MP3+G pair and UltraStar song in it is
added as a song. Check the list, rename or remove songs, give the package a name and a version, and
build it. A folder with more than 999 songs is split into several packages of up to 999 songs each.

Packages made here are marked as uncurated because nobody has reviewed their songs. The mark
appears in the machine's package lists (the admin page, the remote and the API), but not on the
television.
README
  if [ "${3:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

If there is a km-package-simple-console.exe beside km-package-simple.exe, that is the same program
with a console window, for when you need to see why something did not start.
README
  fi
  if [ "${4:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

The application beside this folder
----------------------------------

    KM Simple Package.app

That bundle is the same program as a Mac app, with a Dock icon and its own window. Double-click
it to start it. Nothing needs to be installed or set up first.
README
    if ! dist_signing; then
      cat >> "$1" <<'README'

It is not signed with a developer certificate, so on any other Mac, macOS will not open it until
you remove the quarantine flag:

    xattr -dr com.apple.quarantine "KM Simple Package.app"

The first launch is slow while macOS checks the app. Later launches are fast.
README
    fi
    cat >> "$1" <<'README'

The km-package-simple executable in this folder is the same program for use in a terminal.
The commands below use it.
README
  fi
  cat >> "$1" <<'README'

Running it
----------

    km-package-simple
    km-package-simple <folder>

The program opens in its own window. If your build has no window, open the address it prints
(http://127.0.0.1:8181/, or another port if that one is in use) in a browser. If you name a
folder, it opens that folder right away.

    --browser       show the page in your web browser instead of in a window
    --open          open the page in a browser once it is running
    --port N        the port to try first
    --log-file      also write this run's log to a file
    -v, -vv         show more detail in the log

Packages are saved in the folder chosen on the page, each with a .txt file listing its songs.
Install a package on a machine the same way as any other package.
README
  if [ "${2:-0}" -eq 0 ]; then
    cat >> "$1" <<'README'

This build has no video support, so video songs are left out of the package and listed as
skipped.
README
  fi
  cat >> "$1" <<'README'

Licenses
--------

km-package-simple is MIT OR Apache-2.0, at your option; both texts are next to this file.
README
}

readme_km_song_sync() { # <file> <video: 1 or 0> <console twin: 1 or 0> <macOS bundle: 1 or 0>
  cat > "$1" <<'README'
km-song-sync
============

Add lyrics to a MIDI file. Browse to the file, press Select, paste the lyrics of the song, and
press Start.

Start opens the karaoke machine's sync editor with that song. The song plays, and you press Space
as each word is sung. The editor saves a new .kar file next to the song. The original song file is
not changed.

The page lists folders and MIDI files (.mid, .midi and .kar). Leave the lyrics box unchecked to use
the text file next to the song that has the same name and a .txt extension. A song that already
has lyrics opens with them, so you can correct them.

This program needs KaraokeMachine
---------------------------------

The sync editor is part of KaraokeMachine, which is not in this folder. Installed and portable
copies include both programs and need nothing more. To use this folder on its own, tell it where
KaraokeMachine is:

    km-song-sync --machine-exe <the karaokemachine program>

Without KaraokeMachine the page still opens, but it says that the editor cannot be started.
README
  if [ "${3:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

If there is a km-song-sync-console.exe beside km-song-sync.exe, that is the same program with
a console window, for when you need to see why something did not start.
README
  fi
  if [ "${4:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

The application beside this folder
----------------------------------

    KM Song Sync.app

That bundle is the same program as a Mac app, with a Dock icon and its own window. Double-click
it to start it. It looks for Karaoke Machine.app in the folder it is in, and then in /Applications.
README
    if ! dist_signing; then
      cat >> "$1" <<'README'

It is not signed with a developer certificate, so on any other Mac, macOS will not open it until
you remove the quarantine flag:

    xattr -dr com.apple.quarantine "KM Song Sync.app"

The first launch is slow while macOS checks the app. Later launches are fast.
README
    fi
    cat >> "$1" <<'README'

The km-song-sync executable in this folder is the same program for use in a terminal.
The commands below use it.
README
  fi
  cat >> "$1" <<'README'

Running it
----------

    km-song-sync
    km-song-sync <folder>

The program opens in its own window. If your build has no window, open the address it prints
(http://127.0.0.1:8182/, or another port if that one is in use) in a browser. The page opens
the folder you name, or the last folder you used.

    --machine-exe FILE       the karaokemachine program, if it is not in the same folder
    --machine-data-dir DIR   the data folder the editor reads the machine's settings from
    --browser                show the page in your web browser instead of in a window
    --open                   open the page in a browser once it is running
    --port N                 the port to try first
    --log-file               also write this run's log to a file
    -v, -vv                  show more detail in the log

If a synced copy already exists, it is replaced only if you check the box to replace it.

Licenses
--------

km-song-sync is MIT OR Apache-2.0, at your option; both texts are next to this file.
README
}

readme_km_remote() { # <file> <video: 1 or 0> <console twin: 1 or 0> <macOS bundle: 1 or 0>
  cat > "$1" <<'README'
km-remote
=========

The karaoke remote, with your own copy of the song list.

Connect it to a karaoke machine once and it copies the whole catalog to this device. After that,
browsing, searching and your favorites work **even when the machine is turned off**. When the
machine is on, the same pages also queue songs, show what is playing and control playback.
README
  # Only the folder that has two, which is the Windows one with a window. Saying it anywhere else
  # would send somebody looking for a file that is not there.
  if [ "${3:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

If there is a km-remote-console.exe beside km-remote.exe, that is the same program with a console
window, for when you need to see why something did not start. Every command below works with
either name.

The window is shaped like a phone screen: a single column with three tabs along the bottom. To quit
the remote, close the window. The page has no Quit button.
README
  fi
  # macOS gets the same two forms under different names: the bundle beside this folder is the one with
  # a Dock icon, and the executable in the folder is the one to type. Said only where the bundle was
  # actually staged, so a --no-desktop folder does not point at a file that is not there.
  if [ "${4:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

The application beside this folder
----------------------------------

    KM Remote.app

That bundle is the same program as a Mac app, with a Dock icon and its own window. Double-click
it to start it. Nothing needs to be installed or set up first.
README
    # Only for the build it is true of: an ad-hoc bundle needs the quarantine flag cleared, a signed
    # one does not, and printing the incantation anyway teaches somebody to do it by reflex.
    if ! dist_signing; then
      cat >> "$1" <<'README'

It is not signed with a developer certificate, so on any other Mac, macOS will not open it until
you remove the quarantine flag:

    xattr -dr com.apple.quarantine "KM Remote.app"

The first launch is slow while macOS checks the app. Later launches are fast.
README
    fi
    cat >> "$1" <<'README'

macOS asks once for permission to find devices on your local network. The remote needs it to find
a karaoke machine. If you decline, the song list, search and favorites still work from this
device's copy, but finding the machine, queueing songs and refreshing the song list do not.

The km-remote executable in this folder is the same program for use in a terminal.
The commands below use it.
README
  fi
  cat >> "$1" <<'README'

Running it
----------

    km-remote

The program opens in its own window. If your build has no window, open the address it prints
(http://127.0.0.1:8179/) in a browser. It finds a machine on the network automatically and
remembers it, so after the first run you do not need to type anything.

    km-remote --machine 192.168.1.5

connects to a specific machine, for a network where automatic discovery does not work or where
there is more than one machine.

Options
-------

    --machine <address>     the karaoke machine's address; found automatically if omitted
    --data-dir <folder>     where to store the song list and the favorites
    --port <number>         the port to use (default 8179)
    --lan                   make the remote available to the whole network, not only this device
    --open                  open a browser once it has started
    --browser               show the remote in your web browser instead of in its own window
    --refresh               download the whole song list again, even if nothing has changed

Files it stores
---------------

Two files, in this platform's data folder unless you set --data-dir:

    catalog.sqlite        the copy of the machine's song list
    favorites.sqlite      your folders and the songs in them

They are kept separate so that your favorites are never lost when the song list is refreshed. A
refresh may delete and rebuild catalog.sqlite.

When nothing has changed, a refresh is instant. The machine reports a version number that changes
only when a package is installed or removed, and the remote stops if its copy already matches.

--lan
-----

Off by default, unlike on the karaoke machine. The machine's own remote is open to everyone on the
network so that anyone in the room can queue a song. This remote holds your personal favorites, so
by default only this device can use it.

Notes
-----

* Machines with an admin password set are not supported yet. Browsing works, but queueing reports
  "not authorized", and there is no place to enter the password. Everything the remote uses is
  public in a machine's default configuration.
* It does not connect to the internet. It only talks to one karaoke machine on your own network.

--------

km-remote is MIT OR Apache-2.0, at your option; both texts are next to this file.
README
}
# The same program under the name that it has on macOS.
readme_km_remote_web() {
  readme_km_remote "$@"
  sed -e 's/km-remote/km-remote-web/g' -e 's/KM Remote/KM Remote Web/g' \
      -e '2s/.*/=============/' "$1" > "$1.web"
  mv "$1.web" "$1"
}
readme_km_package_builder() { # <file> <video: 1 or 0> <console twin: 1 or 0> <macOS bundle: 1 or 0>
  cat > "$1" <<'README'
km-package-builder
==================

Browse a folder of karaoke files (.mid / .kar), review them, and create .kmpkg packages for
karaokemachine. It is a small web server: start it, then open the address it prints.
README
  # Only the folder that has two, which is the Windows one with a window. Saying it anywhere else
  # would send somebody looking for a file that is not there, and for a good reason -- see the twin's
  # own comment beside the `cp` below.
  if [ "${3:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

If there is a km-package-builder-console.exe beside km-package-builder.exe, that is the same
program with a console window, for when you need to see why something did not start. Every
command below works with either name.
README
  fi
  cat >> "$1" <<'README'

Running it
----------

    km-package-builder

Started without a folder, it opens a page where you choose one: a folder you opened before, a new
folder you browse to, or a path you paste in. You can switch folders later from the page header
without restarting.

You can also name the folder on the command line:

    km-package-builder <folder> --init

<folder> is the folder with your karaoke files. --init creates the tool's database in it, and is
only needed the first time. After that, `km-package-builder <folder>` is enough. Without --init,
a folder that has no database is refused, so opening the wrong folder shows an error instead of
an empty list. The "Create here" button on the Open page does the same as --init.

The database is called km-package-builder.kmbuild. Double-click it to open that folder again.
README
  # How that is arranged differs by platform, and on macOS it is not a command at all -- the file type
  # is declared in the bundle's own Info.plist and LaunchServices reads it when the .app is placed. So
  # the folder points at the bundle beside it rather than telling somebody to run --register, which
  # there only nudges lsregister and does nothing a person who just unzipped this needs.
  if [ "${4:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

To set this up, open the application next to this folder once:

    KM Package Builder.app

That bundle is the same program as a Mac app, with a Dock icon and a window. It registers the
.kmbuild file type with macOS, so double-clicking a .kmbuild file opens it. If the app is already
open, the folder opens in the existing window instead of starting a second copy.

README
    if ! dist_signing; then
      cat >> "$1" <<'README'

The bundle is not signed with a developer certificate, so on any other Mac, macOS will not open
it until you remove the quarantine flag:

    xattr -dr com.apple.quarantine "KM Package Builder.app"
README
    fi
    cat >> "$1" <<'README'

The km-package-builder executable in this folder is the same program for use in a terminal.
The commands below use it.
README
  else
    cat >> "$1" <<'README'

To open .kmbuild files by double-clicking them, run this once:

    km-package-builder --register

This associates .kmbuild files with this copy of the program, for your user only. It does not need
administrator rights and does not change anything for other users. It saves the program's current
location, so run it again if you move this folder. --unregister removes the association.
README
  fi
  cat >> "$1" <<'README'

When started without a folder, it reopens the folder you used last. --pick shows the list of
folders instead.

Then open http://127.0.0.1:8178/ and use the Scan page, or start it with --scan to scan right away.
A first scan of ten thousand files takes a few seconds. Later scans are faster, because files whose
size and date have not changed are skipped.

The program is a single file: the page, its script and its stylesheet are built into it. You can
copy km-package-builder anywhere on its own and it works.

It never changes your karaoke files. It reads them, saves what it found and your choices in
km-package-builder.kmbuild in the same folder, and writes packages.

Options
-------

    --init                create the database in this folder (first run only)
    --scan                start a scan as soon as the server has started
    --open                open the address in a browser
    --pick                start on the Open page instead of reopening the last folder
    --browser             show the page in your web browser instead of in its own window
    --reanalyze           analyze every song again and update the results, then exit
                          (on Windows, use km-package-builder-console for this)
    --register            make .kmbuild files open with this program (for your user), then exit
    --unregister          remove that association, then exit
    --port N              use port N instead of 8178
    --lan                 accept connections from the whole network, not only this computer
    --machine URL         the karaoke machine to use, default http://127.0.0.1:8177
    --version             show the version number

This tool has no password, and it can open files and write packages with your permissions. Only
this computer can connect to it unless you use --lan, and it shows a warning when you do.

Playing a song on the karaoke machine
-------------------------------------

The play button asks a running karaokemachine to play the file. The machine only plays files from
the folders listed in its settings, and that list is empty at first, so the first attempt fails.
The error message tells you which folder to add and where. Add it and restart the machine.
README
  if [ "$2" -eq 1 ]; then
    cat >> "$1" <<'README'

Video songs
-----------

This build scans, browses, rates and packages video songs (.mp4) as well as MIDI songs. A build
without video support still lists each video, with a note that it cannot read the file.
README
    video_runtime_note "$1" km-package-builder
    cat >> "$1" <<'README'

The first time you open a database created before video support, its `songs` table is updated.
This happens once, and all your edits are kept. Back up the database of a large collection first.
README
  else
    cat >> "$1" <<'README'

No video songs
--------------

This is the --no-video build. It scans, browses, rates and packages MIDI songs only. Video files
are still listed, with a note that this build cannot read them. The files are not damaged; the
standard build of this tool reads them.
README
  fi
  cat >> "$1" <<'README'

Licenses
--------

The included copy of htmx is unmodified. While the tool is running, its license is available at
/static/htmx-LICENSE.txt.
km-package-builder is MIT OR Apache-2.0, at your option; both texts are next to this file.
README
}

readme_km_admin() { # <file> <video: 1 or 0> <console twin: 1 or 0> <macOS bundle: 1 or 0>
  cat > "$1" <<'README'
km-admin
========

KM Admin finds pictures and instrument banks for a karaoke machine and sends them to it.

The machine cannot search for these files itself. It may not have internet access, it should not
store your accounts for other services, and it needs its resources for playing songs. KM Admin runs
on a desktop computer, does the searching, and sends the results to the machine.

Everything it creates is saved in its own folder and also sent to the machine. If the machine is
turned off, you can send the files later.
README
  if [ "${3:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

If there is a km-admin-console.exe beside km-admin.exe, that is the same program with a console
window, for when you need to see why something did not start. Every command below works with
either name.
README
  fi
  if [ "${4:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

The application beside this folder
----------------------------------

    KM Admin.app

That bundle is the same program as a Mac app, with a Dock icon and its own window. Double-click
it to start it. Nothing needs to be installed or set up first.
README
    if ! dist_signing; then
      cat >> "$1" <<'README'

It is not signed with a developer certificate, so on any other Mac, macOS will not open it until
you remove the quarantine flag:

    xattr -dr com.apple.quarantine "KM Admin.app"

The first launch is slow while macOS checks the app. Later launches are fast.
README
    fi
    cat >> "$1" <<'README'

The km-admin executable in this folder is the same program for use in a terminal. The commands
below use it.
README
  fi
  cat >> "$1" <<'README'

Running it
----------

    km-admin

The program opens in its own window. If your build has no window, open the address it prints
(http://127.0.0.1:8180/) in a browser.

    km-admin --machine 192.168.1.5

sets the machine to send files to. You can also enter it on the Machine page, where it is saved.

Pictures
--------

KM Admin finds photographs that keep two lines of lyrics readable. It measures this instead of
guessing: it calculates the contrast in the part of the screen where the lyrics appear, using the
lyrics' near-white color and the dimming the machine adds to every picture. Most photographs fail.
A picture that looks fine in a browser is often hard to read behind moving text.

There are three sources, and **the source decides what you are allowed to do with the result**:

    Openverse    no account needed. Only CC0, Public Domain Mark and CC BY images, so you can
                 share a pack made from them.
    Pixabay      needs your own API key. Pixabay's license does not allow distributing content
                 "on a Standalone basis", and names wallpaper as an example, so a pack made from
                 it is only for your own machine.
    Pexels       needs your own API key. Pexels' API guidelines do not allow offering its content
                 as a wallpaper app, so the same limit applies.

Their terms allow you to use Pixabay and Pexels with your own key, for your own machine. This
program does not keep or share copies of pictures; each picture is downloaded from the source
directly to you. The result page shows which kind of pack you made.

API keys are kept in memory unless you check the box to save them. Saved keys are stored only in
this program's own folder, never in a file you would share. On macOS and Linux only you can read
that file. On Windows this program cannot restrict access to the file, and the page says so.

Sound
-----

Sixty-three General MIDI instrument banks, with the download size, the license and a one-line
description of the sound. Every download is verified before it is installed, and a file that does
not match is deleted.

A machine with its own internet connection can download these itself. KM Admin is for machines
that cannot, and for TV boxes, where there is no other way to copy a file onto them.

Options
-------

    --machine <address>     the karaoke machine to send files to
    --data-dir <folder>     where downloads, packs, keys and settings are stored
    --port <number>         the port to use (default 8180)
    --lan                   make it available to the whole network, not only this device
    --open                  open a browser once it has started
    --browser               show the page in your web browser instead of in its own window
    --log-file              also save this run's log to a file in the data folder

--lan
-----

Usually not needed. This program has no password, it holds any API keys you have given it, and it
writes files with your permissions. It shows a warning when you use --lan.

If the machine has a password
-----------------------------

Most machines do not. KM Admin only asks for a password when the machine refuses a request. The
Machine page then asks for the machine's admin password (the one its /admin/ page uses) and
exchanges it for a token that is kept in memory until this program closes. The password itself is
never saved.
README
}

# The song library server. Two shapes the README has to tell apart: with the `desktop` feature --
# Windows and macOS -- an icon in the bar and a window behind it; without it -- Linux always -- a
# server you reach in a browser. The video argument is accepted and ignored: the library has none.
readme_km_library() { # <file> <video: 1 or 0> <console twin: 1 or 0> <macOS bundle: 1 or 0>
  cat > "$1" <<'README'
km-library
==========

The song library: one computer stores your song packages and wallpaper packs, and every karaoke
machine on the network gets its songs from it. Install a package here once and every machine that
uses the library has it.

It needs no screen or speakers, so it can run on any computer that stays on, such as a desktop in
another room or a small Linux server. Each machine is set to use the library on its own admin
page.
README
  if [ "${3:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

km-library.exe adds an icon to the notification area, with a window that shows the library's
address, its PIN and its contents. Closing the window keeps the library running; choose Quit in
the icon's menu to stop it. km-library-console.exe beside it is the same program with a console
window and no icon, for when you need to see why something did not start.
README
  fi
  if [ "${4:-0}" -eq 1 ]; then
    cat >> "$1" <<'README'

The application beside this folder
----------------------------------

    KM Library.app

That bundle is the same program as a Mac app, with a menu bar icon and a window. Double-click
it to start it. The first time, it asks whether to start the library whenever you log in; the
window has the same checkbox. Closing the window keeps the library running; choose Quit in the
icon's menu to stop it.
README
    if ! dist_signing; then
      cat >> "$1" <<'README'

It is not signed with a developer certificate, so on any other Mac, macOS will not open it until
you remove the quarantine flag:

    xattr -dr com.apple.quarantine "KM Library.app"
README
    fi
    cat >> "$1" <<'README'

The km-library executable in this folder is the same program for use in a terminal, with no icon
and no window. The commands below use it.
README
  fi
  cat >> "$1" <<'README'

Running it
----------

    km-library

It accepts connections on every network interface, on port 8183, so that machines in other rooms
can reach it. Its admin page is at

    http://<this computer's address>:8183/admin/

On the first start it creates a PIN, which it prints and saves in its log. The page asks for it.
Set your own password on the page to replace the PIN.

    --data-dir <folder>      store settings, the catalog and the packages here
    --port <number>          use this port for this run
    --api-bind <address>     use this address and port for this run, like 127.0.0.1:8381
    --autostart on|off       turn starting the library at sign-in on or off, then exit.
                             On Linux it starts with the computer instead; see below
    --background             start with only the tray or menu bar icon, and no window. Used
                             when starting at sign-in
    --version                show the version number

Starting it with the computer on Linux
--------------------------------------

The Debian package karaokemachine-library installs it with a system service that is turned off.
`sudo systemctl enable --now km-library` turns it on. From then on it starts with the computer and
stores its files in /var/lib/km-library. A folder like this one has no service; use your usual way
of starting programs at boot.

Licenses
--------

km-library is MIT OR Apache-2.0, at your option; both texts are next to this file.
README
}

readme_km_wallpaper_pack() { # <file> <video: 1 or 0>
  cat > "$1" <<'README'
km-wallpaper-pack
=================

Builds a wallpaper pack for karaokemachine from royalty-free stock photos, keeping only the images
that lyrics are easy to read over. Every image is measured: it calculates the WCAG contrast ratio
for near-white text in the part of the screen where the lyrics appear, with the dimming the app
adds. Images are accepted or rejected automatically.

This tool needs setting up first
--------------------------------

Unlike the other tools in dist/, this program needs two things before it can run:

  1. A config file. Copy config.example.toml from the repository to config.toml next to the
     program and edit the search terms. Use `--config PATH` to use a different file.

  2. API keys, set as environment variables and never in the config file:

         PIXABAY_API_KEY=...    https://pixabay.com/api/docs/
         PEXELS_API_KEY=...     https://www.pexels.com/api/

     If the config file contains anything that looks like a key, the program stops with an error,
     so a config file is always safe to commit or share.

Running it
----------

    km-wallpaper-pack all --config config.toml

runs the three steps in order. Only the first one uses the network:

    fetch      search the providers and download the original images into the cache
    analyze    measure, remove duplicates and select images, and write analysis.json
    build      process the selected images and write the pack
    verify     check a built pack again against its contrast threshold; exits with code 2
               if any image fails

`analyze` and `build` only use the cache, so you can adjust thresholds without using any API quota.
This matters because the quotas allow only a few hundred requests an hour.

Useful options
--------------

    --out DIR           where to build the pack, default ./out
    --cache-dir DIR     the cache folder, default ./.wpcache
    --zip-dest DIR      where to copy the finished zip; set it to the --out folder to skip the copy
    --remeasure         measure every image again instead of using cached measurements. Only
                        needed after the tool's measuring code changes; a config change updates
                        what it needs automatically
    --jobs N            how many images to measure at once, default one per CPU core
    --dry-run           show what would happen without writing anything
    --json              print machine-readable output

What it produces
----------------

The result is the zip file. karaokemachine reads a zip in its wallpaper folder as a folder of
images, so a pack is one file to add or remove. The --out folder also holds the separate images, a
manifest and ATTRIBUTION.md. The attribution file is required: both providers require credit, and
the pack includes it.

A note on resolution
--------------------

Choose the size of your display, not the largest size available. Pixabay's API limits images to
1280 pixels on the longest side, whatever the size of the original photo, so a 4K output from
Pixabay enlarges every image and makes it blurrier. `build` shows a warning for each image that is
smaller than the output size.

Licenses
--------

km-wallpaper-pack is MIT OR Apache-2.0, at your option; both texts are next to this file. The photos
it downloads have their own licenses: each provider's license applies, and ATTRIBUTION.md in every
pack lists the photographer of each image.
README
}

# -- what every selected tool has to have before any of them is built --------------------------------
#
# Resolved here for the reason the ffmpeg question above is: a missing piece should cost a second
# rather than a release build. This one is later in the file only because it asks about functions,
# which have to have been defined first; it still runs before the first `cargo build` below.
#
# **What it catches is a rename that moved a string and not a definition.** The staging loop spells
# each tool's README function by turning its hyphens into underscores, so the name never appears in
# this file as itself -- `bash -n` sees nothing, shellcheck sees nothing, and every tool staged
# before the broken one succeeds. `km-wallpaper-pack` is the whole argument: it is staged last, and
# when `wallpaper-pack` took the family name everywhere except its own `readme_` definition, a
# `task dist:setup` built every tool ahead of it and the machine's application bundle and then
# stopped on `readme_km_wallpaper_pack: command not found`.
#
# The bundle tables are checked here too, and for the same reason: `bundle_plist` and `bundle_icns`
# are read in argument position, where their own default arm cannot stop anything.
readme_fn() { printf 'readme_%s' "$(echo "$1" | tr - _)"; }

tool_preconditions() {
  local t fn missing=0
  for t in "${TOOLS[@]}"; do
    fn="$(readme_fn "$t")"
    if ! declare -F "$fn" >/dev/null; then
      echo "dist-tools: $t has no README function -- expected $fn" >&2
      missing=1
    fi
    bundle_capable "$t" || continue
    if [ -z "$(bundle_name "$t")" ] \
       || [ ! -f "$(bundle_plist "$t")" ] \
       || [ ! -f "$(bundle_icns "$t")" ]; then
      echo "dist-tools: $t is staged as a macOS bundle, but its name, plist or icon is missing" >&2
      missing=1
    fi
  done
  [ "$missing" -eq 0 ] || exit 2
}
tool_preconditions

# -- the tools -------------------------------------------------------------------------------------

staged=()
# The macOS bundles, which are a second artifact for the same tool rather than another entry above.
staged_apps=()

for tool in "${TOOLS[@]}"; do
  FEATURES=()
  features=""
  suffix=""
  video=0
  desktop=0
  # Whether a `.app` is staged beside this folder. Decided here so the staged README can say so; the
  # bundle itself is built at the end of the loop, after the folder is finished.
  bundle=0
  if video_capable "$tool"; then
    if [ "$VIDEO" -eq 1 ]; then
      features="video"
      video=1
    else
      # The two are different products in the same version -- one handles a kind of song the other
      # cannot -- so they cannot share a folder: the second staging would silently replace the first,
      # and `--zip` would overwrite a zip that had already been sent to somebody. **The marker is on
      # the declined build**, because video is the default and the plain name should name the thing
      # the plain command produces. It spells the flag exactly, so the folder is guessable from the
      # command that made it.
      suffix="-no-video"
    fi
  fi
  # km-lyrics and km-wallpaper-pack get no marker either way: they have no such feature, so naming one
  # would describe a choice they were never offered.

  if desktop_capable "$tool"; then
    if [ "$DESKTOP" -eq 1 ]; then
      features="${features:+$features,}desktop"
      desktop=1
    else
      # Same rule as `-no-video`, and for the same reason: the two are different products and must
      # not share a folder. A tool asked for both declines lands in `-no-video-no-desktop`, which is
      # ugly and is exactly what was asked for.
      suffix="$suffix-no-desktop"
    fi
  fi
  # On Linux `desktop_capable` is false, so no marker appears there whichever way the flag went --
  # naming a choice that platform was never offered would be a lie in a folder name.

  # A bundle needs both: the platform, and a window to receive an Apple Event in. Decided here rather
  # than beside `bundle_capable` because `desktop` is not known until now, and the staged README says
  # which of the two artifacts it is sitting in.
  if bundle_capable "$tool" && [ "$desktop" -eq 1 ]; then bundle=1; fi

  [ -n "$features" ] && FEATURES=(--features "$features")

  dist_step "build $tool"
  build_started=$SECONDS
  # `--no-console` names the tool's own executable, which is what stops cargo building its twin.
  BINS=()
  if [ "$CONSOLE" -eq 0 ]; then BINS=(--bin "$(tool_bin "$tool")"); fi
  # Word-split on purpose: `tool_build_args` prints either `-p <name>` or `--manifest-path <path>`,
  # and `dist_cargo_quiet` prints one flag or nothing at all.
  # shellcheck disable=SC2046
  cargo build --release --locked $(dist_cargo_quiet) $(tool_build_args "$tool") \
    "${BINS[@]+"${BINS[@]}"}" "${FEATURES[@]+"${FEATURES[@]}"}"
  # Per tool rather than once at the end, and this is the loop that most needs it: six quiet builds
  # in a row is otherwise several silent minutes with nothing saying which one is running.
  printf '   built in %s\n' "$(dist_elapsed "$build_started")"

  EXE="$(tool_exe "$(tool_bin "$tool")" "$EXT")"
  if [ ! -f "$EXE" ]; then
    echo "dist-tools: $EXE was not produced" >&2
    exit 1
  fi

  VERSION="$(dist_version "$EXE")"

  NAME="$tool-$VERSION-$TARGET$suffix"
  PARENT="$(dist_dir "$tool" "$PLATFORM")"
  DEST="$PARENT/$NAME"

  dist_clear "$DEST"
  cp "$EXE" "$DEST/$tool$EXT"

  # **The console twin, and only on Windows.** With a window, `km-package-builder` is built
  # GUI-subsystem there -- which is what stops a console flashing past on the way to the window, and
  # is also what stops it answering `--help`, printing a version, or saying why it refused to start.
  # `km-package-builder-console` is the same program with none of that taken away and no window; it is
  # what a person at a terminal should run. See the `Two executables on Windows` row in docs/decisions/.
  #
  # macOS gets one file, deliberately: it has no subsystem to choose, so the windowed executable there
  # still prints to a Terminal that started it and a twin would be a second identical program. Linux
  # never has the feature at all, so the question does not arise.
  twin=0
  if [ "$desktop" -eq 1 ] && [ "$PLATFORM" = "windows" ] && [ "$CONSOLE" -eq 1 ]; then
    TWIN="$(tool_exe "$(tool_bin "$tool")-console" "$EXT")"
    if [ ! -f "$TWIN" ]; then
      echo "dist-tools: $TWIN was not produced" >&2
      exit 1
    fi
    cp "$TWIN" "$DEST/$tool-console$EXT"
    twin=1
  fi

  dlls=0
  dylibs=0
  if [ "$video" -eq 1 ] && [ "$PLATFORM" = "windows" ]; then
    dlls="$(dist_stage_ffmpeg "$DEST" "$FFMPEG_DIR")"
  fi
  # The macOS equivalent, and it takes more than a copy: the load commands are absolute Homebrew paths
  # and have to be rewritten to @rpath, or the folder plays video only on the machine that built it.
  # A subfolder rather than beside the exe, because it is thirteen libraries and the exe is one file.
  if [ "$video" -eq 1 ] && [ "$PLATFORM" = "macos" ]; then
    dylibs="$(dist_stage_ffmpeg_macos "$DEST/$tool$EXT" "$DEST/lib" "@executable_path/lib")"
  fi

  "$(readme_fn "$tool")" "$DEST/README.txt" "$video" "$twin" "$bundle"

  # Every folder, whether or not it carries ffmpeg: these are the *application's* terms, and every
  # README above already names them. See `dist_stage_app_licenses` for why naming is not enough.
  # **A tool with no video feature is never signed by anything else**, and that is the gap this
  # closes: on macOS the executable only ever reached `codesign` as the last step of
  # `dist_stage_ffmpeg_macos`, which runs only for the three tools that link ffmpeg. km-lyrics,
  # km-wallpaper-pack and km-remote-web were staged by a plain `cp` and kept whatever the linker gave
  # them -- fine while everything was ad-hoc, and a mixed folder the moment an identity is set.
  # Only when signing, so an unsigned build stages exactly the bytes it always did.
  if [ "$PLATFORM" = macos ] && dist_signing; then
    dist_codesign "$DEST/$tool$EXT"
  fi

  dist_stage_app_licenses "$DEST"

  # The LGPL notice goes on the end of whichever README was just written, so the three do not each
  # have to remember it.
  if [ "$dlls" -gt 0 ]; then
    dist_ffmpeg_license_note "$FFMPEG_DIR" >> "$DEST/README.txt"
  fi
  # A different note, because a different ffmpeg: see dist_stage_ffmpeg_license_macos on why the one
  # above cannot be reused here. The terms go in lib/, beside the libraries they cover -- there is no
  # bundle here, so nothing objects to a text file sitting among them.
  if [ "$dylibs" -gt 0 ]; then
    dist_stage_ffmpeg_license_macos "$FFMPEG_DIR" "$DEST/lib" "$DEST/lib" >> "$DEST/README.txt"
  fi

  total="$(dist_bytes "$DEST")"
  printf 'staged %s\n' "$DEST"
  printf '  %s%s %s\n' "$tool" "$EXT" "$VERSION"
  if [ "$twin" -eq 1 ]; then
    printf '  %s-console%s -- the same program for a terminal: --help, --version, no window\n' \
      "$tool" "$EXT"
  fi
  if [ "$dlls" -gt 0 ]; then
    printf '  %s ffmpeg DLL(s) + ffmpeg-LICENSE.txt\n' "$dlls"
  fi
  if [ "$dylibs" -gt 0 ]; then
    printf '  %s ffmpeg dylib(s) in lib/, + their terms\n' "$dylibs"
  fi
  # Said for every tool that *could* have taken the feature, including off Windows where no DLL count
  # gives it away. Which of the two builds you are holding is the thing this script is now most able
  # to get wrong quietly.
  if video_capable "$tool"; then
    if [ "$video" -eq 1 ]; then
      printf '  video yes\n'
    else
      printf '  video no  -- video files are listed but cannot be read\n'
    fi
  fi
  # The same reasoning as the video line above: which of the two you are holding is invisible from the
  # outside, so it is said rather than left to be discovered. On Linux nothing is printed, because
  # nothing was offered.
  if desktop_capable "$tool"; then
    if [ "$desktop" -eq 1 ]; then
      printf '  window yes -- opens in its own window; --browser opens a browser tab instead\n'
    else
      printf '  window no  -- opens its page in your web browser\n'
    fi
  fi
  printf '  %s bytes total (~%s MiB)\n' "$total" "$((total / 1024 / 1024))"

  # The claim a Windows video build makes is that the folder is self-contained, and that is worth
  # *testing* rather than asserting: the whole point of staging the DLLs is that the exe starts with
  # no ffmpeg anywhere else on the machine. So run it with a PATH stripped of everything that could be
  # hiding the failure. `--version` prints and exits, which makes it a cheap way to prove the process
  # got as far as running its own code.
  if [ "$dlls" -gt 0 ]; then
    # Both executables when there are two: they link the same DLLs, so staging that satisfied one and
    # not the other would be a folder half of which works. `--version` is answered by the
    # GUI-subsystem one as well, because a redirected standard output is a handle it inherits
    # whatever its subsystem -- see `stdout_goes_nowhere` in crates/platform/km-console.
    exes=("$tool")
    if [ "$twin" -eq 1 ]; then
      exes+=("$tool-console")
    fi
    ok=1
    for exe in "${exes[@]}"; do
      ( cd "$DEST" && PATH="/c/Windows/System32:/c/Windows" "./$exe$EXT" --version >/dev/null 2>&1 ) || ok=0
    done
    if [ "$ok" -eq 1 ]; then
      echo "  verified: starts with no ffmpeg on PATH, so the folder is self-contained."
    else
      echo "dist-tools: the staged $tool would not start with a bare PATH." >&2
      echo "            Something it links is missing from the folder; it will fail elsewhere." >&2
      exit 1
    fi
  fi
  # A desktop build with no DLLs to prove staged still has something worth proving, and it is not a
  # formality: that the **GUI-subsystem** executable answers `--version` down a redirected handle.
  # `dist_version` above stages every release by relying on exactly that, and it is the case
  # `stdout_goes_nowhere` in crates/platform/km-console exists to get right -- a process with no console still
  # has a standard output when a shell gave it a pipe, and a build that got that wrong would print
  # nothing here while working perfectly when double-clicked. km-remote is the first tool to
  # reach this arm: it has a window but stages no libraries, so before this it was checked by nothing.
  if [ "$dlls" -eq 0 ] && [ "$dylibs" -eq 0 ] && [ "$desktop" -eq 1 ] && [ "$PLATFORM" = "windows" ]; then
    ok=1
    exes=("$tool")
    if [ "$twin" -eq 1 ]; then exes+=("$tool-console"); fi
    for exe in "${exes[@]}"; do
      ( cd "$DEST" && "./$exe$EXT" --version >/dev/null 2>&1 ) || ok=0
    done
    if [ "$ok" -eq 1 ]; then
      echo "  verified: every staged executable starts and answers --version."
    else
      echo "dist-tools: a staged $tool executable would not answer --version." >&2
      echo "            A GUI-subsystem build that cannot print breaks dist_version too." >&2
      exit 1
    fi
  fi

  # The same claim on macOS, proved differently, because PATH has nothing to do with it here: a dylib
  # is found by the path in the load command, so what has to be shown is that none of those paths
  # leads outside the folder -- and then that the thing actually starts.
  if [ "$dylibs" -gt 0 ]; then
    dist_verify_macho_portable "$DEST"
    if ( cd "$DEST" && "./$tool$EXT" --version >/dev/null 2>&1 ); then
      echo "  verified: nothing loads by absolute path, and it starts. The folder is self-contained."
    else
      echo "dist-tools: the staged $tool would not start." >&2
      echo "            Something it links is missing from lib/; it will fail elsewhere too." >&2
      exit 1
    fi
  fi

  if [ "$ZIP" -eq 1 ]; then
    dist_zip "$PARENT" "$NAME"
  fi

  # -- and, on macOS, the same executable again as an application bundle ------------------------------
  #
  # **Staged from `$EXE`, never from `$DEST/$tool`.** That copy has already had its load commands
  # rewritten to `@executable_path/lib` a few lines above, so handing it to `dist_stage_ffmpeg_macos` a
  # second time would have it hunting for `@rpath/...` dependencies and finding none. Two copies of one
  # build, two different rpaths, both starting from the untouched build output.
  #
  # No second `cargo build`: this is the same binary the folder holds, in the layout macOS needs.
  if [ "$bundle" -eq 1 ]; then
    # Separated from the folder's report above rather than from the next tool below: the loop already
    # ends every tool with a blank line, so one here too gave the bundle two and the two reports for
    # this tool none between them.
    echo
    APP="$PARENT/$(bundle_name "$tool").app"
    APP_CONTENTS="$APP/Contents"

    dist_stage_macos_bundle "$APP" "$(bundle_plist "$tool")" \
                            "$EXE" "$tool" \
                            "$(bundle_icns "$tool")" "$VERSION"

    # Contents/Frameworks and `@executable_path/../Frameworks`, where the folder above uses `lib/` and
    # `@executable_path/lib`. Apple's layout rather than a preference -- it is what anything that later
    # signs or notarizes this will expect to find.
    bundle_dylibs=0
    if [ "$video" -eq 1 ]; then
      bundle_dylibs="$(dist_stage_ffmpeg_macos "$APP_CONTENTS/MacOS/$tool" \
                                               "$APP_CONTENTS/Frameworks" \
                                               "@executable_path/../Frameworks")"
      # Terms in Resources, libraries in Frameworks: `codesign` treats Frameworks as code and refuses
      # to seal a bundle with a text file in it. The folder above has no such rule and keeps both in
      # `lib/`. The directory is made here because the shell opens the redirect before the function runs.
      mkdir -p "$APP_CONTENTS/Resources/ffmpeg"
      dist_stage_ffmpeg_license_macos "$FFMPEG_DIR" "$APP_CONTENTS/Frameworks" \
                                      "$APP_CONTENTS/Resources/ffmpeg" \
        > "$APP_CONTENTS/Resources/ffmpeg/README.txt"
    fi

    # The application's own terms, on the same footing as ffmpeg's above and in the same place, for
    # the same `codesign` reason. Before the seal, so they are signed rather than added to a sealed
    # bundle. A bundle is a copy of the software like any other, and MIT asks the notice to travel in
    # every copy -- see `dist_stage_app_licenses`.
    dist_stage_app_licenses "$APP_CONTENTS/Resources"

    # Last, and it checks as well as signs -- see `dist_seal_macos_bundle`.
    dist_seal_macos_bundle "$APP"

    app_total="$(dist_bytes "$APP")"
    printf 'staged %s\n' "$APP"
    printf '  the same %s %s as a Mac app, with a Dock icon.\n' "$tool" "$VERSION"
    # Only the builder declares a document type; saying it of the remote would name a file type that
    # bundle knows nothing about.
    if [ "$tool" = km-package-builder ]; then
      printf '  It opens .kmbuild files when you double-click them.\n'
    fi
    printf '  The folder above has the command-line version.\n'
    if [ "$bundle_dylibs" -gt 0 ]; then
      printf '  %s ffmpeg dylib(s) in Contents/Frameworks, + their terms in Contents/Resources\n' \
        "$bundle_dylibs"
    fi
    printf '  %s bytes total (~%s MiB)\n' "$app_total" "$((app_total / 1024 / 1024))"
    # Said here rather than left to be discovered, exactly as tools/platform/macos/app-bundle.sh says it --
    # and only for the build it is true of. Telling somebody to strip quarantine off a
    # Developer-ID-signed bundle teaches a habit that defeats the point of signing it.
    if dist_signing; then
      printf '  signed %s\n' "$(dist_signing_note)"
    else
      printf '  on another Mac: xattr -dr com.apple.quarantine "%s"\n' "$APP"
    fi

    if [ "$ZIP" -eq 1 ]; then
      dist_zip_macos_bundle "$APP" "$PARENT/$tool-$VERSION-macos$suffix.zip"
    fi

    staged_apps+=("$APP")
  fi

  staged+=("$DEST")
  echo
done

# -- report ------------------------------------------------------------------------------------------

# A runnable line per tool rather than just a path. `tools/cmd/km-package-builder/src/lib.rs` has a
# test asserting that the km-package-builder line below actually parses -- `--open` was once
# documented in three places and implemented in none of them, so the first command the README told
# anybody to run failed. A flag that exists only in prose is worse than no flag at all.
echo "staged ${#staged[@]} tool(s):"
for d in "${staged[@]}"; do
  tool="$(basename "$(dirname "$(dirname "$d")")")"
  printf '  %s\n' "$d"
  case "$tool" in
    km-pack)
      # Two lines, because `build` takes a description and nothing else -- never a folder. This said
      # `build <your karaoke folder> --out vol1.kmpkg` until M19 made a package a document, and it
      # went on saying it after the staged README had been rewritten. It **parses** either way --
      # `<SPEC>` is a path and `--out` is a real option -- so it failed at run time with `Is a
      # directory`, on the first command a fresh release told anybody to type. km-pack now has a
      # test holding these two lines to what the binary accepts.
      printf '    cd %s && ./km-pack%s spec <your karaoke folder> --out vol1.kmspec.yaml\n' "$d" "$EXT"
      printf '    cd %s && ./km-pack%s build vol1.kmspec.yaml\n' "$d" "$EXT" ;;
    km-lyrics) printf '    cd %s && ./km-lyrics%s scan <your karaoke folder>\n' "$d" "$EXT" ;;
    km-site-pack) printf '    cd %s && ./km-site-pack%s <address> <your karaoke folder> --dry-run\n' "$d" "$EXT" ;;
    km-package-builder)
      # **The console executable where there is one**, because these are lines to type: the windowed
      # one is GUI-subsystem on Windows and would run perfectly while appearing to say nothing at all,
      # which from a prompt reads as a program that failed. Where there is no twin the plain name is
      # already the one that prints.
      exe="km-package-builder"
      if [ "$DESKTOP" -eq 1 ] && [ "$PLATFORM" = "windows" ] && [ "$CONSOLE" -eq 1 ]; then
        exe="km-package-builder-console"
      fi
      printf '    cd %s && ./%s%s <your karaoke folder> --init --scan --open\n' "$d" "$exe" "$EXT"
      # Said once here rather than left in the README, because it is the step that turns this from a
      # program you run into one you open a corpus with, and it is easy to never find. It registers
      # the *windowed* executable whichever of the two you run it from -- a corpus double-clicked in
      # Explorer should open a window, not a browser tab. See `windowed_twin_of` in src/register.rs.
      #
      # **Not on macOS, where it would be misleading.** There the file type is declared by the bundle's
      # own Info.plist and LaunchServices reads it when the `.app` is placed, so what makes double-click
      # work is the bundle rather than a command -- and `--register` only nudges `lsregister`, which
      # matters while developing and not to somebody who has just unzipped this. The bundle's line is
      # printed below instead.
      if [ "$PLATFORM" != "macos" ]; then
        printf '    cd %s && ./%s%s --register   # double-click .kmbuild from then on\n' \
          "$d" "$exe" "$EXT"
      fi ;;
    km-remote|km-remote-web)
      # The console executable where there is one, for the reason given above the km-package-builder
      # arm: a GUI-subsystem exe run from a prompt appears to say nothing at all.
      #
      # And **no `--open` where there is a window**, which is not a cosmetic difference: a build with
      # one opens it unasked, so printing the flag would suggest it is needed and invite somebody to
      # conclude the window was what `--open` did. Where there is no window the flag is exactly how
      # you get the page in front of you, so it stays.
      # The two decisions are tied together, and getting them independently is how you produce a line
      # that is wrong: the exe named here is the console twin on Windows, and **the console twin
      # never opens a window whatever the build** -- that is what it is for. So it is precisely the
      # case that still needs `--open`. The only line without the flag is the one naming a windowed
      # executable, which is a desktop build anywhere except Windows.
      exe="$tool"
      open=" --open"
      if desktop_capable "$tool" && [ "$DESKTOP" -eq 1 ]; then
        if [ "$PLATFORM" = "windows" ] && [ "$CONSOLE" -eq 1 ]; then
          exe="$tool-console"
        else
          open=""
        fi
      fi
      printf '    cd %s && ./%s%s%s\n' "$d" "$exe" "$EXT" "$open" ;;
    km-admin)
      # The same two decisions as the remote's arm above, for the same two reasons: the console twin
      # is what a person at a prompt should type on Windows, and it is precisely the executable that
      # never opens a window — so it is the one that still needs `--open`.
      exe="km-admin"
      open=" --open"
      if desktop_capable km-admin && [ "$DESKTOP" -eq 1 ]; then
        if [ "$PLATFORM" = "windows" ] && [ "$CONSOLE" -eq 1 ]; then
          exe="km-admin-console"
        else
          open=""
        fi
      fi
      printf '    cd %s && ./%s%s%s\n' "$d" "$exe" "$EXT" "$open" ;;
    km-package-simple)
      # The remote's two decisions again: the console twin on Windows, and `--open` only where no
      # window opens by itself.
      exe="km-package-simple"
      open=" --open"
      if desktop_capable km-package-simple && [ "$DESKTOP" -eq 1 ]; then
        if [ "$PLATFORM" = "windows" ] && [ "$CONSOLE" -eq 1 ]; then
          exe="km-package-simple-console"
        else
          open=""
        fi
      fi
      printf '    cd %s && ./%s%s <your karaoke folder>%s\n' "$d" "$exe" "$EXT" "$open" ;;
    km-song-sync)
      # The remote's two decisions again. A staged folder holds no machine, so the line names one.
      exe="km-song-sync"
      open=" --open"
      if desktop_capable km-song-sync && [ "$DESKTOP" -eq 1 ]; then
        if [ "$PLATFORM" = "windows" ] && [ "$CONSOLE" -eq 1 ]; then
          exe="km-song-sync-console"
        else
          open=""
        fi
      fi
      printf '    cd %s && ./%s%s --machine-exe <the karaokemachine program> <your karaoke folder>%s\n' \
        "$d" "$exe" "$EXT" "$open" ;;
    km-library)
      # Its own data folder, so a staged library tried out here is not the one somebody runs.
      exe="km-library"
      if desktop_capable km-library && [ "$DESKTOP" -eq 1 ] && [ "$PLATFORM" = "windows" ] && [ "$CONSOLE" -eq 1 ]; then
        exe="km-library-console"
      fi
      printf '    cd %s && ./%s%s --data-dir <a folder for it>\n' "$d" "$exe" "$EXT" ;;
  esac
done

# The macOS bundles, listed separately because they are a second artifact for a tool already named
# above rather than a seventh tool -- and because what you do with one is open it, not type it.
if [ "${#staged_apps[@]}" -gt 0 ]; then
  echo
  echo "and ${#staged_apps[@]} application bundle(s):"
  for a in "${staged_apps[@]}"; do
    printf '  %s\n' "$a"
    case "$a" in
      *"KM Package Builder.app")
        printf '    open "%s"   # ...and .kmbuild files open in it from now on\n' "$a" ;;
      *)
        printf '    open "%s"\n' "$a" ;;
    esac
  done
fi
