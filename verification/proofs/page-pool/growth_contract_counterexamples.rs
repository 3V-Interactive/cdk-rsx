//! Deliberately unsupported unsafe providers: this source preserves the concrete
//! counterexamples that motivated the exact/failure-atomic Backing contract.
//! Run with the pinned SDK rustc, writing the binary beneath verification/tmp/.
//! These implementations intentionally violate the repaired unsafe contract;
//! they are negative boundary fixtures, never supported provider examples.
#![allow(dead_code, unexpected_cfgs)]
#[path = "../../../cdk-rsx/ver1/crates/cdk-rsx-platform/src/memory/page_pool.rs"]
mod page_pool;
use page_pool::*;
use std::alloc::{Layout, alloc_zeroed, dealloc};
struct Arena {
    pointer: *mut u8,
    pages: usize,
    mode: u8,
}
impl Arena {
    fn new(mode: u8) -> Self {
        let pointer =
            unsafe { alloc_zeroed(Layout::from_size_align(8 * PAGE_BYTES, PAGE_BYTES).unwrap()) };
        assert!(!pointer.is_null());
        Self {
            pointer,
            pages: 1,
            mode,
        }
    }
}
impl Drop for Arena {
    fn drop(&mut self) {
        unsafe {
            dealloc(
                self.pointer,
                Layout::from_size_align(8 * PAGE_BYTES, PAGE_BYTES).unwrap(),
            )
        }
    }
}
unsafe impl Backing for Arena {
    fn control_ptr(&self) -> *mut u8 {
        self.pointer
    }
    fn pages(&self) -> usize {
        self.pages
    }
    fn grow_to(&mut self, pages: usize) -> bool {
        self.pages = pages + 1;
        self.mode == 0
    }
    unsafe fn zero(&mut self, bytes: std::ops::Range<usize>) {
        unsafe { std::ptr::write_bytes(self.pointer.add(bytes.start), 0, bytes.len()) }
    }
}
fn main() {
    for mode in [0, 1] {
        let config = Config {
            reserved_pages: 1,
            max_pages: 8,
            alignment_origin: 0,
            protected: None,
        };
        let mut p = unsafe { Pool::initialize(Arena::new(mode), config).unwrap() };
        assert_eq!(p.validate(), Ok(()));
        let result = p.claim(Owner::Runtime, 1, 1);
        let header = p.committed_pages();
        let physical = p.into_backing();
        let real = physical.pages();
        let p = unsafe { Pool::attach(physical, config) };
        println!(
            "mode={mode}: claim={result:?}, saved_pages={header}, physical_pages={real}, validate={:?}",
            p.validate()
        );
        assert_eq!(p.validate(), Err(PoolError::Corrupt));
    }
}
