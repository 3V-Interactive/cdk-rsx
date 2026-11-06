#[kani::proof]
#[kani::unwind(4)]
fn actual_read_frame_derives_global_exclusion_for_typed_aliases() {
    let value: u64 = kani::any();
    let owner = TypedOwner::new(value);
    let store = Store::default();
    assert!(store.fixture_constructor_state(), "actual default Core is healthy with absent provider and empty destructor map");
    let root = supplied(&store, &owner);
    let other = Store::default();
    assert!(other.fixture_constructor_state(), "actual neighbor Core is healthy with absent provider and empty destructor map");
    scope::execute_read(&store, |scope| {
        assert!(scope::records_empty(scope), "actual new Context owns empty FrameRecords");
        assert!(scope::active_matches(scope) && scope::mode(scope), "actual read context owns global active pointer and mode");
        let first = root.read(scope, &KEY)?;
        let second = root.read(scope, &KEY)?;
        assert!(scope::loans(scope) == 2, "read aliases acquire exact counted loans");
        assert!(scope::execute_write(&other, |_| Ok(())).err() == Some(Error::ActiveScope), "another Store write is excluded globally");
        assert!(scope::execute_read(&other, |_| Ok(())).err() == Some(Error::ActiveScope), "another Store read is excluded globally");
        assert!(*first == value && *second == value, "immutable aliases preserve owned value");
        drop(first); drop(second);
        assert!(scope::loans(scope) == 0 && scope::fence(scope).is_ok(), "all read guards end before completion");
        kani::cover!(scope::active_matches(scope), "reachable real shared frame");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    std::mem::forget(store); std::mem::forget(other);
}
#[kani::proof]
#[kani::unwind(4)]
fn actual_write_frame_preserves_dynamic_counter_on_failed_alias() {
    let owner = TypedOwner::new(kani::any());
    let store = Store::default();
    assert!(store.fixture_constructor_state(), "actual default Core is healthy with absent provider and empty destructor map");
    let root = supplied(&store, &owner);
    scope::execute_write(&store, |scope| {
        assert!(scope::records_empty(scope), "actual new Context owns empty FrameRecords");
        assert!(!scope::mode(scope) && scope::active_matches(scope), "actual write frame creates active write mode");
        let writer = root.write(scope, &KEY)?;
        assert!(root.read(scope, &KEY).err() == Some(Error::Borrowed), "write frame dynamically excludes aliases");
        assert!(scope::loans(scope) == 1, "failed borrow adds no loan");
        drop(writer);
        assert!(scope::loans(scope) == 0 && scope::fence(scope).is_ok(), "writer drop restores exact counter before finish");
        kani::cover!(scope::active_matches(scope), "reachable real dynamic write frame");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    std::mem::forget(store);
}
#[kani::proof]
#[kani::unwind(4)]
fn actual_error_completion_releases_active_for_neighbor_context() {
    let owner = TypedOwner::new(7);
    let store = Store::default();
    assert!(store.fixture_constructor_state(), "actual default Core is healthy with absent provider and empty destructor map");
    let root = supplied(&store, &owner);
    let other = Store::default();
    assert!(other.fixture_constructor_state(), "actual neighbor Core is healthy with absent provider and empty destructor map");
    let result: Result<()> = scope::execute_write(&store, |scope| {
        assert!(scope::records_empty(scope), "actual new Context owns empty FrameRecords");
        assert!(scope::fence(scope).is_ok(), "empty write frame has no outstanding loan");
        Err(Error::Conversion)
    });
    assert!(result == Err(Error::Conversion), "returned error survives exact actual completion");
    scope::assert_quiescent();
    assert!(scope::execute_write(&other, |scope| {
        assert!(root.read(scope, &KEY).err() == Some(Error::WrongNamespace), "wrong Context refuses another Store binding");
        kani::cover!(scope::active_matches(scope), "reachable neighbor after actual error completion");
        Ok(())
    }).is_ok(), "neighbor frame enters after owning frame completes");
    std::mem::forget(store); std::mem::forget(other);
}
