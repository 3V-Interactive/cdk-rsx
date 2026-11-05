// Actual complete resize guard/fast paths on one explicitly owned native page.
// No PageSource operation is assumed: either callback is an observable failure.
use super::*;

struct NoCalls {
    base: NonNull<u8>,
    count: usize,
    live: bool,
    allocations: usize,
    releases: usize,
}
unsafe impl PageSource for NoCalls {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> {
        self.allocations += 1;
        panic!("checked fast resize must not allocate pages");
    }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        self.releases += 1;
        panic!("checked fast resize must not release pages");
    }
}

fn owned_page() -> NonNull<u8> {
    let layout = Layout::from_size_align(PAGE, PAGE * 2).unwrap();
    let raw = unsafe { std::alloc::alloc(layout) };
    assert!(!raw.is_null());
    assert!(raw.addr().is_multiple_of(PAGE * 2));
    NonNull::new(raw).unwrap()
}

pub fn direct_resize_fast<const B: usize, const P: usize>() {
    let base = owned_page();
    let pointer = base.as_ptr();
    let old_size: u32 = kani::any();
    let new_size: u32 = kani::any();
    kani::assume(old_size > 0 && old_size as usize <= PAGE && new_size as usize <= PAGE);
    let over_aligned: bool = kani::any();
    let old_align = if over_aligned { PAGE * 2 } else { 64 };
    let new_align = if over_aligned { PAGE * 2 } else { 128 };
    let old = Layout::from_size_align(old_size as usize, old_align).unwrap();
    let new = Layout::from_size_align(new_size as usize, new_align).unwrap();
    let query: u16 = kani::any();
    kani::assume((query as u32) < old_size);
    let byte: u8 = kani::any();
    unsafe { pointer.add(query as usize).write(byte); }
    let mut source = NoCalls { base, count: 1, live: true, allocations: 0, releases: 0 };
    let mut heap = AllocatorHeap::<B, P>::empty();
    let result = unsafe { heap.resize_layout(&mut source, pointer, old, new) };
    assert!(result == pointer);
    assert!(result.addr().is_multiple_of(new_align));
    assert!(source.base == base && source.count == 1 && source.live);
    assert!(source.allocations == 0 && source.releases == 0);
    assert!(unsafe { pointer.add(query as usize).read() } == byte);
    let domain: u8 = kani::any();
    let class: u8 = kani::any();
    let band: u8 = kani::any();
    let order: u8 = kani::any();
    kani::assume((domain as usize) < B && (class as usize) < CLASSES);
    kani::assume((band as usize) < P && (order as usize) < ORDERS);
    assert!(heap.partial[domain as usize][class as usize].is_null());
    assert!(heap.pages[band as usize][order as usize].is_null());
    kani::cover!(!over_aligned && old_size != new_size, "direct geometry fast path permits changed size and alignment");
    kani::cover!(over_aligned && old_size != new_size, "over-page alignment fast path has an actual native owner");
    kani::cover!(old_size as usize == PAGE && new_size == 0, "one-page direct capacity can shrink to zero logical bytes");
    kani::cover!(old_size == 1 && new_size as usize == PAGE, "one-page direct capacity can grow logical size without allocation");
    // The fixture ends all local uses before deallocating its native object.
    // This is test-domain teardown, not an allocator release theorem.
    unsafe { std::alloc::dealloc(pointer, Layout::from_size_align(PAGE, PAGE * 2).unwrap()); }
}

pub fn invalid_resize<const B: usize, const P: usize>() {
    let base = owned_page();
    let pointer = base.as_ptr();
    let old = Layout::from_size_align(37, 64).unwrap();
    let size: usize = kani::any();
    kani::assume(size > isize::MAX as usize - 63);
    let query: u8 = kani::any();
    kani::assume(query < 37);
    let byte: u8 = kani::any();
    unsafe { pointer.add(query as usize).write(byte); }
    let mut source = NoCalls { base, count: 1, live: true, allocations: 0, releases: 0 };
    let mut heap = AllocatorHeap::<B, P>::empty();
    assert!(unsafe { heap.resize(&mut source, pointer, old, size) }.is_null());
    assert!(source.base == base && source.count == 1 && source.live);
    assert!(source.allocations == 0 && source.releases == 0);
    assert!(unsafe { pointer.add(query as usize).read() } == byte);
    kani::cover!(size == usize::MAX, "invalid maximum resize keeps original bytes and ownership");
    unsafe { std::alloc::dealloc(pointer, Layout::from_size_align(PAGE, PAGE * 2).unwrap()); }
}

pub fn failure_release_control() {
    let base = owned_page();
    let pointer = base.as_ptr();
    let old = Layout::from_size_align(37, 64).unwrap();
    let mut source = NoCalls { base, count: 1, live: true, allocations: 0, releases: 0 };
    let mut heap = Heap::empty();
    assert!(unsafe { heap.resize(&mut source, pointer, old, usize::MAX) }.is_null());
    assert!(source.allocations == 0 && source.releases == 0);
    assert!(!source.live, "NEGATIVE_CONTROL_FACADE_FAILURE_RELEASED_OLD");
}

pub fn fast_pointer_control() {
    let base = owned_page();
    let pointer = base.as_ptr();
    let mut source = NoCalls { base, count: 1, live: true, allocations: 0, releases: 0 };
    let mut heap = Heap::empty();
    let old = Layout::from_size_align(37, 64).unwrap();
    let new = Layout::from_size_align(99, 128).unwrap();
    let result = unsafe { heap.resize_layout(&mut source, pointer, old, new) };
    assert!(source.allocations == 0 && source.releases == 0 && source.live);
    assert!(result.is_null(), "NEGATIVE_CONTROL_FACADE_FAST_POINTER_LOST");
}

struct FailingSource {
    base: NonNull<u8>, count: usize, live: bool,
    allocations: usize, releases: usize, requested_count: usize, requested_alignment: usize,
}
unsafe impl PageSource for FailingSource {
    unsafe fn allocate_pages(&mut self, count: usize, alignment: usize) -> Option<NonNull<u8>> {
        self.allocations += 1;
        self.requested_count = count;
        self.requested_alignment = alignment;
        None
    }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        self.releases += 1;
        panic!("failed direct replacement must not release its live old run");
    }
}

pub fn failed_growth<const B: usize, const P: usize>() -> bool {
    let base = owned_page();
    let pointer = base.as_ptr();
    let old = Layout::from_size_align(37, PAGE).unwrap();
    let new = Layout::from_size_align(PAGE + 1, PAGE).unwrap();
    let query: u8 = kani::any();
    kani::assume(query < 37);
    let byte: u8 = kani::any();
    unsafe { pointer.add(query as usize).write(byte); }
    let mut source = FailingSource { base, count: 1, live: true, allocations: 0,
        releases: 0, requested_count: 0, requested_alignment: 0 };
    let mut heap = AllocatorHeap::<B, P>::empty();
    let result = unsafe { heap.resize_layout(&mut source, pointer, old, new) };
    assert!(result.is_null());
    assert!(source.allocations == 1 && source.releases == 0);
    assert!(source.requested_count == 2 && source.requested_alignment == 1);
    assert!(source.base == base && source.count == 1 && source.live);
    assert!(unsafe { pointer.add(query as usize).read() } == byte);
    kani::cover!(source.allocations == 1 && source.live, "actual two-page replacement failure preserves the one-page owner");
    unsafe { std::alloc::dealloc(pointer, Layout::from_size_align(PAGE, PAGE * 2).unwrap()); }
    source.live
}
