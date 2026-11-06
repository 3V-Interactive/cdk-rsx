use super::*;

#[kani::proof]
#[kani::unwind(36)]
fn negative_typed_guard_modifies_the_neighbor() {
    let first = TypedOwner::new(5);
    let neighbor = TypedOwner::new(19);
    let (store, id, other) = directory(&first, &neighbor);
    let cx = scope::Context::fixture_new(&store, false);
    let access = cx.fixture_scope();
    let pin = bind(&store, &neighbor, other).read(&access, &KEY).unwrap();
    let mut guard = bind(&store, &first, id).write(&access, &KEY).unwrap();
    *guard = 29;
    assert!(*pin == 19 && cx.count() == 2, "true neighboring owner and loan facts retained");
    kani::cover!(*guard == 29, "negative real typed write reached");
    assert!(*pin == 29, "NEGATIVE_CONTROL_STORE_LOAN_NEIGHBOR");
}

#[kani::proof]
#[kani::unwind(36)]
fn negative_dropped_guard_keeps_a_live_loan() {
    let first = TypedOwner::new(5);
    let neighbor = TypedOwner::new(19);
    let (store, id, _) = directory(&first, &neighbor);
    let cx = scope::Context::fixture_new(&store, false);
    let access = cx.fixture_scope();
    let guard = bind(&store, &first, id).write(&access, &KEY).unwrap();
    drop(guard);
    assert!(cx.completion() == Ok(()), "true final loan fence retained");
    kani::cover!(cx.count() == 0, "negative guard drop reached");
    assert!(cx.count() != 0, "NEGATIVE_CONTROL_STORE_LOAN_DROP");
}

#[kani::proof]
#[kani::unwind(36)]
fn negative_live_guard_passes_completion_fence() {
    let first = TypedOwner::new(5);
    let neighbor = TypedOwner::new(19);
    let (store, id, _) = directory(&first, &neighbor);
    let cx = scope::Context::fixture_new(&store, false);
    let access = cx.fixture_scope();
    let guard = bind(&store, &first, id).read(&access, &KEY).unwrap();
    assert!(cx.count() == 1 && *guard == 5, "true live guard fact retained");
    kani::cover!(cx.completion() == Err(Error::Borrowed), "negative live fence reached");
    assert!(cx.completion() == Ok(()), "NEGATIVE_CONTROL_STORE_LOAN_FENCE");
}

#[kani::proof]
#[kani::unwind(36)]
fn negative_old_epoch_can_obtain_a_typed_guard() {
    let first = TypedOwner::new(5);
    let neighbor = TypedOwner::new(19);
    let (store, id, _) = directory(&first, &neighbor);
    let old = bind(&store, &first, id);
    let cx = scope::Context::fixture_new(&store, false);
    let access = cx.fixture_scope();
    let current = publish_next_epoch(&store, &first, id);
    assert!(matches!(old.read(&access, &KEY), Err(Error::Stale)) && cx.count() == 0, "true stale guard refusal retained");
    kani::cover!(current.binding_epoch == 2, "negative next physical epoch reached");
    assert!(old.read(&access, &KEY).is_ok(), "NEGATIVE_CONTROL_STORE_LOAN_EPOCH");
}
