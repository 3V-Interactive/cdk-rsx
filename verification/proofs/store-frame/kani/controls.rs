#[kani::proof]
#[kani::unwind(4)]
fn actual_context_active_and_loan_controls_from_real_core() {
    let store = Store::default();
    let other = Store::default();
    assert!(store.fixture_constructor_state(), "actual first Core constructor is healthy and provider-free");
    assert!(other.fixture_constructor_state(), "actual neighbor Core constructor is healthy and provider-free");
    scope::frame_controls(&store, &other);
    std::mem::forget(store); std::mem::forget(other);
}
