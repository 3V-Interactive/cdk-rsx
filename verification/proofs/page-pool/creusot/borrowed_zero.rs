//! Actual fixed native receiver zero body, with an explicit standard fill leaf.
use super::*;
use super::super::super::borrowed_backing::BorrowedBacking;
use super::super::super as page_pool;

impl BorrowedBacking<'_> {
    #[erasure(<BorrowedBacking<'_> as Backing>::zero)]
    #[requires(PAGE_BYTES <= bytes.start && bytes.start <= bytes.end)]
    #[requires(bytes.end@ - PAGE_BYTES@ <= self.payload@.len())]
    #[ensures(self.base == (^self).base && self.pages == (^self).pages)]
    #[ensures(^(^self).payload == ^self.payload)]
    #[ensures((^self).payload@.len() == self.payload@.len())]
    #[ensures(forall<i> 0 <= i && i < self.payload@.len() ==> (^self).payload@[i] ==
        if bytes.start@ - PAGE_BYTES@ <= i && i < bytes.end@ - PAGE_BYTES@ { 0u8 }
        else { self.payload@[i] })]
    pub(super) unsafe fn cleared_payload(&mut self, bytes: core::ops::Range<usize>) {
        self.payload[bytes.start - page_pool::PAGE_BYTES .. bytes.end - page_pool::PAGE_BYTES].fill(0);
    }
}
