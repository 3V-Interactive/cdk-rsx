use crate::error::{MemoryError as Error, MemoryResult as Result};
use crate::stable_capacity::{CapacityError, StableCapacity};

const MAX_PAGES: u64 = u64::MAX / 65_536;
#[derive(Clone, Copy)]
struct Primitive {
    pages: u64,
    fail: bool,
    calls: u8,
    delta: u64,
}
static mut PRIMITIVE: Primitive = Primitive { pages: 0, fail: false, calls: 0, delta: 0 };

// Assumed scalar System API semantics, not a verified implementation of the VM.
unsafe fn stable64_size() -> i64 {
    let p = unsafe { PRIMITIVE };
    assert!(p.pages <= MAX_PAGES);
    p.pages as i64
}
unsafe fn stable64_grow(delta: i64) -> i64 {
    assert!(delta >= 0, "adapter sends nonnegative signed page delta");
    let mut p = unsafe { PRIMITIVE };
    p.calls += 1;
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
unsafe fn stable64_read(_: i64, _: i64, _: i64) { panic!("read excluded from stable count proof") }
unsafe fn stable64_write(_: i64, _: i64, _: i64) { panic!("write excluded from stable count proof") }
fn checked(_: u64, _: usize, _: u64) -> Result<()> { panic!("read/write bounds excluded") }
fn abort_storage(_: Error) -> ! { panic!("adapter abort") }

// Signature-only shell: actual implemented methods are staged verbatim.
unsafe trait Memory {
    fn abort(&self, error: Error) -> !;
    fn len(&self) -> u64;
    fn grow_to(&mut self, bytes: u64) -> Result<()>;
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()>;
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()>;
}
