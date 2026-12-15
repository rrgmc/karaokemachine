//! Where a package's bytes are read from, when they are not a file on this disk.
//!
//! **A machine on a song library opens the library's packages over the network**, and the reader
//! for manifests, graphics, timelines and media windows stays this crate's, one piece of code for
//! both (`The library serves a package as one file, by byte range` in `docs/decisions/library.md`).
//! This crate knows nothing of HTTP: the machine hands it a [`PackageSource`] that opens readers,
//! and [`crate::Package::open_source`] reads through it exactly as [`crate::Package::open`] reads
//! a file.
//!
//! A `File` stays the common case and costs nothing new: [`Reader`] is an enum, so a local package
//! reads through no box and no vtable.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

/// A reader a [`PackageSource`] hands out: `Read + Seek + Send + Sync`, which is what a decoder
/// thread needs of a media window. See [`crate::EntryWindow`].
pub trait SourceReader: Read + Seek + Send + Sync {}

impl<T: Read + Seek + Send + Sync> SourceReader for T {}

/// Opens the bytes of one package that is not a file here.
pub trait PackageSource: std::fmt::Debug + Send + Sync {
    /// What to call the package in an error, in place of a path.
    fn describe(&self) -> String;

    /// A new reader over the whole package file, at its start.
    ///
    /// Called once for every read the package makes, as [`crate::Package::open`] opens its file
    /// once for every read, so it should be cheap.
    ///
    /// # Errors
    ///
    /// When the package cannot be reached.
    fn open(&self) -> std::io::Result<Box<dyn SourceReader>>;

    /// A reader over one of a linked package's song files, by its name in the package, and its
    /// length.
    ///
    /// # Errors
    ///
    /// When the file cannot be reached.
    fn open_linked(&self, name: &str) -> std::io::Result<(Box<dyn SourceReader>, u64)>;
}

/// The reader a package reads through: its file, or what a [`PackageSource`] opened.
pub(crate) enum Reader {
    /// A package or linked file on this disk.
    File(File),
    /// Anything else.
    Source(Box<dyn SourceReader>),
}

impl std::fmt::Debug for Reader {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::File(file) => formatter.debug_tuple("File").field(file).finish(),
            Self::Source(_) => formatter.write_str("Source"),
        }
    }
}

impl Read for Reader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::File(file) => file.read(buf),
            Self::Source(source) => source.read(buf),
        }
    }
}

impl Seek for Reader {
    fn seek(&mut self, from: SeekFrom) -> std::io::Result<u64> {
        match self {
            Self::File(file) => file.seek(from),
            Self::Source(source) => source.seek(from),
        }
    }

    fn stream_position(&mut self) -> std::io::Result<u64> {
        match self {
            Self::File(file) => file.stream_position(),
            Self::Source(source) => source.stream_position(),
        }
    }
}

/// One stretch of bytes a song is read from, for a cache that wants to hold all of it.
///
/// See [`crate::Package::song_parts`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SongPart {
    /// The entry's name in the package.
    pub name: String,
    /// Whether the bytes are a linked file rather than a stretch of the package file. A linked
    /// part is the whole of that file: its offset is 0, and its length the one the package
    /// recorded.
    pub linked: bool,
    /// Where the bytes start in the package file, or 0 for a linked file.
    pub offset: u64,
    /// How many bytes.
    pub len: u64,
    /// Whether this is the entry a decoder seeks into while the song plays: a video, or the audio
    /// of an MP3+G, UltraStar or LRC song. A MIDI file, a `.cdg` and a timeline are read whole.
    pub media: bool,
}
