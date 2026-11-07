fn query_completion(scalar: u8, ordinary_error: bool) -> (bool, bool) {
    let (directory, store) = backend::fixture_store(31);
    let mut image = Image::new();
    let block = image.allocate(2).unwrap();
    image.write(block, 0, &[scalar, 0]).unwrap();
    let events = image.events.clone();
    let store = store.with_hylix(image).unwrap();
    let mut first_epoch = 0;
    let first: Result<()> = store.read(|access| {
        let cx = scope::context(access);
        first_epoch = cdk_rsx_engine_hylix::context::context_id().unwrap();
        assert!(first_epoch != 0, "actual public query enters the provider epoch");
        assert!(scope::with_current(|current| std::ptr::eq(current, cx)) == Some(true), "actual Store TLS points at this query Context");
        let entry = cx.records.selected_publish_decoded(block, Row { scalar, edge: 0 })?;
        assert!(entry.value.borrow().scalar == scalar && cx.records.fixture_shape().0 == 1, "actual public query owns one initialized boxed snapshot");
        if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }
    });
    assert!(first == if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }, "ordinary query result survives natural owning cleanup");
    let provider_gone = cdk_rsx_engine_hylix::context::context_id().is_err();
    assert!(provider_gone && scope::with_current(|_| ()).is_none(), "actual query clears both provider and Store TLS");
    let second_empty = store.read(|access| {
        let cx = scope::context(access);
        let epoch = cdk_rsx_engine_hylix::context::context_id().unwrap();
        assert!(epoch > first_epoch, "actual subsequent query gets a fresh provider epoch");
        let empty = cx.records.fixture_shape() == (0, 0);
        assert!(empty, "actual subsequent query starts without the prior snapshot");
        Ok(empty)
    }).unwrap();
    assert!(events.begins.get() == 2 && events.read_begins.get() == 2 && events.discards.get() == 2, "actual query provider begins and discards each frame exactly once");
    scope::assert_quiescent();
    drop(store);
    assert!(events.provider_drops.get() == 1, "actual final Store owner destroys its provider exactly once");
    drop(directory);
    (second_empty, provider_gone)
}
