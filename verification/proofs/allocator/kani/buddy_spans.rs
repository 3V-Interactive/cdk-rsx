// Unqualified bounded-history research harnesses; see the engine workstream.
include!("buddy_span_support.rs");

macro_rules! pair {
    ($name:ident, $first:literal, $second:literal, $success:literal) => {
        #[kani::proof]
        #[kani::unwind(10)]
        fn $name() {
            let success = two_spans($first, $second);
            assert!(success == $success);
            kani::cover!(success == $success, "stated two-span outcome is reachable");
        }
    };
}
pair!(two_minimum_spans, 0, 0, true);
pair!(minimum_then_maximum, 0, 7, true);
pair!(maximum_then_minimum, 7, 0, true);
pair!(split_next_order, 1, 0, true);
pair!(second_maximum_fails, 7, 7, false);

#[kani::proof]
#[kani::unwind(10)]
fn full_depth_split_and_coalesce() {
    let mut source = Source::new();
    let mut heap = HintedHeap::empty();
    let band = band();
    // Occupy every initially free lower order. The next minimum request must
    // split the sole order-seven node all the way down to order zero.
    let a = unsafe { heap.acquire_span(&mut source, 1, band) }.unwrap();
    let b = unsafe { heap.acquire_span(&mut source, 2, band) }.unwrap();
    let c = unsafe { heap.acquire_span(&mut source, 3, band) }.unwrap();
    let d = unsafe { heap.acquire_span(&mut source, 4, band) }.unwrap();
    let e = unsafe { heap.acquire_span(&mut source, 5, band) }.unwrap();
    let f = unsafe { heap.acquire_span(&mut source, 6, band) }.unwrap();
    let split = unsafe { heap.acquire_span(&mut source, 0, band) }.unwrap();
    assert!(split.addr() - source.base.as_ptr().addr() == 32_768);
    state(&heap, &source, band, &[(a, 1), (b, 2), (c, 3), (d, 4), (e, 5), (f, 6), (split, 0)]);
    unsafe { a.write(0xb7); heap.release_span(&mut source, split, 0) };
    assert!(unsafe { a.read() } == 0xb7);
    state(&heap, &source, band, &[(a, 1), (b, 2), (c, 3), (d, 4), (e, 5), (f, 6)]);
    let page = unsafe { &*source.base.as_ptr().cast::<PageHeader>() };
    assert!(page.free[7] & 0x3000_0000_0000_0000 == 0x2000_0000_0000_0000);
    assert!(page.available == 0x80);
    kani::cover!(page.available == 0x80, "seven-level split coalesces to the maximum order");
    unsafe {
        heap.release_span(&mut source, a, 1);
        heap.release_span(&mut source, b, 2);
        heap.release_span(&mut source, c, 3);
        heap.release_span(&mut source, d, 4);
        heap.release_span(&mut source, e, 5);
        heap.release_span(&mut source, f, 6);
    }
    empty(&heap);
    source.finish();
}
