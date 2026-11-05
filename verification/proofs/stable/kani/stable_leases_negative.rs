#[kani::proof]
fn negative_stale_noop_renews_capacity() {
    unsafe { PRIMITIVE = Primitive { pages: 1, fail: false, size_calls: 0, grow_calls: 0, delta: 0 }; }
    let mut first = unsafe { StableMemory::acquire() };
    // Both negative controls deliberately violate acquire's exclusive-authority contract.
    let mut stale = unsafe { StableMemory::acquire() };
    assert!(outcome(first.grow_to(2 * PAGE)) == 0);
    assert!(outcome(stale.grow_to(PAGE)) == 0);
    let p = unsafe { PRIMITIVE };
    assert!(p.pages == 2 && p.grow_calls == 1 && p.size_calls == 2);
    kani::cover!(stale.len() == PAGE && p.pages == 2,
                 "negative no-op control reaches a successful stale handle");
    assert!(stale.len() == p.pages * PAGE, "NEGATIVE_CONTROL_STABLE_NOOP_RENEWS_CAPACITY");
}

#[kani::proof]
fn negative_stale_retry_reuses_previous_growth() {
    unsafe { PRIMITIVE = Primitive { pages: 0, fail: false, size_calls: 0, grow_calls: 0, delta: 0 }; }
    let mut first = unsafe { StableMemory::acquire() };
    let mut stale = unsafe { StableMemory::acquire() };
    assert!(outcome(first.grow_to(PAGE)) == 0);
    assert!(outcome(stale.grow_to(PAGE)) == 3);
    assert!(unsafe { PRIMITIVE.pages } == 2);
    assert!(outcome(stale.grow_to(PAGE)) == 3);
    let p = unsafe { PRIMITIVE };
    assert!(stale.len() == 0 && p.grow_calls == 3 && p.size_calls == 2);
    kani::cover!(p.pages == 3, "negative stale retry control reaches repeated physical growth");
    assert!(p.pages == 2, "NEGATIVE_CONTROL_STABLE_RETRY_REUSES_GROWTH");
}
