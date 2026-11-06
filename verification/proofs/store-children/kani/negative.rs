#[kani::proof]
#[kani::unwind(36)]
fn negative_attached_child_remains_pending() {
    let (directory, store) = backend::fixture_store(31);
    let root = fixture_write(&store, |scope| {
        let ticket = create(scope, 0, 12);
        let root = ticket.reference();
        scope.cx.make_root(ticket)?;
        let ticket = create(scope, 1, 29);
        let child = ticket.reference();
        let fields = root.children(scope, &KEY)?;
        fields.child.attach(scope, ticket)?;
        assert!(store.slot(child.identity)?.parent == root.identity, "negative caller reaches actual attached parent");
        kani::cover!(scope.cx.fixture_pending(child.identity) == 0, "negative caller reaches removed pending owner");
        assert!(scope.cx.fixture_pending(child.identity) == 1, "NEGATIVE_CONTROL_STORE_CHILD_PENDING");
        Ok(root)
    }).unwrap();
    fixture_write(&store, |scope| { dispose_root(scope, root); Ok(()) }).unwrap();
    drop(store);
    drop(directory);
}
