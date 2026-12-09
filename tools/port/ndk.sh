# shellcheck shell=bash
#
# Finding the Android NDK, and the three paths inside it every caller needs.
#
#   . tools/port/ndk.sh          # from the repository root, which both callers cd to first
#   ndk_require                     # then this, which exports the variables below
#
# Sourced, never executed -- no shebang and no `set -euo pipefail`, for the reason
# tools/dist/common.sh, tools/setup/features.sh and tools/setup/ffmpeg-pin.sh all give: a sourced file that sets
# shell options changes the caller's shell in ways the caller did not ask for.
#
# **This exists because there are now two callers.** `tools/port/machine/android/build.sh` found the NDK
# itself from the day it was written, which was right while it was the only script that needed one;
# `tools/port/machine/android/ffmpeg.sh` needs the same NDK, the same "the pinned version first" rule
# and the same "is this really an NDK?" check, and a second copy of that would be a second thing to
# fix when the layout changes. The discovery below is `build.sh`'s, moved rather than rewritten.
#
# Beside the NDK it finds the SDK (`android_sdk`, `sdk_require`), the SDK's `adb` (`sdk_adb`), and
# checks the JDK Gradle will run on (`java_require`), which `tools/port/gradle.sh` uses.
#
# What `ndk_require` sets, on success:
#
#   ANDROID_NDK_HOME   the NDK root (also exported as ANDROID_NDK_ROOT; some tooling reads only one)
#   NDK_HOST           the prebuilt host tag -- `windows-x86_64`, `linux-x86_64`, `darwin-x86_64`
#   NDK_BIN            the LLVM toolchain's bin directory: clang, llvm-ar, llvm-strip, llvm-readelf
#   NDK_SYSROOT        the unified sysroot every Android target compiles against
#   NDK_TOOLCHAIN      build/cmake/android.toolchain.cmake, which the SDL `-sys` crates want
#   NDK_MAKE           a GNU make -- see below, this is the interesting one

# The API level floor, shared so the two callers cannot disagree about what they are building for.
#
# **26 is a hard floor, not a preference**: `libaaudio.so` does not exist below it and cpal's Android
# backend links against it unconditionally, so a lower level fails at the link with
# `unable to find library -laaudio`. ffmpeg does not care, but it must be built for the same level as
# the code that loads it, so it reads the same variable.
ANDROID_PLATFORM="${ANDROID_PLATFORM:-26}"

# The Android SDK's folder, as a POSIX path: `ANDROID_HOME`, `ANDROID_SDK_ROOT`, or the platform's
# default location (Android Studio's). Printed whether or not it exists; callers check.
android_sdk() {
  local sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
  if [ -z "$sdk" ]; then
    case "$(uname -s)" in
      Darwin) sdk="$HOME/Library/Android/sdk" ;;
      Linux) sdk="$HOME/Android/Sdk" ;;
      *) sdk="${LOCALAPPDATA:-$HOME}/Android/Sdk" ;;
    esac
  fi
  command -v cygpath >/dev/null 2>&1 && sdk="$(cygpath -u "$sdk")"
  printf '%s\n' "$sdk"
}

# Finds the SDK for Gradle and exports it as `ANDROID_HOME`, so Gradle needs no `local.properties`;
# or explains what to install and returns 1.
sdk_require() {
  ANDROID_HOME="$(android_sdk)"
  if [ ! -d "$ANDROID_HOME/platforms" ]; then
    echo "error: no Android SDK at $ANDROID_HOME. Install one with Android Studio's SDK Manager," >&2
    echo "       or set ANDROID_HOME to it." >&2
    return 1
  fi
  # Gradle is a Windows program on Windows, and reads `/c/...` as no path at all.
  command -v cygpath >/dev/null 2>&1 && ANDROID_HOME="$(cygpath -m "$ANDROID_HOME")"
  export ANDROID_HOME
}

