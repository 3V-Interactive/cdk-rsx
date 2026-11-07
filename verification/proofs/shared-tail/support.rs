// Explicit lower seam: Global supplies real allocated storage. This is not
// Nyxus Heap/provider refinement, nor a Rust alias-permission model.
use core::{alloc::Layout, cell::Cell, mem::MaybeUninit, ops::Range, ptr::{self, NonNull}};
use std::alloc::{AllocError, Allocator, Global, handle_alloc_error};
use std::sync::atomic::{AtomicUsize, Ordering};

static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
static RELEASES: AtomicUsize = AtomicUsize::new(0);
static DROPPED: AtomicUsize = AtomicUsize::new(0);
struct Nyxus;
unsafe impl Allocator for Nyxus {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let allocation = Global.allocate(layout)?;
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        Ok(allocation)
    }
    unsafe fn deallocate(&self, pointer: NonNull<u8>, layout: Layout) {
        RELEASES.fetch_add(1, Ordering::Relaxed);
        unsafe { Global.deallocate(pointer, layout) };
    }
}
// Same marker shape, omitting only its unused policy metadata. The fixture
// types contain no reference or hidden owner; allocator-domain admission is
// deliberately outside this Global-backed selected-body experiment.
unsafe trait NyxusData: 'static {}
unsafe impl NyxusData for u8 {}

struct Tracked(u8);
unsafe impl NyxusData for Tracked {}
impl Drop for Tracked {
    fn drop(&mut self) {
        let bit = 1usize << self.0;
        let previous = DROPPED.fetch_or(bit, Ordering::Relaxed);
        assert!(previous & bit == 0, "each initialized element drops once");
    }
}
