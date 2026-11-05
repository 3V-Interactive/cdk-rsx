// Actual complete resize guard/fast paths on one explicitly owned native page.
// No PageSource operation is assumed: either callback is an observable failure.
use super::*;

struct NoCalls {
    base: NonNull<u8>,
    count: usize,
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
    // The aligned allocator contract is a fixture premise. This assertion
    // checks only Kani's native pointer encoding, not host or VM alignment.
    assert!(raw.addr().is_multiple_of(PAGE * 2));
    NonNull::new(raw).unwrap()
}

pub fn direct_resize_fast<const B: usize, const P: usize>() {
    let base = owned_page();
    let pointer = base.as_ptr();
    let old_size = 37u32;
    let new_size = 99u32;
    let old_align = 64;
    let new_align = 128;
    let old = Layout::from_size_align(old_size as usize, old_align).unwrap();
    let new = Layout::from_size_align(new_size as usize, new_align).unwrap();
    let query: u16 = kani::any();
    kani::assume((query as u32) < old_size);
    let byte: u8 = kani::any();
    unsafe { pointer.add(query as usize).write(byte); }
    let mut source = NoCalls { base, count: 1, allocations: 0, releases: 0 };
    let mut heap = AllocatorHeap::<B, P>::empty();
    let result = unsafe { heap.resize_layout(&mut source, pointer, old, new) };
    assert!(result == pointer);
    // Model sanity under the aligned-input premise; pointer identity is the
    // checked resize result, not an independent physical-alignment theorem.
    assert!(result.addr().is_multiple_of(new_align));
    assert!(source.base == base && source.count == 1);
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
    kani::cover!(result == pointer && source.allocations == 0, "equal direct geometry changes logical size and alignment without allocation");
    // The fixture ends all local uses before deallocating its native object.
    // This is test-domain teardown, not an allocator release theorem.
    unsafe { std::alloc::dealloc(pointer, Layout::from_size_align(PAGE, PAGE * 2).unwrap()); }
}

pub fn invalid_resize<const B: usize, const P: usize>() {
    let base = owned_page();
    let pointer = base.as_ptr();
    let old = Layout::from_size_align(37, 64).unwrap();
    let size = usize::MAX;
    let query: u8 = kani::any();
    kani::assume(query < 37);
    let byte: u8 = kani::any();
    unsafe { pointer.add(query as usize).write(byte); }
    let mut source = NoCalls { base, count: 1, allocations: 0, releases: 0 };
    let mut heap = AllocatorHeap::<B, P>::empty();
    assert!(unsafe { heap.resize(&mut source, pointer, old, size) }.is_null());
    assert!(source.base == base && source.count == 1);
    assert!(source.allocations == 0 && source.releases == 0);
    assert!(unsafe { pointer.add(query as usize).read() } == byte);
    kani::cover!(size == usize::MAX, "invalid maximum resize keeps original bytes and source record");
    unsafe { std::alloc::dealloc(pointer, Layout::from_size_align(PAGE, PAGE * 2).unwrap()); }
}

pub fn fast_pointer_control() {
    let base = owned_page();
    let pointer = base.as_ptr();
    let mut source = NoCalls { base, count: 1, allocations: 0, releases: 0 };
    let mut heap = Heap::empty();
    let old = Layout::from_size_align(37, 64).unwrap();
    let new = Layout::from_size_align(99, 128).unwrap();
    let result = unsafe { heap.resize_layout(&mut source, pointer, old, new) };
    assert!(source.allocations == 0 && source.releases == 0);
    assert!(result.is_null(), "NEGATIVE_CONTROL_FACADE_FAST_POINTER_LOST");
}

struct FailingSource {
    base: NonNull<u8>, count: usize,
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
        panic!("failed direct replacement must not release its old run");
    }
}

pub fn failed_growth<const B: usize, const P: usize>() -> usize {
    let base = owned_page();
    let pointer = base.as_ptr();
    let old = Layout::from_size_align(37, PAGE).unwrap();
    let new = Layout::from_size_align(PAGE + 1, PAGE).unwrap();
    let query: u8 = kani::any();
    kani::assume(query < 37);
    let byte: u8 = kani::any();
    unsafe { pointer.add(query as usize).write(byte); }
    let mut source = FailingSource { base, count: 1, allocations: 0,
        releases: 0, requested_count: 0, requested_alignment: 0 };
    let mut heap = AllocatorHeap::<B, P>::empty();
    let result = unsafe { heap.resize_layout(&mut source, pointer, old, new) };
    assert!(result.is_null());
    assert!(source.allocations == 1 && source.releases == 0);
    assert!(source.requested_count == 2 && source.requested_alignment == 1);
    assert!(source.base == base && source.count == 1);
    assert!(unsafe { pointer.add(query as usize).read() } == byte);
    kani::cover!(source.allocations == 1 && source.releases == 0,
                 "actual failed replacement observes one attempt and zero releases");
    let attempts = source.allocations;
    unsafe { std::alloc::dealloc(pointer, Layout::from_size_align(PAGE, PAGE * 2).unwrap()); }
    attempts
}
