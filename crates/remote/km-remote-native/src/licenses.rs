//! The licenses of what is in the app.

/// One license text, and what it is for.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct License {
    /// The first names, and how many more there are, such as `axum, tower, hyper +4`.
    pub title: String,
    /// Every name, where the title does not show them all.
    pub names: Option<String>,
    /// The text, in paragraphs with an empty line between them.
    pub text: String,
}

/// The licenses of this app and of the libraries in it, the app's own first. They are in the library, so
/// this works offline and needs no session.
#[uniffi::export]
pub fn licenses() -> Vec<License> {
    // Kotlin's tests on a computer are the Android app's.
    #[cfg(target_vendor = "apple")]
    let licenses = km_licenses::native_remote_apple();
    #[cfg(not(target_vendor = "apple"))]
    let licenses = km_licenses::native_remote_android();
    licenses
        .into_iter()
        .map(|license| License {
            title: license.title,
            names: license.names.map(str::to_owned),
            text: license.text,
        })
        .collect()
}
