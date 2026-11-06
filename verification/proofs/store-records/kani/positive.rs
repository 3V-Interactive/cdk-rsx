#[kani::proof]
#[kani::unwind(16)]
fn actual_boxed_cache_survives_growth_and_loan_refusal() {
    let value: u8 = kani::any();
    let (before, after) = cache_growth(value);
    assert!(before == after, "actual cached pointee address stays stable across Vec growth");
    kani::cover!(value == 255 && before == after, "maximum-value cache growth is reachable");
}

#[kani::proof]
#[kani::unwind(16)]
fn actual_buffered_any_roundtrip_preserves_row() {
    let scalar: u8 = kani::any();
    let owner = Box::new(Buffered { value: RefCell::new(Row { scalar, edge: 0 }), dirty: Cell::new(false) });
    let address = (&*owner as *const Buffered<Row>).addr();
    let erased: Box<dyn BufferedValue> = owner;
    let borrowed = erased.as_any().downcast_ref::<Buffered<Row>>().unwrap();
    assert!((borrowed as *const Buffered<Row>).addr() == address, "actual Any projection preserves boxed allocation address");
    let guard = borrowed.value.borrow();
    assert!(!erased.unborrowed() && guard.scalar == scalar, "actual BufferedValue observes live typed borrow");
    drop(guard);
    assert!(erased.unborrowed(), "actual BufferedValue observes completed borrow");
    let restored = erased.into_any().downcast::<Buffered<Row>>().unwrap();
    assert!((&*restored as *const Buffered<Row>).addr() == address, "actual Any owner downcast preserves exact Box");
    let value = restored.value.into_inner();
    assert!(value.scalar == scalar && value.edge == 0, "typed value moves out without alteration");
    kani::cover!(scalar == 255, "maximum-value Any ownership roundtrip is reachable");
}

#[kani::proof]
#[kani::unwind(16)]
fn actual_seeded_cache_growth_take_and_finish() {
    let value: u8 = kani::any();
    let (before, after) = seeded_cache_growth(value);
    assert!(before == after, "actual cached address stays stable across publication growth");
    kani::cover!(value == 255 && before == after, "maximum-value seeded cache lifecycle is reachable");
}
