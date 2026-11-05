mod numeric { include!("../shared/ceil64.rs"); }
// Explicit numeric stdlib bridge used only with divisor64 by buddy geometry.
#[kani::proof]
fn ceil64_matches_wide_rounding() {
    let value: usize = kani::any();
    let result = numeric::ceil64(value);
    assert!(result as u128 == (value as u128 + 63) / 64);
    assert!(value <= 256 && result <= 4 || value > 256);
    kani::cover!(value == 0 && result == 0, "zero input has zero ceiling");
    kani::cover!(value == usize::MAX, "maximum native value without addition overflow");
    kani::cover!(value == 63 && result == 1, "nonmultiple rounds upward");
    kani::cover!(value == 256 && result == 4, "largest buddy input");
}
