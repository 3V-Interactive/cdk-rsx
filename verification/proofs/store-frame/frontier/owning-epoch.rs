#[kani::proof]
#[kani::unwind(24)]
fn actual_conversion_invalidates_binding_and_preserves_neighbor() {
    let value: u64 = kani::any();
    let actor = installed(value);
    let neighbor = installed(23);
    let old = actor.root();
    let next = actor.upgrade(&KEY, &KEY, |_, data| Ok(data), |_, _, _| Ok(())).unwrap();
    next.read(|scope, root| {
        assert!(old.read(scope, &KEY).err() == Some(Error::Stale), "actual converter changes epoch before old guard access");
        assert!(*root.read(scope, &KEY)? == value, "identity conversion preserves owned payload");
        kani::cover!(root.binding_epoch == old.binding_epoch + 1, "reachable real next epoch");
        Ok(())
    }).unwrap();
    neighbor.read(|scope, root| {
        assert!(*root.read(scope, &KEY)? == 23, "conversion leaves another Store payload unchanged");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
}
