#[kani::proof]
#[kani::unwind(4)]
fn actual_nonempty_context_destructor() {
    let scalar: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31);
    {
        let cx = scope::Context::fixture_new(&store);
        let block = cdk_rsx_engine_hylix::fixture_block(1, 1);
        let entry = cx.records.selected_publish_decoded(block, Row { scalar, edge: 0 }).unwrap();
        assert!(entry.value.borrow().scalar == scalar, "natural destructor input owns the decoded scalar");
        assert!(cx.records.fixture_shape().0 == 1, "natural destructor input owns one actual boxed snapshot");
    }
    scope::assert_quiescent();
    drop(store);
    drop(directory);
    kani::cover!(scalar == 255, "maximum row reaches actual nonempty Context destructor");
}
