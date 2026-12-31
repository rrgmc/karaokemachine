//! The check between the templates and the catalog in `km_remote_flows::words`.
//!
//! It is here and not beside the catalog because it reads this crate's `templates/`.

use sm_locale::Locale;

use crate::words::{
    ERROR_FAILED, ERROR_NOT_ACKNOWLEDGED, ERROR_NOT_FOUND, ERROR_QUEUE_FULL, ERROR_UNAUTHORIZED,
    ERROR_UNAVAILABLE, messages,
};

/// Every `|t` key in the markup is in the catalog.
///
/// **The half a constant cannot reach.** A key in a template is a string literal askama passes
/// through untouched, so a rename that misses one compiles and renders `⟦tab-songs⟧` on a
/// singer's phone. Scanning the markup is crude and is the only thing that can see inside it —
/// the same bargain `tools/dev/check-no-local-refs.sh` already makes.
#[test]
fn every_key_in_the_markup_is_in_the_catalog() {
    let english = messages(Locale::English);
    let mut seen = 0usize;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/templates"))
        .expect("the templates directory")
    {
        let path = entry.expect("a directory entry").path();
        if path.extension().is_none_or(|ext| ext != "html") {
            continue;
        }
        let markup = std::fs::read_to_string(&path).expect("read the template");
        for key in template_keys(&markup) {
            seen += 1;
            assert!(
                english.keys().contains(&key),
                "{} asks for `{key}`, which no catalog has",
                path.display()
            );
        }
    }
    assert!(
        seen > 40,
        "the scanner found only {seen} keys; it is broken"
    );
}

#[test]
fn no_message_is_left_unused() {
    // Read backwards: a key nothing looks up is a leftover from a rename, sitting there looking
    // like work for whoever translates next.
    let mut used: Vec<String> = ALL_MESSAGE_IDS.iter().map(|id| (*id).to_owned()).collect();
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/templates"))
        .expect("the templates directory")
    {
        let path = entry.expect("a directory entry").path();
        if path.extension().is_none_or(|ext| ext != "html") {
            continue;
        }
        let markup = std::fs::read_to_string(&path).expect("read the template");
        used.extend(template_keys(&markup));
    }
    for key in messages(Locale::English).keys() {
        assert!(
            used.contains(key),
            "`{key}` is in the catalog and nothing asks for it"
        );
    }
}

/// Every `"key"|t` in a template, however much whitespace is around the pipe.
fn template_keys(markup: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for (index, _) in markup.match_indices('"') {
        let rest = &markup[index + 1..];
        let Some(end) = rest.find('"') else { continue };
        let candidate = &rest[..end];
        if candidate.is_empty()
            || !candidate
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            continue;
        }
        let after = rest[end + 1..].trim_start();
        if after.starts_with("|t }}") || after.starts_with("| t }}") {
            keys.push(candidate.to_owned());
        }
    }
    keys
}

