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
    #[erasure(VecMemory::from_bytes)]
    #[ensures(result.bytes@ == bytes@ && !result.sparse)]
    fn from_bytes_root(bytes: Vec<u8>) -> Self {
        Self { bytes, sparse: false }
    }

    #[erasure(VecMemory::into_bytes)]
    #[ensures(result@ == self.bytes@)]
    fn into_bytes_root(self) -> Vec<u8> {
        self.bytes
    }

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
    #[requires(forall<bytes: &[u8]> bytes@.len() == len@ ==> f.precondition((bytes,)))]
    #[ensures(offset@ + len@ <= page_pool::ROOT_BYTES@ ==>
        exists<bytes: &[u8]> bytes@ == self.bytes@.subsequence(offset@, offset@ + len@)
            && f.postcondition_once((bytes,), result))]
    fn read_root<T>(&self, offset: u64, len: usize, f: impl FnOnce(&[u8]) -> Result<T>) -> Result<T> {
        f(&self.bytes[self.check_range_root(offset, len)?])
    }

    #[erasure(<VecMemory as Memory>::with_retained_bytes_mut)]
    #[requires(page_pool::PAGE_BYTES@ <= self.bytes@.len())]
    #[requires(self.bytes@.len() <= page_pool::MAX_PAGES@ * page_pool::PAGE_BYTES@)]
    #[requires(offset@ + len@ > self.bytes@.len() || offset@ + len@ <= page_pool::ROOT_BYTES@)]
    #[requires(forall<bytes: &mut [u8]> bytes@.len() == len@ ==> f.precondition((bytes,)))]
    #[ensures((^self).bytes@.len() == self.bytes@.len())]
    #[ensures((^self).sparse == self.sparse)]
    #[ensures(forall<i> 0 <= i && i < self.bytes@.len()
        && (i < offset@ || offset@ + len@ <= i) ==> (^self).bytes@[i] == self.bytes@[i])]
    #[ensures(offset@ + len@ <= page_pool::ROOT_BYTES@ ==>
        exists<bytes: &mut [u8]> bytes@ == self.bytes@.subsequence(offset@, offset@ + len@)
            && (^bytes)@ == (^self).bytes@.subsequence(offset@, offset@ + len@)
            && f.postcondition_once((bytes,), result))]
    fn write_root<T>(&mut self, offset: u64, len: usize, f: impl FnOnce(&mut [u8]) -> Result<T>) -> Result<T> {
        let range = self.check_range_root(offset, len)?;
        f(&mut self.bytes[range])
    }
}

#[requires(page_pool::PAGE_BYTES@ <= image.bytes@.len())]
#[requires(image.bytes@.len() <= page_pool::MAX_PAGES@ * page_pool::PAGE_BYTES@)]
fn root_range_cases(image: &VecMemory) {
    assert!(match image.check_range_root(0, 512) { Ok(r) => r.start == 0 && r.end == 512, _ => false });
    assert!(match image.check_range_root(512, 0) { Ok(r) => r.start == 512 && r.end == 512, _ => false });
    assert!(match image.check_range_root(u64::MAX, 1) { Err(_) => true, _ => false });
}

#[requires(page_pool::PAGE_BYTES@ <= image.bytes@.len())]
#[requires(image.bytes@.len() <= page_pool::MAX_PAGES@ * page_pool::PAGE_BYTES@)]
fn root_read_client(image: &VecMemory) {
    let value = image.read_root(7, 1, |window| Ok(window[0]));
    assert!(match value { Ok(value) => value == image.bytes[7], _ => false });
}

#[requires(page_pool::PAGE_BYTES@ <= image.bytes@.len())]
#[requires(image.bytes@.len() <= page_pool::MAX_PAGES@ * page_pool::PAGE_BYTES@)]
fn root_write_client(image: &mut VecMemory, value: u8, fail: bool) {
    let original = snapshot!(image.bytes@);
    let result = image.write_root(7, 1, |window| {
        window[0] = value;
        if fail { Err(Error::Capacity) } else { Ok(23usize) }
    });
    assert!(match result { Ok(number) => !fail && number == 23, Err(Error::Capacity) => fail, _ => false });
    assert!(image.bytes[7] == value);
    proof_assert!(forall<i> 0 <= i && i < original.len() && i != 7 ==> image.bytes@[i] == original[i]);
}

// Construct a valid public plain owner satisfying the one-page precondition,
// end the current borrow, then consume it back into the ultimate Vec owner.
// This establishes reachability without claiming a formatted sparse provider.
fn constructed_root_owner(value: u8, fail: bool) {
    let mut image = VecMemory::from_bytes_root(creusot_std::vec![0xa5u8; page_pool::PAGE_BYTES]);
    let original = snapshot!(image.bytes@);
    {
        let current = &mut image;
        let result = current.write_root(7, 1, |window| {
            window[0] = value;
            if fail { Err(Error::Capacity) } else { Ok(23usize) }
        });
        assert!(match result { Ok(number) => !fail && number == 23, Err(Error::Capacity) => fail, _ => false });
        assert!(current.bytes[7] == value);
    }
    let bytes = image.into_bytes_root();
    assert!(bytes.len() == page_pool::PAGE_BYTES);
    assert!(bytes[7] == value);
    proof_assert!(forall<i> 0 <= i && i < bytes@.len() && i != 7 ==> bytes@[i] == original[i]);
}
