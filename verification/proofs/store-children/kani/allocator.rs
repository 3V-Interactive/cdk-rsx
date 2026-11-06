// This lane-local lower allocator forwards real native Global ownership. Only
// numeric containment observations are supplied; it grants no pointer owner.
use std::alloc::{Allocator, AllocError, Global, Layout};
use std::ptr::NonNull;
thread_local! {
    static LIVE_RANGES: Cell<[(usize, usize); 8]> = const { Cell::new([(0, 0); 8]) };
}
#[derive(Clone, Copy)]
struct Nyxus;
fn observe_allocate(pointer: usize, size: usize) {
    if size == 0 { return; }
    let mut ranges = LIVE_RANGES.get();
    let mut index = 0;
    while index < ranges.len() && ranges[index].0 != 0 { index += 1; }
    ranges[index] = (pointer, pointer.checked_add(size).unwrap());
    LIVE_RANGES.set(ranges);
}
fn observe_deallocate(pointer: usize, size: usize) {
    if size == 0 { return; }
    let mut ranges = LIVE_RANGES.get();
    let end = pointer.checked_add(size).unwrap();
    let mut index = 0;
    while index < ranges.len() && ranges[index] != (pointer, end) { index += 1; }
    ranges[index] = (0, 0);
    LIVE_RANGES.set(ranges);
}
fn live_range_count() -> usize {
    let ranges = LIVE_RANGES.get();
    let mut index = 0;
    let mut count = 0;
    while index < ranges.len() {
        if ranges[index].0 != 0 { count += 1; }
        index += 1;
    }
    count
}
unsafe impl Allocator for Nyxus {
    fn allocate(&self, layout: Layout) -> std::result::Result<NonNull<[u8]>, AllocError> {
        let allocation = Global.allocate(layout)?;
        observe_allocate(allocation.as_ptr().cast::<u8>().addr(), layout.size());
        Ok(allocation)
    }
    unsafe fn deallocate(&self, pointer: NonNull<u8>, layout: Layout) {
        observe_deallocate(pointer.as_ptr().addr(), layout.size());
        unsafe { Global.deallocate(pointer, layout); }
    }
}
mod cdk_rsx_engine_nyxus {
    pub fn contains(query: std::ops::Range<usize>) -> bool {
        if query.start >= query.end { return false; }
        let ranges = super::LIVE_RANGES.get();
        let mut index = 0;
        while index < ranges.len() {
            let (start, end) = ranges[index];
            if start != 0 && start <= query.start && query.end <= end { return true; }
            index += 1;
        }
        false
    }
}
