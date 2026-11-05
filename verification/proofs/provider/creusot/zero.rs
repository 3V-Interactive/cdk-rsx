//! Actual VecBacking::zero, conditional on the explicit standard slice-fill
//! contract below. The algorithm is not replaced by a proof-side loop.
use super::*;
use creusot_std::prelude::*;


impl VecBacking<'_> {
    #[erasure(<VecBacking<'_> as page_pool::Backing>::zero)]
    #[requires(bytes.start <= bytes.end && bytes.end@ <= self.0@.len())]
    #[ensures(^(^self).0 == ^self.0)]
    #[ensures((^self).0@.len() == self.0@.len())]
    #[ensures(forall<i> 0 <= i && i < self.0@.len() ==> (^self).0@[i] ==
        if bytes.start@ <= i && i < bytes.end@ { 0u8 } else { self.0@[i] })]
    pub unsafe fn zero_proof(&mut self, bytes: core::ops::Range<usize>) {
        self.0[bytes].fill(0);
    }
}

pub fn dirty_reuse_zero_witness() {
    let mut bytes = creusot_std::vec![0xa5u8; page_pool::PAGE_BYTES * 3];
    {
        let mut backing = VecBacking(&mut bytes);
        unsafe { backing.zero_proof(page_pool::PAGE_BYTES..page_pool::PAGE_BYTES * 2); }
    }
    assert!(bytes[0] == 0xa5u8);
    assert!(bytes[page_pool::PAGE_BYTES] == 0u8);
    assert!(bytes[page_pool::PAGE_BYTES * 2 - 1] == 0u8);
    assert!(bytes[page_pool::PAGE_BYTES * 2] == 0xa5u8);
}

pub fn empty_zero_witness() {
    let mut bytes = creusot_std::vec![0x3cu8; 4];
    {
        let mut backing = VecBacking(&mut bytes);
        unsafe { backing.zero_proof(2..2); }
    }
    assert!(bytes[0] == 0x3cu8 && bytes[2] == 0x3cu8 && bytes[3] == 0x3cu8);
}
