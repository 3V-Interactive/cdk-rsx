// A provider fixture owning two fresh native objects; no allocator operation
// is replaced. Base alignment and bounded object extents are admitted inputs.
use super::*;

struct DirectSource {
    initial: NonNull<u8>,
    initial_bytes: usize,
    initial_count: usize,
    initial_alignment: usize,
    replacement: NonNull<u8>,
    replacement_bytes: usize,
    replacement_count: usize,
    replacement_alignment: usize,
    allow_replacement: bool,
    old_live: bool,
    replacement_live: bool,
    allocations: usize,
    releases: usize,
}

unsafe impl PageSource for DirectSource {
    unsafe fn allocate_pages(&mut self, count: usize, alignment: usize) -> Option<NonNull<u8>> {
        request_geometry(count, alignment);
        self.allocations += 1;
        if self.allocations == 1 {
            initial_grant(self, count, alignment);
            self.old_live = true;
            Some(self.initial)
        } else {
            replacement_attempt(self, count, alignment);
            if self.allow_replacement {
                replacement_grant(self, count, alignment);
                self.replacement_live = true;
                Some(self.replacement)
            } else {
                None
            }
        }
    }

    unsafe fn release_pages(&mut self, base: NonNull<u8>, count: usize) {
        exact_release(self, base, count);
        self.old_live = false;
        self.releases += 1;
    }
}

fn request_geometry(count: usize, alignment: usize) {
    assert!(count > 0 && alignment.is_power_of_two());
}
fn initial_grant(source: &DirectSource, count: usize, alignment: usize) {
    assert!(source.allocations == 1 && !source.old_live);
    assert!(count == source.initial_count && alignment == source.initial_alignment);
    assert!(count * PAGE == source.initial_bytes);
    assert!(source.initial.as_ptr().addr().is_multiple_of(alignment * PAGE));
}
fn replacement_attempt(source: &DirectSource, count: usize, alignment: usize) {
    assert!(source.allocations == 2 && source.old_live && !source.replacement_live);
    assert!(count == source.replacement_count && alignment == source.replacement_alignment);
}
fn replacement_grant(source: &DirectSource, count: usize, alignment: usize) {
    assert!(count * PAGE == source.replacement_bytes);
    assert!(source.replacement != source.initial);
    assert!(source.replacement.as_ptr().addr().is_multiple_of(alignment * PAGE));
}
fn exact_release(source: &DirectSource, base: NonNull<u8>, count: usize) {
    assert!(source.old_live && source.replacement_live && source.releases == 0);
    assert!(base == source.initial && count == source.initial_count);
}

