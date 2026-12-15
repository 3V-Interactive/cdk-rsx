//! This native test binary routes page-aligned runs through the actual shared
//! page authority. It models the runtime direct-run path, without Wasm growth.
#![cfg(not(target_family = "wasm"))]

use cdk_rsx_platform::{
    WASM_PAGE,
    memory::page_pool::{Backing, Config, Owner, Pool, PoolError, Run},
    scratch::{Error, Workspace},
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
    store_bytes(left, |bytes| assert!(bytes.iter().all(|&b| b == 0x56)));
    store_bytes(right, |bytes| assert!(bytes.iter().all(|&b| b == 0x65)));
    assert_eq!(pool().allocated_pages(Owner::Runtime), 0);
    pool().validate().unwrap();
}
