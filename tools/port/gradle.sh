#!/usr/bin/env bash
#
# Runs an Android project's Gradle with a JDK it accepts and the SDK found.
#
#   bash tools/port/gradle.sh --check-java                    # the JDK check alone
#   bash tools/port/gradle.sh <project dir> <gradle args...>  # e.g. ports/machine/android assembleFlatDebug
#
# Both Android tasks in the Taskfile go through this rather than `gradlew` directly, for two things
# ndk.sh knows how to do:
#
#   - `java_require`: JAVA_HOME must be a JDK 17 or 21, read from `java -version`. The Taskfile asks
#     with `--check-java` before the native build too, so a wrong JDK fails before the cross-compile
#     rather than after it.
#   - `sdk_require`: ANDROID_HOME is found the way the NDK is, so a fresh clone needs no
#     `local.properties`. A project that has one, with no ANDROID_HOME or ANDROID_SDK_ROOT set, is
#     left to it: Gradle reads `sdk.dir` there itself, and it may name an SDK nothing else knows.
#
# The POSIX `gradlew` through bash on every platform, for the reason the Taskfile gives.

set -euo pipefail

cd "$(dirname "$0")/../.."

. tools/port/ndk.sh

[ $# -ge 1 ] || { echo "usage: bash tools/port/gradle.sh --check-java | <project dir> <gradle args...>" >&2; exit 2; }

java_require || exit 1
[ "$1" = "--check-java" ] && exit 0

project="$1"
shift
[ -x "$project/gradlew" ] || [ -f "$project/gradlew" ] || { echo "gradle: no gradlew in $project" >&2; exit 2; }

if [ -n "${ANDROID_HOME:-}${ANDROID_SDK_ROOT:-}" ] || ! grep -q '^sdk\.dir=' "$project/local.properties" 2>/dev/null; then
  sdk_require || exit 1
fi

exec bash "$project/gradlew" -p "$project" "$@"
