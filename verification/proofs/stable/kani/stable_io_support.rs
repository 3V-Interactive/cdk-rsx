use crate::error::{MemoryError as Error, MemoryResult as Result};
use crate::stable_capacity::{CapacityError, StableCapacity};

const PAGE: u64 = 65_536;
const MAX_PAGES: u64 = u64::MAX / PAGE;
// Explicit native-object scope: avoids the pinned backend's huge-object pointer
// encoding limit. Logical stable locations and page counts stay full-width.
const OBJECT_LIMIT: usize = u32::MAX as usize;
const READ_LIMIT: usize = 255;

fn input_object() -> &'static [u8] {
    let bytes = kani::arbitrary::any_slice_ref_unbounded::<u8>();
    kani::assume(bytes.len() <= OBJECT_LIMIT);
    bytes
}
fn output_object() -> &'static mut [u8] {
    let bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(bytes.len() <= OBJECT_LIMIT);
    bytes
}

#[derive(Clone, Copy)]
struct Primitive {
    pages: u64,
    base: u64,
    image: *mut u8,
    extent: usize,
    reads: u8,
    writes: u8,
    pointer: u64,
    offset: u64,
    size: u64,
}
static mut PRIMITIVE: Primitive = Primitive {
    pages: 0, base: 0, image: core::ptr::null_mut(), extent: 0,
    reads: 0, writes: 0, pointer: 0, offset: 0, size: 0,
};

// Explicit System API model: one exclusive logical stable window backed by a
// real native object. These copy bodies model the imports, not the actual VM.
unsafe fn stable64_size() -> i64 {
    let p = unsafe { PRIMITIVE };
    assert!(p.pages <= MAX_PAGES);
    p.pages as i64
}
unsafe fn stable64_grow(_: i64) -> i64 { panic!("growth excluded from symbolic byte I/O") }

unsafe fn stable64_read(destination: i64, offset: i64, size: i64) {
    #[cfg(stable_io_reject)]
    { panic!("rejected request reached a stable I/O import"); }
    #[cfg(not(stable_io_reject))]
    {
    let mut p = unsafe { PRIMITIVE };
    assert!(size >= 0);
    assert!(offset as u64 >= p.base);
    let start = (offset as u64 - p.base) as usize;
    assert!(start <= p.extent && size as usize <= p.extent - start);
    assert!((offset as u64 as u128) + size as u128 <= p.pages as u128 * PAGE as u128);
    p.reads += 1;
    p.pointer = destination as u64;
    p.offset = offset as u64;
    p.size = size as u64;
    unsafe {
        core::ptr::copy_nonoverlapping(p.image.add(start), destination as *mut u8, size as usize);
        PRIMITIVE = p;
    }
    }
}

unsafe fn stable64_write(offset: i64, source: i64, size: i64) {
    #[cfg(stable_io_reject)]
    { panic!("rejected request reached a stable I/O import"); }
    #[cfg(not(stable_io_reject))]
    {
    let mut p = unsafe { PRIMITIVE };
    assert!(size >= 0);
    assert!(offset as u64 >= p.base);
    let start = (offset as u64 - p.base) as usize;
    assert!(start <= p.extent && size as usize <= p.extent - start);
    assert!((offset as u64 as u128) + size as u128 <= p.pages as u128 * PAGE as u128);
    p.writes += 1;
    p.pointer = source as u64;
    p.offset = offset as u64;
    p.size = size as u64;
    unsafe {
        core::ptr::copy_nonoverlapping(source as *const u8, p.image.add(start), size as usize);
        PRIMITIVE = p;
    }
    }
}

fn abort_storage(_: Error) -> ! { panic!("symbolic byte adapter abort") }

unsafe trait Memory {
    fn abort(&self, error: Error) -> !;
    fn len(&self) -> u64;
    fn grow_to(&mut self, bytes: u64) -> Result<()>;
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()>;
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()>;
}

fn outcome(result: Result<()>) -> u8 {
    match result { Ok(()) => 0, Err(Error::Bounds) => 1, Err(Error::Overflow) => 2, _ => 3 }
}
