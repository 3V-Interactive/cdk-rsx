//! This native test binary routes page-aligned runs through the actual shared
//! page authority. It exercises direct runs and the Nyxus slab allocator,
//! without Wasm growth.
#![cfg(not(target_family = "wasm"))]

use cdk_rsx_platform::{
    WASM_PAGE, WritePriority,
    memory::page_pool::{Backing, Config, Owner, Pool, PoolError, Run},
    scratch::{Error, Workspace},
    transient::{HintedHeap, PageSource},
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    ops::Range,
    ptr, slice,
    sync::{LazyLock, Mutex, MutexGuard},
};

// Control page, left Store canary, two recyclable pages, right Store canary.
const PAGES: usize = 5;
#[repr(C, align(65536))]
struct Image([u8; PAGES * WASM_PAGE]);
static mut IMAGE: Image = Image([0; PAGES * WASM_PAGE]);

struct Fixed;

// SAFETY: the single pool below serializes all provider operations. The
// image never moves and no payload loan includes the control page.
unsafe impl Backing for Fixed {
    fn control_ptr(&self) -> *mut u8 {
        (&raw mut IMAGE).cast()
    }

    fn pages(&self) -> usize {
        PAGES
    }

    fn grow_to(&mut self, pages: usize) -> bool {
        pages <= PAGES
    }

    unsafe fn zero(&mut self, bytes: Range<usize>) {
        // SAFETY: the pool only clears newly claimed, in-bounds Store bytes.
        unsafe {
            self.control_ptr()
                .add(bytes.start)
                .write_bytes(0, bytes.len())
        };
    }
}

fn pool() -> MutexGuard<'static, Pool<Fixed>> {
    static POOL: LazyLock<Mutex<Pool<Fixed>>> = LazyLock::new(|| {
        let config = Config {
            reserved_pages: 1,
            max_pages: PAGES,
            alignment_origin: 0,
            protected: None,
        };
        // SAFETY: first and only formatting of this static image.
        let pool =
            unsafe { Pool::initialize(Fixed, config) }.unwrap_or_else(|_| std::process::abort());
        Mutex::new(pool)
    });
    POOL.lock().unwrap_or_else(|_| std::process::abort())
}

struct DirectRuns;

#[global_allocator]
static ALLOCATOR: DirectRuns = DirectRuns;

// SAFETY: only exact whole-page layouts use the aligned, disjoint runs.
// Both paths pair allocation with release via the same layout. The provider
// performs no allocations. Never unwind out of a GlobalAlloc method.
unsafe impl GlobalAlloc for DirectRuns {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.align() != WASM_PAGE || !layout.size().is_multiple_of(WASM_PAGE) {
            return unsafe { System.alloc(layout) };
        }
        match pool().claim(Owner::Runtime, layout.size() / WASM_PAGE, 1) {
            Ok(run) => unsafe { Fixed.control_ptr().add(run.address()) },
            Err(PoolError::Exhausted) => ptr::null_mut(),
            Err(_) => std::process::abort(),
        }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        if layout.align() != WASM_PAGE || !layout.size().is_multiple_of(WASM_PAGE) {
            return unsafe { System.dealloc(pointer, layout) };
        }
        let run = Run {
            start: (pointer.addr() - Fixed.control_ptr().addr()) / WASM_PAGE,
            count: layout.size() / WASM_PAGE,
        };
        if unsafe { pool().release(Owner::Runtime, run) }.is_err() {
            std::process::abort();
        }
    }
}

fn store_bytes(run: Run, f: impl FnOnce(&mut [u8])) {
    let pool = pool();
    assert_eq!(pool.containing(Owner::Store, run.start), Some(run));
    // SAFETY: the verified Store claim stays locked and distinct from all
    // runtime allocations. Store claims are initialized before publication.
    let bytes =
        unsafe { slice::from_raw_parts_mut(Fixed.control_ptr().add(run.address()), run.bytes()) };
    f(bytes);
}

// SAFETY: the tested small layouts request single pages. The allocator above
// grants each such aligned page exclusively and only recycles released runs.
unsafe impl PageSource for DirectRuns {
    unsafe fn allocate_pages(
        &mut self,
        count: usize,
        alignment: usize,
    ) -> Option<ptr::NonNull<u8>> {
        assert_eq!((count, alignment), (1, 1));
        let layout = Layout::from_size_align(WASM_PAGE, WASM_PAGE).unwrap();
        ptr::NonNull::new(unsafe { self.alloc(layout) })
    }

    unsafe fn release_pages(&mut self, base: ptr::NonNull<u8>, count: usize) {
        assert_eq!(count, 1);
        let layout = Layout::from_size_align(WASM_PAGE, WASM_PAGE).unwrap();
        unsafe { self.dealloc(base.as_ptr(), layout) };
    }
}

