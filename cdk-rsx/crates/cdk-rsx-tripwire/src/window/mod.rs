use crate::{Error, Source};
use core::{fmt, mem::MaybeUninit, ops::Range};

/// An exact frame on its original immutable source, carried by value.
///
/// Slicing keeps the original source lifetime. A child does not borrow a local
/// adapter or its parent's fixed-header buffer. The window owns no payload.
#[derive(Clone, Copy)]
pub struct SourceWindow<'message> {
    pub(crate) source: &'message dyn Source,
    pub(crate) start: usize,
    pub(crate) length: usize,
}

impl<'message> SourceWindow<'message> {
    /// Select the complete source without fetching bytes.
    #[inline]
    pub fn from_source(source: &'message dyn Source) -> Self {
        Self {
            source,
            start: 0,
            length: source.len(),
        }
    }

    /// Select one exact source-relative range, checking it before any copy.
    pub fn new(source: &'message dyn Source, range: Range<usize>) -> Result<Self, Error> {
        let length = range.end.checked_sub(range.start).ok_or(Error::Bounds)?;
        if range.end > source.len() {
            return Err(Error::Bounds);
        }
        Ok(Self {
            source,
            start: range.start,
            length,
        })
    }

    pub fn len(&self) -> usize {
        self.length
    }
    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// Select an exact window-relative subframe, without copying.
    pub fn slice(&self, range: Range<usize>) -> Result<Self, Error> {
        let length = range.end.checked_sub(range.start).ok_or(Error::Bounds)?;
        if range.end > self.length {
            return Err(Error::Bounds);
        }
        let start = self.start.checked_add(range.start).ok_or(Error::Bounds)?;
        Ok(Self {
            source: self.source,
            start,
            length,
        })
    }

    #[inline]
    fn absolute(&self, offset: usize, length: usize) -> Result<usize, Error> {
        let end = offset.checked_add(length).ok_or(Error::Bounds)?;
        if end > self.length {
            return Err(Error::Bounds);
        }
        self.start.checked_add(offset).ok_or(Error::Bounds)
    }

    #[inline]
    pub fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
        let start = self.absolute(offset, output.len())?;
        if !output.is_empty() {
            self.source.copy_range(start, output)?;
        }
        Ok(())
    }

    pub fn copy_range_uninit<'output>(
        &self,
        offset: usize,
        output: &'output mut [MaybeUninit<u8>],
    ) -> Result<&'output mut [u8], Error> {
        let start = self.absolute(offset, output.len())?;
        if output.is_empty() {
            return Ok(output.write_copy_of_slice(&[]));
        }
        self.source.copy_range_uninit(start, output)
    }

    pub fn borrow_range(&self, offset: usize, length: usize) -> Option<&'message [u8]> {
        let start = self.absolute(offset, length).ok()?;
        let bytes = self.source.borrow_range(start, length)?;
        (bytes.len() == length).then_some(bytes)
    }
}

impl Source for SourceWindow<'_> {
    fn len(&self) -> usize {
        self.length
    }
    fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
        Self::copy_range(self, offset, output)
    }
    fn copy_range_uninit<'output>(
        &self,
        offset: usize,
        output: &'output mut [MaybeUninit<u8>],
    ) -> Result<&'output mut [u8], Error> {
        Self::copy_range_uninit(self, offset, output)
    }
    fn borrow_range(&self, offset: usize, length: usize) -> Option<&[u8]> {
        Self::borrow_range(self, offset, length)
    }
}

impl fmt::Debug for SourceWindow<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SourceWindow")
            .field("start", &self.start)
            .field("length", &self.length)
            .finish()
    }
}
