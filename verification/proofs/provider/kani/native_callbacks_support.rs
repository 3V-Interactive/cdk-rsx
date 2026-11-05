use super::*;
use page_pool::{Owner, Pool, PAGE_BYTES as PAGE, ROOT_BYTES};

const IMAGE_PAGES: usize = 5;
const IMAGE_BYTES: usize = IMAGE_PAGES * PAGE;
const INITIAL: u8 = 0;

// Complete production constructors and three real claims establish this image:
// control/root page 0, Store page 1, Runtime page 2, Store page 3, free page 4.
// It never needs a grow or realloc: every operation has five pages available.
pub fn actual_fixture() -> VecMemory {
    let mut image = VecMemory::from_bytes(vec![INITIAL; IMAGE_BYTES]);
    let base = image.bytes.as_ptr();
    image.initialize_retained_storage().unwrap();
    let first = image.allocate_retained_extent(PAGE as u64, PAGE as u64).unwrap();
    let runtime = unsafe { Pool::attach(VecBacking(&mut image.bytes), native_pool_config()) }
        .claim(Owner::Runtime, 1, 1).unwrap();
    let second = image.allocate_retained_extent(PAGE as u64, PAGE as u64).unwrap();
    assert!(first == PAGE as u64 && runtime.start == 2 && runtime.count == 1);
    assert!(second == (3 * PAGE) as u64);
    assert!(image.bytes.as_ptr() == base && image.bytes.len() == IMAGE_BYTES);
    image
}

// Independent geometry for the above actual history, including the provider's
// zero-page-query convention at whole-page boundaries. No bitmap decoding or
// production contains/ceil helper is reused in this oracle.
fn admitted(start: usize, end: usize) -> bool {
    start <= end && end <= IMAGE_BYTES && (
        end <= ROOT_BYTES
        || (PAGE <= start && end <= 2 * PAGE)
        || (3 * PAGE <= start && end <= 4 * PAGE)
        || (start == end && start >= PAGE && start % PAGE == 0))
}

// A reviewed valid saved-image PRECONDITION for the callback checkpoint, not a
// replacement constructor algorithm. Kani starts here, rather than deriving
// this format from initialize/claim. The native witness compares EVERY byte to
// actual_fixture() and reopens/validates it, which is complementary finite
// evidence, not a deductive initialization/history bridge.
pub fn fixture() -> VecMemory {
    let mut bytes = vec![INITIAL; IMAGE_BYTES];
    let header = page_pool::HEADER_OFFSET;
    let owner = header + 64;
    let heads = owner + (page_pool::MAX_PAGES / 32) * 8;
    let ends = heads + (page_pool::MAX_PAGES / 64) * 8;
    let free = ends + (page_pool::MAX_PAGES / 64) * 8;
    let head_summary = free + (page_pool::MAX_PAGES / 2048) * 8;
    let end_summary = head_summary + (page_pool::MAX_PAGES / 4096) * 8;
    // SAFETY: each aligned-format word is inside this owned initialized Vec.
    // Writing no word overlaps root or payload. The native fixture checks the
    // complete physical image against production initialization plus claims.
    let mut word = |offset: usize, value: u64| unsafe {
        core::ptr::write_unaligned(bytes.as_mut_ptr().add(offset).cast::<u64>(), value);
    };
    word(header, IMAGE_PAGES as u64);
    word(header + 8, !(IMAGE_PAGES as u64));
    word(header + 16, 1);
    word(header + 24, !1u64);
    word(header + 32, page_pool::MAX_PAGES as u64);
    word(header + 40, page_pool::METADATA_END as u64);
    word(header + 48, 1);
    word(header + 56, 0);
    // Four one-page runs: Control, Store, Runtime, Store. Free page 4 follows.
    word(owner, 3 | (2 << 2) | (1 << 4) | (2 << 6));
    word(heads, 0b1111);
    word(ends, 0b1111);
    // All owner words have a free slot. Explicit iterator loop is bounded by
    // the real table geometry; no production page constant is reduced.
    for n in 0..page_pool::MAX_PAGES / 2048 { word(free + n * 8, !0); }
    word(head_summary, 1);
    word(end_summary, 1);
    VecMemory { bytes, sparse: true }
}
