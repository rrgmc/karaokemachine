//! Handing a folder to another phone as a code, and taking one in.
//!
//! The code itself, its digits and its check, is [`crate::share`]'s.

use km_songcode::SongCode;
use sm_locale::{Catalog, Locale};

use crate::Flows;
use crate::favorites::in_folder;
use crate::machine::{FolderRow, Miss, RemoteError, SongRef};
use crate::said::say;
use crate::sentences::song_count;
use crate::share;
use crate::words;

/// A folder's code as a picture, row by row from the top left.
///
/// The modules alone. Whoever draws it leaves a margin of four light modules on every side, which
/// the standard asks for and a reader needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodePicture {
    /// How many modules one side has.
    pub side: u32,
    /// Whether each module is dark, `side * side` of them.
    pub dark: Vec<bool>,
}

impl CodePicture {
    /// The picture of a code, or `None` for one that no picture can hold.
    ///
    /// **Level M and not L**, spelled out although it is the library's own default. These are read
    /// off a glossy screen at an angle, and fifteen percent recovery buys a much better chance of a
    /// scan succeeding the first time for a few modules.
    fn of(code: &str) -> Option<Self> {
        let drawn =
            qrcode::QrCode::with_error_correction_level(code.as_bytes(), qrcode::EcLevel::M)
                .ok()?;
        Some(Self {
            side: drawn.width() as u32,
            dark: drawn
                .to_colors()
                .into_iter()
                .map(|module| module == qrcode::Color::Dark)
                .collect(),
        })
    }
}

/// A folder's code, for another phone to read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderCode {
    /// There is one.
    Ready {
        /// The digits, for a phone that cannot scan.
        code: String,
        /// The picture. `None` where the folder is larger than one picture can hold, and the digits
        /// still work.
        picture: Option<CodePicture>,
    },
    /// There is none.
    Refused {
        /// Why.
        why: String,
    },
}

/// What a scanned or typed code holds, before anything is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeReading {
    /// A folder.
    Folder {
        /// The name it had on the phone that sent it, where the code carries one.
        name: Option<String>,
        /// `12 songs`.
        count: String,
        /// A sentence where that name is not the name of the folder it goes into. It is no error,
        /// and it is said because a code scanned by mistake looks the same.
        mismatch: Option<String>,
    },
    /// Not a folder's code.
    Refused {
        /// Why.
        why: String,
    },
}

/// What adding a scanned folder's songs came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeAnswer {
    /// The songs are in the folder.
    Merged {
        /// `18 songs added, 4 already here`.
        outcome: String,
        /// How many this device's catalog does not hold, where there are any.
        left_out: Option<String>,
    },
    /// Not a folder's code, so nothing was written.
    Refused {
        /// Why.
        why: String,
    },
}

/// What this device's catalog made of a set of incoming favorites.
pub(crate) struct Placed {
    /// The numbers to file, **as this catalog numbers them** rather than as they arrived.
    ///
    /// The difference is the point of carrying an identity at all: a folder shared from a phone
    /// whose machine banked a package differently arrives naming numbers that mean other songs
    /// here, and resolving by content is what turns them into the right ones.
    pub(crate) keep: Vec<SongCode>,
    /// The ones nothing here could place, with why.
    ///
    /// **Listed rather than only dropped.** Silently discarding them leaves somebody counting a
    /// folder to work out that anything happened at all. The remedy differs by [`Miss`], which is
    /// why the reason travels with the row.
    pub(crate) missing: Vec<(SongRef, Miss)>,
}

/// Reads a code for a folder, and writes nothing.
#[must_use]
pub fn read_code(into: &FolderRow, code: &str, locale: Locale) -> CodeReading {
    let scanned = match share::decode(code) {
        Ok(scanned) => scanned,
        Err(refusal) => {
            return CodeReading::Refused {
                why: say(locale, refusal.message_key()),
            };
        }
    };
    let words = words::messages(locale);
    let count = song_count(words, scanned.songs.len());
    let name = (!scanned.name.is_empty()).then_some(scanned.name);
    let mismatch = name
        .as_ref()
        .filter(|from| !from.eq_ignore_ascii_case(&into.name))
        .map(|from| {
            words
                .msg_with(
                    "share-confirm-mismatch",
                    &[
                        ("from", from.as_str().into()),
                        ("into", into.name.as_str().into()),
                    ],
                )
                .into_owned()
        });
    CodeReading::Folder {
        name,
        count,
        mismatch,
    }
}

/// `18 songs added`.
pub(crate) fn added_line(words: &Catalog, added: usize) -> String {
    counted(words, "favorites-added", "added", added)
}

/// `4 already here`, or nothing for none.
pub(crate) fn already_line(words: &Catalog, already: usize) -> Option<String> {
    (already > 0).then(|| counted(words, "favorites-already-here", "count", already))
}

