#[kani::proof]
#[kani::unwind(4)]
fn actual_single_snapshot_natural_context_cleanup() {
    let scalar: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31);
    scope::execute_write(&store, |scope| {
        let block = cdk_rsx_engine_hylix::fixture_block(1, 1);
        let entry = scope.cx.records.selected_publish_decoded(block, Row { scalar, edge: 0 })?;
        assert!(entry.value.borrow().scalar == scalar, "actual nonempty snapshot exists in the live Context");
        assert!(scope.cx.records.fixture_shape().0 == 1, "actual Context owns exactly one boxed snapshot");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    drop(store);
    drop(directory);
    kani::cover!(scalar == 255, "maximum clean row reaches natural Context and retained directory destruction");
}
