#[kani::proof]
#[kani::unwind(36)]
fn negative_nonunit_child_keeps_old_pending_destructor() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 1);
    let neighbor = Box::new(73u64);
    let old_binding = Cell::new(None);
    let result: Result<()> = fixture_write(&store, |scope| {
        let ticket = create(scope, 2, value);
        let old = ticket.reference(); old_binding.set(Some(old));
        let next = scope.cx.fixture_convert(ticket, &KEY, &NKEY, convert_node, |_, _, _| Ok(()))?;
        assert!(next.reference().identity == old.identity && scope.cx.resolve(old) == Err(Error::Stale),
            "actual detached conversion retains identity and refuses source binding");
        let slot = store.slot(old.identity)?;
        assert!(slot.state == backend::DETACHED && slot.binding_epoch == 2
            && slot.semantic == NewLeaf::CONTRACT && slot.physical == NewLeaf::physical_contract(),
            "actual target type and next epoch replace detached source metadata");
        assert!(next.reference().read(scope, &NKEY)?.scalar == u16::from(value) + 1,
            "converted target data satisfies specified value relation");
        assert!(scope.cx.fixture_pending(old.identity) == 1 && DROPS.get() == [0, 0, 1, 0, 0, 0]
            && TARGET_DROPS.get() == [0; 6], "old data consumes once and new owner remains pending");
        std::mem::forget(next);
        Err(Error::Conversion)
    });
    let old = old_binding.get().unwrap();
    assert!(result == Err(Error::Conversion), "ordinary error retains actual target pending drain");
    assert!(store.resolve_bound(old.identity, old.pointer, old.binding_epoch) == Err(Error::Stale),
        "finished converted orphan refuses its original binding");
    assert!(DROPS.get() == [0, 0, 1, 0, 0, 0] && TARGET_DROPS.get() == [0, 0, 1, 0, 0, 0],
        "actual pending destructor replacement destroys target type once");
    assert!(*neighbor == 73 && live_range_count() == 1, "target retirement preserves native neighbor and directory");
    kani::cover!(value == 255 && TARGET_DROPS.get()[2] == 1,
        "converted nonunit child target destruction is reachable");
    drop(store); drop(directory); drop(neighbor);
    assert!(live_range_count() == 0, "actual converted leaf and directory allocations are returned");
    assert!(TARGET_DROPS.get()[2] == 0, "NEGATIVE_CONTROL_STORE_TARGET_DESTRUCTOR");
    scope::assert_quiescent();
}
