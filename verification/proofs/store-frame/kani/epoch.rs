#[kani::proof]
#[kani::unwind(4)]
fn actual_epoch_resolution_in_real_frame_rejects_old_binding() {
    let value: u64 = kani::any();
    let owner = TypedOwner::new(value);
    let store = Store::default();
    assert!(store.fixture_constructor_state(), "actual default Core is healthy with absent provider and empty destructor map");
    let old = supplied(&store, &owner);
    let before = store.slot(old.identity).unwrap();
    let epoch = metadata_next_epoch(before).unwrap();
    store.update(old.identity, |s| s.binding_epoch = epoch).unwrap();
    let next = ModuleRef { binding_epoch: epoch, ..old };
    scope::execute_read(&store, |scope| {
        assert!(scope::records_empty(scope), "actual new Context owns empty FrameRecords");
        assert!(old.read(scope, &KEY).err() == Some(Error::Stale), "actual Core epoch resolution rejects old binding before guard");
        assert!(*next.read(scope, &KEY)? == value, "supplied owner survives epoch metadata update");
        kani::cover!(epoch == 2, "reachable next-epoch metadata in actual frame");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    // Allocations remain live; eventual Core/descriptor-map Drop is outside this frame theorem.
    std::mem::forget(store);
}
