//! Percent-encoding, for a link and for the values the web remote keeps in a cookie.

/// Percent-encodes everything a cookie value or a query parameter may not carry.
///
/// Conservative on purpose — anything outside the unreserved set goes through — because the values
/// here are song titles and people's names out of a corpus that contains every punctuation mark
/// there is.
///
/// **Not the same codec as `km-package-builder`'s `form::encode`, and not to be merged with it.**
/// They were read as duplicates in a review and are not: that one is *form* encoding and writes a
/// space as `+`, because it is the inverse of a form body's parser. This one writes `%20`, because
/// what it mostly encodes is a **cookie value**, where `+` is a plus sign and nothing else. Sharing
/// one function would mean choosing one of those two meanings for a space and being wrong about the
/// other half of the callers.
///
/// The same reason rules out `form_urlencoded::byte_serialize` here, which is what the builder's now
/// uses: it is the form convention, `+` and all. `percent-encoding` with RFC 3986's unreserved set is
/// the codec that writes `%20`.
pub fn encode(value: &str) -> String {
    percent_encoding::utf8_percent_encode(value, NOT_UNRESERVED).to_string()
}

/// Everything outside RFC 3986's unreserved set: letters, digits, `-`, `.`, `_` and `~`.
const NOT_UNRESERVED: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// Undoes [`encode`], and leaves anything malformed alone rather than failing.
///
/// Anybody can edit a cookie. The right response to a stray `%` is to render it, not to refuse the
/// page. A `+` reads as a space, which is harmless for a cookie because [`encode`] never writes one.
pub fn decode(value: &str) -> String {
    percent_encoding::percent_decode_str(&value.replace('+', " "))
        .decode_utf8_lossy()
        .into_owned()
}