# Returns 1, saying why, unless `JAVA_HOME` names a JDK 17 or 21, the ones this Gradle runs on.
#
# **The version is read, not assumed.** The JDK Android Studio bundles is 25, and Gradle's error for
# it is `Unsupported class file major version 69`, which names neither the JDK nor the fix. A JDK on
# `PATH` is not looked for: which of several is meant is the person's choice.
java_require() {
  if [ -z "${JAVA_HOME:-}" ]; then
    echo "error: JAVA_HOME is unset, and Gradle needs a JDK 17 or 21 there." >&2
    echo "       'task build:android:native' does the cargo half without one." >&2
    return 1
  fi
  local java major
  java="$JAVA_HOME/bin/java"
  command -v cygpath >/dev/null 2>&1 && java="$(cygpath -u "$java")"
  major="$("$java" -version 2>&1 | sed -n 's/.*version "\([0-9]*\).*/\1/p' | head -1)"
  case "$major" in
    17 | 21) ;;
    "")
      echo "error: JAVA_HOME ($JAVA_HOME) holds no java that runs; Gradle needs a JDK 17 or 21." >&2
      return 1
      ;;
    *)
      echo "error: JAVA_HOME ($JAVA_HOME) is a JDK $major, and Gradle needs a 17 or 21." >&2
      echo "       See ports/machine/android/README.md." >&2
      return 1
      ;;
  esac
}

# The SDK's adb, or else the one on PATH; empty when there is none.
sdk_adb() {
  local adb
  adb="$(android_sdk)/platform-tools/adb"
  [ -x "$adb" ] || [ -x "$adb.exe" ] || adb="$(command -v adb || true)"
  printf '%s\n' "$adb"
}

