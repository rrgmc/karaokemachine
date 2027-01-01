//! Installing a package that was dragged onto the window.
//!
//! **Why this exists.** The other ways a `.kmpkg` reaches the machine both assume somebody who
//! already knows where things are: a `POST /api/v1/packages` naming a path, or a file copied into
//! the packages folder that `--show-paths` has to tell you about first. The machine has a window on
//! a desktop, and a file manager is the tool the owner already has open when they have just built a
//! package; dropping it on the window is the shortest route from *I have a package* to *the songs
//! are there*, and it needs no restart.
//!
//! Three things about the shape of this module, each of which the alternative gets wrong.
//!
//! **The work is on a thread of its own.** `Catalog::install` holds the library's mutex for the
//! whole transaction, and indexing a four-thousand-song package into SQLite and rebuilding the
//! search index takes seconds — the API route runs it under `spawn_blocking` for exactly this
//! reason. Run inline in the event loop it would freeze the picture, which on a machine that may be
//! playing a song at the time is not a cosmetic problem.
//!
//! **The file is copied into the packages folder first, and that rule is now shared.** [`place`] is
//! called by the API route too, so there is one home for the naming and copying decisions rather
//! than two that can drift apart. Installing where the file lies is the alternative, and it is not
//! on offer: the folders are the truth, so a package left in a downloads folder is not installed at
//! all. Copying in is simply what *taking* a file means. Where the copy goes is [`crate::settings::Paths::packages_write_dir`], which on Android is
//! the external folder rather than the private one, because a package can be tens of gigabytes.
//!
//! **A package is stored under a name the manifest decides, not under the one it arrived as.**
//! `<name>-<id>.kmpkg`, so a folder can be read at a glance and a rebuilt package lands on top of
//! the one it replaces however the sender happened to name the file. The id in the name is what
//! makes that true: it is what an install is keyed on, so two files carrying it are one package and
//! two files without it never are.
//!
//! **Nothing is ever overwritten with something else.** A file already at the derived name is
//! opened, and it is taken only when it holds the same package. Anything else — a file that will
//! not open, most of all — gets stepped over to `-2`, because destroying the owner's only copy of a
//! package is precisely the mistake the uninstall route was designed not to make.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::thread;

use km_api::machine::Catalog as _;
use km_install::is_package;

use crate::machine::Machine;
use crate::settings::Paths;

/// The most files one drop may hand over before the rest are refused.
///
/// SDL delivers one event per file, so a folder's worth of packages dragged in one gesture arrives
/// as a burst. The queue is unbounded and the worker is sequential, so the only real cost of a large
/// burst is a long silence; the cap exists so that a mis-drag of a whole music library says so
/// rather than appearing to hang for an hour.
const MAX_QUEUED: usize = 32;

/// What became of a dropped file.
///
/// Rendered by the display as a [`km_display::Flash`]; the strings are written here rather than
/// there because they name packages and songs, which `km-display` knows nothing about — the same
/// seam `SongInfo::language` and the standing package notice both use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropStatus {
    /// Something is being installed, and nothing has gone wrong yet.
    Working(String),
    /// It went in.
    Done(String),
    /// It did not.
    Failed(String),
}

/// Something for the worker to do.
///
/// Both jobs hold the library's mutex for seconds, so both belong off the display thread — and
/// putting them on **one** queue rather than two is what stops a rescan and a drop running at the
/// same time and each waiting on the other's transaction.
enum Job {
    /// A file somebody dropped on the window.
    Install(PathBuf),
    /// Read the packages folders again. `Ctrl+F10`.
    Rescan,
}

/// What a rescan has to say for itself in one line across a television.
///
/// Reads as a sentence rather than a report, because it is shown for a few seconds from across a
/// room. Deferred removals are named as *waiting* rather than omitted: a rescan that found a package
/// gone and could not act must not look like one that found nothing.
fn rescan_summary(report: &km_api::machine::RescanReport) -> String {
    let mut parts = vec![match report.installed {
        1 => "1 package".to_owned(),
        n => format!("{n} packages"),
    }];
    if !report.removed.is_empty() {
        parts.push(format!("{} removed", report.removed.len()));
    }
    if !report.deferred.is_empty() {
        parts.push(format!(
            "{} waiting for the queue to empty",
            report.deferred.len()
        ));
    }
    if report.problems > 0 {
        parts.push(match report.problems {
            1 => "1 problem".to_owned(),
            n => format!("{n} problems"),
        });
    }
    parts.join(" \u{b7} ")
}

