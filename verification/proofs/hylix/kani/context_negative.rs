#[kani::proof]
#[kani::unwind(20)]
fn negative_returned_error_discards_instead_of_finishing() {
    let mut storage = TraceStorage::new(0);
    let returned = using(&mut storage, || -> Result<()> { Err(Error::Bounds) });
    assert!(returned.is_err());
    assert!(storage.events.get() == 0x15, "NEGATIVE_CONTROL_HYLIX_ERR_DISCARDS");
}
#[kani::proof]
#[kani::unwind(20)]
fn negative_query_calls_finish() {
    let storage = TraceStorage::new(0);
    using_read(&storage, || Ok(())).unwrap();
    assert!(storage.events.get() == 0x63, "NEGATIVE_CONTROL_HYLIX_QUERY_FINISHES");
}
#[kani::proof]
#[kani::unwind(20)]
fn negative_stale_guard_can_publish() {
    EPOCH.set(2);
    LOANS.set(0);
    let guard = ContextLoan { epoch: 1, _local: core::marker::PhantomData };
    assert!(guard.check().is_ok(), "NEGATIVE_CONTROL_HYLIX_STALE_GUARD_ACCEPTED");
}
