#[kani::proof]
fn negative_lease_failure_rolls_back_physical_growth() {
    unsafe { PRIMITIVE = Primitive { pages: 0, fail: false, calls: 0, delta: 0 }; }
    let mut memory = unsafe { StableMemory::acquire() };
    unsafe { stable64_grow(1); }
    let result = memory.grow_to(2 * 65_536);
    assert!(result == Err(Error::Corrupt("stable capacity lease changed")));
    let physical = unsafe { PRIMITIVE };
    assert!(physical.pages == 1, "NEGATIVE_CONTROL_STABLE_PHYSICAL_ROLLBACK");
}
