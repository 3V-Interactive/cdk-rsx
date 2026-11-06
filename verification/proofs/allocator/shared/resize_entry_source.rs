// Fixed native provider fixture; physical runs are supplied by its caller.
// It caches returned storage and poisons it immediately, as PageSource permits.
struct ResizeSource {
    old_base: *mut u8,
    new_base: *mut u8,
    old_count: usize,
    new_count: usize,
    old_live: bool,
    new_live: bool,
    allocations: usize,
    calls: usize,
    refuse: bool,
    releases: usize,
    released_base: *mut u8,
    released_count: usize,
}
unsafe impl PageSource for ResizeSource {
    unsafe fn allocate_pages(&mut self, count: usize, alignment_pages: usize) -> Option<NonNull<u8>> {
        self.calls += 1;
        assert!(alignment_pages == 1);
        if self.allocations != 0 && self.refuse {
            return None;
        }
        let pointer = if self.allocations == 0 {
            assert!(count == self.old_count && !self.old_live);
            self.old_live = true;
            self.old_base
        } else {
            assert!(self.allocations == 1 && self.old_live && !self.new_live && count == self.new_count);
            self.new_live = true;
            self.new_base
        };
        self.allocations += 1;
        NonNull::new(pointer)
    }
    unsafe fn release_pages(&mut self, base: NonNull<u8>, count: usize) {
        assert!(self.old_live && self.new_live && self.releases == 0);
        assert!(base.as_ptr() == self.old_base && count == self.old_count);
        self.old_live = false;
        self.releases += 1;
        self.released_base = base.as_ptr();
        self.released_count = count;
        unsafe { ptr::write_bytes(self.old_base, 0xd9, self.old_count * PAGE); }
    }
}
