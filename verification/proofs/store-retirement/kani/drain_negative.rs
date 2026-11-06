#[kani::proof]
#[kani::unwind(36)]
fn negative_leaf_pending_drain_uses_no_destructor() {
    let value: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31, 3);
    // Separate supplied valid post-parent ownership state; real cells and
    // directory insertions, but no claim of the preceding first-step history.
    let root = SuppliedCell::new(&store, 0, value);
    let orphan = SuppliedCell::new(&store, 2, 41);
    let sibling = SuppliedCell::new(&store, 3, 73);
    store.update(root.identity(), |slot| slot.state = backend::ROOT).unwrap();
    store.set_root(root.identity());
    store.update(sibling.identity(), |slot| { slot.state = backend::ATTACHED; slot.parent = root.identity(); }).unwrap();
    root.fields().sibling.fixture_seed(sibling.identity());
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(&store));
    cx.fixture_seed_pending(orphan.reference);
    let result: Result<()> = scope::selected_execute_write(&cx, |_| Err(Error::Conversion));
    assert!(result == Err(Error::Conversion), "ordinary returned error still runs actual leaf drain");
    assert!(matches!(store.slot(orphan.identity()), Err(Error::Stale))
        && cx.resolve(orphan.reference) == Err(Error::Stale), "retired leaf old identity and binding refuse");
    assert!(DROPS.get() == [0, 0, 1, 0, 0, 0], "actual pending leaf destructor runs exactly once");
    assert!(cx.fixture_retirement_completed(), "actual leaf loop drains its sole pending owner");
    assert!(store.root() == root.identity() && root.fields().child.fixture_identity().is_none()
        && root.fields().sibling.fixture_identity() == sibling.identity()
        && store.slot(sibling.identity()).unwrap().parent == root.identity(),
        "leaf drain preserves unrelated root and sibling ownership");
    assert!(root.scalar() == value && sibling.scalar() == 73 && live_range_count() == 3,
        "leaf drain preserves other real typed values and directory allocation");
    kani::cover!(value == 255 && DROPS.get()[2] == 1 && cx.fixture_pending_len() == 0,
        "leaf pending drain with surviving sibling is reachable");
    assert!(DROPS.get()[2] == 0, "NEGATIVE_CONTROL_STORE_DESCENDANT_DRAIN");
    scope::assert_quiescent();
    std::mem::forget(store);
    std::mem::forget(directory);
}
