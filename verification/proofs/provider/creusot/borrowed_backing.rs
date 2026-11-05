//! Proof-side fixed, borrowed native image. Not an SDK provider replacement.
//! Its constructor holds the original exclusive byte loan throughout Pool use.
pub(super) struct BorrowedBacking<'a> {
    pub(super) base: *mut u8,
    pub(super) pages: usize,
    pub(super) payload: &'a mut [u8],
}

unsafe impl super::Backing for BorrowedBacking<'_> {
    #[creusot_std::prelude::trusted]
    fn control_ptr(&self) -> *mut u8 { self.base }
    #[creusot_std::prelude::trusted]
    fn pages(&self) -> usize { self.pages }
    #[creusot_std::prelude::trusted]
    fn grow_to(&mut self, pages: usize) -> bool { pages <= self.pages }
    #[creusot_std::prelude::trusted]
    unsafe fn zero(&mut self, bytes: core::ops::Range<usize>) {
        self.payload[bytes.start - super::PAGE_BYTES .. bytes.end - super::PAGE_BYTES].fill(0);
    }
}