fn last_cell_releases_page_and_reacquires_dirty_storage(middle: Run) {
    // Keep only one free page, between three independently owned Store pages.
    unsafe { pool().release(Owner::Store, middle).unwrap() };
    let guard = pool().claim(Owner::Store, 1, 1).unwrap();
    store_bytes(guard, |bytes| bytes.fill(0x33));
    let mut source = DirectRuns;
    let mut heap = HintedHeap::empty();
    let small = Layout::from_size_align(16, 8).unwrap();
    let large = Layout::from_size_align(16_384, 8).unwrap();
    let merged = Layout::from_size_align(160, 8).unwrap();
    let mut allocate = |heap: &mut HintedHeap, layout| {
        let p = unsafe { heap.allocate(&mut source, layout, WritePriority::MIXED) };
        assert!(!p.is_null());
        p
    };
    // Fourteen 16-byte cells fill the first 256-byte slab. One cell starts
    // its buddy. A separate slab protects a payload as these two coalesce.
    let cells: [_; 15] = std::array::from_fn(|_| allocate(&mut heap, small));
    let first = cells[0].addr();
    assert_eq!(cells[14].addr(), first + 256);
    let pinned = allocate(&mut heap, large);
    assert_eq!(pool().allocated_pages(Owner::Runtime), 1);
    // SAFETY: each release below ends exactly one live allocation and is
    // paired with its original layout. Only numeric addresses survive reuse.
    unsafe {
        pinned.write_bytes(0xb7, large.size());
        for cell in cells {
            heap.release(&mut source, cell, small);
        }
        let joined = heap.allocate(&mut source, merged, WritePriority::MIXED);
        assert_eq!(
            joined.addr(),
            first,
            "the two buddies must form a 512-byte span"
        );
        joined.write_bytes(0x51, merged.size());
        heap.release(&mut source, joined, merged);
        assert_eq!(pool().claim(Owner::Store, 1, 1), Err(PoolError::Exhausted));
        assert!(
            slice::from_raw_parts(pinned, large.size())
                .iter()
                .all(|&b| b == 0xb7)
        );
        heap.release(&mut source, pinned, large);
    }
    assert_eq!(pool().allocated_pages(Owner::Runtime), 0);
    let page = pool().claim(Owner::Store, 1, 1).unwrap();
    let base = Fixed.control_ptr().addr() + page.address();
    assert!((base..base + WASM_PAGE).contains(&first));
    store_bytes(page, |bytes| {
        assert!(bytes.iter().all(|&b| b == 0));
        bytes.fill(0xa6);
    });
    // SAFETY: no Store borrow remains. The fresh allocation must reinitialize
    // page and slab headers before the new cell can be released.
    unsafe {
        pool().release(Owner::Store, page).unwrap();
        let fresh = heap.allocate(&mut source, small, WritePriority::MIXED);
        assert_eq!(fresh.addr(), first);
        assert_eq!(pool().containing(Owner::Runtime, page.start), Some(page));
        fresh.write_bytes(0x17, small.size());
        heap.release(&mut source, fresh, small);
    }
    store_bytes(guard, |bytes| assert!(bytes.iter().all(|&b| b == 0x33)));
}

#[test]
fn live_neighbors_survive_exhaustion_and_bidirectional_reuse() {
    let left = pool().claim(Owner::Store, 1, 1).unwrap();
    let middle = pool().claim(Owner::Store, 2, 1).unwrap();
    let right = pool().claim(Owner::Store, 1, 1).unwrap();
    store_bytes(left, |bytes| bytes.fill(0x56));
    store_bytes(right, |bytes| bytes.fill(0x65));
    store_bytes(middle, |bytes| bytes.fill(0x9a));

    let workspace = Workspace::new(WASM_PAGE + 3);
    workspace
        .with_bytes(0, |bytes| assert!(bytes.is_empty()))
        .unwrap();
    assert_eq!(
        workspace.with_bytes(1, |_| ()),
        Err(Error::AllocationFailed)
    );
    store_bytes(middle, |bytes| assert!(bytes.iter().all(|&b| b == 0x9a)));
    // SAFETY: release the exact middle run after its last Store borrow.
    unsafe { pool().release(Owner::Store, middle).unwrap() };

    for len in [1, workspace.capacity(), 9] {
        workspace
            .with_bytes(len, |bytes| {
                assert_eq!(
                    pool().containing(Owner::Runtime, middle.start),
                    Some(middle)
                );
                assert_eq!(
                    bytes.as_ptr().addr(),
                    Fixed.control_ptr().addr() + middle.address()
                );
                assert!(bytes.iter().all(|&b| b == 0));
                bytes.fill(0x42);
            })
            .unwrap();
    }
    assert_eq!(pool().claim(Owner::Store, 1, 1), Err(PoolError::Exhausted));
    drop(workspace);
    let reclaimed = pool().claim(Owner::Store, 2, 1).unwrap();
    assert_eq!(reclaimed, middle);
    store_bytes(reclaimed, |bytes| assert!(bytes.iter().all(|&b| b == 0)));
    last_cell_releases_page_and_reacquires_dirty_storage(reclaimed);
    store_bytes(left, |bytes| assert!(bytes.iter().all(|&b| b == 0x56)));
    store_bytes(right, |bytes| assert!(bytes.iter().all(|&b| b == 0x65)));
    assert_eq!(pool().allocated_pages(Owner::Runtime), 0);
    pool().validate().unwrap();
}
