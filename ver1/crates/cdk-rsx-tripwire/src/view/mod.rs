use crate::{Error, Source};
use core::{fmt, ops::Range, str};

/// A validated byte range in the original message, without copied payload data.
#[derive(Clone, Copy)]
pub struct BytesView<'message, const MAX: usize> {
    source: &'message dyn Source,
    start: usize,
    length: usize,
}

impl<'message, const MAX: usize> BytesView<'message, MAX> {
    pub(crate) fn new(source: &'message dyn Source, start: usize, length: usize) -> Self {
        Self {
            source,
            start,
            length,
        }
    }

    /// Selected field length in bytes, with no source copy.
    pub fn len(&self) -> usize {
        self.length
    }

    /// Whether the selected field contains no bytes.
    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// Copy the complete field into reusable caller storage.
    /// A short buffer fails before copying; only `Ok` returns a valid slice.
    pub fn read_into<'output>(&self, storage: &'output mut [u8]) -> Result<&'output [u8], Error> {
        self.read_range_into(0..self.length, storage)
    }

    /// Copy exactly one field-relative byte range into caller storage.
    /// No bytes outside this range are fetched or validated.
    pub fn read_range_into<'output>(
        &self,
        range: Range<usize>,
        storage: &'output mut [u8],
    ) -> Result<&'output [u8], Error> {
        let count = range.end.checked_sub(range.start).ok_or(Error::Bounds)?;
        if range.end > self.length {
            return Err(Error::Bounds);
        }
        let output = storage.get_mut(..count).ok_or(Error::BufferTooSmall)?;
        if count != 0 {
            let offset = self.start.checked_add(range.start).ok_or(Error::Bounds)?;
            self.source.copy_range(offset, output)?;
        }
        Ok(output)
    }

    /// Fetch at most one scratch buffer of data starting at a field byte offset.
    /// Returns an empty slice at the end; a larger offset is rejected.
    pub fn read_chunk_into<'output>(
        &self,
        offset: usize,
        storage: &'output mut [u8],
    ) -> Result<&'output [u8], Error> {
        let remaining = self.length.checked_sub(offset).ok_or(Error::Bounds)?;
        let count = remaining.min(storage.len());
        self.read_range_into(offset..offset + count, storage)
    }
}

impl<const MAX: usize> fmt::Debug for BytesView<'_, MAX> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("BytesView")
            .field("start", &self.start)
            .field("length", &self.length)
            .field("maximum", &MAX)
            .finish()
    }
}

/// A bounded text range whose bytes and UTF-8 are checked when fetched.
#[derive(Clone, Copy, Debug)]
pub struct TextView<'message, const MAX: usize> {
    bytes: BytesView<'message, MAX>,
}

impl<'message, const MAX: usize> TextView<'message, MAX> {
    pub(crate) fn new(bytes: BytesView<'message, MAX>) -> Self {
        Self { bytes }
    }

    /// Selected text length in bytes, without fetching or validating UTF-8.
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// Whether the selected text contains no bytes.
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Fetch and validate the complete field as UTF-8 in caller storage.
    pub fn read_into<'output>(&self, storage: &'output mut [u8]) -> Result<&'output str, Error> {
        str::from_utf8(self.bytes.read_into(storage)?).map_err(|_| Error::Utf8)
    }

    /// Fetch one field-relative byte range and validate those bytes as UTF-8.
    /// Splitting a code point returns [`Error::Utf8`]; other ranges stay unread.
    pub fn read_range_into<'output>(
        &self,
        range: Range<usize>,
        storage: &'output mut [u8],
    ) -> Result<&'output str, Error> {
        str::from_utf8(self.bytes.read_range_into(range, storage)?).map_err(|_| Error::Utf8)
    }
}
