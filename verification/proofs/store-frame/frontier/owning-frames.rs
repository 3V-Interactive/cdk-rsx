#[kani::proof]
#[kani::unwind(24)]
fn actual_public_frames_exclude_every_other_store_and_restore_loans() {
    let value: u64 = kani::any();
    let actor = installed(value);
    let other = Store::default();
    actor.read(|scope, root| {
        assert!(scope::active_matches(scope), "actual read context owns global active pointer");
        let first = root.read(scope, &KEY)?;
        let second = root.read(scope, &KEY)?;
        assert!(scope::loans(scope) == 2, "read aliases acquire exact counted loans");
        assert!(other.with(|_| Ok(())).err() == Some(Error::ActiveScope), "another Store write is excluded globally");
        assert!(other.read(|_| Ok(())).err() == Some(Error::ActiveScope), "another Store read is excluded globally");
        assert!(*first == value && *second == value, "immutable aliases preserve owned value");
        drop(first); drop(second);
        assert!(scope::loans(scope) == 0 && scope::fence(scope).is_ok(), "all read guards end before completion");
        kani::cover!(scope::active_matches(scope), "reachable real shared frame");
        Ok(())
    }).unwrap();
    actor.with(|scope, root| {
        let before = scope::loans(scope);
        let writer = root.write(scope, &KEY)?;
        assert!(root.read(scope, &KEY).err() == Some(Error::Borrowed), "write frame dynamically excludes aliases");
        assert!(scope::loans(scope) == before + 1, "failed borrow adds no loan");
        drop(writer);
        assert!(scope::loans(scope) == before, "writer drop restores exact counter");
        Ok(())
    }).unwrap();
    scope::assert_quiescent();
    assert!(other.with(|scope| {
        assert!(actor.root().read(scope, &KEY).err() == Some(Error::WrongNamespace), "wrong Context refuses another Store binding");
        Ok(())
    }).is_ok(), "neighbor frame enters after owning frame completes");
}