/// What this device's catalog cannot show, said once for a code and for a file.
pub(crate) fn left_out_line(words: &Catalog, unknown: usize) -> Option<String> {
    (unknown > 0).then(|| counted(words, "favorites-left-out", "count", unknown))
}

/// A sentence with one figure in it.
pub(crate) fn counted(words: &Catalog, key: &str, argument: &str, count: usize) -> String {
    words
        .msg_with(key, &[(argument, (count as i64).into())])
        .into_owned()
}

impl Flows {
    /// One folder, or `None` for one that is gone, which another phone can do at any moment.
    pub async fn folder(&self, id: i64) -> Result<Option<FolderRow>, RemoteError> {
        self.collection()?.folder(id).await
    }

    /// The code another phone reads to take in this folder.
    pub async fn folder_code(
        &self,
        folder: &FolderRow,
        locale: Locale,
    ) -> Result<FolderCode, RemoteError> {
        let songs = self.collection()?.song_ids(folder.id).await?;
        let encoded = share::encode(&share::Folder {
            name: folder.name.clone(),
            songs,
        });
        Ok(match encoded {
            Ok(code) => FolderCode::Ready {
                picture: CodePicture::of(&code),
                code,
            },
            Err(refusal) => FolderCode::Refused {
                why: say(locale, refusal.message_key()),
            },
        })
    }

    /// Adds a scanned folder's songs to a folder here.
    ///
    /// It only adds, and adding twice changes nothing. So it needs no confirmation of its own, and
    /// a repeated press does no harm.
    pub async fn merge_code(
        &self,
        into: &FolderRow,
        code: &str,
        locale: Locale,
    ) -> Result<MergeAnswer, RemoteError> {
        let scanned = match share::decode(code) {
            Ok(scanned) => scanned,
            Err(refusal) => {
                return Ok(MergeAnswer::Refused {
                    why: say(locale, refusal.message_key()),
                });
            }
        };
        // **A code carries numbers and nothing else**, which is the format's own constraint rather
        // than an oversight: it has to fit through a QR in numeric mode and stay byte-for-byte what
        // the sibling project writes. So a scanned folder resolves on the number rung alone —
        // correct for what sharing is for, two phones in one room pointed at one machine.
        let wanted: Vec<_> = scanned.songs.iter().copied().map(SongRef::code).collect();
        let keep = self.placed(&wanted).await?.keep;
        let added = self.collection()?.add_songs(into.id, &keep).await?;
        let unknown = wanted.len() - keep.len();
        tracing::info!(
            folder = %into.name,
            scanned = wanted.len(),
            added,
            unknown,
            "merged a shared folder"
        );
        let words = words::messages(locale);
        let mut parts = vec![added_line(words, added)];
        parts.extend(already_line(words, keep.len() - added));
        Ok(MergeAnswer::Merged {
            outcome: parts.join(", "),
            left_out: left_out_line(words, unknown),
        })
    }

    /// The songs from `wanted` that this device's catalog can actually show.
    ///
    /// **Dropped before the write rather than stored and hidden.** A folder's count comes from the
    /// favorites database while its listing is filtered through the catalog, so keeping a code
    /// nothing can draw would make a folder claim more songs than it lists. They are *reported* on
    /// the way past, so a merge can say what it could not take.
    ///
    /// **One call with the whole slice, and no batching.** Neither implementation of
    /// [`Songs::resolve`](crate::machine::Songs::resolve) binds a parameter per row — the mirror
    /// runs prepared statements per song and the machine's adapter loops its catalog inside a single
    /// visit — so there is no variable limit to divide up, and a batch loop would only add hops onto
    /// the blocking pool.
    ///
    /// **A catalog holding nothing keeps everything, and that case is not academic**: it is a
    /// `km-remote-web` that has never reached a machine, which is this app's normal starting state.
    /// Filtering against an empty mirror would discard somebody's whole collection at the exact
    /// moment they were restoring it, and report the loss as a count. The temporary drift is a state
    /// this app already accepts — a favorite is allowed to outlive the package its song came from —
    /// and it resolves itself the first time the catalog is copied.
    pub(crate) async fn placed(&self, wanted: &[SongRef]) -> Result<Placed, RemoteError> {
        let mut placed = Placed {
            keep: Vec::with_capacity(wanted.len()),
            missing: Vec::new(),
        };
        if wanted.is_empty() {
            return Ok(placed);
        }
        // **The error propagates rather than reading as an empty catalog.** `unwrap_or(0)` here
        // would fold a transient fault into the "nothing copied yet" branch, which skips the filter
        // entirely — so a catalog that failed to answer would silently file codes it could have
        // rejected, and say nothing.
        if self.songs.count().await? == 0 {
            placed.keep.extend(wanted.iter().map(|asked| asked.code));
            return Ok(placed);
        }
        for resolution in self.songs.resolve(wanted).await? {
            match resolution.outcome {
                Ok(song) => placed.keep.push(song.number),
                Err(miss) => placed.missing.push((resolution.asked, miss)),
            }
        }
        Ok(placed)
    }
}