# Locates the NDK and everything inside it, or explains what to install and returns 1.
#
# A function rather than top-level code so that sourcing this file is free of side effects and a
# caller decides when -- and whether -- it needs an NDK at all. `ANDROID_NDK_HOME` or
# `ANDROID_NDK_ROOT` if set, otherwise the SDK `android_sdk` names.
ndk_require() {
  pin=""
  if [ -z "${ANDROID_NDK_HOME:-}" ] && [ -n "${ANDROID_NDK_ROOT:-}" ]; then
    ANDROID_NDK_HOME="$ANDROID_NDK_ROOT"
  fi
  if [ -z "${ANDROID_NDK_HOME:-}" ]; then
    sdk="$(android_sdk)"
    # **The version `build.gradle` pins comes first.** Gradle strips and packages with that NDK, so
    # the Rust half must compile with the same one. An SDK can hold several NDKs side by side, and
    # another project sharing the SDK can install a newer one at any time.
    pin="$(sed -n "s/.*ndkVersion = '\([^']*\)'.*/\1/p" ports/machine/android/app/build.gradle 2>/dev/null | head -1)"
    if [ -n "$pin" ] && [ -d "$sdk/ndk/$pin" ]; then
      ANDROID_NDK_HOME="$sdk/ndk/$pin"
    elif [ -d "$sdk/ndk" ] && [ -n "$(ls -1 "$sdk/ndk")" ]; then
      # The newest installed version stands in, and the warning names what Gradle will ask for.
      ANDROID_NDK_HOME="$sdk/ndk/$(ls -1 "$sdk/ndk" | sort -V | tail -1)"
      if [ -n "$pin" ]; then
        echo "warning: NDK $pin is not installed, so this build uses $ANDROID_NDK_HOME." >&2
        echo "         Gradle uses the pinned one. Install it:  sdkmanager \"ndk;$pin\"" >&2
      fi
    fi
  fi
  if [ -z "${ANDROID_NDK_HOME:-}" ] || [ ! -d "$ANDROID_NDK_HOME" ]; then
    echo "error: no Android NDK found. Install the version build.gradle pins, with" >&2
    echo "       sdkmanager \"ndk;${pin:-<version>}\" or Android Studio's SDK Manager," >&2
    echo "       or set ANDROID_NDK_HOME (or ANDROID_HOME)." >&2
    return 1
  fi

  # **Converted to a POSIX path before anything is built from it.** On Windows the fallback above
  # comes from $LOCALAPPDATA, which is `C:\Users\...` -- and a backslash path concatenated into a
  # `--sysroot=` argument produces an error from ffmpeg's configure that names neither the NDK nor
  # the backslash. Harmless everywhere else: without cygpath the value is already POSIX.
  if command -v cygpath >/dev/null 2>&1; then
    ANDROID_NDK_HOME="$(cygpath -u "$ANDROID_NDK_HOME")"
  fi

  export ANDROID_NDK_HOME
  # The CMake toolchain file reads this one; some tooling only sets the other.
  export ANDROID_NDK_ROOT="$ANDROID_NDK_HOME"

  NDK_TOOLCHAIN="$ANDROID_NDK_HOME/build/cmake/android.toolchain.cmake"
  if [ ! -f "$NDK_TOOLCHAIN" ]; then
    echo "error: $NDK_TOOLCHAIN is missing; is ANDROID_NDK_HOME really an NDK?" >&2
    return 1
  fi

  # One entry, whatever this host is. Listed rather than derived from `uname`, because the NDK's own
  # spelling (`windows-x86_64`) is not what `uname -s` says on any of the three platforms, and the
  # directory is the authority on which prebuilt is actually installed.
  NDK_HOST="$(ls -1 "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt" 2>/dev/null | head -1)"
  if [ -z "$NDK_HOST" ]; then
    echo "error: no LLVM prebuilt under $ANDROID_NDK_HOME/toolchains/llvm/prebuilt" >&2
    return 1
  fi

  NDK_BIN="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$NDK_HOST/bin"
  NDK_SYSROOT="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/$NDK_HOST/sysroot"

  # **The NDK ships a GNU make, and on Windows it is the only one.** ffmpeg is an autotools-shaped
  # build: it needs `make`, and Git Bash -- which is where this project is largely developed -- has
  # `sh`, `awk`, `sed` and `perl` but no `make` at all. The NDK's is GNU Make 4.3, which is ample,
  # so an ffmpeg cross-build needs no MSYS2, no WSL and no new prerequisite on this platform. Prefer
  # it everywhere rather than only on Windows, so that all three platforms run the same program.
  if [ -x "$ANDROID_NDK_HOME/prebuilt/$NDK_HOST/bin/make" ]; then
    NDK_MAKE="$ANDROID_NDK_HOME/prebuilt/$NDK_HOST/bin/make"
  elif [ -x "$ANDROID_NDK_HOME/prebuilt/$NDK_HOST/bin/make.exe" ]; then
    NDK_MAKE="$ANDROID_NDK_HOME/prebuilt/$NDK_HOST/bin/make.exe"
  elif command -v make >/dev/null 2>&1; then
    NDK_MAKE="make"
  else
    echo "error: no make found -- not in the NDK at" >&2
    echo "       $ANDROID_NDK_HOME/prebuilt/$NDK_HOST/bin, and not on PATH." >&2
    return 1
  fi

  export NDK_HOST NDK_BIN NDK_SYSROOT NDK_TOOLCHAIN NDK_MAKE
}

# The Rust target triple for an ABI, which is also the stem of the clang driver that targets it.
#
# Both callers need this mapping and neither should spell it twice: `build.sh` turns an ABI into the
# directory cargo built into, and `ffmpeg.sh` turns it into `--cc=<triple><api>-clang`.
ndk_triple() {
  case "$1" in
    arm64-v8a) echo "aarch64-linux-android" ;;
    armeabi-v7a) echo "armv7-linux-androideabi" ;;
    x86_64) echo "x86_64-linux-android" ;;
    x86) echo "i686-linux-android" ;;
    *) return 1 ;;
  esac
}

# The clang driver's target for an ABI, which is *not* always the Rust triple.
#
# 32-bit ARM is the exception and the reason this is a second function: rustc says
# `armv7-linux-androideabi` where clang says `armv7a-linux-androideabi` -- `armv7a`, with the `a`.
# Getting this wrong produces a clang that reports "unknown target", which reads like a broken NDK.
ndk_clang_target() {
  case "$1" in
    arm64-v8a) echo "aarch64-linux-android" ;;
    armeabi-v7a) echo "armv7a-linux-androideabi" ;;
    x86_64) echo "x86_64-linux-android" ;;
    x86) echo "i686-linux-android" ;;
    *) return 1 ;;
  esac
}
