#[kani::proof]
#[kani::unwind(36)]
fn actual_nonunit_conversion_adopts_converts_and_omits() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 4);
    let tree = ConversionTree::new(&store, value);
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    cx.fixture_transition(|scope| {
        let next = scope.cx.convert_root(tree.parent, &PKEY, &QKEY, convert_node, convert_child_fields)?;
        assert!(next.identity == tree.parent.identity && store.root() == next.identity,
            "nonunit parent conversion preserves published identity");
        assert!(cx.resolve(tree.parent) == Err(Error::Stale)
            && cx.resolve(tree.changed.reference) == Err(Error::Stale),
            "source parent and converted child bindings become stale");
        assert!(cx.resolve(tree.retained.reference).is_ok(), "adopted child keeps its existing bound identity");
        let fields = next.children(scope, &QKEY)?;
        let retained = fields.retained.reference(scope)?.unwrap();
        let changed = fields.changed.reference(scope)?.unwrap();
        assert!(retained.identity == tree.retained.identity() && changed.identity == tree.changed.identity(),
            "actual destination ownership fields name the same retained child identities");
        assert!(store.slot(retained.identity)?.parent == next.identity
            && store.slot(changed.identity)?.parent == next.identity,
            "both retained directory edges name the converted parent");
        assert!(next.read(scope, &QKEY)?.scalar == u16::from(value) + 1
            && changed.read(scope, &NKEY)?.scalar == 42 && retained.read(scope, &KEY)?.scalar == 29,
            "specified parent and child data relations hold");
        assert!(store.slot(next.identity)?.binding_epoch == 2 && store.slot(changed.identity)?.binding_epoch == 2,
            "both actual conversions advance their binding epoch once");
        let removed = store.slot(tree.removed.identity())?;
        assert!(removed.state == backend::DETACHED && removed.parent.is_none()
            && cx.fixture_pending(tree.removed.identity()) == 1 && cx.fixture_pending_len() == 1,
            "old nonadopted child enters pending retirement exactly once");
        assert!(DROPS.get() == [1, 0, 1, 0, 0, 0] && TARGET_DROPS.get() == [0; 6],
            "actual conversions consume old data while retained target owners remain live");
        kani::cover!(value == 255 && cx.fixture_pending_len() == 1,
            "nonunit adoption conversion and intentional omission are reachable");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    std::mem::forget(store); std::mem::forget(directory);
}
