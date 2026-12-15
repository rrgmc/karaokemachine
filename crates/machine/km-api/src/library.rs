//! What a song library serves a machine beside the machine's own routes, and what goes over the wire.
//!
//! **Both ends in one place.** `km-library` serves these and the machine reads them, and neither
//! crate can depend on the other: the library cannot take the machine's crate, which links SDL and
//! the audio engine, and the machine has no business linking the library's server. So the paths, the
//! header and the bodies are here, where both already reach. The decisions are in
//! `docs/decisions/library.md`.

use km_catalog::{CatalogSong, SongCode, SongKind};
use serde::{Deserialize, Serialize};

/// Where the library's own routes live.
pub const PREFIX: &str = "/library/v1";

/// `GET` — one page of the whole catalog, every column a machine plays from, as NDJSON of
/// [`CopiedSongDto`]. Paged by `?after=<number>&limit=<n>`, as `/api/v1/songs/export` is.
pub const CATALOG_PATH: &str = "/library/v1/catalog";

/// `POST` — the read password for a [`ReadToken`], when the library has one.
pub const LOGIN_PATH: &str = "/library/v1/login";

/// `GET` — the wallpaper packs' manifest, for `sm-mirror`. The files are beside it, under `files/`.
pub const WALLPAPERS_MANIFEST_PATH: &str = "/library/v1/wallpapers/manifest.json";

/// `GET` — a package's file, whole or by byte range, for a machine reading it through `sm-range`.
#[must_use]
pub fn package_path(id: &str) -> String {
    format!("{PREFIX}/packages/{}", segment(id))
}

/// `GET` — one of a linked package's song files, by its name in the package, whole or by range.
///
/// Each segment of the name is percent-encoded and the slashes between them kept, so a name with a
/// space or an accent in it is one URL and still the path the library resolves.
#[must_use]
pub fn linked_path(id: &str, name: &str) -> String {
    let encoded: Vec<String> = name.split('/').map(segment).collect();
    format!(
        "{PREFIX}/packages/{}/linked/{}",
        segment(id),
        encoded.join("/")
    )
}

/// One path segment, percent-encoded.
fn segment(text: &str) -> String {
    /// Everything but the unreserved characters of RFC 3986.
    const SEGMENT: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
        .remove(b'-')
        .remove(b'_')
        .remove(b'.')
        .remove(b'~');
    percent_encoding::utf8_percent_encode(text, SEGMENT).to_string()
}

/// The header every catalog page carries: the `catalog_version` the page was read at.
///
/// The same header `/api/v1/songs/export` sends. A copy whose pages disagree about it straddled an
/// install, and is thrown away rather than kept.
pub const CATALOG_VERSION_HEADER: &str = "x-km-catalog-version";

/// A password, for [`LOGIN_PATH`] and the library's read-password route.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordRequest {
    /// The password, or `None` to clear the read password.
    pub password: Option<String>,
}

/// Whether reading needs a password, as the read password's route answers.
///
/// **Here rather than in `km-library`**, so a tool setting it over the network reads the answer
/// into the type the library wrote it from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadPasswordDto {
    /// Whether one is set.
    pub read_password_set: bool,
}

/// A read token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadToken {
    /// The bearer token. A machine keeps it, keyed by the library's id.
    pub token: String,
    /// `None`: a read token lasts until the read password changes.
    pub expires_in_secs: Option<u64>,
}

