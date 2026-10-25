use crate::{ARENA_BASE, STATIC_LIMIT};
use crate::current::Arena;
use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
fn ensure_memory(_:usize)->Result<(),()> { Ok(()) }
pub fn reset() { unsafe { *RUNTIME_HEAP.0.get()=Arena::empty(); } }
/// Single-threaded IC runtime allocator with segregated size bins and boundary
/// tags. Allocation selects a bin without scanning; release coalesces adjacent
/// blocks directly. Allocations survive messages and asynchronous suspension.
/// This is a bounded 14-MiB profile, not an unbounded production allocator.
pub struct RuntimeAllocator;
struct RuntimeHeap(UnsafeCell<Arena>);
// SAFETY: the IC executes Wasm on one thread, without reentrant allocator calls.
// These methods never invoke user code or allocate while holding this state.
unsafe impl Sync for RuntimeHeap {}
static RUNTIME_HEAP: RuntimeHeap = RuntimeHeap(UnsafeCell::new(Arena::empty()));

unsafe impl GlobalAlloc for RuntimeAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: single-threaded, non-reentrant access owns the transient zone.
        unsafe {
            let heap = &mut *RUNTIME_HEAP.0.get();
            if !heap.initialized() {
                if ensure_memory(ARENA_BASE).is_err() {
                    return core::ptr::null_mut();
                }
                heap.initialize(STATIC_LIMIT as *mut u8, ARENA_BASE - STATIC_LIMIT);
            }
            heap.allocate(layout)
        }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        // SAFETY: GlobalAlloc's caller supplies a live allocation from this heap.
        unsafe { (&mut *RUNTIME_HEAP.0.get()).release(ptr) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: GlobalAlloc's caller supplies a live allocation and its layout.
        unsafe { (&mut *RUNTIME_HEAP.0.get()).resize(ptr, layout, new_size) }
    }
}