/// Installs packages dropped on the window, off the display thread.
///
/// Owns one worker for the life of the window. Dropping this closes the channel, which is what ends
/// the worker: it finishes the package in hand and then returns, so a machine closed mid-install
/// does not leave a half-copied file behind.
pub struct DropInstaller {
    to_worker: Sender<Job>,
    from_worker: Receiver<DropStatus>,
    /// How many paths have been handed over and not yet reported on.
    ///
    /// Kept here rather than asked of the channel because a `Sender` cannot say how much is
    /// outstanding, and the cap is about what the owner just did rather than about memory.
    outstanding: usize,
}

impl DropInstaller {
    /// Starts the worker.
    pub fn spawn(machine: Arc<Machine>) -> Self {
        let (to_worker, work) = channel::<Job>();
        let (report, from_worker) = channel::<DropStatus>();

        thread::Builder::new()
            .name("km-package-install".to_owned())
            .spawn(move || {
                // Ends when the sender is dropped, which is when the window closes.
                for job in work {
                    // **Said before the work, not after.** Both jobs take seconds, and the whole
                    // point of this message is that something is on screen while they do.
                    let working = match &job {
                        Job::Install(path) => format!("installing {}…", file_name(path)),
                        Job::Rescan => "reading the packages folders…".to_owned(),
                    };
                    if report.send(DropStatus::Working(working)).is_err() {
                        break;
                    }

                    let status = match job {
                        Job::Install(path) => {
                            let name = file_name(&path);
                            match install(&machine, &path) {
                                Ok(message) => DropStatus::Done(message),
                                Err(reason) => {
                                    tracing::warn!(path = %path.display(), reason, "a dropped file was not installed");
                                    DropStatus::Failed(format!(
                                        "\"{name}\" was not installed: {reason}"
                                    ))
                                }
                            }
                        }
                        Job::Rescan => DropStatus::Done(rescan_summary(&machine.rescan_now())),
                    };
                    if report.send(status).is_err() {
                        break;
                    }
                }
            })
            // A machine that cannot start a thread has worse problems than drag-and-drop, but it
            // must not fail to open a window over one: the caller treats this as absent.
            .ok();

        Self {
            to_worker,
            from_worker,
            outstanding: 0,
        }
    }

    /// Hands a dropped path to the worker.
    ///
    /// Returns the message to show if the drop was refused outright — a file that is not a package,
    /// or too many at once. Both are answered here rather than on the worker so that the refusal is
    /// immediate: a `.mp3` dropped on the window should say so at once, not after whatever is ahead
    /// of it in the queue.
    pub fn submit(&mut self, path: PathBuf) -> Option<DropStatus> {
        if !is_package(&path) {
            let name = file_name(&path);
            return Some(DropStatus::Failed(format!(
                "\"{name}\" is not a song package: drop a .kmpkg file"
            )));
        }
        if self.outstanding >= MAX_QUEUED {
            return Some(DropStatus::Failed(format!(
                "too many at once: {MAX_QUEUED} packages are already going in"
            )));
        }
        self.hand_over(Job::Install(path))
    }

    /// Asks the worker to read the packages folders again. `Ctrl+F10`.
    ///
    /// Capped alongside drops on the same counter, because it is the same worker and the same
    /// library mutex: thirty rescans queued behind each other would be one long silence, which is
    /// exactly what the cap exists to say something about.
    pub fn rescan(&mut self) -> Option<DropStatus> {
        if self.outstanding >= MAX_QUEUED {
            return Some(DropStatus::Failed(
                "not just now: packages are still going in".to_owned(),
            ));
        }
        self.hand_over(Job::Rescan)
    }

    /// Whether something handed over has not been reported on yet.
    pub fn is_busy(&self) -> bool {
        self.outstanding > 0
    }

    /// The shared tail of [`Self::submit`] and [`Self::rescan`].
    fn hand_over(&mut self, job: Job) -> Option<DropStatus> {
        match self.to_worker.send(job) {
            Ok(()) => {
                self.outstanding += 1;
                None
            }
            Err(_) => Some(DropStatus::Failed(
                "packages cannot be installed in this run".to_owned(),
            )),
        }
    }

    /// The next thing the worker has to say, if it has anything.
    ///
    /// Non-blocking, and called once a frame: the display thread may never wait on this.
    pub fn poll(&mut self) -> Option<DropStatus> {
        match self.from_worker.try_recv() {
            Ok(status) => {
                // Only a verdict retires a path; a `Working` is the same one still in progress.
                if !matches!(status, DropStatus::Working(_)) {
                    self.outstanding = self.outstanding.saturating_sub(1);
                }
                Some(status)
            }
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => None,
        }
    }
}