/// One song of the library's catalog, with everything the machine plays it from.
///
/// **Not [`crate::dto::SongDto`]**, which is what a remote lists and leaves out what only playing
/// needs: the file inside the package, the lyric encoding, the corrections, the melody channel,
/// whether the words are hidden and the loudness. A machine's copy is the catalog it plays from, so
/// it carries the whole row. The sort keys and the initial are not carried; the machine folds them
/// itself, with its own build's fold.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CopiedSongDto {
    /// The number the library assigned: its bank and the song's slot.
    pub number: SongCode,
    /// Which package it came from.
    pub package_id: String,
    /// Title.
    pub title: String,
    /// Performer.
    pub artist: Option<String>,
    /// Language tag.
    pub language: Option<String>,
    /// What kind of song it is.
    pub kind: SongKind,
    /// The file inside the package, or inside its media folder.
    pub file: String,
    /// Length in milliseconds.
    pub duration_ms: u32,
    /// Encoding to decode lyrics with.
    pub lyric_encoding: Option<String>,
    /// Transposition to apply by default.
    pub default_transpose: i8,
    /// Whether the machine draws none of the song's words.
    #[serde(default)]
    pub lyrics_hidden: bool,
    /// The corrections in force on the song's own MIDI events.
    #[serde(default)]
    pub fixes: Vec<km_fixes::Fix>,
    /// The melody channel, when detection found one.
    pub melody_channel: Option<u8>,
    /// The 0-10 suitability.
    pub suitability: Option<u8>,
    /// Hash of the song's bytes.
    pub content_hash: Option<String>,
    /// The song's first line or two.
    #[serde(default)]
    pub lyric_preview: Vec<String>,
    /// Its tags, sorted.
    #[serde(default)]
    pub tags: Vec<String>,
    /// Its measured loudness, in LUFS.
    pub loudness_lufs: Option<f32>,
}

impl From<&CatalogSong> for CopiedSongDto {
    fn from(song: &CatalogSong) -> Self {
        Self {
            number: song.number,
            package_id: song.package_id.clone(),
            title: song.title.clone(),
            artist: song.artist.clone(),
            language: song.language.clone(),
            kind: song.kind,
            file: song.file.clone(),
            duration_ms: song.duration_ms,
            lyric_encoding: song.lyric_encoding.clone(),
            default_transpose: song.default_transpose,
            lyrics_hidden: song.lyrics_hidden,
            fixes: song.fixes.clone(),
            melody_channel: song.melody_channel,
            suitability: song.suitability,
            content_hash: song.content_hash.clone(),
            lyric_preview: song.lyric_preview.clone(),
            tags: song.tags.clone(),
            loudness_lufs: song.loudness_lufs,
        }
    }
}

impl From<CopiedSongDto> for CatalogSong {
    fn from(song: CopiedSongDto) -> Self {
        Self {
            number: song.number,
            package_id: song.package_id,
            title: song.title,
            artist: song.artist,
            language: song.language,
            kind: song.kind,
            file: song.file,
            duration_ms: song.duration_ms,
            lyric_encoding: song.lyric_encoding,
            default_transpose: song.default_transpose,
            lyrics_hidden: song.lyrics_hidden,
            fixes: song.fixes,
            melody_channel: song.melody_channel,
            suitability: song.suitability,
            content_hash: song.content_hash,
            lyric_preview: song.lyric_preview,
            tags: song.tags,
            loudness_lufs: song.loudness_lufs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_linked_name_is_one_path_with_its_slashes_kept() {
        assert_eq!(
            package_path("1f4a9c8e2b7d0356"),
            "/library/v1/packages/1f4a9c8e2b7d0356"
        );
        assert_eq!(
            linked_path("1f4a9c8e2b7d0356", "cdg/alpha/Song One #2.mp3"),
            "/library/v1/packages/1f4a9c8e2b7d0356/linked/cdg/alpha/Song%20One%20%232.mp3"
        );
        assert_eq!(
            linked_path("x", "música.cdg"),
            "/library/v1/packages/x/linked/m%C3%BAsica.cdg"
        );
    }

    #[test]
    fn a_song_goes_over_the_wire_and_back_whole() {
        let song = CatalogSong {
            number: SongCode::new(17_003),
            package_id: "1f4a9c8e2b7d0356".to_owned(),
            title: "Índios".to_owned(),
            artist: Some("Legião Urbana".to_owned()),
            language: Some("por".to_owned()),
            kind: SongKind::Midi,
            file: "songs/003.mid".to_owned(),
            duration_ms: 300_000,
            lyric_encoding: Some("windows-1252".to_owned()),
            default_transpose: -2,
            lyrics_hidden: true,
            fixes: Vec::new(),
            melody_channel: Some(3),
            suitability: Some(8),
            content_hash: Some("abc".to_owned()),
            lyric_preview: vec!["Quem me dera".to_owned()],
            tags: vec!["rock".to_owned()],
            loudness_lufs: Some(-14.5),
        };
        let line = serde_json::to_string(&CopiedSongDto::from(&song)).expect("serialize");
        let back: CopiedSongDto = serde_json::from_str(&line).expect("deserialize");
        assert_eq!(CatalogSong::from(back), song);
    }
}
