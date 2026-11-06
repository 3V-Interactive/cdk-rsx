// This lane-local lower allocator forwards real native Global ownership. Only
// numeric containment observations are supplied; it grants no pointer owner.
use std::alloc::{Allocator, AllocError, Global, Layout};
use std::ptr::NonNull;
thread_local! {
    static LIVE_RANGES: Cell<[(usize, usize); 16]> = const { Cell::new([(0, 0); 16]) };
}
#[derive(Clone, Copy)]
struct Nyxus;
fn observe_allocate(pointer: usize, size: usize) {
    if size == 0 { return; }
    let mut ranges = LIVE_RANGES.get();
    let index = ranges.iter().position(|&(start, _)| start == 0).unwrap();
    ranges[index] = (pointer, pointer.checked_add(size).unwrap());
    LIVE_RANGES.set(ranges);
}
fn observe_deallocate(pointer: usize, size: usize) {
    if size == 0 { return; }
    let mut ranges = LIVE_RANGES.get();
    let end = pointer.checked_add(size).unwrap();
    let index = ranges.iter().position(|&range| range == (pointer, end)).unwrap();
    ranges[index] = (0, 0);
    LIVE_RANGES.set(ranges);
}
fn live_range_count() -> usize {
    LIVE_RANGES.get().iter().filter(|&&(start, _)| start != 0).count()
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
        query.start < query.end && super::LIVE_RANGES.get().iter().any(|&(start, end)|
            start != 0 && start <= query.start && query.end <= end)
    }
}
