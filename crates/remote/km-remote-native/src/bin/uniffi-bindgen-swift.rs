//! Writes the Swift bindings, their C header and its module map.
//! `tools/port/remote-native/apple/core.sh` runs it.
//!
//! It is a program of this crate, so the generator and the library are always one version of UniFFI.

fn main() {
    uniffi::uniffi_bindgen_swift();
}
