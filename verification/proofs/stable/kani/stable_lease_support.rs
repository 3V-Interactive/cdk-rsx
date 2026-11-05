use crate::error::{MemoryError as Error, MemoryResult as Result};
use crate::stable_capacity::{CapacityError, StableCapacity};

const PAGE: u64 = 65_536;
const MAX_PAGES: u64 = u64::MAX / PAGE;

#[derive(Clone, Copy)]
struct Primitive {
    pages: u64,
    fail: bool,
    size_calls: u8,
    grow_calls: u8,
    delta: u64,
}
static mut PRIMITIVE: Primitive = Primitive {
    pages: 0, fail: false, size_calls: 0, grow_calls: 0, delta: 0,
};

// Explicit scalar System API semantics. This is not the IC VM or byte ownership.
unsafe fn stable64_size() -> i64 {
    let mut p = unsafe { PRIMITIVE };
    assert!(p.pages <= MAX_PAGES);
    p.size_calls += 1;
    unsafe { PRIMITIVE = p; }
    p.pages as i64
}
unsafe fn stable64_grow(delta: i64) -> i64 {
    assert!(delta >= 0, "stable lease sends a nonnegative page delta");
    let mut p = unsafe { PRIMITIVE };
    assert!(p.pages <= MAX_PAGES);
    p.grow_calls += 1;
    p.delta = delta as u64;
    let after = p.pages as u128 + delta as u128;
    let result = if p.fail || after > MAX_PAGES as u128 {
        -1
    } else {
        let previous = p.pages;
        p.pages = after as u64;
        previous as i64
    };
    unsafe { PRIMITIVE = p; }
    result
}
unsafe fn stable64_read(_: i64, _: i64, _: i64) { panic!("byte I/O excluded from lease count proof") }
unsafe fn stable64_write(_: i64, _: i64, _: i64) { panic!("byte I/O excluded from lease count proof") }
fn checked(_: u64, _: usize, _: u64) -> Result<()> { panic!("byte bounds excluded from lease count proof") }
fn abort_storage(_: Error) -> ! { panic!("adapter abort") }

unsafe trait Memory {
    fn abort(&self, error: Error) -> !;
    fn len(&self) -> u64;
    fn grow_to(&mut self, bytes: u64) -> Result<()>;
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()>;
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()>;
}

fn outcome(result: Result<()>) -> u8 {
    match result {
        Ok(()) => 0,
        Err(Error::Overflow) => 1,
        Err(Error::Capacity) => 2,
        Err(Error::Corrupt(_)) => 3,
        _ => 4,
    }
}
