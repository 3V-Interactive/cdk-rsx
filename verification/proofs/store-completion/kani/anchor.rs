#[kani::proof]
#[kani::unwind(4)]
fn actual_seeded_vtable_public_query_cleanup() {
    // Independent real erased owner seeds the exact concrete destructor in
    // the verifier's reachable call graph. It replaces no frame operation.
    let owner: Box<dyn BufferedValue> = Box::new(Buffered {
        value: RefCell::new(Row { scalar: 19, edge: 0 }), dirty: Cell::new(false) });
    drop(owner);
    let scalar: u8 = kani::any();
    let ordinary_error: bool = kani::any();
    let (directory, store) = backend::fixture_store(31);
    let image = Image::new();
    let events = image.events.clone();
    let store = store.with_hylix(image).unwrap();
    let result: Result<()> = store.read(|access| {
        let cx = scope::context(access);
        let block = cdk_rsx_engine_hylix::fixture_block(1, 1);
        cx.records.selected_publish_decoded(block, Row { scalar, edge: 0 })?;
        assert!(cx.records.fixture_shape().0 == 1, "single query owns one actual boxed snapshot");
        if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }
    });
    assert!(result == if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }, "single query returns its ordinary result after cleanup");
    assert!(cdk_rsx_engine_hylix::context_id().is_err() && scope::with_current(|_| ()).is_none(), "single query naturally clears both TLS contexts");
    assert!(events.begins.get() == 1 && events.read_begins.get() == 1 && events.discards.get() == 1, "single query begins and discards its provider once");
    drop(store);
    assert!(events.provider_drops.get() == 1, "single query Store drops its provider once");
    drop(directory);
    kani::cover!(scalar == 255 && ordinary_error, "single ordinary Err query reaches natural nonempty cleanup");
    kani::cover!(scalar == 0 && !ordinary_error, "single successful query reaches natural nonempty cleanup");
}
