#[kani::proof]
#[kani::unwind(36)]
fn actual_created_root_and_child_preserve_ownership() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31);
    fixture_write(&store, |scope| {
        let ticket = create(scope, 0, value);
        let root = ticket.reference();
        scope.cx.make_root(ticket)?;
        assert!(store.root() == root.identity && store.slot(root.identity)?.state == backend::ROOT,
            "actual create and make_root publish one root");
        assert!(scope.cx.fixture_pending(root.identity) == 0, "root leaves pending retirement");
        let ticket = create(scope, 1, 29);
        let child = ticket.reference();
        assert!(scope.cx.fixture_pending(child.identity) == 1, "created orphan has one pending owner");
        let fields = root.children(scope, &KEY)?;
        assert!(fields.child.attach(scope, ticket)?.is_none(), "empty actual child slot takes new owner");
        let slot = store.slot(child.identity)?;
        assert!(slot.parent == root.identity && slot.state == backend::ATTACHED,
            "child directory points to its owning parent");
        assert!(fields.child.reference(scope)?.unwrap().identity == child.identity,
            "actual slot and directory child agree");
        assert!(scope.cx.fixture_pending_len() == 0, "attached identities leave pending retirement");
        assert!(root.read(scope, &KEY)?.scalar == value && child.read(scope, &KEY)?.scalar == 29,
            "owned parent and child retain their values");
        kani::cover!(value == 255 && slot.state == backend::ATTACHED, "created full-value parent and child reachable");
        Ok(())
    }).unwrap();
    assert!(DROPS.get() == [0; 6], "published parent and child remain live after transition");
    assert!(live_range_count() == 3, "published tree retains its two cells and one directory buffer");
    scope::assert_quiescent();
    // The ownership-transition export retains this actual published tree.
    // Destruction and complete Context cleanup are separate claims.
    std::mem::forget(store);
    std::mem::forget(directory);
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_global_observer_refuses_wrong_and_retired_ranges() {
    let owner = Box::new_in(73u64, Nyxus);
    let start = (&*owner as *const u64).expose_provenance();
    let end = start + std::mem::size_of::<u64>();
    assert!(cdk_rsx_engine_nyxus::contains(start..end), "real allocation supplies exact containment");
    assert!(!cdk_rsx_engine_nyxus::contains(start..end + 1), "observer rejects extent outside actual owner");
    assert!(*owner == 73 && live_range_count() == 1, "observing containment preserves the owner");
    kani::cover!(cdk_rsx_engine_nyxus::contains(start..end), "real observed allocation is reachable");
    drop(owner);
    assert!(!cdk_rsx_engine_nyxus::contains(start..end) && live_range_count() == 0,
        "released allocation cannot supply containment");
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_created_orphan_retires_once_despite_returned_error() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31);
    let identity = Cell::new(Identity::NONE);
    let result: Result<()> = fixture_write(&store, |scope| {
        let ticket = create(scope, 0, value);
        identity.set(ticket.reference().identity);
        assert!(scope.cx.fixture_pending(ticket.reference().identity) == 1,
            "actual created orphan enters pending retirement once");
        assert!(ticket.reference().read(scope, &KEY)?.scalar == value,
            "created orphan preserves its specified value");
        std::mem::forget(ticket);
        Err(Error::Conversion)
    });
    assert!(result == Err(Error::Conversion), "ordinary error is retained after pending prefix");
    assert!(matches!(store.slot(identity.get()), Err(Error::Stale)), "retired orphan has no live directory entry");
    assert!(DROPS.get() == [1, 0, 0, 0, 0, 0], "created typed orphan destroys exactly once");
    kani::cover!(value == 255 && DROPS.get()[0] == 1, "maximum-value orphan retirement is reachable");
    drop(store);
    drop(directory);
    assert!(live_range_count() == 0, "orphan and directory allocations are returned");
    scope::assert_quiescent();
}
