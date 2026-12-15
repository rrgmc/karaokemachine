//! Thin `.kmpkg` adapter over `sm-pkg`'s container, binding the `.kmpkg` magic bytes and
//! [`PackageFlags`].

use std::io::{Read, Seek, Write};

pub(crate) use sm_pkg::{CappedRead, ContainerError, Entry, Format, Method, read_capped};

use crate::PackageFlags;

/// Container format for `.kmpkg` packages (v1 bundled and v2 linked).
pub(crate) const FORMAT: Format = Format {
    magic: [b'K', b'M', b'P', b'K', b'G', 0x1a, 0x00, 0x00],
    footer_magic: *b"KMPKGEND",
    linked_flag: Some(PackageFlags::LINKED.bits()),
};

/// An open `.kmpkg` container.
#[derive(Debug)]
pub(crate) struct Container<R>(sm_pkg::Container<R>);

impl<R: Read + Seek> Container<R> {
    pub(crate) fn open(reader: R) -> Result<Self, ContainerError> {
        sm_pkg::Container::open(reader, FORMAT).map(Self)
    }

    pub(crate) fn flags(&self) -> PackageFlags {
        PackageFlags::from_bits(self.0.flags())
    }

    pub(crate) fn entry(&self, name: &str) -> Option<&Entry> {
        self.0.entry(name)
    }

    pub(crate) fn contains(&self, name: &str) -> bool {
        self.0.contains(name)
    }

    pub(crate) fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.0.entries()
    }

    pub(crate) fn read_entry(&mut self, entry: &Entry, limit: u64) -> Result<Vec<u8>, CappedRead> {
        self.0.read_entry(entry, limit)
    }

    pub(crate) fn verify(&mut self, entry: &Entry) -> Result<bool, ContainerError> {
        self.0.verify(entry)
    }

    pub(crate) fn reader_mut(&mut self) -> &mut R {
        self.0.reader_mut()
    }

    /// The reader the directory was read through, as a window over one stored entry.
    pub(crate) fn into_window(self, entry: &Entry) -> Result<sm_pkg::Window<R>, ContainerError> {
        self.0.into_window(entry)
    }
}

/// Writes a `.kmpkg` container entry by entry.
pub(crate) struct Writer<W: Write>(sm_pkg::Writer<W>);

impl<W: Write> Writer<W> {
    #[cfg(test)]
    pub(crate) fn new(writer: W) -> Result<Self, ContainerError> {
        Self::with_flags(writer, PackageFlags::NONE)
    }

    pub(crate) fn with_flags(writer: W, flags: PackageFlags) -> Result<Self, ContainerError> {
        sm_pkg::Writer::with_flags(writer, FORMAT, flags.bits()).map(Self)
    }

    pub(crate) fn write_entry(
        &mut self,
        name: &str,
        method: Method,
        bytes: &[u8],
    ) -> Result<(), ContainerError> {
        self.0.write_entry(name, method, bytes)
    }

    pub(crate) fn stream_entry(
        &mut self,
        name: &str,
        method: Method,
        source: &mut impl Read,
    ) -> Result<u64, ContainerError> {
        self.0.stream_entry(name, method, source)
    }

    pub(crate) fn link_entry(
        &mut self,
        name: &str,
        source: &mut impl Read,
    ) -> Result<u64, ContainerError> {
        self.0.link_entry(name, source)
    }

    pub(crate) fn raw_copy(
        &mut self,
        name: &str,
        source: &mut (impl Read + Seek),
        entry: &Entry,
    ) -> Result<(), ContainerError> {
        self.0.raw_copy(name, source, entry)
    }

    pub(crate) fn finish(self) -> Result<W, ContainerError> {
        self.0.finish()
    }
}
