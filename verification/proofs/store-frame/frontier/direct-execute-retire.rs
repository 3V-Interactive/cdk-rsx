#[kani::proof]
#[kani::unwind(4)]
fn actual_returned_error_finishes_orphans_and_preserves_neighbor() {
    let value: u64 = kani::any();
    let owner = TypedOwner::new(value);
    let store = Store::default();
    assert!(store.fixture_constructor_state(), "actual default Core is healthy with absent provider and empty destructor map");
    let root = supplied(&store, &owner);
    let orphan = Cell::new(None);
    let result: Result<()> = scope::execute_write(&store, |scope| {
        assert!(scope::records_empty(scope), "actual new Context owns empty FrameRecords");
        let cell = Box::new(PhysicalModule::<M> { data: RefCell::new(41), children: () });
        let reference = scope::admit_pending(scope, Box::into_raw(cell));
        orphan.set(Some(reference));
        let guard = reference.read(scope, &KEY)?;
        assert!(*guard == 41, "supplied typed orphan is initialized before retirement");
        drop(guard);
        assert!(scope::fence(scope).is_ok(), "retirement starts with no live guard");
        assert!(*root.read(scope, &KEY)? == value, "neighbor owner remains live before finish");
        Err(Error::Conversion)
    });
    assert!(result == Err(Error::Conversion), "ordinary Err is returned after actual finish");
    scope::execute_read(&store, |scope| {
        assert!(scope::records_empty(scope), "actual new Context owns empty FrameRecords");
        assert!(orphan.get().unwrap().read(scope, &KEY).err() == Some(Error::Stale), "actual release retires supplied pending cell");
        assert!(*root.read(scope, &KEY)? == value, "retirement preserves neighbor value");
        kani::cover!(result == Err(Error::Conversion), "reachable error completion with retirement");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    // Allocations remain live; eventual Core/descriptor-map Drop is outside this frame theorem.
    std::mem::forget(store);
}
