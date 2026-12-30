//! The native remote's icons and colors, written for its Apple and its Android project.
//!
//! ```text
//! cargo km-native-assets             # write them
//! cargo km-native-assets --check     # fail when what is committed is not what this writes
//! ```
//!
//! The icons are the web remote's, read from `icons.rs` in `km-remote-pages`. The colors are the
//! table in [`palette`]. Both projects commit the output, because neither Xcode nor Gradle can run
//! this. `task check` and CI's `guards` job run `--check`.

mod android;
mod apple;
mod marks;
mod palette;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const ICONS: &str = "crates/remote/km-remote-pages/src/icons.rs";
#[cfg(test)]
const STYLES: &str = "crates/remote/km-remote-pages/static/app.css";
#[cfg(test)]
const TELEVISION: &str = "crates/playback/km-display/src/theme.rs";

/// The folder that holds both asset catalogs and nothing else.
const APPLE: &str = "ports/remote-native/apple/Shared/Generated";
/// The app's drawables. Only a file that starts with [`android::PREFIX`] is this tool's.
const DRAWABLE: &str = "ports/remote-native/android/app/src/main/res/drawable";
const KOTLIN: &str = "ports/remote-native/android/app/src/main/java/com/rrgmc/karaokemachine/remotenative/theme/Palette.kt";

fn main() -> ExitCode {
    let mut arguments = std::env::args().skip(1);
    let check = match (arguments.next().as_deref(), arguments.next()) {
        (None, _) => false,
        (Some("--check"), None) => true,
        _ => {
            eprintln!("usage: km-native-assets [--check]");
            return ExitCode::from(2);
        }
    };
    let result = if check {
        check_all(&root())
    } else {
        write_all(&root())
    };
    match result {
        Ok(line) => {
            println!("km-native-assets: {line}");
            ExitCode::SUCCESS
        }
        Err(fault) => {
            eprintln!("km-native-assets: {fault}");
            ExitCode::FAILURE
        }
    }
}

/// The checkout this was built in.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// A file of this repository, as text.
fn source(path: &str) -> Result<String, String> {
    std::fs::read_to_string(root().join(path)).map_err(|error| format!("{path}: {error}"))
}

/// Every file this writes, by its path in the repository.
fn files() -> Result<BTreeMap<String, String>, String> {
    let marks = marks::read(&source(ICONS)?)?;
    let mut files = BTreeMap::new();
    apple::write(&mut files, APPLE, &marks, palette::COLORS);
    android::write(&mut files, DRAWABLE, KOTLIN, &marks, palette::COLORS);
    Ok(files)
}

/// The files on disk that are this tool's by their place, but that it no longer writes.
fn strays(root: &Path, files: &BTreeMap<String, String>) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    let mut folders = vec![APPLE.to_owned(), DRAWABLE.to_owned()];
    while let Some(folder) = folders.pop() {
        let entries = match std::fs::read_dir(root.join(&folder)) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("{folder}: {error}")),
        };
        for entry in entries {
            let entry = entry.map_err(|error| format!("{folder}: {error}"))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = format!("{folder}/{name}");
            if entry.path().is_dir() {
                if folder != DRAWABLE {
                    folders.push(path);
                }
            } else if !files.contains_key(&path)
                && name != ".DS_Store"
                && (folder != DRAWABLE || name.starts_with(android::PREFIX))
            {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

fn write_all(root: &Path) -> Result<String, String> {
    let files = files()?;
    let mut changed = 0;
    for stray in strays(root, &files)? {
        let path = root.join(&stray);
        std::fs::remove_file(&path).map_err(|error| format!("{stray}: {error}"))?;
        // The folder of a mark that is gone. It stays when something else is in it.
        if let Some(folder) = path.parent() {
            let _ = std::fs::remove_dir(folder);
        }
        changed += 1;
    }
    for (name, text) in &files {
        let path = root.join(name);
        if std::fs::read_to_string(&path).is_ok_and(|old| old == *text) {
            continue;
        }
        path.parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, text))
            .map_err(|error| format!("{name}: {error}"))?;
        changed += 1;
    }
    Ok(format!("{} files, {changed} changed", files.len()))
}

fn check_all(root: &Path) -> Result<String, String> {
    let files = files()?;
    let mut faults: Vec<String> = strays(root, &files)?
        .into_iter()
        .map(|stray| format!("  {stray} is not written any more"))
        .collect();
    for (name, text) in &files {
        match std::fs::read_to_string(root.join(name)) {
            Ok(old) if old == *text => {}
            Ok(_) => faults.push(format!("  {name} differs")),
            Err(error) => faults.push(format!("  {name}: {error}")),
        }
    }
    if faults.is_empty() {
        return Ok(format!("clean, {} files match their sources", files.len()));
    }
    Err(format!(
        "the native remote's icons or colors are not what their sources say.\n{}\n\
         Run `cargo km-native-assets` and commit what it writes.",
        faults.join("\n")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use km_testkit::Scratch;

    #[test]
    fn a_check_finds_what_writing_repairs() {
        let scratch = Scratch::new("native-assets");
        assert!(check_all(&scratch).is_err(), "nothing is written yet");
        write_all(&scratch).unwrap();
        check_all(&scratch).unwrap();

        let icon = format!("{DRAWABLE}/icon_plus.xml");
        scratch.write(&icon, "changed by hand");
        assert!(check_all(&scratch).unwrap_err().contains(&icon));

        let old = format!("{APPLE}/Icons.xcassets/old.imageset/old.svg");
        scratch.write(&old, "");
        assert!(check_all(&scratch).unwrap_err().contains(&old));

        write_all(&scratch).unwrap();
        check_all(&scratch).unwrap();
        assert!(!scratch.join(&old).parent().unwrap().exists());
    }

    #[test]
    fn another_drawable_is_left_alone() {
        let scratch = Scratch::new("native-assets");
        let other = scratch.write(format!("{DRAWABLE}/launcher.xml"), "");
        write_all(&scratch).unwrap();
        check_all(&scratch).unwrap();
        assert!(other.exists());
    }
}
