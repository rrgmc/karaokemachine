//! The licenses of the application, and of the libraries, fonts and sounds in it.
//!
//! Most of them ask that their text goes with every copy, and an app from a store has no folder to
//! put them in. The machine's page for its owner, the remote's Setup tab and the native remote apps
//! each have a page that shows them. `tools/dev/licenses.py` collects the texts, and CI checks that they are up to date.

/// The texts of others in the machine and in the remote with web pages: parts divided by [`SEPARATOR`], each a line of names, an empty line and the
/// text.
const OTHERS: &str = include_str!("../texts/licenses.txt");
/// The same, for the native remote app on Android.
const REMOTE_ANDROID: &str = include_str!("../texts/remote-android.txt");
/// The same, for the native remote app on iOS and macOS.
const REMOTE_APPLE: &str = include_str!("../texts/remote-apple.txt");
const SEPARATOR: &str = "\n\n%%\n\n";
const MIT: &str = include_str!("../../../../LICENSE-MIT");
const APACHE: &str = include_str!("../../../../LICENSE-APACHE");
/// How many names a title shows before it only counts the rest.
const NAMES_SHOWN: usize = 3;
/// A paragraph with no line this long was not broken to fit a page.
const PAGE_WIDTH: usize = 45;

/// One license text, and what it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct License {
    /// The first names, and how many more there are, such as `axum, tower, hyper +4`.
    pub title: String,
    /// Every name, where the title does not show them all.
    pub names: Option<&'static str>,
    /// The text, without the line breaks that only fit it to a page.
    pub text: String,
}

/// Every license of the machine and of the remote with web pages, the application's own first.
pub fn all() -> Vec<License> {
    with_own(OTHERS)
}

/// Every license of the native remote app on Android, the application's own first.
pub fn native_remote_android() -> Vec<License> {
    with_own(REMOTE_ANDROID)
}

/// Every license of the native remote app on iOS and macOS, the application's own first.
pub fn native_remote_apple() -> Vec<License> {
    with_own(REMOTE_APPLE)
}

fn with_own(list: &'static str) -> Vec<License> {
    [
        ("KaraokeMachine (MIT)", MIT),
        ("KaraokeMachine (Apache 2.0)", APACHE),
    ]
    .into_iter()
    .chain(others(list))
    .map(|(names, text)| license(names, text))
    .collect()
}

fn others(list: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    list.split(SEPARATOR)
        .filter_map(|part| part.split_once("\n\n"))
}

fn license(names: &'static str, text: &str) -> License {
    let all: Vec<&str> = names.split(", ").collect();
    let shown = all[..all.len().min(NAMES_SHOWN)].join(", ");
    let more = all.len().saturating_sub(NAMES_SHOWN);
    License {
        title: if more == 0 {
            shown
        } else {
            format!("{shown} +{more}")
        },
        names: (more > 0).then_some(names),
        text: unwrapped(text),
    }
}

/// The text without the line breaks that only fit it to a page, so that it fits a phone too.
///
/// Such a break stands where the next word would have made the line longer than the longest one of
/// its paragraph. A line of its own, such as a second copyright holder, stays one.
fn unwrapped(text: &str) -> String {
    text.split("\n\n")
        .map(paragraph)
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn paragraph(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let length = |line: &str| line.chars().count();
    let width = lines.iter().map(|line| length(line)).max().unwrap_or(0);
    let mut result = String::with_capacity(text.len());
    for (at, line) in lines.iter().enumerate() {
        if at > 0 {
            let word = line.split(' ').next().unwrap_or_default();
            let broken = width >= PAGE_WIDTH
                && length(lines[at - 1]) + 1 + length(word) > width
                && !["Copyright", "-", "*"].contains(&word);
            result.push(if broken { ' ' } else { '\n' });
        }
        result.push_str(line);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_has_names_and_a_text() {
        for list in [OTHERS, REMOTE_ANDROID, REMOTE_APPLE] {
            assert_eq!(others(list).count(), list.split(SEPARATOR).count());
            for (names, text) in others(list) {
                assert!(!names.is_empty() && !names.contains('\n'), "{names}");
                assert!(text.trim().len() > 100, "{names}");
            }
        }
    }

    #[test]
    fn each_native_app_names_what_is_in_it() {
        let names = |list| -> Vec<&str> { others(list).flat_map(|(n, _)| n.split(", ")).collect() };
        let (android, apple) = (names(REMOTE_ANDROID), names(REMOTE_APPLE));
        for name in [
            "Jetpack Compose",
            "Material 3",
            "CameraX",
            "AndroidX",
            "Kotlin",
            "Kotlin coroutines",
            "ZXing",
            "JNA",
            "libffi",
            "libyuv",
        ] {
            assert!(android.contains(&name) && !apple.contains(&name), "{name}");
        }
        for name in ["uniffi", "rusqlite", "Rust standard library"] {
            assert!(android.contains(&name) && apple.contains(&name), "{name}");
        }
        for name in ["htmx", "FFmpeg", "DejaVu Sans (font)"] {
            assert!(!android.contains(&name) && !apple.contains(&name), "{name}");
        }
        assert_eq!(native_remote_apple()[0].title, "KaraokeMachine (MIT)");
    }

    #[test]
    fn what_cargo_does_not_know_is_there() {
        let names: Vec<&str> = others(OTHERS)
            .flat_map(|(names, _)| names.split(", "))
            .collect();
        for name in [
            "SDL",
            "FreeType",
            "FFmpeg",
            "GeneralUser GS (sound bank)",
            "htmx",
            "axum",
        ] {
            assert!(names.contains(&name), "{name}");
        }
    }

    #[test]
    fn a_long_list_of_names_is_counted_in_the_title() {
        let few = license("one, two, three", "text");
        assert_eq!((few.title.as_str(), few.names), ("one, two, three", None));
        let many = license("one, two, three, four, five", "text");
        assert_eq!(many.title, "one, two, three +2");
        assert_eq!(many.names, Some("one, two, three, four, five"));
    }

    #[test]
    fn only_page_breaks_go() {
        let text = "MIT License\n\n\
            Copyright (c) 2018-2024 The Project Developers of One\n\
            Copyright (c) 2018 Somebody\n\n\
            Permission is hereby granted, free of charge, to any\n\
            person obtaining a copy of this software and associated\n  files.\n\
            - an item";
        assert_eq!(
            unwrapped(text),
            "MIT License\n\n\
            Copyright (c) 2018-2024 The Project Developers of One\n\
            Copyright (c) 2018 Somebody\n\n\
            Permission is hereby granted, free of charge, to any \
            person obtaining a copy of this software and associated files.\n\
            - an item"
        );
    }
}