pub fn direct_resize<const B: usize, const P: usize>() {
    let old_bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    let new_bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(old_bytes.len() <= u32::MAX as usize);
    kani::assume(new_bytes.len() > 0 && new_bytes.len() <= u32::MAX as usize);
    let old_size: usize = kani::any();
    let new_size: usize = kani::any();
    let old_large_alignment: bool = kani::any();
    let new_large_alignment: bool = kani::any();
    let old_align = if old_large_alignment { 131_072 } else { 64 };
    let new_align = if new_large_alignment { 131_072 } else { 64 };
    kani::assume(old_size <= isize::MAX as usize - old_align + 1);
    kani::assume(new_size <= isize::MAX as usize - new_align + 1);
    let old = Layout::from_size_align(old_size, old_align).unwrap();
    let new = Layout::from_size_align(new_size, new_align).unwrap();
    let old_extent = ((old_size.max(1) as u128 + 65_535) / 65_536) * 65_536;
    let new_extent = ((new_size.max(1) as u128 + 65_535) / 65_536) * 65_536;
    kani::assume(old_bytes.len() as u128 == old_extent);
    let new_geometry = new_extent <= isize::MAX as u128;
    let allow: bool = kani::any();
    if allow && new_geometry {
        kani::assume(new_bytes.len() as u128 == new_extent);
    }
    let old_pointer = old_bytes.as_mut_ptr();
    let new_pointer = new_bytes.as_mut_ptr();
    kani::assume(old_pointer.addr().is_multiple_of(old_align.max(PAGE)));
    kani::assume(new_pointer.addr().is_multiple_of(new_align.max(PAGE)));
    let old_count = (old_extent / 65_536) as usize;
    let new_count = if new_geometry { (new_extent / 65_536) as usize } else { 0 };
    let mut source = DirectSource {
        initial: NonNull::new(old_pointer).unwrap(), initial_bytes: old_bytes.len(),
        initial_count: old_count, initial_alignment: old_align.max(PAGE) / PAGE,
        replacement: NonNull::new(new_pointer).unwrap(), replacement_bytes: new_bytes.len(),
        replacement_count: new_count, replacement_alignment: new_align.max(PAGE) / PAGE,
        allow_replacement: allow, old_live: false, replacement_live: false,
        allocations: 0, releases: 0,
    };
    let mut heap = AllocatorHeap::<B, P>::empty();
    let priority = WritePriority(kani::any());
    let pointer = unsafe { heap.allocate(&mut source, old, priority) };
    assert!(pointer == old_pointer && source.old_live && source.allocations == 1);
    let old_query: usize = kani::any();
    let new_query: usize = kani::any();
    kani::assume(old_query < old_bytes.len() && new_query < new_bytes.len());
    let before_old = unsafe { old_pointer.add(old_query).read() };
    let before_new = unsafe { new_pointer.add(new_query).read() };
    let copied = old_size.min(new_size);
    let copied_byte = if new_query < copied {
        unsafe { old_pointer.add(new_query).read() }
    } else { 0 };
    let result = unsafe { heap.resize_layout(&mut source, pointer, old, new) };
    let same = new_geometry && old_count == new_count
        && old_align.max(PAGE) == new_align.max(PAGE);
    let moved = !same && new_geometry && allow;
    assert!(result == if same { old_pointer } else if moved { new_pointer } else { ptr::null_mut() });
    assert!(source.allocations == if same || !new_geometry { 1 } else { 2 });
    assert!(source.releases == usize::from(moved));
    assert!(source.old_live == !moved && source.replacement_live == moved);
    if !moved {
        assert!(unsafe { old_pointer.add(old_query).read() } == before_old);
    }
    let final_new = unsafe { new_pointer.add(new_query).read() };
    assert!(final_new == if moved && new_query < copied { copied_byte } else { before_new });
    if !result.is_null() {
        assert!(result.addr().is_multiple_of(new_align));
    }
    let qd: u8 = kani::any();
    let qc: u8 = kani::any();
    let qb: u8 = kani::any();
    let qo: u8 = kani::any();
    kani::assume((qd as usize) < B && (qc as usize) < CLASSES);
    kani::assume((qb as usize) < P && (qo as usize) < ORDERS);
    assert!(heap.partial[qd as usize][qc as usize].is_null());
    assert!(heap.pages[qb as usize][qo as usize].is_null());
    kani::cover!(same && old_size != new_size, "same direct geometry returns the exact live pointer");
    kani::cover!(!same && new_geometry && !allow, "failed replacement preserves old live allocation");
    kani::cover!(!new_geometry, "rounded direct extent rejects without consulting provider");
    kani::cover!(moved && new_query < copied, "moved allocation copies a selected prefix byte");
    kani::cover!(moved && new_query >= copied, "moved allocation preserves a selected destination suffix byte");
    kani::cover!(moved && old_align != new_align, "alignment change copies then releases exact old run");
    kani::cover!(moved && old_large_alignment, "131072-byte old alignment has a real admitted owner");
    kani::cover!(moved && !old_large_alignment, "64-byte old alignment has a real admitted owner");
    kani::cover!(moved && new_large_alignment, "131072-byte replacement alignment has a real admitted owner");
    kani::cover!(moved && !new_large_alignment, "64-byte replacement alignment has a real admitted owner");
    kani::cover!(same && old_size == 0 && new_size == 0, "zero logical direct allocation keeps its owned page");
}

