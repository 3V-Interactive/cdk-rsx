mod numeric { include!("../shared/ceil64.rs"); }
#[kani::proof]
fn negative_ceil64_truncates_partial_word() {
    let value: usize = kani::any();
    kani::assume(value % 64 != 0);
    let result = numeric::ceil64(value);
    kani::cover!(value == 63, "partial word witness for wrong rounding");
    assert!(result == value / 64, "NEGATIVE_CONTROL_BUDDY_CEIL64_TRUNCATES");
}