/// Puts one dropped package where it belongs and installs it.
///
/// The error is a sentence for the screen, already stripped of the path — the same treatment
/// `km_install::Installer` gives a refused package, and for the same reason: a Windows
/// path is one unbreakable word and would take the whole line the reason needs.
fn install(machine: &Arc<Machine>, path: &Path) -> Result<String, String> {
    // Before the copy: a machine on a library puts nothing in the packages folder.
    machine.refuse_on_a_library("installing a package")?;
    let debug_packages = machine.debug_packages();
    let (destination, _id) = adopt(
        machine.paths(),
        &debug_packages,
        &machine.linked_packages(),
        path,
    )?;
    let report = machine
        .catalog()
        .install(&destination)
        .map_err(|error| error.to_string())?;

    // The wording is [`km_api::dto::InstallReportDto::sentence`]'s and is not spelled out here.
    // Spelling it out here and again in `Machine::accept_upload` is two copies of one sentence in
    // one crate, which is how a drop and an upload come to report the same install in two different
    // ways. What it quotes is the package's name, which the report carries out of the manifest the
    // install just read — `adopt` has the same manifest open a moment earlier and passing its copy
    // along would be a second route to one string.
    Ok(km_api::dto::InstallReportDto::from(&report).sentence())
}

/// Takes a package into the machine's own folders, and says where it landed.
///
/// The half of [`install`] that does not need a running machine, split out because a
/// double-clicked `.kmpkg` reaches [`crate::cli`] before there is one — and putting a second copy
/// policy there is exactly how two copies of a package under two names get into a catalog. There
/// is one, and this is it.
///
/// Nothing is installed here: on the cold path the ordinary startup scan finds the file where this
/// left it, which is the behavior `km_install::packages_to_install` has always had.
///
/// Returns where it landed **and what it calls itself**, because both callers need the id and
/// opening the package a second time to get it would be reading a manifest off a spinning disk
/// twice for a string already in hand.
pub(crate) fn adopt(
    paths: &Paths,
    debug_packages: &[PathBuf],
    linked: &crate::settings::LinkedPackagesSettings,
    path: &Path,
) -> Result<(PathBuf, String), String> {
    // The **write** folder, which on Android is the external one rather than the private one: a
    // package reaches tens of gigabytes and internal storage is the smaller volume. Deliberately not
    // the first folder scanned; see `Paths::write_dir`.
    //
    // The copy policy itself is `km_install`'s, which the library server shares.
    km_install::adopt_with(
        &paths.packages_write_dir(),
        &paths.packages_dirs(),
        debug_packages,
        |package| linked.admit(package).map_err(|refusal| refusal.to_string()),
        path,
    )
}

