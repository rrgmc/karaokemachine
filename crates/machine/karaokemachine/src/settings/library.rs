//! Where the machine takes its songs from: its own folders, or one library.
//!
//! The decisions are `A machine takes its songs from its own folders or from one library, never
//! both` and the ones around it in `docs/decisions/library.md`. This module holds the setting and
//! the one answer every caller asks of it, [`Mode`].

use super::*;

/// `library` in `settings.json`: which source the songs come from.
///
/// ```json
/// "library": { "source": "local" }
/// "library": { "source": "3f9a0c21d4e5b6a7", "address": "192.168.1.x:8181" }
/// ```
///
/// **A new key, so no `settings_version` step.** A file without it reads as `local`, which is what
/// every machine was before there were libraries.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LibrarySettings {
    /// `local`, or the id of the one library this machine follows.
    pub source: LibrarySource,
    /// Where that library was last found. **A cache, not an identity**, by `A machine is known by
    /// its id, and its address is a cache`: a library found at another address is followed, and a
    /// different library at this one is not adopted. Meaningless while the source is `local`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// The library's read password, **until it has been exchanged for a token**.
    ///
    /// `A library's password is optional for reading and never for changing it` says a machine
    /// keeps the token, keyed by the library's id, and not how the owner hands the machine the
    /// password. Until the owner's page has a card for it, the password is typed here. The machine
    /// signs in with it, writes the token to `library/<id>/token`, and removes this key from the
    /// file, so the password is held only until it has been used. A password the library refuses
    /// stays, and is not tried again this run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_password: Option<String>,
    /// The bound on the cache of song bytes fetched from the library, in MiB. Absent is
    /// [`crate::library_songs::DEFAULT_CACHE_MIB`].
    ///
    /// **Bytes the cache may hold, evicted least recently used first.** A song queued is fetched
    /// into it, and a song wholly in it plays while the library does not answer, so a larger bound
    /// is more of the evening that survives the library being switched off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache_mib: Option<u64>,
}

/// `library.source`: `local`, or one library named by its id.
///
/// **One string in the file**, as the decision spells it: `"local"` or the id. An id is sixteen hex
/// digits, so it can never read as the word.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum LibrarySource {
    /// The machine's own folders, catalog and banks.
    #[default]
    Local,
    /// The library with this id.
    Library(String),
}

/// What `library.source` says in the file for the machine's own folders.
pub const LOCAL_SOURCE: &str = "local";

impl From<String> for LibrarySource {
    fn from(source: String) -> Self {
        let trimmed = source.trim();
        if trimmed.is_empty() || trimmed == LOCAL_SOURCE {
            Self::Local
        } else {
            Self::Library(trimmed.to_owned())
        }
    }
}

impl From<LibrarySource> for String {
    fn from(source: LibrarySource) -> Self {
        match source {
            LibrarySource::Local => LOCAL_SOURCE.to_owned(),
            LibrarySource::Library(id) => id,
        }
    }
}

/// The source a run takes its songs from, with the files that source writes.
///
/// **Decided once, when the machine starts, and held for the run.** A song number means a
/// different song in each mode, so a mode that changed under a running machine would leave a queue
/// of numbers from the other catalog. Switching is a restart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    /// The machine's own folders, `library.sqlite` and `settings.package_banks`.
    Local,
    /// One library. Every file this mode writes is one of these, below `library/<library id>/`.
    Library {
        /// The library's id.
        id: String,
        /// Every file the mode writes. See [`km_dirs::library_files`]. Boxed, for `Local`'s size.
        files: Box<km_dirs::LibraryFiles>,
    },
}

impl Mode {
    /// Whether this run follows a library.
    #[must_use]
    pub fn is_library(&self) -> bool {
        matches!(self, Self::Library { .. })
    }

    /// The catalog this mode reads: `library.sqlite`, or the copy of the library's.
    #[must_use]
    pub fn catalog_file(&self, paths: &Paths) -> PathBuf {
        match self {
            Self::Local => paths.library_file(),
            Self::Library { files, .. } => files.catalog.clone(),
        }
    }

    /// The evening this mode keeps across a restart, and its earlier copy.
    ///
    /// **Per mode, because the evening holds song numbers**, and a number from the library's
    /// catalog is a different song in the local one.
    #[must_use]
    pub fn evening_files(&self, paths: &Paths) -> [PathBuf; 2] {
        match self {
            Self::Local => [paths.evening_file(), paths.evening_previous_file()],
            Self::Library { files, .. } => [files.evening.clone(), files.evening_previous.clone()],
        }
    }
}

