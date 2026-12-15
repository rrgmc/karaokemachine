//! A folder of wallpaper packs: taking one in, naming one, and listing what is there.
//!
//! **Shared by both hosts.** The machine keeps the owner's wallpapers in a folder of its own and the
//! library keeps the household's in another; both take an upload in the same way and give a file
//! the same id, so `DELETE /api/v1/admin/wallpapers/{id}` means one thing whichever answers it.
//!
//! What differs is counting the pictures in a pack: the machine asks the playlist its display
//! already reads, and the library, which links no display, asks [`pictures_in`].

use std::path::{Path, PathBuf};

use km_api::machine::ControlError;

/// Moves one finished upload out of the staging folder and into `dir`, and says what it is called.
///
/// **A rename first and a copy only if that fails**, which is the ordinary shape and worth stating
/// here because the staging folder is inside the data directory: on the same filesystem the rename
/// is atomic and free, and the copy is for a data directory somebody has put across a mount point.
///
/// The name is the staged file's own, which is safe because it is not the client's: the handler
/// sanitised it before a byte was written, and what is on disk is what that produced.
pub fn move_into(dir: &Path, staged: &Path) -> Result<String, ControlError> {
    let name = staged
        .file_name()
        .ok_or_else(|| ControlError::Rejected("the upload has no name".to_owned()))?
        .to_string_lossy()
        .into_owned();
    std::fs::create_dir_all(dir).map_err(|error| {
        ControlError::Unavailable(format!("could not make {}: {error}", dir.display()).into())
    })?;
    let destination = dir.join(&name);
    if std::fs::rename(staged, &destination).is_err() {
        std::fs::copy(staged, &destination).map_err(|error| {
            ControlError::Unavailable(format!("could not keep the upload: {error}").into())
        })?;
        let _ = std::fs::remove_file(staged);
    }
    Ok(name)
}

/// A stable id for one file in the wallpaper folder.
///
/// **The whole file name, extension included**, where the machine's SoundFont id slugs the stem.
/// The difference is not an inconsistency: a folder holds one `.sf2` per bank, and a wallpaper
/// folder very reasonably holds `sunset.jpg` beside `sunset.png`, which a stem-based id would give
/// one id and make one of them undeletable.
///
/// Like a bank id it does not need to round-trip: a delete finds the file by
/// matching a fresh scan rather than by joining this onto the folder, which is what stops a crafted
/// id reaching the filesystem.
pub fn picture_id(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let mut id = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            id.push(ch.to_ascii_lowercase());
        } else if !id.ends_with('-') {
            id.push('-');
        }
    }
    let id = id.trim_matches('-').to_owned();
    if id.is_empty() { None } else { Some(id) }
}

/// The files in a wallpaper folder that are packs, sorted by name.
///
/// A missing folder is an empty one: a library that has never been sent a pack has none.
pub fn packs_in(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut packs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_pack(path))
        .collect();
    packs.sort();
    packs
}

/// Whether a file is a wallpaper pack, by extension and ignoring case.
pub fn is_pack(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"))
}

/// How many pictures a pack holds, by the extensions the display draws.
///
/// Counted from the archive's directory and never decoded. A pack that will not open holds none.
/// The display's rule (`km_display::Playlist`), which this crate cannot take: its extensions, and
/// nothing under `__MACOSX` or named `._*`, so a machine and a library count one pack alike.
pub fn pictures_in(pack: &Path) -> usize {
    const PICTURES: [&str; 6] = ["jpg", "jpeg", "png", "webp", "bmp", "gif"];
    let Ok(file) = std::fs::File::open(pack) else {
        return 0;
    };
    let Ok(archive) = zip::ZipArchive::new(std::io::BufReader::new(file)) else {
        return 0;
    };
    archive
        .file_names()
        .filter_map(Result::ok)
        .filter(|name| !name.ends_with('/'))
        .filter(|name| {
            !name
                .split('/')
                .any(|part| part == "__MACOSX" || part.starts_with("._"))
        })
        .filter(|name| {
            Path::new(name.as_ref())
                .extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| {
                    PICTURES
                        .iter()
                        .any(|picture| extension.eq_ignore_ascii_case(picture))
                })
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_id_is_the_whole_name_slugged() {
        assert_eq!(
            picture_id(Path::new("Sunset.JPG")).as_deref(),
            Some("sunset-jpg")
        );
        assert_eq!(
            picture_id(Path::new("sunset.png")).as_deref(),
            Some("sunset-png")
        );
        assert_eq!(picture_id(Path::new("---")), None);
    }

    #[test]
    fn only_a_zip_is_a_pack() {
        assert!(is_pack(Path::new("beach.zip")));
        assert!(is_pack(Path::new("BEACH.ZIP")));
        assert!(!is_pack(Path::new("beach.jpg")));
    }
}
