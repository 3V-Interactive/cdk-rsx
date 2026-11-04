include!("model.rs");

#[kani::proof]
fn negative_failed_growth_has_requested_capacity() {
    let observed = observe_growth(0, PAGE, None);
    assert!(observed.1 >= PAGE, "NEGATIVE_CONTROL_STABLE_FAILED_GROWTH");
}
