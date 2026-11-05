use crate::error::{MemoryError as Error, MemoryResult as Result};
use crate::stable_capacity::{CapacityError, StableCapacity};

const MAX_PAGES: u64 = u64::MAX / 65_536;
const WINDOW: usize = 16;
const BUFFER: usize = 8;

#[derive(Clone, Copy)]
struct Primitive {
    pages: u64,
    base: u64,
    bytes: [u8; WINDOW],
    reads: u8,
    writes: u8,
    pointer: u64,
    offset: u64,
    size: u64,
}

static mut PRIMITIVE: Primitive = Primitive {
    pages: 0, base: 0, bytes: [0; WINDOW], reads: 0, writes: 0,
    pointer: 0, offset: 0, size: 0,
};

// Explicit System API assumption: one exclusive stable domain and one borrowed
// 16-byte image window. These functions model the VM; they do not verify it.
unsafe fn stable64_size() -> i64 {
    let state = unsafe { PRIMITIVE };
    assert!(state.pages <= MAX_PAGES);
    state.pages as i64
}

unsafe fn stable64_grow(_: i64) -> i64 { panic!("growth excluded from byte I/O proof") }

unsafe fn stable64_read(destination: i64, offset: i64, size: i64) {
    let mut state = unsafe { PRIMITIVE };
    assert!(size >= 0 && size as u64 <= BUFFER as u64);
    assert!(offset as u64 >= state.base);
    let start = (offset as u64 - state.base) as usize;
    assert!(start <= WINDOW && size as usize <= WINDOW - start);
    assert!((offset as u64 as u128) + size as u128 <= state.pages as u128 * 65_536);
    state.reads += 1;
    state.pointer = destination as u64;
    state.offset = offset as u64;
    state.size = size as u64;
    for index in 0..size as usize {
        unsafe { (destination as *mut u8).add(index).write(state.bytes[start + index]); }
    }
    unsafe { PRIMITIVE = state; }
}

unsafe fn stable64_write(offset: i64, source: i64, size: i64) {
    let mut state = unsafe { PRIMITIVE };
    assert!(size >= 0 && size as u64 <= BUFFER as u64);
    assert!(offset as u64 >= state.base);
    let start = (offset as u64 - state.base) as usize;
    assert!(start <= WINDOW && size as usize <= WINDOW - start);
    assert!((offset as u64 as u128) + size as u128 <= state.pages as u128 * 65_536);
    state.writes += 1;
    state.pointer = source as u64;
    state.offset = offset as u64;
    state.size = size as u64;
    for index in 0..size as usize {
        state.bytes[start + index] = unsafe { (source as *const u8).add(index).read() };
    }
    unsafe { PRIMITIVE = state; }
}

fn abort_storage(_: Error) -> ! { panic!("byte adapter abort") }

// Signature-only shell. Every implementation body and the range checker are
// copied unchanged from wasm.rs; only external System API imports are modeled.
unsafe trait Memory {
    fn abort(&self, error: Error) -> !;
    fn len(&self) -> u64;
    fn grow_to(&mut self, bytes: u64) -> Result<()>;
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()>;
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()>;
}