impl LibrarySettings {
    /// The cache's bound in bytes. See [`LibrarySettings::cache_mib`].
    #[must_use]
    pub fn cache_bytes(&self) -> u64 {
        self.cache_mib
            .unwrap_or(crate::library_songs::DEFAULT_CACHE_MIB)
            .saturating_mul(1024 * 1024)
    }

    /// The mode these settings ask for, below the data directory in `paths`.
    ///
    /// **An id that cannot be a folder name is `Local`, said loudly.** Only a hand-edited file can
    /// hold one, and refusing to start is worse than a machine on its own songs. Nothing the
    /// library mode would write is written in that case, because the mode is not entered.
    #[must_use]
    pub fn mode(&self, paths: &Paths) -> Mode {
        match &self.source {
            LibrarySource::Local => Mode::Local,
            LibrarySource::Library(id) => match km_dirs::library_files(&paths.data_dir, id) {
                Some(files) => Mode::Library {
                    id: id.clone(),
                    files: Box::new(files),
                },
                None => {
                    tracing::error!(
                        source = %id,
                        "library.source is not a library id this machine can keep files for; \
                         taking songs from this machine's own folders"
                    );
                    Mode::Local
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_without_the_key_is_local() {
        let settings: Settings = serde_json::from_str("{}").expect("an empty file reads");
        assert_eq!(settings.library, LibrarySettings::default());
        assert_eq!(settings.library.source, LibrarySource::Local);
    }

    #[test]
    fn the_source_is_one_string_either_way() {
        let local = serde_json::to_value(LibrarySettings::default()).expect("serialize");
        assert_eq!(local, serde_json::json!({ "source": "local" }));

        let library = LibrarySettings {
            source: LibrarySource::Library("3f9a0c21d4e5b6a7".to_owned()),
            address: Some("192.168.1.x:8181".to_owned()),
            read_password: None,
            cache_mib: None,
        };
        let json = serde_json::to_value(&library).expect("serialize");
        assert_eq!(
            json,
            serde_json::json!({ "source": "3f9a0c21d4e5b6a7", "address": "192.168.1.x:8181" })
        );
        let back: LibrarySettings = serde_json::from_value(json).expect("deserialize");
        assert_eq!(back, library);
    }

    #[test]
    fn the_cache_is_four_gibibytes_unless_the_file_says() {
        assert_eq!(
            LibrarySettings::default().cache_bytes(),
            4 * 1024 * 1024 * 1024
        );
        let settings: LibrarySettings =
            serde_json::from_str(r#"{ "source": "local", "cache_mib": 512 }"#).expect("read");
        assert_eq!(settings.cache_bytes(), 512 * 1024 * 1024);
    }

    #[test]
    fn a_blank_source_is_local() {
        let settings: LibrarySettings =
            serde_json::from_str(r#"{ "source": "  " }"#).expect("deserialize");
        assert_eq!(settings.source, LibrarySource::Local);
    }

    #[test]
    fn a_library_keeps_its_evening_and_catalog_below_its_own_folder() {
        let paths = Paths::rooted_at("data");
        let settings = LibrarySettings {
            source: LibrarySource::Library("3f9a0c21d4e5b6a7".to_owned()),
            address: None,
            read_password: None,
            cache_mib: None,
        };
        let mode = settings.mode(&paths);
        assert!(mode.is_library());
        let below = paths.data_dir.join(km_dirs::LIBRARY_FOLDER);
        assert!(mode.catalog_file(&paths).starts_with(&below));
        assert_ne!(mode.catalog_file(&paths), paths.library_file());
        for file in mode.evening_files(&paths) {
            assert!(file.starts_with(&below), "{}", file.display());
        }

        assert_eq!(
            Mode::Local.evening_files(&paths),
            [paths.evening_file(), paths.evening_previous_file()]
        );
        assert_eq!(Mode::Local.catalog_file(&paths), paths.library_file());
    }

    #[test]
    fn an_id_that_is_not_a_folder_name_stays_local() {
        let paths = Paths::rooted_at("data");
        let settings = LibrarySettings {
            source: LibrarySource::Library("../elsewhere".to_owned()),
            address: None,
            read_password: None,
            cache_mib: None,
        };
        assert_eq!(settings.mode(&paths), Mode::Local);
    }
}
