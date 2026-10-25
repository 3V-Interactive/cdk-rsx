use super::*;

struct Fixture(Heap);
impl Fixture {
    fn new() -> Self {
        Self(Heap::empty())
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        if !self.0.base.is_null() {
            // All test allocations are released before their backing.
            unsafe { System.dealloc(self.0.base, BACKING) };
        }
    }
}
fn layout(size: usize, alignment: usize) -> Layout {
    Layout::from_size_align(size, alignment).unwrap()
}

#[test]
fn escaped_ownership_and_full_pool_fall_back_to_system() {
    let mut fixture = Fixture::new();
    let heap = &mut fixture.0;
    let selection = Selection::new();
    let block = layout(1024, 64);
    let escaped = selection.scope(|| unsafe { heap.allocate(selection.0.get(), block) });
    assert!(heap.owns(escaped));
    assert!(!selection.0.get());
    unsafe { escaped.write_bytes(0x91, block.size()) };
    let mut blocks = Vec::new();
    loop {
        let pointer = unsafe { heap.allocate(true, block) };
        assert!(!pointer.is_null());
        if !heap.owns(pointer) {
            unsafe { heap.release(pointer, block) };
            break;
        }
        blocks.push(pointer);
    }
    assert!(!blocks.is_empty());
    assert_eq!(
        unsafe { core::slice::from_raw_parts(escaped, block.size()) },
        &[0x91; 1024]
    );
    unsafe { heap.release(escaped, block) };
    let reused = unsafe { heap.allocate(true, block) };
    assert_eq!(reused, escaped);
    unsafe { heap.release(reused, block) };
    for pointer in blocks.into_iter().rev() {
        unsafe { heap.release(pointer, block) };
    }
    let whole_layout = layout(CAPACITY - 16, 8);
    let whole = unsafe { heap.allocate(true, whole_layout) };
    assert!(heap.owns(whole), "every released block coalesces");
    unsafe { heap.release(whole, whole_layout) };
}

#[test]
fn realloc_preserves_alignment_bytes_and_owner_on_failure() {
    let mut fixture = Fixture::new();
    let heap = &mut fixture.0;
    for alignment in [1, 8, 64, 256, 4096] {
        let original = layout(100, alignment);
        let pointer = unsafe { heap.allocate(true, original) };
        assert!(heap.owns(pointer));
        assert_eq!(pointer.addr() % alignment, 0);
        unsafe { pointer.write_bytes(0x73, original.size()) };
        let grown = unsafe { heap.resize(pointer, original, 2000) };
        assert!(!grown.is_null());
        assert_eq!(grown.addr() % alignment, 0);
        assert_eq!(
            unsafe { core::slice::from_raw_parts(grown, 100) },
            &[0x73; 100]
        );
        let moved = unsafe { heap.resize(grown, layout(2000, alignment), CAPACITY * 2) };
        assert!(!moved.is_null());
        assert!(!heap.owns(moved));
        assert_eq!(moved.addr() % alignment, 0);
        assert_eq!(
            unsafe { core::slice::from_raw_parts(moved, 100) },
            &[0x73; 100]
        );
        let shrunk = unsafe { heap.resize(moved, layout(CAPACITY * 2, alignment), 50) };
        assert!(!shrunk.is_null());
        assert!(
            !heap.owns(shrunk),
            "System origin stays System even in a codec scope"
        );
        assert_eq!(shrunk.addr() % alignment, 0);
        assert_eq!(
            unsafe { core::slice::from_raw_parts(shrunk, 50) },
            &[0x73; 50]
        );
        unsafe { heap.release(shrunk, layout(50, alignment)) };
    }
    let original = layout(100, 8);
    let pointer = unsafe { heap.allocate(true, original) };
    unsafe { pointer.write_bytes(0x24, original.size()) };
    // Observe both size and returned pointer so release optimization cannot
    // elide the fallback allocation whose failure this native test exercises.
    // This valid layout is too large for System to satisfy on the test host.
    let requested = std::hint::black_box(isize::MAX as usize - 4096);
    let failed = std::hint::black_box(unsafe { heap.resize(pointer, original, requested) });
    assert!(failed.is_null());
    assert!(heap.owns(pointer));
    assert_eq!(
        unsafe { core::slice::from_raw_parts(pointer, 100) },
        &[0x24; 100]
    );
    unsafe { heap.release(pointer, original) };
}

#[test]
fn scopes_restore_nested_selection_and_unwind_without_resetting_owned_values() {
    let selection = Selection::new();
    assert!(!selection.0.get());
    selection.scope(|| {
        assert!(selection.0.get());
        selection.scope(|| assert!(selection.0.get()));
        selection.with(false, || assert!(!selection.0.get()));
        assert!(selection.0.get());
        let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            selection.scope(|| panic!("nested scope"));
        }));
        assert!(panic.is_err());
        assert!(selection.0.get());
    });
    assert!(!selection.0.get());
}

#[test]
fn mixed_alignment_fragmentation_and_random_realloc_keeps_payloads() {
    let mut fixture = Fixture::new();
    let heap = &mut fixture.0;
    let mut live = Vec::<(*mut u8, Layout, u8)>::new();
    let mut random = 0x127d_1e5a_70b6_09c3u64;
    for turn in 0..20_000 {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        let index = random as usize % (live.len() + 1);
        if index == live.len() && live.len() < 96 {
            let block = layout(1 + random as usize % 4096, 1 << (random >> 32) as usize % 9);
            let pointer = unsafe { heap.allocate(turn % 3 != 0, block) };
            assert!(!pointer.is_null());
            let value = turn as u8;
            unsafe { pointer.write_bytes(value, block.size()) };
            live.push((pointer, block, value));
        } else if !live.is_empty() {
            let index = index.min(live.len() - 1);
            let (pointer, block, value) = live[index];
            assert_eq!(
                unsafe { core::slice::from_raw_parts(pointer, block.size()) },
                vec![value; block.size()]
            );
            if random & 1 != 0 {
                let size = 1 + (random >> 16) as usize % 40_000;
                let moved = unsafe { heap.resize(pointer, block, size) };
                assert!(!moved.is_null());
                assert_eq!(moved.addr() % block.align(), 0);
                assert_eq!(
                    unsafe { core::slice::from_raw_parts(moved, size.min(block.size())) },
                    vec![value; size.min(block.size())]
                );
                unsafe { moved.write_bytes(value, size) };
                live[index] = (moved, layout(size, block.align()), value);
            } else {
                live.swap_remove(index);
                unsafe { heap.release(pointer, block) };
            }
        }
    }
    for (pointer, block, _) in live {
        unsafe { heap.release(pointer, block) };
    }
    let block = layout(CAPACITY - 16, 8);
    let pointer = unsafe { heap.allocate(true, block) };
    assert!(heap.owns(pointer));
    unsafe { heap.release(pointer, block) };
}
