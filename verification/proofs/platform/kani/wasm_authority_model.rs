//! Explicit changing WebAssembly page-count semantics, not a verified VM.
//! All wrapper calls in one harness observe this single mutable state.
//! No physical byte contents, pointer authority or aliasing law is represented.
static mut PAGES: usize = 0;
static mut FAIL: bool = false;
static mut CALLS: usize = 0;
static mut DELTA: usize = 0;

pub fn initialize(pages: usize, fail: bool) {
    unsafe {
        PAGES = pages;
        FAIL = fail;
        CALLS = 0;
        DELTA = 0;
    }
}

pub fn set_failure(fail: bool) {
    unsafe { FAIL = fail; }
}

pub fn memory_size<const MEMORY: u32>() -> usize {
    assert!(MEMORY == 0);
    unsafe { PAGES }
}

pub fn memory_grow<const MEMORY: u32>(delta: usize) -> usize {
    assert!(MEMORY == 0);
    unsafe {
        CALLS += 1;
        DELTA = delta;
        if FAIL {
            usize::MAX
        } else {
            let old = PAGES;
            PAGES += delta;
            old
        }
    }
}

pub fn observation() -> (usize, usize, usize) {
    unsafe { (PAGES, CALLS, DELTA) }
}
