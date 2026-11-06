#[kani::proof]
#[kani::unwind(24)]
fn negative_other_store_can_enter_during_shared_read() {
    let actor = installed(7);
    let other = Store::default();
    actor.read(|scope, root| {
        let guard = root.read(scope, &KEY)?;
        let nested = other.with(|_| Ok(()));
        assert!(*guard == 7, "negative retains real read view");
        kani::cover!(nested == Err(Error::ActiveScope), "nested denial is reachable");
        assert!(nested.is_ok(), "NEGATIVE_CONTROL_STORE_FRAME_CONTEXT");
        Ok(())
    }).unwrap();
}
#[kani::proof]
#[kani::unwind(24)]
fn negative_forgotten_loan_passes_fence() {
    let store = Store::default();
    let result = scope::forgotten_fence(&store);
    assert!(result == Err(Error::Borrowed), "actual forgotten loan refuses completion");
    kani::cover!(result == Err(Error::Borrowed), "forgotten loan refusal is reachable");
    assert!(result.is_ok(), "NEGATIVE_CONTROL_STORE_FRAME_LOAN");
    scope::assert_quiescent();
}
#[kani::proof]
#[kani::unwind(24)]
fn negative_stale_binding_reads_after_conversion() {
    let actor = installed(7);
    let old = actor.root();
    let next = actor.upgrade(&KEY, &KEY, |_, data| Ok(data), |_, _, _| Ok(())).unwrap();
    next.read(|scope, root| {
        let stale = old.read(scope, &KEY);
        assert!(*root.read(scope, &KEY)? == 7, "negative retains actual converted payload");
        kani::cover!(stale.as_ref().err() == Some(&Error::Stale), "old epoch refusal is reachable");
        assert!(stale.is_ok(), "NEGATIVE_CONTROL_STORE_FRAME_EPOCH");
        Ok(())
    }).unwrap();
}
