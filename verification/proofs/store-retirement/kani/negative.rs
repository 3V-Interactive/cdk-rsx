#[kani::proof]
#[kani::unwind(36)]
fn negative_parent_retirement_loses_descendant() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 4);
    let tree = SuppliedTree::new(&store, value);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    supplied_detached_child(&cx, &tree);
    let parent = tree.child.reference;
    let descendant = tree.grandchild.reference;
    assert!(cx.fixture_pending(parent.identity) == 1 && cx.fixture_pending(descendant.identity) == 0,
        "only removed parent initially has pending responsibility");
    assert!(cx.fixture_step() == Ok(true), "actual pending step consumes its parent entry");
    assert!(matches!(store.slot(parent.identity), Err(Error::Stale))
        && cx.resolve(parent) == Err(Error::Stale), "actual parent destruction refuses old bound reference");
    assert!(cx.fixture_pending(parent.identity) == 0 && cx.fixture_pending(descendant.identity) == 1
        && cx.fixture_pending_len() == 1, "typed ChildSlot drop enqueues descendant exactly once");
    let descendant_slot = store.slot(descendant.identity).unwrap();
    assert!(descendant_slot.parent.is_none() && descendant_slot.state == backend::DETACHED
        && cx.resolve(descendant).is_ok(), "actual retiring detaches the still-owned descendant");
    assert!(DROPS.get() == [0, 1, 0, 0, 0, 0] && tree.grandchild.scalar() == 41,
        "only parent dies and descendant retains its original typed value");
    assert!(store.root() == tree.root.identity() && tree.root.fields().child.fixture_identity().is_none()
        && tree.root.fields().sibling.fixture_identity() == tree.sibling.identity()
        && store.slot(tree.sibling.identity()).unwrap().parent == tree.root.identity(),
        "actual parent release preserves root and sibling owning edges");
    assert!(tree.root.scalar() == value && tree.sibling.scalar() == 73 && live_range_count() == 4,
        "parent release frames other genuine typed owners and directory");
    kani::cover!(value == 255 && DROPS.get()[1] == 1 && cx.fixture_pending_len() == 1,
        "actual parent destruction with descendant enqueue is reachable");
    assert!(cx.fixture_pending_len() == 0, "NEGATIVE_CONTROL_STORE_RECURSIVE_RETIREMENT");
    scope::assert_quiescent();
    std::mem::forget(store);
    std::mem::forget(directory);
}
