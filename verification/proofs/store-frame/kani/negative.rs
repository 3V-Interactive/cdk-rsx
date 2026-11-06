#[kani::proof]
#[kani::unwind(4)]
fn negative_other_store_can_enter_during_active_context() {
    let store = Store::default();
    let other = Store::default();
    assert!(store.fixture_constructor_state() && other.fixture_constructor_state(), "negative retains actual healthy Core constructors");
    let result = scope::nested_refusal(&store, &other);
    assert!(result == Err(Error::ActiveScope), "actual other-Store Context is refused by global Active");
    kani::cover!(result == Err(Error::ActiveScope), "actual global context refusal is reachable");
    assert!(result.is_ok(), "NEGATIVE_CONTROL_STORE_FRAME_CONTEXT");
    std::mem::forget(store); std::mem::forget(other);
}
#[kani::proof]
#[kani::unwind(4)]
fn negative_forgotten_loan_passes_fence() {
    let store = Store::default();
    assert!(store.fixture_constructor_state(), "negative forgotten-loan Core is healthy and provider-free");
    let result = scope::forgotten_fence(&store);
    assert!(result == Err(Error::Borrowed), "actual forgotten Loan refuses no-loans fence");
    kani::cover!(result == Err(Error::Borrowed), "actual forgotten-loan refusal is reachable");
    assert!(result.is_ok(), "NEGATIVE_CONTROL_STORE_FRAME_LOAN");
    std::mem::forget(store);
}
#[kani::proof]
#[kani::unwind(4)]
fn negative_stale_binding_resolves_after_epoch_change() {
    let owner = TypedOwner::new(7);
    let store = Store::default();
    assert!(store.fixture_constructor_state(), "negative stale-binding Core is healthy and provider-free");
    let old = supplied(&store, &owner);
    store.update(old.identity, |s| s.binding_epoch = 2).unwrap();
    let result = scope::retained_resolve(&store, old);
    assert!(result == Err(Error::Stale), "actual current Core rejects old epoch");
    kani::cover!(result == Err(Error::Stale), "actual old-epoch refusal is reachable");
    assert!(result.is_ok(), "NEGATIVE_CONTROL_STORE_FRAME_EPOCH");
    std::mem::forget(store);
}
