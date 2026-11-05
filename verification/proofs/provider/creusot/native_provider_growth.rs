//! Actual VecBacking::grow_to nonallocating paths, for arbitrary Vec contents.
//! Allocating growth and relocation are deliberately not admitted by this contract.
use super::*;
use creusot_std::prelude::*;

impl VecBacking<'_> {
    #[erasure(<VecBacking<'_> as page_pool::Backing>::grow_to)]
    #[requires(pages@ * page_pool::PAGE_BYTES@ > usize::MAX@
        || pages@ * page_pool::PAGE_BYTES@ <= self.0@.len())]
    #[ensures(^(^self).0 == ^self.0)]
    #[ensures((^self).0@ == self.0@)]
    #[ensures(result == (pages@ * page_pool::PAGE_BYTES@ <= usize::MAX@))]
    pub fn grow_to_proof(&mut self, pages: usize) -> bool {
        let Some(len) = pages.checked_mul(page_pool::PAGE_BYTES) else {
            return false;
        };
        if len > self.0.len() {
            if self.0.try_reserve_exact(len - self.0.len()).is_err() {
                return false;
            }
            self.0.resize(len, 0);
        }
        true
    }
}

pub fn empty_no_growth_witness() {
    let mut bytes = Vec::<u8>::new();
    {
        let mut backing = VecBacking(&mut bytes);
        assert!(backing.grow_to_proof(0));
    }
    assert!(bytes.len() == 0);
}

pub fn sufficient_capacity_witness() {
    let mut bytes = creusot_std::vec![0xa5u8; page_pool::PAGE_BYTES * 2];
    {
        let mut backing = VecBacking(&mut bytes);
        assert!(backing.grow_to_proof(1));
        assert!(backing.grow_to_proof(2));
    }
    assert!(bytes.len() == page_pool::PAGE_BYTES * 2);
    assert!(bytes[0] == 0xa5u8);
    assert!(bytes[page_pool::PAGE_BYTES * 2 - 1] == 0xa5u8);
}

pub fn overflow_rejection_witness() {
    let mut bytes = creusot_std::vec![0x3cu8; 4];
    {
        let mut backing = VecBacking(&mut bytes);
        assert!(!backing.grow_to_proof(usize::MAX));
    }
    assert!(bytes.len() == 4);
    assert!(bytes[0] == 0x3cu8 && bytes[3] == 0x3cu8);
}

pub fn partial_image_frame_witness() {
    let mut bytes = creusot_std::vec![0x7bu8; page_pool::PAGE_BYTES + 1];
    {
        let mut backing = VecBacking(&mut bytes);
        assert!(backing.grow_to_proof(1));
    }
    assert!(bytes.len() == page_pool::PAGE_BYTES + 1);
    assert!(bytes[page_pool::PAGE_BYTES] == 0x7bu8);
}
