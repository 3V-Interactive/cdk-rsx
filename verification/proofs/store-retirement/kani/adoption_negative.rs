#[kani::proof]
#[kani::unwind(36)]
fn negative_nonunit_parent_omission_is_not_pending() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 3);
    let tree = AdoptionTree::new(&store, value);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    cx.fixture_transition(|scope| {
        let next = scope.cx.convert_root(tree.parent, &PKEY, &QKEY, convert_node, adopt_and_omit)?;
        assert!(next.identity == tree.parent.identity && store.root() == next.identity,
            "nonunit parent conversion preserves published identity");
        assert!(cx.resolve(tree.parent) == Err(Error::Stale), "converted parent old binding becomes stale");
        let fields = next.children(scope, &QKEY)?;
        let retained = fields.retained.reference(scope)?.unwrap();
        assert!(retained.identity == tree.retained.identity() && cx.resolve(tree.retained.reference).is_ok()
            && store.slot(retained.identity)?.parent == next.identity,
            "adopted child preserves its identity binding and parent edge");
        assert!(fields.changed.reference(scope)?.is_none(), "unused target field remains empty");
        assert!(next.read(scope, &QKEY)?.scalar == u16::from(value) + 1
            && retained.read(scope, &KEY)?.scalar == 29, "parent conversion and retained data relations hold");
        let removed = store.slot(tree.removed.identity())?;
        assert!(removed.state == backend::DETACHED && removed.parent.is_none()
            && cx.fixture_pending(tree.removed.identity()) == 1 && cx.fixture_pending_len() == 1,
            "actual source child-group drop enqueues only omitted child");
        assert!(store.slot(next.identity)?.binding_epoch == 2 && DROPS.get() == [1, 0, 0, 0, 0, 0]
            && TARGET_DROPS.get() == [0; 6], "old parent data consumes once and target owners remain live");
        kani::cover!(value == 255 && cx.fixture_pending_len() == 1,
            "nonunit parent conversion adoption and omission are reachable");
        Ok(())
    }).unwrap();
    assert!(cx.fixture_pending_len() == 0, "NEGATIVE_CONTROL_STORE_NONUNIT_OMISSION");
    scope::assert_quiescent();
    std::mem::forget(store); std::mem::forget(directory);
}
