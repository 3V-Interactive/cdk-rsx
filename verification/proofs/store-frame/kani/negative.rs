#[kani::proof]
#[kani::unwind(4)]
fn negative_other_store_can_enter_during_shared_read() {
    let owner = TypedOwner::new(7);
    let store = Store::default();
    assert!(store.fixture_constructor_state(), "actual default Core is healthy with absent provider and empty destructor map");
    let root = supplied(&store, &owner);
    let other = Store::default();
    assert!(other.fixture_constructor_state(), "actual neighbor Core is healthy with absent provider and empty destructor map");
    scope::execute_read(&store, |scope| {
        assert!(scope::records_empty(scope), "actual new Context owns empty FrameRecords");
        let guard = root.read(scope, &KEY)?;
        let nested = scope::execute_write(&other, |_| Ok(()));
        assert!(*guard == 7, "negative retains real read view");
        kani::cover!(nested == Err(Error::ActiveScope), "nested denial is reachable");
        assert!(nested.is_ok(), "NEGATIVE_CONTROL_STORE_FRAME_CONTEXT");
        Ok(())
    }).unwrap();
    std::mem::forget(store);
    std::mem::forget(other);
}
#[kani::proof]
#[kani::unwind(4)]
fn negative_forgotten_loan_passes_fence() {
    let store = Store::default();
    assert!(store.fixture_constructor_state(), "actual default Core is healthy with absent provider and empty destructor map");
    let result = scope::forgotten_fence(&store);
    assert!(result == Err(Error::Borrowed), "actual forgotten loan refuses completion");
    kani::cover!(result == Err(Error::Borrowed), "forgotten loan refusal is reachable");
    assert!(result.is_ok(), "NEGATIVE_CONTROL_STORE_FRAME_LOAN");
    scope::assert_quiescent();
    std::mem::forget(store);
}
#[kani::proof]
#[kani::unwind(4)]
fn negative_stale_binding_reads_after_epoch_change() {
    let owner = TypedOwner::new(7);
    let store = Store::default();
    assert!(store.fixture_constructor_state(), "actual default Core is healthy with absent provider and empty destructor map");
    let old = supplied(&store, &owner);
    store.update(old.identity, |s| s.binding_epoch = 2).unwrap();
    let next = ModuleRef { binding_epoch: 2, ..old };
    scope::execute_read(&store, |scope| {
        assert!(scope::records_empty(scope), "actual new Context owns empty FrameRecords");
        let stale = old.read(scope, &KEY);
        assert!(*next.read(scope, &KEY)? == 7, "negative retains typed payload after epoch metadata change");
        kani::cover!(stale.as_ref().err() == Some(&Error::Stale), "old epoch refusal is reachable");
        assert!(stale.is_ok(), "NEGATIVE_CONTROL_STORE_FRAME_EPOCH");
        Ok(())
    }).unwrap();
    std::mem::forget(store);
}
