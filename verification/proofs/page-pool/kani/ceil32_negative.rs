#[kani::proof]
fn negative_ceil32_rounds_down() {
    let value: usize = kani::any();
    kani::cover!(value % 32 == 0, "floor can agree on an exact word");
    kani::cover!(value % 32 != 0, "partial final word is reachable");
    assert!(value.div_ceil(32) == value / 32, "NEGATIVE_CONTROL_CEIL32");
}
