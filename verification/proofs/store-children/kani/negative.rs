#[kani::proof]
#[kani::unwind(36)]
fn negative_attached_child_remains_pending() {
    let (directory, store) = backend::fixture_store(31);
    let tree = SuppliedTree::new(&store, 12);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    cx.fixture_transition(|scope| {
        let ticket = create(scope, 4, 91);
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