pub fn invalid_resize<const B: usize, const P: usize>() {
    let old_bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(old_bytes.len() == PAGE);
    let pointer = old_bytes.as_mut_ptr();
    kani::assume(pointer.addr().is_multiple_of(PAGE));
    let old = Layout::from_size_align(37, 64).unwrap();
    let mut source = DirectSource {
        initial: NonNull::new(pointer).unwrap(), initial_bytes: PAGE,
        initial_count: 1, initial_alignment: 1,
        replacement: NonNull::dangling(), replacement_bytes: 0,
        replacement_count: 0, replacement_alignment: 1,
        allow_replacement: false, old_live: false, replacement_live: false,
        allocations: 0, releases: 0,
    };
    let mut heap = AllocatorHeap::<B, P>::empty();
    let pointer = unsafe { heap.allocate(&mut source, old, WritePriority::MIXED) };
    let size: usize = kani::any();
    kani::assume(size > isize::MAX as usize - 63);
    let query: usize = kani::any();
    kani::assume(query < 37);
    let before = unsafe { pointer.add(query).read() };
    assert!(unsafe { heap.resize(&mut source, pointer, old, size) }.is_null());
    assert!(source.allocations == 1 && source.releases == 0 && source.old_live);
    assert!(unsafe { pointer.add(query).read() } == before);
    kani::cover!(size == usize::MAX, "invalid maximum resize keeps original bytes and ownership");
}

pub fn failure_release_control() {
    let bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(bytes.len() == PAGE);
    let base = bytes.as_mut_ptr();
    kani::assume(base.addr().is_multiple_of(PAGE));
    let mut source = DirectSource {
        initial: NonNull::new(base).unwrap(), initial_bytes: PAGE, initial_count: 1,
        initial_alignment: 1, replacement: NonNull::dangling(), replacement_bytes: 0,
        replacement_count: 2, replacement_alignment: 1, allow_replacement: false,
        old_live: false, replacement_live: false, allocations: 0, releases: 0,
    };
    let mut heap = Heap::empty();
    let old = Layout::from_size_align(17_000, 64).unwrap();
    let new = Layout::from_size_align(70_000, 64).unwrap();
    let pointer = unsafe { heap.allocate(&mut source, old, WritePriority::MIXED) };
    assert!(unsafe { heap.resize_layout(&mut source, pointer, old, new) }.is_null());
    assert!(source.old_live && source.allocations == 2);
    assert!(source.releases == 1, "NEGATIVE_CONTROL_FACADE_FAILURE_RELEASED_OLD");
}

pub fn copied_prefix_control() {
    let old_bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    let new_bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(old_bytes.len() == PAGE && new_bytes.len() == PAGE * 2);
    let old_pointer = old_bytes.as_mut_ptr();
    let new_pointer = new_bytes.as_mut_ptr();
    kani::assume(old_pointer.addr().is_multiple_of(PAGE));
    kani::assume(new_pointer.addr().is_multiple_of(PAGE));
    old_bytes[0] = 0xa5;
    new_bytes[0] = 0x5a;
    let mut source = DirectSource {
        initial: NonNull::new(old_pointer).unwrap(), initial_bytes: PAGE, initial_count: 1,
        initial_alignment: 1, replacement: NonNull::new(new_pointer).unwrap(),
        replacement_bytes: PAGE * 2, replacement_count: 2, replacement_alignment: 1,
        allow_replacement: true, old_live: false, replacement_live: false,
        allocations: 0, releases: 0,
    };
    let mut heap = Heap::empty();
    let old = Layout::from_size_align(17_000, 64).unwrap();
    let new = Layout::from_size_align(70_000, 64).unwrap();
    let pointer = unsafe { heap.allocate(&mut source, old, WritePriority::MIXED) };
    let result = unsafe { heap.resize_layout(&mut source, pointer, old, new) };
    assert!(result == new_pointer && source.releases == 1 && !source.old_live);
    assert!(unsafe { result.read() } == 0x5a, "NEGATIVE_CONTROL_FACADE_COPY_OMITTED");
}
