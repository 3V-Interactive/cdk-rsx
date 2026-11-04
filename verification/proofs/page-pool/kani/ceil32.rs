include!("../shared/count_model.rs");

#[kani::proof]
fn ceil32_matches_wide_arithmetic() {
    let value: usize = kani::any();
    assert!(value.div_ceil(32) == ceil32_model(value));
    kani::cover!(value == 0, "empty scan is reachable");
    kani::cover!(value == usize::MAX, "maximum native input is reachable");
    kani::cover!(value == 32, "exact word boundary is reachable");
    kani::cover!(value == 33, "partial final word is reachable");
}
