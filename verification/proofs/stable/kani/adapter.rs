#[kani::proof]
fn actual_adapter_exclusive_growth() {
    let old: u64 = kani::any();
    kani::assume(old <= MAX_PAGES);
    let fail: bool = kani::any();
    unsafe { PRIMITIVE = Primitive { pages: old, fail, calls: 0, delta: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    assert!(memory.len() == old * 65_536);
    let request: u64 = kani::any();
    let result = memory.grow_to(request);
    let physical = unsafe { PRIMITIVE };
    let rounded = ((request as u128 + 65_535) / 65_536) * 65_536;
    if request <= old * 65_536 {
        assert!(result == Ok(()));
        assert!(physical.calls == 0 && physical.pages == old);
        assert!(memory.len() == old * 65_536);
    } else if rounded > u64::MAX as u128 {
        assert!(result == Err(Error::Overflow));
        assert!(physical.calls == 0 && physical.pages == old);
        assert!(memory.len() == old * 65_536);
    } else {
        let pages = (rounded / 65_536) as u64;
        assert!(physical.calls == 1 && physical.delta == pages - old);
        if fail {
            assert!(result == Err(Error::Capacity));
            assert!(physical.pages == old && memory.len() == old * 65_536);
        } else {
            assert!(result == Ok(()));
            assert!(physical.pages == pages && memory.len() == rounded as u64);
        }
    }
    kani::cover!(result == Ok(()) && physical.calls == 1 && physical.delta == MAX_PAGES,
                 "adapter admits maximum representable growth delta");
    kani::cover!(result == Err(Error::Capacity), "stable64 minus one maps to capacity");
    kani::cover!(result == Err(Error::Overflow), "arithmetic overflow makes no System API call");
}

#[kani::proof]
fn actual_adapter_stale_lease_physical_growth_witness() {
    unsafe { PRIMITIVE = Primitive { pages: 0, fail: false, calls: 0, delta: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    // Deliberate violation of acquire's lifetime-exclusive safety requirement.
    let external_previous = unsafe { stable64_grow(1) };
    assert!(external_previous == 0);
    let result = memory.grow_to(2 * 65_536);
    let physical = unsafe { PRIMITIVE };
    assert!(result == Err(Error::Corrupt("stable capacity lease changed")));
    assert!(memory.len() == 0);
    assert!(physical.pages == 3);
    assert!(physical.calls == 2 && physical.delta == 2);
    kani::cover!(memory.len() == 0 && physical.pages == 3,
                 "lease failure preserves cache after physical growth");
}