/// `Add to Rock`, `Code for Rock` and the other sentences around a share that name the folder.
#[must_use]
pub fn folder_sentence(folder: &FolderRow, key: &str, locale: Locale) -> String {
    in_folder(locale, key, &folder.name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FakeFavorites, FakeMachine, FakeSongs, Stage, song};

    const EN: Locale = Locale::English;

    fn stage(numbers: &[u32], favorites: FakeFavorites) -> Stage {
        let songs = numbers.iter().map(|n| song(*n, "Garota", None)).collect();
        Stage::new(FakeMachine::default(), FakeSongs::holding(songs)).favorites(favorites)
    }

    async fn folder(stage: &Stage, id: i64) -> FolderRow {
        let found = stage.flows.folder(id).await.expect("the collection");
        found.expect("the folder")
    }

    async fn code(stage: &Stage, id: i64) -> (String, Option<CodePicture>) {
        let row = folder(stage, id).await;
        match stage.flows.folder_code(&row, EN).await.expect("the code") {
            FolderCode::Ready { code, picture } => (code, picture),
            FolderCode::Refused { why } => panic!("{why}"),
        }
    }

    #[tokio::test]
    async fn a_folder_goes_from_one_phone_to_another() {
        let sender = FakeFavorites::default();
        sender.file("Bossa", &[1001, 1002, 1003]);
        let (code, picture) = code(&stage(&[], sender), 1).await;
        let picture = picture.expect("a small folder has a picture");
        assert_eq!(picture.dark.len() as u32, picture.side * picture.side);
        assert!(picture.dark[0], "a corner is always dark");

        // The receiving catalog holds two of the three, and one of those is filed already.
        let receiver = FakeFavorites::default();
        receiver.file("Mine", &[1001]);
        let stage = stage(&[1001, 1002], receiver);
        let into = folder(&stage, 1).await;
        let CodeReading::Folder {
            name,
            count,
            mismatch,
        } = read_code(&into, &code, EN)
        else {
            panic!("not read");
        };
        assert_eq!(name.as_deref(), Some("Bossa"));
        assert_eq!(count, "3 songs");
        assert!(mismatch.is_some(), "Bossa is not Mine");

        let answer = stage.flows.merge_code(&into, &code, EN).await;
        let MergeAnswer::Merged { outcome, left_out } = answer.expect("merged") else {
            panic!("refused");
        };
        assert_eq!(outcome, "1 song added, 1 already here");
        assert!(left_out.is_some());
        assert_eq!(folder(&stage, 1).await.songs, 2);
    }

    #[tokio::test]
    async fn an_empty_catalog_takes_every_song() {
        let sender = FakeFavorites::default();
        sender.file("Bossa", &[1001, 1002]);
        let (code, _) = code(&stage(&[], sender), 1).await;
        let receiver = FakeFavorites::default();
        receiver.file("Bossa", &[]);
        let stage = stage(&[], receiver);
        let into = folder(&stage, 1).await;
        let answer = stage.flows.merge_code(&into, &code, EN).await;
        let MergeAnswer::Merged { left_out, .. } = answer.expect("merged") else {
            panic!("refused");
        };
        assert_eq!(left_out, None);
        assert_eq!(folder(&stage, 1).await.songs, 2);
    }

    #[tokio::test]
    async fn what_is_not_a_code_is_refused_with_a_sentence() {
        let favorites = FakeFavorites::default();
        favorites.file("Bossa", &[]);
        let stage = stage(&[], favorites);
        let into = folder(&stage, 1).await;
        assert!(matches!(
            read_code(&into, "hello", EN),
            CodeReading::Refused { .. }
        ));
        let answer = stage.flows.merge_code(&into, "hello", EN).await;
        assert!(matches!(answer, Ok(MergeAnswer::Refused { .. })));
        let empty = stage.flows.folder_code(&into, EN).await;
        assert!(matches!(empty, Ok(FolderCode::Refused { .. })));
    }

    #[tokio::test]
    async fn a_folder_too_large_for_a_picture_still_has_its_digits() {
        let favorites = FakeFavorites::default();
        let numbers: Vec<u32> = (100_000..102_000).collect();
        favorites.file("All", &numbers);
        let (code, picture) = code(&stage(&[], favorites), 1).await;
        assert!(!code.is_empty());
        assert_eq!(picture, None);
    }
}
