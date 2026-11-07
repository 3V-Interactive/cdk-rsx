#[kani::proof]
#[kani::unwind(4)]
fn actual_read_context_natural_completion() {
    let scalar: u8 = kani::any();
    let ordinary_error: bool = kani::any();
    let (directory, store) = backend::fixture_store(31);
    let result: Result<()> = scope::execute_read(&store, |access| {
        let cx = scope::context(access);
        let block = cdk_rsx_engine_hylix::fixture_block(1, 1);
        let entry = cx.records.selected_publish_decoded(block, Row { scalar, edge: 0 })?;
        assert!(entry.value.borrow().scalar == scalar && cx.records.fixture_shape().0 == 1, "actual read Context owns its nonempty decoded snapshot");
        assert!(scope::with_current(|current| std::ptr::eq(current,cx)) == Some(true), "actual read Active points at its own Context");
        if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }
    });
    assert!(result == if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }, "actual read Context returns its ordinary result after natural cleanup");
    let gone = scope::with_current(|_| ()).is_none();
    assert!(gone, "actual read Active clears before natural Context destruction");
    drop(store);
    drop(directory);
    kani::cover!(scalar == 255 && ordinary_error, "maximum ordinary Err read reaches actual nonempty Context destruction");
    kani::cover!(scalar == 0 && !ordinary_error, "minimum successful read reaches actual nonempty Context destruction");
}
