#[kani::proof]
fn sole_owner_failure_then_retry() {
    let old: u64 = kani::any();
    kani::assume(old <= MAX_PAGES);
    unsafe { PRIMITIVE = Primitive { pages: old, fail: true, size_calls: 0, grow_calls: 0, delta: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    let request: u64 = kani::any();
    let first = outcome(memory.grow_to(request));
    let failed = unsafe { PRIMITIVE };
    assert!(memory.len() == old * PAGE && failed.pages == old);
    assert!(failed.size_calls == 1);
    unsafe { PRIMITIVE.fail = false; }
    let second = outcome(memory.grow_to(request));
    let retried = unsafe { PRIMITIVE };
    let rounded = ((request as u128 + PAGE as u128 - 1) / PAGE as u128) * PAGE as u128;
    if request <= old * PAGE {
        assert!(first == 0 && second == 0);
        assert!(retried.grow_calls == 0 && memory.len() == old * PAGE);
    } else if rounded > u64::MAX as u128 {
        assert!(first == 1 && second == 1);
        assert!(retried.grow_calls == 0 && memory.len() == old * PAGE);
    } else {
        let pages = (rounded / PAGE as u128) as u64;
        assert!(first == 2 && second == 0);
        assert!(failed.grow_calls == 1 && retried.grow_calls == 2);
        assert!(retried.delta == pages - old);
        assert!(retried.pages == pages && memory.len() == rounded as u64);
    }
    assert!(retried.size_calls == 1);
    kani::cover!(first == 2 && second == 0 && retried.delta == MAX_PAGES,
                 "sole owner retries maximum failed growth successfully");
    kani::cover!(first == 0 && old == 0 && retried.grow_calls == 0,
                 "empty sole owner admits a zero-byte no-op");
    kani::cover!(first == 1 && second == 1,
                 "overflow retries make no physical growth call");
}

#[kani::proof]
fn two_handle_interference_full_domain() {
    let old: u64 = kani::any();
    let interference: u64 = kani::any();
    kani::assume(old < MAX_PAGES && interference > 0 && interference <= MAX_PAGES - old);
    unsafe { PRIMITIVE = Primitive { pages: old, fail: false, size_calls: 0, grow_calls: 0, delta: 0 }; }
    let mut first = unsafe { StableMemory::acquire() };
    // Deliberately violates acquire's lifetime-exclusive caller contract.
    let mut stale = unsafe { StableMemory::acquire() };
    assert!(outcome(first.grow_to((old + interference) * PAGE)) == 0);
    let fail: bool = kani::any();
    unsafe { PRIMITIVE.fail = fail; }
    let request: u64 = kani::any();
    let result = outcome(stale.grow_to(request));
    let p = unsafe { PRIMITIVE };
    let rounded = ((request as u128 + PAGE as u128 - 1) / PAGE as u128) * PAGE as u128;
    assert!(stale.len() == old * PAGE);
    assert!(first.len() == (old + interference) * PAGE);
    assert!(p.size_calls == 2);
    if request <= old * PAGE {
        assert!(result == 0 && p.grow_calls == 1 && p.pages == old + interference);
    } else if rounded > u64::MAX as u128 {
        assert!(result == 1 && p.grow_calls == 1 && p.pages == old + interference);
    } else {
        let target = (rounded / PAGE as u128) as u64;
        assert!(p.grow_calls == 2 && p.delta == target - old);
        if fail || target as u128 + interference as u128 > MAX_PAGES as u128 {
            assert!(result == 2 && p.pages == old + interference);
        } else {
            assert!(result == 3 && p.pages == target + interference);
        }
    }
    kani::cover!(result == 0 && old > 0,
                 "stale fitting request succeeds without detecting interference");
    kani::cover!(result == 1,
                 "stale overflowing request rejects before observing interference");
    kani::cover!(result == 2 && fail,
                 "physical failure masks stale count mismatch as capacity error");
    kani::cover!(result == 2 && !fail,
                 "stale delta can exhaust modeled representable physical capacity");
    kani::cover!(result == 3 && p.pages > old + interference,
                 "mismatch detection follows successful physical growth");
}

#[kani::proof]
fn stale_retries_repeat_physical_growth() {
    let old: u64 = kani::any();
    let interference: u64 = kani::any();
    let delta: u64 = kani::any();
    kani::assume(interference > 0 && delta > 0);
    kani::assume(old as u128 + interference as u128 + 2 * delta as u128 <= MAX_PAGES as u128);
    unsafe { PRIMITIVE = Primitive { pages: old, fail: false, size_calls: 0, grow_calls: 0, delta: 0 }; }
    let mut first = unsafe { StableMemory::acquire() };
    // Diagnostic trace, not an admitted safe use of two exclusive adapters.
    let mut stale = unsafe { StableMemory::acquire() };
    assert!(outcome(first.grow_to((old + interference) * PAGE)) == 0);
    let request = (old + delta) * PAGE;
    assert!(outcome(stale.grow_to(request)) == 3);
    let once = unsafe { PRIMITIVE };
    assert!(once.pages == old + interference + delta);
    assert!(stale.len() == old * PAGE);
    assert!(outcome(stale.grow_to(request)) == 3);
    let twice = unsafe { PRIMITIVE };
    assert!(twice.pages == old + interference + 2 * delta);
    assert!(twice.grow_calls == 3 && twice.size_calls == 2 && twice.delta == delta);
    assert!(stale.len() == old * PAGE && first.len() == (old + interference) * PAGE);
    kani::cover!(twice.pages == MAX_PAGES,
                 "repeated stale retries reach maximum represented physical capacity");
}

#[kani::proof]
fn orderly_reacquisition_observes_current_capacity() {
    let old: u64 = kani::any();
    let first_delta: u64 = kani::any();
    let second_delta: u64 = kani::any();
    kani::assume(old as u128 + first_delta as u128 + second_delta as u128 <= MAX_PAGES as u128);
    unsafe { PRIMITIVE = Primitive { pages: old, fail: false, size_calls: 0, grow_calls: 0, delta: 0 }; }
    let mut first = unsafe { StableMemory::acquire() };
    assert!(outcome(first.grow_to((old + first_delta) * PAGE)) == 0);
    drop(first);
    // The caller transfers its assumed sole authority after ending the old handle.
    let mut next = unsafe { StableMemory::acquire() };
    assert!(next.len() == (old + first_delta) * PAGE);
    assert!(outcome(next.grow_to((old + first_delta + second_delta) * PAGE)) == 0);
    let p = unsafe { PRIMITIVE };
    assert!(next.len() == p.pages * PAGE);
    assert!(p.pages == old + first_delta + second_delta && p.size_calls == 2);
    assert!(p.grow_calls == u8::from(first_delta > 0) + u8::from(second_delta > 0));
    kani::cover!(p.pages == MAX_PAGES && first_delta > 0 && second_delta > 0,
                 "ordered owner transfer preserves maximum-domain growth");
    kani::cover!(old == 0 && first_delta == 0 && second_delta == 0,
                 "ordered empty owner transfer needs no growth");
}
