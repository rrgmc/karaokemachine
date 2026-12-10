//! Fetching a SoundFont bank the owner asked for, on a thread of its own.
//!
//! **This is the first thing in the machine that opens an outbound socket**, and the
//! [`Nothing downloads`] decision was rewritten to allow it rather than stretched to cover it. Every
//! constraint that row still carries is enforced here rather than promised:
//!
//! * nothing is fetched at startup, on a timer, or for a song — only when somebody names one bank;
//! * a machine with no network starts, plays and behaves exactly as before, because nothing on any
//!   other path calls into this module;
//! * a failure is a sentence on a screen, never a machine that will not run.
//!
//! The shape is [`crate::dropped::DropInstaller`]'s: a named thread, a status behind a mutex, and a
//! caller that reads it whenever it likes and never blocks on it. One download at a time, because a
//! second one is not a feature anybody asked for and queueing is the part that would need thinking
//! about.
//!
//! [`Nothing downloads`]: https://example.invalid
//! (see `docs/decisions/repository.md#nothing-downloads`)

use std::path::Path;
use std::sync::{Arc, Mutex};

use sm_bank::CatalogBank;

use crate::settings::Paths;

/// What the downloader is doing, as a person would be told.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Fetching {
    /// Nothing has been asked for since the machine started.
    #[default]
    Idle,
    /// A download is running.
    Working {
        /// The bank's id in the table.
        id: String,
        /// What to call it on a screen.
        name: String,
        /// Bytes read so far.
        done: u64,
        /// What the table says the finished file is, so a bar has an end even before the server
        /// says anything about length.
        total: u64,
    },
    /// The last download finished and the bank is on disk.
    Done { id: String, name: String },
    /// The last download did not finish, and why — already worded for a person.
    Failed {
        id: String,
        name: String,
        why: String,
    },
}

impl Fetching {
    /// Whether a download is running now.
    pub fn busy(&self) -> bool {
        matches!(self, Fetching::Working { .. })
    }
}

/// Runs one download at a time and says how it is going.
#[derive(Debug)]
pub struct Downloader {
    state: Arc<Mutex<Fetching>>,
    paths: Paths,
}

impl Downloader {
    pub fn new(paths: Paths) -> Self {
        Self {
            state: Arc::new(Mutex::new(Fetching::Idle)),
            paths,
        }
    }

