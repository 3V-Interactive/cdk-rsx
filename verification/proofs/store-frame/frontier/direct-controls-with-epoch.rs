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
#[kani::proof]
#[kani::unwind(4)]
fn actual_core_epoch_resolution_rejects_old_binding_in_active_context() {
    let owner = TypedOwner::new(kani::any());
    let store = Store::default();
    assert!(store.fixture_constructor_state(), "actual epoch Core constructor is healthy and provider-free");
    let old = supplied(&store, &owner);
    store.update(old.identity, |s| s.binding_epoch = 2).unwrap();
    let next = ModuleRef { binding_epoch: 2, ..old };
    assert!(scope::retained_resolve(&store, old) == Err(Error::Stale), "actual active Context rejects stale epoch");
    assert!(scope::retained_resolve(&store, next) == Ok(owner.address()), "actual active Context resolves current epoch under supplied typed ownership");
    kani::cover!(store.slot(old.identity).unwrap().binding_epoch == 2, "reachable changed epoch in actual Core");
    std::mem::forget(store);
}
