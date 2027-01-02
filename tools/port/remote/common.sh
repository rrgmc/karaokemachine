# shellcheck shell=bash
#
# What the native remote's scripts share, for both platforms. Sourced from the repository root, after
# tools/dist/common.sh.

NATIVE_CRATE=km-remote-native
NATIVE_LIB=km_remote_native

# Builds the library for this computer, for a generator to read and a test to load.
#
# **`cargo rustc --crate-type`, because the manifest asks for a Rust library alone.** An archive and
# a shared library are each linked where a script asks for one, and never by `cargo build --workspace`.
native_host_library() {
  dist_step "building the Rust core for this computer"
  cargo rustc --locked -p "$NATIVE_CRATE" --lib --crate-type cdylib
}

# Prints the path of the library `native_host_library` built.
native_host_library_path() {
  local target
  target="$(dist_target_dir)/debug"
  case "$(uname -s)" in
    Darwin) echo "$target/lib$NATIVE_LIB.dylib" ;;
    Linux) echo "$target/lib$NATIVE_LIB.so" ;;
    *) echo "$target/$NATIVE_LIB.dll" ;;
  esac
}

# Runs one of the crate's two generators.
#
# **They are programs of the crate itself**, so the generator and the library are always one version
# of UniFFI. They read the bindings out of a library that is not stripped, and every build of the
# crate holds the same ones.
native_bindgen() { # <uniffi-bindgen|uniffi-bindgen-swift> <args...>
  local program="$1"
  shift
  cargo run --locked --quiet -p "$NATIVE_CRATE" --features bindgen --bin "$program" -- "$@"
}

# Starts `km-api`'s double on a loopback port, and sets MACHINE to its address. It ends with the
# script. **Nothing is told to the network**: `KM_NO_MDNS` stops the advertisement. The password is the
# one that a test logs in with, as the machine's owner, to give the machine a host's code.
#
# `evening` in place of a number of songs is the machine of the published pictures, with a song that plays
# and invented names.
native_test_machine() { # <log> [songs|evening]
  local log="$1" server catalog=(--songs "${2:-60}")
  [ "${2:-}" != evening ] || catalog=(--evening)
  dist_step "starting a machine for the test"
  cargo build --locked --quiet -p km-api --example dev_server --features testing
  server="$(dist_target_dir)/debug/examples/dev_server"
  KM_NO_MDNS=1 "$server" --port 0 "${catalog[@]}" --password test-owner > "$log" 2>&1 &
  NATIVE_MACHINE_PID=$!
  trap 'kill "$NATIVE_MACHINE_PID" 2>/dev/null || true' EXIT
  MACHINE=""
  for _ in $(seq 100); do
    MACHINE="$(sed -n 's/^listening on *//p' "$log")"
    [ -n "$MACHINE" ] && return 0
    kill -0 "$NATIVE_MACHINE_PID" 2>/dev/null || break
    sleep 0.1
  done
  echo "$DIST_SCRIPT: the machine did not start:" >&2
  cat "$log" >&2
  return 1
}
