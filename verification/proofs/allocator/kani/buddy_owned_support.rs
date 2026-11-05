// Native ownership seed: one typed header and its payload in one page object.
// The seed is admitted directly, not claimed to come from Wasm or PageSource.
use super::*;
use core::mem::MaybeUninit;

// Affine owner of one actual std-allocated address-space object. Allocation,
// alignment, pinning and exclusivity use the explicit native std premise.
struct OwnedPage { base: NonNull<u8> }
impl OwnedPage {
    fn payload(&mut self) -> &mut [MaybeUninit<u8>] {
        unsafe { core::slice::from_raw_parts_mut(self.base.as_ptr().add(512).cast(), PAGE - 512) }
    }
}
impl Drop for OwnedPage {
    fn drop(&mut self) {
        unsafe { std::alloc::dealloc(self.base.as_ptr(), Layout::from_size_align(PAGE, PAGE).unwrap()); }
    }
}
// No Copy/Clone: the mutable loan, not an integer flag, owns these bytes.
struct Span<'a> { bytes: &'a mut [MaybeUninit<u8>] }
const _: () = { assert!(PAGE == 65536 && core::mem::size_of::<PageHeader>() <= 512); };

#[cfg(not(kani))]
static NATIVE_CELL: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
#[cfg(not(kani))]
static NATIVE_LAST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn cell_query() -> usize {
    #[cfg(kani)] { kani::any::<u8>() as usize }
    #[cfg(not(kani))] { NATIVE_CELL.load(std::sync::atomic::Ordering::Relaxed) as usize }
}
fn index_query(length: usize) -> usize {
    #[cfg(kani)] {
        let index = kani::any::<u8>() as usize;
        kani::assume(index < length);
        index
    }
    #[cfg(not(kani))] {
        if NATIVE_LAST.load(std::sync::atomic::Ordering::Relaxed) { length - 1 } else { 0 }
    }
}
fn byte_query(native: u8) -> u8 {
    #[cfg(kani)] { let _ = native; kani::any() }
    #[cfg(not(kani))] { native }
}

fn seed() -> OwnedPage {
    let layout = Layout::from_size_align(PAGE, PAGE).unwrap();
    let raw = unsafe { std::alloc::alloc(layout) };
    assert!(!raw.is_null());
    assert!(raw.addr().is_multiple_of(PAGE));
    let owned = OwnedPage { base: NonNull::new(raw).unwrap() };
    unsafe {
        raw.cast::<PageHeader>().write(PageHeader {
            previous: ptr::null_mut(), next: ptr::null_mut(),
            free: [0, 0, 0, 0, 0, 0, 0, 1u64 << 61], live_spans: 6,
            available: 128, nonempty_words: 128, band: 0,
        });
    }
    owned
}

fn partition<const B: usize, const P: usize>(heap: &AllocatorHeap<B, P>, page: *mut PageHeader,
    header: &PageHeader, acquired: Option<usize>) {
    // Complete single-page world: every nonempty bin has exactly this page,
    // and every free page belongs to its largest-order bin. No hidden page.
    let largest = if acquired == Some(7) { None }
        else if acquired.is_some() { Some(6) } else { Some(7) };
    for band in 0..P {
        for order in 0..8 {
            assert!(heap.pages[band][order] ==
                if band == 0 && largest == Some(order) { page } else { ptr::null_mut() });
        }
    }
    assert!(header.previous.is_null() && header.next.is_null() && header.band == 0);
    assert!(header.live_spans == if acquired.is_some() { 7 } else { 6 });
    assert!(header.available == match largest { Some(7) => 128, Some(6) => 64, _ => 0 });
    assert!(header.nonempty_words == if largest.is_some() { 128 } else { 0 });
    for word in 0..8 {
        let expected = if word != 7 { 0 } else { match largest {
            Some(7) => 1u64 << 61, Some(6) => 1u64 << 59, _ => 0 } };
        assert!(header.free[word] == expected);
    }
    // Independent per-cell forest oracle over the COMPLETE 256-cell domain.
    // Six pre-owned spans cover [512,32768): [512,1024), ... [16384,32768).
    let cell = cell_query();
    let mut count = usize::from(cell < 2);
    for level in 1..7 {
        count += usize::from(cell >= (1usize << level) && cell < (2usize << level));
    }
    if let Some(order) = acquired { count += usize::from(cell >= 128 && cell < 128 + (1usize << order)); }
    let starts = [0usize, 256, 384, 448, 480, 496, 504, 508];
    for level in 0..8 {
        let bit = starts[level] + (cell >> level);
        count += ((header.free[bit / 64] >> (bit % 64)) & 1) as usize;
    }
    assert!(count == 1, "owned, reserved and free extents partition the entire page");
}

struct NoProvider { allocations: u8, releases: u8 }
unsafe impl PageSource for NoProvider {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> {
        self.allocations += 1;
        None
    }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        self.releases += 1;
        panic!("existing live spans forbid physical page retirement");
    }
}

fn acquire<const B: usize, const P: usize, const ORDER: usize>() -> bool {
    let mut owned = seed();
    let page = owned.base.as_ptr().cast::<PageHeader>();
    let mut heap = AllocatorHeap::<B, P>::empty();
    heap.pages[0][7] = page;
    partition(&heap, page, unsafe { &*page }, None);

    let old_index = index_query(32768 - 512);
    let old_byte = byte_query(0xa5);
    unsafe { owned.base.as_ptr().add(512 + old_index).write(old_byte); }
    let mut source = NoProvider { allocations: 0, releases: 0 };
    let result = unsafe { heap.acquire_span(&mut source, ORDER, 0) }.unwrap();
    assert!(result == unsafe { page.cast::<u8>().add(32768) });
    assert!(result.addr().is_multiple_of(256usize << ORDER));
    assert!(source.allocations == 0 && source.releases == 0);
    partition(&heap, page, unsafe { &*page }, Some(ORDER));
    let index = index_query(256usize << ORDER);
    let byte = byte_query(0x5a);
    unsafe { result.add(index).write(byte); }
    assert!(unsafe { result.add(index).read() } == byte);
    // Only after the raw-pointer consumer ends, split the real owning payload
    // into safe disjoint loans. Matching the actual returned origin connects
    // its selected bytes to this nonduplicable token, with no conjured resource.
    let (old, free) = owned.payload().split_at_mut(32768 - 512);
    assert!(result == free.as_mut_ptr().cast::<u8>());
    let (selected, remaining) = free.split_at_mut(256usize << ORDER);
    let token = Span { bytes: selected };
    assert!(unsafe { token.bytes[index].assume_init() } == byte);
    assert!(unsafe { old[old_index].assume_init() } == old_byte);
    assert!(token.bytes.len() == 256usize << ORDER);
    assert!(remaining.len() == if ORDER == 6 { 16384 } else { 0 });
    assert!(source.releases == 0 && unsafe { (*page).live_spans } == 7);
    let complete = heap.pages[0][if ORDER == 6 { 6 } else { 7 }].is_null();
    #[cfg(kani)] kani::cover!(remaining.len() == 32768 - (256usize << ORDER),
        "owning consumer reaches exact free complement");
    #[cfg(kani)] kani::cover!(byte != old_byte,
        "new payload write preserves a distinct existing live byte");
    // Token, remaining-free and old-live loans end before the owning page drops.
    complete
}
