// A checked PageSource collector. Actual physical permissions are transferred
// by its erasure-checked annotation; no return contract is trusted.
struct ReturnSource { base: *mut u8, live: bool, releases: u8, returned_base: *mut u8, returned_count: usize }
unsafe impl PageSource for ReturnSource {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> { None }
    unsafe fn release_pages(&mut self, base: NonNull<u8>, count: usize) {
        assert!(self.live && self.releases == 0);
        assert!(base.as_ptr() == self.base && count == 1);
        self.live = false;
        self.releases += 1;
        self.returned_base = base.as_ptr();
        self.returned_count = count;
    }
}
