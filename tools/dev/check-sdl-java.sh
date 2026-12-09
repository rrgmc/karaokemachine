#!/usr/bin/env bash
#
# The Android shell's copy of SDL's Java has to be the SDL the native library is built from.
#
#   tools/dev/check-sdl-java.sh          # exit 1 and say which two versions disagree
#
# `ports/machine/android/app/src/main/java/org/libsdl/app` is SDL's own Java, vendored stock, and
# `libSDL3.so` beside it is built from the `sdl3-src` crate `Cargo.lock` pins. **SDL refuses to start
# when the two disagree** -- `SDLActivity` compares its `SDL_*_VERSION` constants with the library's
# and shows "SDL C/Java version mismatch" instead of the machine. CI never builds an APK, so a bump of
# `sdl3` that left the Java behind passed every check and broke Android on the first launch. This is
# that check, without a build: it reads two files.
#
# To fix a disagreement, copy the Java from the crate `Cargo.lock` names, whole:
#
#   cp ~/.cargo/registry/src/*/sdl3-src-<version>/SDL/android-project/app/src/main/java/org/libsdl/app/*.java \
#      ports/machine/android/app/src/main/java/org/libsdl/app/
#
# `task check` runs it beside the other checks in this directory, ahead of fmt. CI runs it in the
# `guards` job.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../.."
[ -f Cargo.toml ] && [ -d crates ] || { echo "${0##*/}: not at the repository root -- landed in $PWD" >&2; exit 1; }

self='check-sdl-java'
activity=ports/machine/android/app/src/main/java/org/libsdl/app/SDLActivity.java

# The version of the `sdl3-src` package, read off the line after its name. `sed` rather than cargo,
# for the reason the pin checks give: this runs before anything compiles.
native="$(sed -n '/^name = "sdl3-src"$/{n;s/^version = "\([^"]*\)"$/\1/p;}' Cargo.lock | head -1)"
[ -n "$native" ] || { echo "$self: Cargo.lock names no sdl3-src package" >&2; exit 1; }

part() { # <MAJOR|MINOR|MICRO>  -> the constant's value in SDLActivity.java
  sed -n "s/.*SDL_$1_VERSION = \([0-9]*\);.*/\1/p" "$activity" | head -1
}
java="$(part MAJOR).$(part MINOR).$(part MICRO)"

if [ "$java" != "$native" ]; then
  echo "$self: $activity is SDL $java, but Cargo.lock builds the native library from sdl3-src $native.
       SDL refuses to start on Android when these differ. Copy the Java from sdl3-src $native whole;
       the command is at the top of ${0##*/}." >&2
  exit 1
fi

echo "$self: clean, the Android Java and the native library are both SDL $native"
