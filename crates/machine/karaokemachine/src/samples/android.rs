//! Android's answer: the package is an asset inside the APK, which only the asset API reads.
//!
//! It is staged into the `flat` flavor alone, outside the `MANIFEST` that
//! [`androidassets`](crate::androidassets) unpacks, so a headset carries none and a phone keeps no
//! second copy. **One APK serves phones and televisions**, so a television is told apart here.

use std::io;
use std::path::PathBuf;

use sdl3::iostream::IOStream;

use crate::settings::Paths;

/// Whether this is a phone or a tablet whose APK holds the package.
pub(super) fn offered(_paths: &Paths) -> bool {
    !is_television() && open().is_ok()
}

/// The package, copied out of the APK into the machine's private folder.
pub(super) fn package(paths: &Paths) -> Result<PathBuf, String> {
    let file = paths.data_dir.join("sample-songs.kmpkg");
    let copied = open().and_then(|mut asset| {
        let mut out = std::fs::File::create(&file)?;
        io::copy(&mut asset, &mut out)
    });
    match copied {
        Ok(_) => Ok(file),
        Err(error) => {
            tracing::warn!(%error, "the sample songs could not be read out of the APK");
            Err("the sample songs could not be read".to_owned())
        }
    }
}

fn open() -> io::Result<IOStream<'static>> {
    IOStream::from_file(super::SUBPATH, "rb").map_err(|error| io::Error::other(error.to_string()))
}

#[expect(
    unsafe_code,
    reason = "one SDL call that sdl3-rs does not wrap, which takes nothing and returns a bool"
)]
fn is_television() -> bool {
    // SAFETY: it reads the device's own configuration, and SDL is running by now.
    unsafe { sdl3::sys::system::SDL_IsTV() }
}
