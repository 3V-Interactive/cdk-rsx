// Bounded reachable histories through the actual span allocator and free bins.
mod spec {
    include!("buddy_support.rs");
}
use super::*;

// One real address-space object, kept alive until every checked span is released.
// This fixture satisfies PageSource's ownership/alignment/pinning contract; it
// intentionally cannot grow. Provider implementation correctness is not proved.
struct Source {
    base: NonNull<u8>,
    owned: bool,
    releases: u8,
}
impl Source {
    fn new() -> Self {
        let layout = Layout::from_size_align(PAGE, PAGE).unwrap();
        let raw = unsafe { std::alloc::alloc(layout) };
        assert!(!raw.is_null());
        assert!(raw.addr().is_multiple_of(PAGE));
        Self { base: unsafe { NonNull::new_unchecked(raw) }, owned: false, releases: 0 }
    }
    fn finish(self) {
        assert!(!self.owned && self.releases == 1);
        unsafe { std::alloc::dealloc(self.base.as_ptr(), Layout::from_size_align(PAGE, PAGE).unwrap()) };
    }
    fn finish_live(self) {
        // Test-domain teardown after dropping its heap, not an allocator release.
        assert!(self.owned && self.releases == 0);
        unsafe { std::alloc::dealloc(self.base.as_ptr(), Layout::from_size_align(PAGE, PAGE).unwrap()) };
    }
}
unsafe impl PageSource for Source {
    unsafe fn allocate_pages(&mut self, count: usize, alignment: usize) -> Option<NonNull<u8>> {
        assert!(count == 1 && alignment == 1);
        if self.owned { return None; }
        self.owned = true;
        Some(self.base)
    }
    unsafe fn release_pages(&mut self, base: NonNull<u8>, count: usize) {
        assert!(self.owned && base == self.base && count == 1);
        self.owned = false;
        self.releases += 1;
    }
}

fn band() -> usize {
    let band: u8 = kani::any();
    kani::assume(band < 3);
    band as usize
}
fn extent(source: &Source, block: *mut u8, order: usize) -> (usize, usize) {
    let offset = block.addr() - source.base.as_ptr().addr();
    let bytes = 256usize << order;
    assert!(offset >= 512 && offset + bytes <= 65_536);
    assert!(offset.is_multiple_of(bytes));
    assert!(block.addr().is_multiple_of(bytes));
    assert!(page_base(block).cast::<u8>() == source.base.as_ptr());
    (offset / 256, bytes / 256)
}

fn empty(heap: &HintedHeap) {
    for band in 0..2 {
        for order in 0..8 { assert!(heap.pages[band][order].is_null()); }
    }
}

// Universally quantified one-cell partition: the symbolic cell ranges over all
// 256 cells. The independent oracle counts free forest ancestors, the reserved
// prefix and the live extents, and requires exactly one covering owner.
fn state(heap: &HintedHeap, source: &Source, band: usize, live: &[(*mut u8, usize)]) {
    assert!(source.owned);
    let page = unsafe { &*source.base.as_ptr().cast::<PageHeader>() };
    assert!(page.live_spans as usize == live.len());
    assert!(page.available == spec::order_summary(page.free));
    assert!(page.nonempty_words == spec::word_summary(page.free));
    assert!(page.free[7] & 0xc000_0000_0000_0000 == 0);
    let page_band = usize::from(band != 0);
    assert!(page.band as usize == page_band);
    assert!(page.previous.is_null() && page.next.is_null());
    let largest = (0..8).rev().find(|&order| page.available & (1 << order) != 0);
    for bin_band in 0..2 {
        for bin in 0..8 {
            let expected = if bin_band == page_band && largest == Some(bin) {
                source.base.as_ptr().cast::<PageHeader>()
            } else { ptr::null_mut() };
            assert!(heap.pages[bin_band][bin] == expected);
        }
    }
    let cell: u8 = kani::any();
    let cell = cell as usize;
    let mut count = usize::from(cell < 2);
    for order in 0..8 {
        let bit = spec::START[order] + (cell >> order);
        count += ((page.free[bit / 64] >> (bit % 64)) & 1) as usize;
    }
    for &(block, order) in live {
        let (start, length) = extent(source, block, order);
        count += usize::from(cell >= start && cell < start + length);
    }
    assert!(count == 1, "reserved, live and free cells partition the page");
}

fn two_spans(first_order: usize, second_order: usize) -> bool {
    let mut source = Source::new();
    let mut heap = HintedHeap::empty();
    let band = band();
    let first = unsafe { heap.acquire_span(&mut source, first_order, band) }.unwrap();
    let second = unsafe { heap.acquire_span(&mut source, second_order, band) };
    if let Some(second) = second {
        state(&heap, &source, band, &[(first, first_order), (second, second_order)]);
        let (a, alen) = extent(&source, first, first_order);
        let (b, blen) = extent(&source, second, second_order);
        assert!(a + alen <= b || b + blen <= a);
        let byte: u8 = kani::any();
        let position: u16 = kani::any();
        kani::assume((position as usize) < (256usize << second_order));
        let witness = unsafe { second.add(position as usize) };
        unsafe { witness.write(byte); heap.release_span(&mut source, first, first_order) };
        assert!(unsafe { witness.read() } == byte);
        state(&heap, &source, band, &[(second, second_order)]);
        unsafe { heap.release_span(&mut source, second, second_order) };
    } else {
        state(&heap, &source, band, &[(first, first_order)]);
        unsafe { heap.release_span(&mut source, first, first_order) };
    }
    empty(&heap);
    source.finish();
    second.is_some()
}
