//! Writes the Kotlin bindings. `tools/port/remote-native/android/core.sh` runs it.
//!
//! It is a program of this crate, so the generator and the library are always one version of UniFFI.

fn main() {
    uniffi::uniffi_bindgen_main();
}
