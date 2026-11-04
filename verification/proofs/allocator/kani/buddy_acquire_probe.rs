// Solver decomposition probe, not a qualified allocator result.
include!("buddy_span_support.rs");

#[kani::proof]
fn fresh_minimum_exact_header() {
    let mut source = Source::new();
    let mut heap = HintedHeap::empty();
    let block = unsafe { heap.acquire_span(&mut source, 0, 0) }.unwrap();
    assert!(block == unsafe { source.base.as_ptr().add(512) });
    let page = unsafe { &*source.base.as_ptr().cast::<PageHeader>() };
    assert!(page.free[0] == 8);
    assert!(page.free[1] == 0 && page.free[2] == 0 && page.free[3] == 0);
    assert!(page.free[4] == 0 && page.free[5] == 0 && page.free[6] == 2);
    assert!(page.free[7] == 0x2202_0002_0000_0002);
    assert!(page.live_spans == 1 && page.band == 0);
    assert!(page.available == 0xfd && page.nonempty_words == 0xc1);
    assert!(page.previous.is_null() && page.next.is_null());
    assert!(heap.pages[0][7] == source.base.as_ptr().cast::<PageHeader>());
    kani::cover!(page.available == 0xfd, "minimum split has its exact expected forest");
    drop(heap);
    source.finish_live();
}
