use crate::{ARENA_BASE, STATIC_LIMIT};
use core::alloc::{GlobalAlloc, Layout};
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
fn ensure_memory(_:usize)->Result<(),()> { Ok(()) }
pub fn reset() { INITIALIZED.store(false, Ordering::Relaxed); }
/// Single-threaded IC runtime allocator with a sorted, coalescing free list.
/// Allocation headers and alignment padding live exclusively in the transient
/// zone. Individual allocations survive messages and are reused after dealloc.
/// This is a bounded 14-MiB profile, not an unbounded production allocator.
pub struct RuntimeAllocator;
static INITIALIZED: AtomicBool = AtomicBool::new(false);
static FREE_HEAD: AtomicUsize = AtomicUsize::new(0);
// These packed u32 links are allocator-internal, never persistent pointers.
// Every block and size is confined to [STATIC_LIMIT, ARENA_BASE), even though
// Wasm pointers are 64 bit. The compile-time bound makes each narrowing exact.
const _: () = assert!(ARENA_BASE <= u32::MAX as usize);
const HEADER: usize = 8;
const MIN_BLOCK: usize = 16;

unsafe fn get_size(p: usize) -> usize {
    // SAFETY: The allocator owns the transient arena; its aligned block list and allocation headers remain within that arena.
    unsafe { *(p as *const u32) as usize }
}
unsafe fn get_next(p: usize) -> usize {
    // SAFETY: The allocator owns the transient arena; its aligned block list and allocation headers remain within that arena.
    unsafe { *((p + 4) as *const u32) as usize }
}
unsafe fn set_block(p: usize, size: usize, next: usize) {
    // SAFETY: The allocator owns the transient arena; its aligned block list and allocation headers remain within that arena.
    unsafe {
        *(p as *mut u32) = size as u32;
        *((p + 4) as *mut u32) = next as u32;
    }
}
unsafe fn set_next(p: usize, next: usize) {
    // SAFETY: The allocator owns the transient arena; its aligned block list and allocation headers remain within that arena.
    unsafe {
        *((p + 4) as *mut u32) = next as u32;
    }
}
fn align_up(x: usize, align: usize) -> Option<usize> {
    x.checked_add(align - 1).map(|v| v & !(align - 1))
}

unsafe impl GlobalAlloc for RuntimeAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The allocator owns the transient arena; its aligned block list and allocation headers remain within that arena.
        unsafe {
            if !INITIALIZED.load(Ordering::Relaxed) {
                if ensure_memory(ARENA_BASE).is_err() {
                    return core::ptr::null_mut();
                }
                set_block(STATIC_LIMIT, ARENA_BASE - STATIC_LIMIT, 0);
                FREE_HEAD.store(STATIC_LIMIT, Ordering::Relaxed);
                INITIALIZED.store(true, Ordering::Relaxed);
            }
            let mut prev = 0;
            let mut current = FREE_HEAD.load(Ordering::Relaxed);
            while current != 0 {
                let size = get_size(current);
                let next = get_next(current);
                let Some(user) = align_up(current + HEADER + 4, layout.align().max(4)) else {
                    return core::ptr::null_mut();
                };
                let Some(end) = user
                    .checked_add(layout.size().max(1))
                    .and_then(|x| align_up(x, 8))
                else {
                    return core::ptr::null_mut();
                };
                let used = end - current;
                if used <= size {
                    let (allocated, successor) = if size - used >= MIN_BLOCK {
                        set_block(end, size - used, next);
                        (used, end)
                    } else {
                        (size, next)
                    };
                    if prev == 0 {
                        FREE_HEAD.store(successor, Ordering::Relaxed);
                    } else {
                        set_next(prev, successor);
                    }
                    set_block(current, allocated, 0);
                    *((user - 4) as *mut u32) = current as u32;
                    return user as *mut u8;
                }
                prev = current;
                current = next;
            }
            core::ptr::null_mut()
        }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        // SAFETY: The allocator owns the transient arena; its aligned block list and allocation headers remain within that arena.
        unsafe {
            if ptr.is_null() {
                return;
            }
            let block = *((ptr as usize - 4) as *const u32) as usize;
            let mut size = get_size(block);
            let mut prev = 0;
            let mut next = FREE_HEAD.load(Ordering::Relaxed);
            while next != 0 && next < block {
                prev = next;
                next = get_next(next);
            }
            if next != 0 && block + size == next {
                size += get_size(next);
                next = get_next(next);
            }
            set_block(block, size, next);
            if prev != 0 && prev + get_size(prev) == block {
                set_block(prev, get_size(prev) + size, next);
            } else if prev == 0 {
                FREE_HEAD.store(block, Ordering::Relaxed);
            } else {
                set_next(prev, block);
            }
        }
    }
}

