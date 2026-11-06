#[kani::proof]
#[kani::unwind(36)]
fn root_conversion_moves_same_payload_and_invalidates_source() {
    let value: u8 = kani::any();
    let (_directory, store) = fixture_store(31);
    let (_other_directory, other) = fixture_store(37);
    let neighbor = fixture_write(&other, |scope| {
        let ticket = create(scope, 73);
        let reference = ticket.reference();
        scope.cx.make_root(ticket)?;
        Ok(reference)
    }).unwrap();
    // Same initialized old/new root cells, in one actual Context. Complete
    // cross-frame/public completion remains in the native owning witnesses.
    let next = fixture_write(&store, |scope| {
        let ticket = create(scope, value);
        let original = ticket.reference();
        scope.cx.make_root(ticket)?;
        let before = store.slot(original.identity)?;
        let address = (&*original.read(scope, &OLD)?.payload as *const u8).expose_provenance();
        let data_calls = Cell::new(0);
        let child_calls = Cell::new(0);
        let next = scope.cx.convert_root(original, &OLD, &NEW,
            |upgrade, old| { data_calls.set(data_calls.get() + 1); convert_data(upgrade, old) },
            |_, _, _| { child_calls.set(child_calls.get() + 1); Ok(()) })?;
        let after = store.slot(next.identity)?;
        assert!(next.identity == original.identity, "root identity is preserved");
        assert!(store.root() == original.identity, "root publication keeps the same owner");
        assert!(after.state == backend::ROOT && after.parent == before.parent, "root ownership is preserved");
        assert!(after.binding_epoch == before.binding_epoch + 1, "conversion advances the epoch once");
        assert!(after.semantic == N::CONTRACT && after.physical == N::physical_contract(), "target contracts are installed");
        assert!(data_calls.get() == 1 && child_calls.get() == 1, "typed callbacks consume each source once");
        assert!(OLD_DROPS.get() == 1 && NEW_DROPS.get() == 0, "only converted source token retires");
        assert!(matches!(original.read(scope, &OLD), Err(Error::Stale)), "source binding is stale before typed access");
        {
            let data = next.read(scope, &NEW)?;
            assert!(data.scalar == u16::from(value) + 1 && *data.payload == value, "specified data relation holds");
            assert!((&*data.payload as *const u8).expose_provenance() == address, "same owned allocation moves to target");
        }
        kani::cover!(after.state == backend::ROOT && value == 255, "reachable root conversion at full u8 value");
        Ok(next)
    }).unwrap();
    scope::execute_read(&other, |scope| {
        assert!(neighbor.read(scope, &OLD)?.scalar == 73, "unrelated Store owner is preserved");
        Ok(())
    }).unwrap();
    dispose(&store, next);
    dispose(&other, neighbor);
    assert!(OLD_DROPS.get() == 2 && NEW_DROPS.get() == 1, "each final typed owner is destroyed once");
    scope::assert_quiescent();
}

#[kani::proof]
#[kani::unwind(36)]
fn detached_conversion_rebinds_pending_destructor_before_error_finish() {
    let value: u8 = kani::any();
    let (_directory, store) = fixture_store(31);
    let identity = Cell::new(Identity::NONE);
    let result: Result<()> = fixture_write(&store, |scope| {
        let ticket = create(scope, value);
        let old = ticket.reference();
        identity.set(old.identity);
        // The public Upgrade constructor is private; this adapter calls actual
        // Context::convert with the actual pending ticket created above.
        let next = scope.cx.fixture_convert(ticket, &OLD, &NEW, convert_data, no_children)?;
        assert!(next.reference().identity == old.identity, "detached identity is preserved");
        assert!(store.slot(old.identity)?.state == backend::DETACHED, "converted ticket stays detached");
        assert!(scope.cx.resolve(old) == Err(Error::Stale), "old detached binding is stale");
        assert!(NEW_DROPS.get() == 0, "new owner remains live until finish");
        std::mem::forget(next);
        Err(Error::Conversion)
    });
    assert!(result == Err(Error::Conversion), "ordinary callback error is retained after pending retirement");
    assert!(matches!(store.slot(identity.get()), Err(Error::Stale)), "forgotten target ticket is retired by the actual pending loop");
    assert!(OLD_DROPS.get() == 1 && NEW_DROPS.get() == 1, "pending destructor uses the target physical type exactly once");
    kani::cover!(result == Err(Error::Conversion) && value == 0, "reachable error still finalizes converted orphan");
    scope::assert_quiescent();
}

#[kani::proof]
#[kani::unwind(36)]
fn preconversion_refusals_preserve_owned_source() {
    let (_directory, store) = fixture_store(31);
    fixture_write(&store, |scope| {
        let ticket = create(scope, 19);
        let old = ticket.reference();
        let held = old.read(scope, &OLD)?;
        let failed = scope.cx.convert_root(old, &OLD, &NEW, convert_data, no_children);
        assert!(matches!(failed, Err(Error::Borrowed)), "global loan fence precedes conversion");
        assert!(held.scalar == 19 && OLD_DROPS.get() == 0, "loan refusal preserves old typed data");
        drop(held);
        let failed = scope.cx.convert_root(old, &OLD, &NEW, convert_data, no_children);
        assert!(matches!(failed, Err(Error::NotDetached)), "root conversion rejects detached state before consuming data");
        store.update(old.identity, |slot| slot.binding_epoch = u64::MAX)?;
        let exhausted = ModuleRef { binding_epoch: u64::MAX, ..old };
        let failed = scope.cx.fixture_convert_ref(exhausted, false, &OLD, &NEW, convert_data, no_children);
        assert!(matches!(failed, Err(Error::GenerationExhausted)), "epoch exhaustion rejects before ownership consumption");
        assert!(OLD_DROPS.get() == 0 && NEW_DROPS.get() == 0, "recoverable refusals do not run typed conversion");
        Ok(())
    }).unwrap();
    assert!(OLD_DROPS.get() == 1 && NEW_DROPS.get() == 0, "original pending owner retires with original destructor");
    kani::cover!(OLD_DROPS.get() == 1, "reachable refused conversion has ordinary frame retirement");
}
