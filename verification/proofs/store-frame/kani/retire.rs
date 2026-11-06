#[kani::proof]
#[kani::unwind(24)]
fn actual_returned_error_finishes_orphans_and_preserves_neighbor() {
    let value: u64 = kani::any();
    let actor = installed(value);
    let orphan = Cell::new(None);
    let result: Result<()> = actor.with(|scope, root| {
        let ticket = scope.create(&KEY, 41)?;
        orphan.set(Some(ticket.reference()));
        let guard = ticket.reference().read(scope, &KEY)?;
        assert!(*guard == 41, "actual typed orphan is initialized before retirement");
        drop(guard);
        assert!(scope::fence(scope).is_ok(), "retirement starts with no live guard");
        assert!(*root.read(scope, &KEY)? == value, "neighbor owner remains live before finish");
        std::mem::forget(ticket);
        Err(Error::Conversion)
    });
    assert!(result == Err(Error::Conversion), "ordinary Err is returned after finish");
    actor.read(|scope, root| {
        assert!(orphan.get().unwrap().read(scope, &KEY).err() == Some(Error::Stale), "forgotten detached ticket is actually retired");
        assert!(*root.read(scope, &KEY)? == value, "retirement preserves neighbor value");
        kani::cover!(result == Err(Error::Conversion), "reachable error completion with retirement");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
}
