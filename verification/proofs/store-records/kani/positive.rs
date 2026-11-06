#[kani::proof]
#[kani::unwind(16)]
fn actual_boxed_cache_survives_growth_and_loan_refusal() {
    let value: u8 = kani::any();
    let (before, after) = cache_growth(value);
    assert!(before == after, "actual cached pointee address stays stable across Vec growth");
    kani::cover!(value == 255 && before == after, "maximum-value cache growth is reachable");
}
