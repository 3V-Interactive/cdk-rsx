#[kani::proof]
#[kani::unwind(4)]
fn actual_dual_erased_owner_cleanup() {
    let scalar: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31);
    let image = Image::new();
    let events = image.events.clone();
    let store = store.with_hylix(image).unwrap();
    {
        let cx = scope::Context::fixture_new(&store);
        let block = cdk_rsx_engine_hylix::fixture_block(1, 1);
        cx.records.selected_publish_decoded(block, Row { scalar, edge: 0 }).unwrap();
        assert!(cx.records.fixture_shape().0 == 1, "dual owner input has one actual boxed snapshot");
    }
    drop(store);
    assert!(events.provider_drops.get() == 1, "dual owner cleanup destroys the concrete provider once");
    drop(directory);
    kani::cover!(scalar == 255, "maximum row reaches both erased owner destructors");
}
