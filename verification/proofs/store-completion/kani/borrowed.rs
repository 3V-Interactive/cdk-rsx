#[kani::proof]
#[kani::unwind(4)]
fn actual_borrowed_provider_query_cleanup() {
    let scalar: u8 = kani::any();
    let ordinary_error: bool = kani::any();
    let (directory, store) = backend::fixture_store(31);
    let image = Image::new();
    let events = image.events.clone();
    let result: Result<()> = cdk_rsx_engine_hylix::using_read(&image, || {
        Ok(scope::execute_read(&store, |access| {
            let cx = scope::context(access);
            let block = cdk_rsx_engine_hylix::fixture_block(1, 1);
            cx.records.selected_publish_decoded(block, Row { scalar, edge: 0 })?;
            assert!(cx.records.fixture_shape().0 == 1, "borrowed provider query owns one actual boxed snapshot");
            if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }
        }))
    }).unwrap();
    assert!(result == if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }, "borrowed provider query preserves its ordinary result");
    assert!(cdk_rsx_engine_hylix::context_id().is_err() && scope::with_current(|_| ()).is_none(), "borrowed provider query clears both actual TLS contexts");
    assert!(events.begins.get() == 1 && events.read_begins.get() == 1 && events.discards.get() == 1, "borrowed query begins and discards its actual provider once");
    drop(image);
    assert!(events.provider_drops.get() == 1, "borrowed query provider naturally drops once");
    drop(store);
    drop(directory);
    kani::cover!(scalar == 255 && ordinary_error, "borrowed provider ordinary Err reaches natural nonempty cleanup");
    kani::cover!(scalar == 0 && !ordinary_error, "borrowed provider success reaches natural nonempty cleanup");
}
