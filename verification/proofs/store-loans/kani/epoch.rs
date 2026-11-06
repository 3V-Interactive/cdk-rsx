use super::*;

#[kani::proof]
#[kani::unwind(36)]
fn actual_epoch_resolution_rejects_old_binding_before_cell_borrow() {
    let first = TypedOwner::new(kani::any());
    let neighbor = TypedOwner::new(kani::any());
    let (store, id, _) = directory(&first, &neighbor);
    let old = bind(&store, &first, id);
    let cx = scope::Context::fixture_new(&store, false);
    let access = cx.fixture_scope();
    let current = publish_next_epoch(&store, &first, id);
    assert!(current.binding_epoch == 2 && store.slot(id).unwrap().pointer == first.address(), "same physical owner is retained across the selected epoch metadata transition");
    // The exact source resolve gate must win over RefCell's Borrowed result.
    let cell = unsafe { &*first.pointer };
    let writer = cell.data.try_borrow_mut().unwrap();
    assert!(matches!(old.read(&access, &KEY), Err(Error::Stale))
        && matches!(old.write(&access, &KEY), Err(Error::Stale)) && cx.count() == 0, "old epoch rejects before touching the borrowed typed cell");
    drop(writer);
    let read = current.read(&access, &KEY_N).unwrap();
    assert!(current.binding_epoch == 2 && cx.count() == 1, "new epoch obtains exactly one live guard");
    kani::cover!(current.pointer == old.pointer && current.binding_epoch != old.binding_epoch, "same-address stale binding reached");
    drop(read);
    assert!(cx.completion() == Ok(()), "fresh epoch reader releases its frame loan");
}
