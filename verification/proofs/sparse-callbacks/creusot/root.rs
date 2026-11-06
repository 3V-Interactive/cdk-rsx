//! Named fallback: unchanged root/extent guard paths, without provider reads.
//! This deliberately exports no Store-page or metadata-token admission.
use super::*;
use creusot_std::prelude::*;

impl VecBounds {
    #[erasure(<VecBounds as RetainedBounds>::contains)]
    #[requires(1usize <= self.pages && self.pages <= page_pool::MAX_PAGES)]
    #[requires(bytes.end <= page_pool::ROOT_BYTES)]
    #[ensures(result == (bytes.start <= bytes.end))]
    fn contains_root(&self, bytes: core::ops::Range<usize>) -> bool {
        if bytes.start > bytes.end || bytes.end > self.pages * page_pool::PAGE_BYTES {
            return false;
        }
        if bytes.end <= page_pool::ROOT_BYTES {
            return true;
        }
        if bytes.start < page_pool::PAGE_BYTES {
            return false;
        }
        if self.pages > page_pool::MAX_PAGES || self.pool().committed_pages() != self.pages {
            return false;
        }
        let end_page = bytes.end.div_ceil(page_pool::PAGE_BYTES);
        self.pool().contains(
            page_pool::Owner::Store,
            bytes.start / page_pool::PAGE_BYTES..end_page,
        )
    }
}

impl VecMemory {
    #[erasure(VecMemory::bounds)]
    #[ensures(result.pages@ == self.bytes@.len() / page_pool::PAGE_BYTES@)]
    fn bounds_root(&self) -> VecBounds {
        VecBounds {
            pointer: self.bytes.as_ptr().cast_mut(),
            pages: self.bytes.len() / page_pool::PAGE_BYTES,
        }
    }

    #[erasure(VecMemory::check_range)]
    #[requires(page_pool::PAGE_BYTES@ <= self.bytes@.len())]
    #[requires(self.bytes@.len() <= page_pool::MAX_PAGES@ * page_pool::PAGE_BYTES@)]
    #[requires(offset@ + len@ > self.bytes@.len() || offset@ + len@ <= page_pool::ROOT_BYTES@)]
    #[ensures(match result {
        Ok(range) => range.start@ == offset@ && range.end@ == offset@ + len@
            && range.end@ <= self.bytes@.len(),
        Err(_) => offset@ + len@ > self.bytes@.len(),
    })]
    fn check_range_root(&self, offset: u64, len: usize) -> Result<core::ops::Range<usize>> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(len).ok_or(Error::Bounds)?;
        if end > self.bytes.len() || (self.sparse && !self.bounds_root().contains_root(start..end)) {
            return Err(Error::Bounds);
        }
        Ok(start..end)
    }

    #[erasure(<VecMemory as Memory>::with_retained_bytes)]
    #[requires(page_pool::PAGE_BYTES@ <= self.bytes@.len())]
    #[requires(self.bytes@.len() <= page_pool::MAX_PAGES@ * page_pool::PAGE_BYTES@)]
    #[requires(offset@ + len@ > self.bytes@.len() || offset@ + len@ <= page_pool::ROOT_BYTES@)]
    #[requires(forall<bytes: &[u8]> f.precondition((bytes,)))]
    fn read_root<T>(&self, offset: u64, len: usize, f: impl FnOnce(&[u8]) -> Result<T>) -> Result<T> {
        f(&self.bytes[self.check_range_root(offset, len)?])
    }

    #[erasure(<VecMemory as Memory>::with_retained_bytes_mut)]
    #[requires(page_pool::PAGE_BYTES@ <= self.bytes@.len())]
    #[requires(self.bytes@.len() <= page_pool::MAX_PAGES@ * page_pool::PAGE_BYTES@)]
    #[requires(offset@ + len@ > self.bytes@.len() || offset@ + len@ <= page_pool::ROOT_BYTES@)]
    #[requires(forall<bytes: &mut [u8]> f.precondition((bytes,)))]
    fn write_root<T>(&mut self, offset: u64, len: usize, f: impl FnOnce(&mut [u8]) -> Result<T>) -> Result<T> {
        let range = self.check_range_root(offset, len)?;
        f(&mut self.bytes[range])
    }
}
