use super::*;
use page_pool::{Owner, Pool, PAGE_BYTES as PAGE, ROOT_BYTES};

const IMAGE_PAGES: usize = 5;
const IMAGE_BYTES: usize = IMAGE_PAGES * PAGE;
const INITIAL: u8 = 0xa5;

// Complete production constructors and three real claims establish this image:
// control/root page 0, Store page 1, Runtime page 2, Store page 3, free page 4.
// It never needs a grow or realloc: every operation has five pages available.
pub fn fixture() -> VecMemory {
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