    /// What the last or current download is doing.
    pub fn status(&self) -> Fetching {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Starts fetching a bank, unless one is already being fetched.
    ///
    /// Returns immediately: the work is on a thread, and the caller reads [`status`](Self::status)
    /// whenever it likes. `Err` is only ever "there is already one running" or "this row cannot be
    /// fetched at all" — a network failure happens later and is reported through the status, because
    /// by then the request that asked for it has long been answered.
    pub fn start(&self, bank: &'static CatalogBank) -> Result<(), String> {
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if state.busy() {
            return Err("a SoundFont is already being fetched".to_owned());
        }
        if bank.url.is_none() {
            // A `manual` row. Its publisher serves it through a page rather than a direct address,
            // so there is nowhere to fetch it from and the page is what a remote offers instead.
            return Err(format!(
                "{} has to be downloaded by hand from {}",
                bank.name,
                bank.page.unwrap_or("its own site")
            ));
        }
        if bank.digest.is_none() {
            return Err(format!("{} is not pinned by a digest", bank.name));
        }

        *state = Fetching::Working {
            id: bank.id.to_owned(),
            name: bank.name.to_owned(),
            done: 0,
            total: bank.bytes,
        };
        drop(state);

        let shared = Arc::clone(&self.state);
        let target = self.paths.soundfonts_dir();
        let name = bank.name;
        let id = bank.id;

        std::thread::Builder::new()
            .name("km-soundfont-fetch".to_owned())
            .spawn(move || {
                let outcome = run(&shared, &target, bank);
                let mut state = shared
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                *state = match outcome {
                    Ok(()) => {
                        tracing::info!(bank = %name, "fetched a SoundFont");
                        Fetching::Done {
                            id: id.to_owned(),
                            name: name.to_owned(),
                        }
                    }
                    Err(why) => {
                        // Warn rather than error: a download that did not finish is a thing that
                        // happens to a machine under a television, and it has changed nothing.
                        tracing::warn!(bank = %name, %why, "could not fetch a SoundFont");
                        Fetching::Failed {
                            id: id.to_owned(),
                            name: name.to_owned(),
                            why,
                        }
                    }
                };
            })
            .map_err(|error| format!("could not start the download: {error}"))?;
        Ok(())
    }
}

/// The download itself, on the worker thread.
fn run(shared: &Arc<Mutex<Fetching>>, target: &Path, bank: &CatalogBank) -> Result<(), String> {
    let name = bank.name;
    sm_bank::fetch_catalog_bank(
        target,
        bank,
        None,
        "KaraokeMachine",
        |done, _total| {
            if let Ok(mut state) = shared.lock()
                && let Fetching::Working { done: at, .. } = &mut *state
            {
                *at = done;
            }
        },
        None,
        |part, final_path| finish(part, final_path, name),
    )
}

/// Checks the bank plays, then moves it into place under its real name.
///
/// **The play check is before the rename and not after**, which is the whole reason a `.part` file
/// exists: a bank that this synthesizer refuses must never appear in the folder, because the folder
/// is a picker and every name in it is a promise that tapping it will work.
fn finish(part: &Path, final_path: &Path, name: &str) -> Result<(), String> {
    if let Err(error) = crate::soundfont::check_plays(part) {
        let _ = std::fs::remove_file(part);
        return Err(format!(
            "{name} downloaded correctly but will not play: {error}. This machine's synthesizer is \
             stricter than most. Nothing was installed."
        ));
    }
    std::fs::rename(part, final_path).map_err(|error| {
        let _ = std::fs::remove_file(part);
        format!("could not put {name} in place: {error}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // The two tests that were here about digests and `.part` names have gone to
    // `km_banks::digest`, with the code they were testing. What is left below is about *this*
    // module: the thread, the refusals, and the sweep.

    #[test]
    fn nothing_is_fetched_for_a_manual_row() {
        let paths = Paths::rooted_at(std::env::temp_dir().join("km-fetch-test"));
        let downloader = Downloader::new(paths);
        let arachno = crate::banks::catalog()
            .iter()
            .find(|bank| bank.id == "arachno")
            .expect("arachno is in the table");

        let refusal = downloader
            .start(arachno)
            .expect_err("arachno cannot be fetched");
        assert!(
            refusal.contains("by hand"),
            "it says what to do instead: {refusal}"
        );
        assert!(refusal.contains("arachnosoft.com"), "and where: {refusal}");
        // And nothing started, so the machine is exactly as it was.
        assert_eq!(downloader.status(), Fetching::Idle);
    }

    #[test]
    fn an_unfinished_download_is_swept_and_the_banks_beside_it_are_not() {
        // The case no error path can reach: the process was killed mid-download, so nothing ran to
        // clean up after it. On Android that leftover sits in app-private storage, where there is no
        // file manager to remove it by hand and it is invisible to the picker, which lists `.sf2`.
        let dir = std::env::temp_dir().join("km-fetch-sweep-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a scratch folder");

        let leftover = dir.join(".FluidR3_GM.sf2.part");
        let archive = dir.join(".fluid-soundfont.zip.part");
        let bank = dir.join("GeneralUser-GS.sf2");
        let notes = dir.join("notes.txt");
        for file in [&leftover, &archive, &bank, &notes] {
            std::fs::write(file, b"x").expect("a file");
        }

        sm_bank::digest::sweep_parts(&dir);

        assert!(!leftover.exists(), "the part file went");
        assert!(!archive.exists(), "the archive's part file went too");
        // The folder is one an owner drops banks into, so the sweep has to be narrow: a real bank
        // and a stray file of their own are both left exactly where they were.
        assert!(bank.exists(), "a real bank is untouched");
        assert!(notes.exists(), "and so is anything else in the folder");

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The recommended bank arrives through this module, from the address the table gives.
    ///
    /// **Ignored, because it downloads a few hundred megabytes.** `task release:bank` runs it before
    /// a release is tagged. Both installers request this bank by default, and its address names a
    /// file rather than a revision, so the publisher can replace the bytes behind it.
    ///
    /// It calls [`run`] rather than a second client. A host may answer one user agent with the file
    /// and another with a page, so only this module's own request proves what a fresh install gets.
    #[test]
    #[ignore = "downloads the recommended bank; run by `task release:bank`"]
    fn the_recommended_bank_is_fetched_and_matches_the_table() {
        let bank = crate::banks::catalog()
            .iter()
            .find(|bank| bank.recommended)
            .expect("one bank is recommended");
        let url = bank.url.expect("the recommended bank has a url");

        let dir = std::env::temp_dir().join("km-fetch-recommended-test");
        let _ = std::fs::remove_dir_all(&dir);

        let shared = Arc::new(Mutex::new(Fetching::Working {
            id: bank.id.to_owned(),
            name: bank.name.to_owned(),
            done: 0,
            total: bank.bytes,
        }));

        let outcome = run(&shared, &dir, bank);

        let fetched = dir.join(bank.name);
        let length = std::fs::metadata(&fetched).map(|file| file.len());
        let _ = std::fs::remove_dir_all(&dir);

        outcome.unwrap_or_else(|why| panic!("{} from {url}: {why}", bank.id));
        assert_eq!(
            length.expect("the bank is in the folder"),
            bank.bytes,
            "{} is not the size the table gives",
            bank.id
        );
    }
}
