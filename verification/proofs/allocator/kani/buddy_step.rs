// Actual failure branch, with pointwise framing instead of large array scans.
use super::*;

struct Exhausted { calls: usize }
unsafe impl PageSource for Exhausted {
    unsafe fn allocate_pages(&mut self, count: usize, alignment: usize) -> Option<NonNull<u8>> {
        assert!(count == 1 && alignment == 1);
        self.calls += 1;
        None
    }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        assert!(false, "exhausted source has no live pages");
    }
}

#[kani::proof]
#[kani::unwind(10)]
fn exhausted_source_keeps_empty_heap() {
    let order: u8 = kani::any();
    let band: u8 = kani::any();
    let page_band: u8 = kani::any();
    let query_order: u8 = kani::any();
    let slot_band: u8 = kani::any();
    let slot: u8 = kani::any();
    kani::assume(order < 8 && band < 3 && page_band < 2 && query_order < 8
        && slot_band < 3 && slot < 77);
    let mut source = Exhausted { calls: 0 };
    let mut heap = HintedHeap::empty();
    let result = unsafe { heap.acquire_span(&mut source, order as usize, band as usize) };
    assert!(result.is_none() && source.calls == 1);
    assert!(heap.pages[page_band as usize][query_order as usize].is_null());
    assert!(heap.partial[slot_band as usize][slot as usize].is_null());
    kani::cover!(order == 7 && band == 2 && query_order == 0 && order != query_order && slot == 76,
        "independent bin and final partial slot survive largest failed request");
}