/// Every id the Rust side looks up, here and in `km-remote-flows`, for the orphan test.
///
/// The markup's are scanned; these are not scannable, because they are constants.
const ALL_MESSAGE_IDS: &[&str] = &[
    ERROR_UNAVAILABLE,
    ERROR_QUEUE_FULL,
    ERROR_UNAUTHORIZED,
    ERROR_NOT_FOUND,
    ERROR_NOT_ACKNOWLEDGED,
    ERROR_FAILED,
    "error-no-key",
    "error-no-tempo",
    "error-no-melody",
    "error-no-melody-channel",
    "error-nothing-playing",
    "error-nothing-loaded",
    "error-nothing-queued",
    "error-no-sound",
    "error-library-offline",
    "error-no-favorites",
    "error-no-demo",
    "error-player-offline",
    "language-picker",
    // Returned by a method and rendered with `|t`, so the markup carries no literal for the
    // scanner above to find — see `Mode::label_key` and `PlayerView::title_key`.
    "mode-songs",
    "mode-artists",
    "mode-favorites",
    "search-placeholder-songs",
    "search-placeholder-artists",
    "search-placeholder-favorites",
    "now-nothing-playing",
    "now-up-next",
    // Returned by `Chrome::access_key` and rendered with `|t`.
    "access-view",
    "access-queue",
    "access-control",
    "access-host",
    "access-admin",
    "access-request",
    // Said by `km_remote_flows::access` for a screen that shows one level alone.
    "access-control-alone",
    "access-host-alone",
    // Asked for by the native apps alone. `tools/dev/check-native-words.sh` compares both ways.
    "native-copy-asking",
    "native-copy-songs",
    "native-copy-songs-of",
    "native-network-denied",
    "native-network-denied-hint",
    "native-open-settings",
    "native-nearby-denied-hint",
    "native-nearby-open-settings",
    "native-not-ready",
    "native-not-ready-hint",
    "native-several-found",
    "native-try-again",
    "native-lost-hint",
    "native-find-song",
    "native-demo-busy",
    "native-transport-hide",
    "native-cancel",
    "native-close",
    "native-code-forget",
    "native-language-device",
    "native-player-show",
    "native-singer-moved",
    "native-singer-remove",
    "native-copy-code",
    "native-code-copied",
    "native-backup-send",
    "native-backup-send-sub",
    "native-backup-saved",
    "native-menu-player",
    "native-back",
    "native-key-reset",
    "native-tempo-reset",
    "native-volume-up",
    "native-volume-down",
    "native-backup-saved-as",
    "native-access-level",
    "native-singer-add",
    "native-packages-hint",
    "native-camera-hold",
    // Said by `km_remote_flows::settings`.
    "access-code-wrong",
    // Composed in Rust, because each puts a value or a count into a sentence.
    "list-count-shown",
    "list-count-of",
    "empty-songs",
    "empty-search",
    "empty-initial",
    "empty-initial-search",
    "empty-folder",
    "empty-folder-initial",
    "empty-folder-search",
    "empty-artists",
    "empty-artists-search",
    "empty-artists-initial",
    "empty-artists-initial-search",
    "empty-folders",
    "empty-folders-search",
    "empty-hidden-packages",
    "count-songs",
    "song-unfavorite-confirm",
    "machine-songs-copied",
    "queue-wait-minutes",
    "queue-wait-soon",
    "error-name-taken",
    "error-name-required",
    "error-unnamed-taken",
    "error-device-full",
    "error-singers-full",
    "error-singer-requests-full",
    "error-requests-full",
    "error-request-finished",
    "error-requests-closed",
    "error-request-not-waiting",
    "ask-again-queued",
    "host-needs-singer",
    "host-added-queued",
    "host-added-waiting",
    "host-singer-counts",
    "asked-waiting",
    "badge-waiting",
    "singer-keeps-name",
    "singer-add-needs-name",
    "singer-guest",
    "singer-unnamed",
    "request-waiting",
    "request-queued",
    "request-accepted",
    "request-played",
    "request-playing",
    "request-declined",
    "request-withdrawn",
    // Keyed by `km-remote-core`'s stable code — see `how_key`.
    "machine-how-asked-for",
    "machine-how-remembered",
    "machine-how-moved",
    "machine-how-adopted",
    "machine-how-chosen",
    // Said by a step in `km-remote-flows`: a toast, a badge, or a question.
    "queued-song",
    "playing-next-song",
    "playing-now-song",
    "queued-not-moved",
    "next-not-started",
    "demo-starting",
    "badge-queued",
    "badge-next-up",
    "badge-playing",
    "badge-sent",
    "machine-not-chooseable",
    "machine-type-address",
    "machine-offer-gone",
    "machine-found-named",
    "machine-found",
    "machine-scan-nothing",
    "machine-scan-already",
    "machine-scan-kept",
    "machine-more-answered",
    "singer-set",
    "singer-cleared",
    "packages-hidden-saved",
    "packages-all-shown",
    "folder-needs-name",
    "folder-made",
    "folder-renamed",
    "folder-deleted",
    "favorite-added",
    "favorite-removed",
    "favorite-removed-short",
    // Keyed by this device's own stable codes — see `code_key`.
    "offline-not-answering",
    "offline-none-found",
    "offline-stream-closed",
    "connection-looking",
    "connection-connecting",
    "folder-name-taken",
    "folder-only-one",
    "machine-now-using",
    "machine-copy-current",
    "machine-copy-imported",
    "machine-copy-not-answering",
    // The newer-release card's sentences, which `handlers::updates_view` composes.
    "updates-found",
    "updates-download",
    "updates-failed",
    "updates-current",
    "updates-checked-on",
    // Keyed by a codec variant rather than by a code off a wire — see `share::ShareError` and
    // `backup::BackupError`, which each carry the mapping beside the enum because there is no
    // process boundary here for a code to cross.
    "share-error-format",
    "share-error-damaged",
    "share-error-empty",
    "share-error-too-large",
    "backup-error-not-ours",
    "backup-error-damaged",
    "backup-error-empty",
    "backup-error-too-large",
    "backup-error-no-file",
    // Composed in Rust, because each puts a folder's name or a count into a sentence.
    "share-title",
    "share-receive-sub",
    "share-one-way",
    "share-code-alt",
    "share-point-at",
    "share-confirm-add",
    "share-confirm-mismatch",
    "share-open-folder",
    "favorites-added",
    "favorites-already-here",
    "favorites-left-out",
    "favorites-not-here",
    "favorites-missing-package",
    "favorites-missing-recording",
    "count-folders",
    "backup-title",
    "backup-save-sub",
    "backup-restore-title",
    "backup-read-from",
    "backup-folders-created",
    "backup-unreadable",
    "backup-format-newer",
];