/// The file's name, for a message that has no room for its path.
fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("that file")
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    use km_testkit::Scratch;

    #[test]
    fn a_dropped_file_that_is_not_a_package_is_refused_before_it_reaches_the_worker() {
        // Answered by `submit` rather than by the worker, so that dropping an `.mp3` says so at
        // once instead of after whatever is ahead of it in the queue.
        let (to_worker, _work) = channel::<Job>();
        let (_report, from_worker) = channel::<DropStatus>();
        let mut installer = DropInstaller {
            to_worker,
            from_worker,
            outstanding: 0,
        };

        let refused = installer.submit(PathBuf::from("/downloads/song.mp3"));
        assert!(matches!(refused, Some(DropStatus::Failed(_))));
        assert_eq!(installer.outstanding, 0, "nothing was queued");

        assert!(
            installer
                .submit(PathBuf::from("/downloads/vol1.kmpkg"))
                .is_none()
        );
        assert_eq!(installer.outstanding, 1);
    }

    #[test]
    fn a_burst_is_capped_rather_than_appearing_to_hang() {
        let (to_worker, _work) = channel::<Job>();
        let (_report, from_worker) = channel::<DropStatus>();
        let mut installer = DropInstaller {
            to_worker,
            from_worker,
            outstanding: MAX_QUEUED,
        };
        assert!(matches!(
            installer.submit(PathBuf::from("/downloads/vol1.kmpkg")),
            Some(DropStatus::Failed(_))
        ));
    }

    /// A rescan queues on the same worker as a drop, and is capped with it.
    ///
    /// One queue rather than two, so a rescan and an install cannot run at once and each wait on
    /// the other's transaction — and one counter, because thirty rescans behind each other is the
    /// same long silence the cap exists to say something about.
    #[test]
    fn a_rescan_shares_the_queue_and_the_cap_with_a_drop() {
        let (to_worker, _work) = channel::<Job>();
        let (_report, from_worker) = channel::<DropStatus>();
        let mut installer = DropInstaller {
            to_worker,
            from_worker,
            outstanding: 0,
        };

        assert!(installer.rescan().is_none(), "an idle worker takes it");
        assert_eq!(installer.outstanding, 1);

        installer.outstanding = MAX_QUEUED;
        assert!(
            matches!(installer.rescan(), Some(DropStatus::Failed(_))),
            "a full queue refuses it rather than making it wait unseen"
        );
    }

    /// A rescan's one line says what it did, and names work it could not do yet.
    ///
    /// The deferred count is the half worth pinning: a rescan that found a package gone and could
    /// not act on it must not read the same as one that found nothing to do.
    #[test]
    fn a_rescan_says_what_it_did_and_what_is_waiting() {
        let quiet = rescan_summary(&km_api::machine::RescanReport {
            installed: 3,
            ..Default::default()
        });
        assert_eq!(quiet, "3 packages");

        let busy = rescan_summary(&km_api::machine::RescanReport {
            installed: 1,
            removed: vec!["vol2".to_owned()],
            deferred: vec!["vol3".to_owned()],
            problems: 2,
        });
        assert!(busy.starts_with("1 package \u{b7} 1 removed"), "{busy}");
        assert!(busy.contains("waiting for the queue to empty"), "{busy}");
        assert!(busy.ends_with("2 problems"), "{busy}");
    }

    #[test]
    fn only_a_verdict_retires_a_queued_drop() {
        // A `Working` is the same package still in progress. Counting it as finished would let the
        // cap drift upwards by one for every file dropped.
        let (to_worker, _work) = channel::<Job>();
        let (report, from_worker) = channel::<DropStatus>();
        let mut installer = DropInstaller {
            to_worker,
            from_worker,
            outstanding: 2,
        };

        report
            .send(DropStatus::Working("installing vol1.kmpkg…".to_owned()))
            .expect("send");
        report
            .send(DropStatus::Done("installed \"vol1\"".to_owned()))
            .expect("send");

        assert!(matches!(installer.poll(), Some(DropStatus::Working(_))));
        assert_eq!(installer.outstanding, 2);
        assert!(matches!(installer.poll(), Some(DropStatus::Done(_))));
        assert_eq!(installer.outstanding, 1);
        assert!(installer.poll().is_none());
    }

    #[test]
    fn a_handed_in_linked_package_is_refused_before_it_is_copied() {
        let scratch = Scratch::new("adopt-linked");
        let library = scratch.join("library");
        let song = scratch.write("library/a.mid", b"MThd");
        let source = scratch.join("downloads").join("vol1.kmpkg");
        fs::create_dir_all(source.parent().expect("a parent")).expect("the downloads folder");

        let mut builder = km_kmpkg::PackageBuilder::new_linked(
            km_kmpkg::PackageMeta {
                id: "1f4a9c8e2b7d0356".to_owned(),
                name: "Vol 1".to_owned(),
                version: "1.0.0".to_owned(),
                publisher: None,
                created: None,
                volume: None,
            },
            Some(library.clone()),
        );
        builder
            .add_midi_linked(
                km_kmpkg::SongEntry {
                    number: 1,
                    kind: km_kmpkg::SongKind::Midi,
                    title: "A Song".to_owned(),
                    artist: None,
                    language: Some("und".to_owned()),
                    file: String::new(),
                    duration_ms: 1_000,
                    lyric_encoding: None,
                    default_transpose: 0,
                    lyrics_hidden: false,
                    fixes: Vec::new(),
                    melody: None,
                    melody_abstained: None,
                    suitability: None,
                    lyric_preview: Vec::new(),
                    tags: Vec::new(),
                    loudness: None,
                    content_hash: None,
                    edited: Vec::new(),
                },
                &song,
                b"MThd",
            )
            .expect("link a song");
        builder.write(&source).expect("write the package");

        let paths = Paths::rooted_at(scratch.join("data"));
        let off = crate::settings::LinkedPackagesSettings::default();
        let refused = adopt(&paths, &[], &off, &source).expect_err("off by default");
        assert!(refused.contains("not allowed"), "{refused}");
        assert!(
            fs::read_dir(paths.packages_write_dir()).map_or(0, Iterator::count) == 0,
            "nothing was copied into the packages folder"
        );

        let on = crate::settings::LinkedPackagesSettings {
            enabled: true,
            dir: Some(library),
        };
        let (destination, id) = adopt(&paths, &[], &on, &source).expect("taken in");
        assert_eq!(id, "1f4a9c8e2b7d0356");
        assert!(destination.is_file());
    }
}
