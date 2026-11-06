#[kani::proof]
#[kani::unwind(36)]
fn negative_attached_child_remains_pending() {
    let (directory, store) = backend::fixture_store(31, 4);
    let tree = SuppliedTree::new(&store, 12);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    supplied_detached_child(&cx, &tree);
    cx.fixture_transition(|scope| {
        let ticket = scope.cx.fixture_ticket(tree.child.reference);
        let child = ticket.reference();
        tree.root.fields().child.attach(scope, ticket)?;
        assert!(store.slot(child.identity)?.parent == tree.root.identity(), "negative caller reaches actual attached parent");
        kani::cover!(scope.cx.fixture_pending(child.identity) == 0, "negative caller reaches removed pending owner");
        assert!(scope.cx.fixture_pending(child.identity) == 1, "NEGATIVE_CONTROL_STORE_CHILD_PENDING");
        Ok(())
    }).unwrap();
    std::mem::forget(store);
    std::mem::forget(directory);
}

#[kani::proof]
#[kani::unwind(36)]
fn negative_taken_child_remains_in_field() {
    let (directory, store) = backend::fixture_store(31, 4);
    let tree = SuppliedTree::new(&store, 12);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    cx.fixture_transition(|scope| {
        let ticket = tree.root.fields().child.take(scope)?.unwrap();
        assert!(ticket.reference().identity == tree.child.identity(), "negative take reaches exact detached owner");
        kani::cover!(tree.root.fields().child.fixture_identity().is_none(), "negative take reaches emptied field");
        assert!(tree.root.fields().child.fixture_identity() == tree.child.identity(), "NEGATIVE_CONTROL_STORE_CHILD_FIELD");
        Ok(())
    }).unwrap();
    std::mem::forget(store);
    std::mem::forget(directory);
}
