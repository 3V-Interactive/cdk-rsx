//! Malformed framing must not turn a small input into a maximum-bound allocation.
use cdk_rsx_store::Codec;
use cdk_rsx_store::codec::BoundedVec;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static WATCH: Cell<bool> = const { Cell::new(false) };
    static LARGEST: Cell<usize> = const { Cell::new(0) };
}

struct MeasuredAllocator;
#[global_allocator]
static ALLOCATOR: MeasuredAllocator = MeasuredAllocator;

fn observe(size: usize) {
    let _ = WATCH.try_with(|watch| {
        if watch.get() {
            let _ = LARGEST.try_with(|largest| largest.set(largest.get().max(size)));
        }
    });
}

unsafe impl GlobalAlloc for MeasuredAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        observe(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        observe(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[test]
fn invalid_element_lengths_do_not_allocate_the_declared_native_vector() {
    type LargeElements = BoundedVec<[u8; 4096], 1024>;
    // A legal count and enough element prefixes, but the first array is empty.
    let mut input = vec![0; 4 + 1024 * 4];
    input[..4].copy_from_slice(&1024u32.to_le_bytes());
    LARGEST.set(0);
    WATCH.set(true);
    let rejected = LargeElements::decode(&input).is_err();
    WATCH.set(false);
    assert!(rejected);
    assert!(
        LARGEST.get() <= input.len(),
        "malformed 4 KiB input requested an allocation of {} bytes",
        LARGEST.get(),
    );
}
