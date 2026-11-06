#[kani::proof]
#[kani::unwind(36)]
fn negative_pending_drain_keeps_descendant_live() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 4);
    let tree = SuppliedTree::new(&store, value);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    // Supplied valid post-detachment ownership state; constructor/clear history
    // is not part of this retirement theorem. All four cells are real owners.
    supplied_detached_child(&cx, &tree);
    let parent = tree.child.reference;
    let descendant = tree.grandchild.reference;
    let result: Result<()> = scope::selected_execute_write(&cx, |scope| {
        assert!(scope.cx.fixture_pending(parent.identity) == 1
            && scope.cx.fixture_pending(descendant.identity) == 0,
            "only detached parent initially has pending responsibility");
        assert!(store.slot(descendant.identity)?.parent == parent.identity
            && tree.child.fields().child.fixture_identity() == descendant.identity,
            "actual parent owns the attached descendant before drain");
        assert!(DROPS.get() == [0; 6], "both real subtree cells begin live");
        Err(Error::Conversion)
    });
    assert!(result == Err(Error::Conversion), "ordinary error still drains pending subtree");
    assert!(matches!(store.slot(parent.identity), Err(Error::Stale))
        && matches!(store.slot(descendant.identity), Err(Error::Stale)),
        "removed parent and dynamically enqueued descendant have no live slots");
    assert!(cx.resolve(parent) == Err(Error::Stale) && cx.resolve(descendant) == Err(Error::Stale),
        "both old bound references are refused after actual destruction");
    assert!(DROPS.get() == [0, 1, 1, 0, 0, 0],
        "actual typed parent and descendant each destroy exactly once");
    assert!(cx.fixture_retirement_completed(), "actual pending prefix ends quiescent with empty records");
    assert!(store.root() == tree.root.identity()
        && store.slot(tree.root.identity()).unwrap().state == backend::ROOT,
        "unrelated root remains published");
    assert!(tree.root.fields().child.fixture_identity().is_none()
        && tree.root.fields().sibling.fixture_identity() == tree.sibling.identity()
        && store.slot(tree.sibling.identity()).unwrap().parent == tree.root.identity(),
        "sibling owning field and directory edge are preserved");
    assert!(tree.root.scalar() == value && tree.sibling.scalar() == 73 && live_range_count() == 3,
        "surviving typed values and directory allocation remain owned");
    kani::cover!(value == 255 && DROPS.get()[2] == 1 && cx.fixture_pending_len() == 0,
        "dynamically enqueued descendant retirement is reachable");
    assert!(DROPS.get()[2] == 0, "NEGATIVE_CONTROL_STORE_RECURSIVE_RETIREMENT");
    scope::assert_quiescent();
    std::mem::forget(store);
    std::mem::forget(directory);
}
