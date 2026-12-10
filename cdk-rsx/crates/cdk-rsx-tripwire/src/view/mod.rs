use crate::{Error, Source, SourceWindow};
use alloc::{alloc::Allocator, vec::Vec};
use core::{fmt, mem::MaybeUninit, ops::Range, str};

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

    /// Carry this exact frame on the original source, without borrowing self.
    pub fn window(&self) -> SourceWindow<'message> {
        SourceWindow {
            source: self.source,
            start: self.start,
            length: self.length,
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

    /// Borrow this exact range when the source exposes native backing bytes.
    /// Current arguments and default custom sources return `None` without
    /// fetching data. The result keeps this request's source lifetime.
    pub fn as_slice(&self) -> Option<&'message [u8]> {
        let bytes = self.source.borrow_range(self.start, self.length)?;
        (bytes.len() == self.length).then_some(bytes)
    }

    /// Select a field-relative child view without copying or allocating.
    ///
    /// The child keeps this source, lifetime and declared maximum. Its range
    /// must be ordered and contained in this view; an empty range at the end is
    /// valid. Fetching or owning the selected bytes remains an explicit read.
    pub fn slice(&self, range: Range<usize>) -> Result<Self, Error> {
        let length = range.end.checked_sub(range.start).ok_or(Error::Bounds)?;
        if range.end > self.length {
            return Err(Error::Bounds);
        }
        let start = self.start.checked_add(range.start).ok_or(Error::Bounds)?;
        Ok(Self::new(self.source, start, length))
    }

    /// Copy the complete field into reusable caller storage.
    /// A short buffer fails before copying; only `Ok` returns a valid slice.
    pub fn read_into<'output>(&self, storage: &'output mut [u8]) -> Result<&'output [u8], Error> {
        self.read_range_into(0..self.length, storage)
    }

    /// Copy the complete field into an owned buffer using the chosen allocator.
    ///
    /// The field is copied directly into its final allocation; there is no
    /// intermediate payload buffer. IC and [`crate::SliceSource`] reads initialize
    /// the final storage directly, without a preceding zeroing pass. Other
    /// sources may use [`Source::copy_range_uninit`]'s zero-initializing default.
    /// Allocation failure returns [`Error::Allocation`], and a failed source copy
    /// drops the unpublished buffer. A source returning a different initialized
    /// span is rejected with [`Error::Source`]. The returned bytes do not borrow
    /// this request or its source.
    ///
    /// A retained allocator can select the final persistent allocation without
    /// making Tripwire depend on a storage engine. Text owners can separately
    /// validate these bytes with their own UTF-8 constructor.
    pub fn read_in<A: Allocator>(&self, allocator: A) -> Result<Vec<u8, A>, Error> {
        let mut bytes = Vec::new_in(allocator);
        bytes
            .try_reserve_exact(self.length)
            .map_err(|_| Error::Allocation)?;
        if self.length == 0 {
            return Ok(bytes);
        }
        {
            let destination = &mut bytes.spare_capacity_mut()[..self.length];
            let expected_pointer = destination.as_mut_ptr().cast::<u8>();
            let initialized = self.source.copy_range_uninit(self.start, destination)?;
            // A safe Source implementation can return a foreign or short slice.
            // Its initialized reference proves only the span actually returned.
            if initialized.as_mut_ptr() != expected_pointer || initialized.len() != self.length {
                return Err(Error::Source);
            }
        }
        // SAFETY: the returned initialized u8 slice covered exactly the requested
        // spare-capacity prefix. Its borrow ended above; no partial or foreign
        // span can publish Vec elements. On error or panic, length remains zero.
        unsafe { bytes.set_len(self.length) };
        Ok(bytes)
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

/// A selected byte field can itself supply a nested, field-relative message.
/// Opening that message copies only its fixed area; payload reads remain
/// explicit and use this field's already validated bounds.
impl<const MAX: usize> Source for BytesView<'_, MAX> {
    fn len(&self) -> usize {
        self.length
    }

    fn copy_range(&self, offset: usize, destination: &mut [u8]) -> Result<(), Error> {
        let end = offset.checked_add(destination.len()).ok_or(Error::Bounds)?;
        self.read_range_into(offset..end, destination).map(|_| ())
    }

    fn copy_range_uninit<'destination>(
        &self,
        offset: usize,
        destination: &'destination mut [MaybeUninit<u8>],
    ) -> Result<&'destination mut [u8], Error> {
        let end = offset.checked_add(destination.len()).ok_or(Error::Bounds)?;
        if end > self.length {
            return Err(Error::Bounds);
        }
        if destination.is_empty() {
            return Ok(destination.write_copy_of_slice(&[]));
        }
        let start = self.start.checked_add(offset).ok_or(Error::Bounds)?;
        self.source.copy_range_uninit(start, destination)
    }

    fn borrow_range(&self, offset: usize, length: usize) -> Option<&[u8]> {
        let end = offset.checked_add(length)?;
        if end > self.length {
            return None;
        }
        let start = self.start.checked_add(offset)?;
        let bytes = self.source.borrow_range(start, length)?;
        (bytes.len() == length).then_some(bytes)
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

    /// Borrow this text range without copying when the source exposes native
    /// backing bytes, validating UTF-8 before returning.
    /// Current IC arguments and default custom sources return `Ok(None)`.
    pub fn as_str(&self) -> Result<Option<&'message str>, Error> {
        match self.bytes.as_slice() {
            Some(bytes) => str::from_utf8(bytes).map(Some).map_err(|_| Error::Utf8),
            None => Ok(None),
        }
    }

    /// Fetch and validate the complete field as UTF-8 into an owned buffer
    /// allocated with the chosen allocator.
    pub fn read_in<A>(&self, allocator: A) -> Result<Vec<u8, A>, Error>
    where
        A: Allocator,
    {
        let bytes = self.bytes.read_in(allocator)?;
        str::from_utf8(&bytes).map_err(|_| Error::Utf8)?;
        Ok(bytes)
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
