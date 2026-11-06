use super::*;

#[kani::proof]
#[kani::unwind(36)]
fn actual_guard_bodies_resolve_owned_cells_and_restore_dynamic_loans() {
    let value = kani::any::<u64>();
    let neighbor_value = kani::any::<u64>();
    let first = TypedOwner::new(value);
    let neighbor = TypedOwner::new(neighbor_value);
    let (store, a, b) = directory(&first, &neighbor);
    let reference = bind(&store, &first, a);
    let other = bind(&store, &neighbor, b);
    let cx = scope::Context::fixture_new(&store, false);
    let access = cx.fixture_scope();
    assert!(reference.pointer == first.address() && other.pointer == neighbor.address(), "canonical slots refer to exact initialized typed cells");
    let pin = other.read(&access, &KEY).unwrap();
    let read = reference.read(&access, &KEY).unwrap();
    assert!(*read == value && *pin == neighbor_value && cx.count() == 2, "actual read guards borrow their original cells");
    assert!(matches!(reference.write(&access, &KEY), Err(Error::Borrowed)) && cx.count() == 2, "competing mutable loan refuses without a counter increment");
    assert!(cx.completion() == Err(Error::Borrowed), "live reads reject the actual no-loans fence");
    drop(read);
    let mut write = reference.write(&access, &KEY).unwrap();
    assert!(cx.count() == 2 && *write == value, "write starts after the read guard releases its Ref");
    assert!(matches!(reference.read(&access, &KEY), Err(Error::Borrowed))
        && matches!(reference.write(&access, &KEY), Err(Error::Borrowed)), "live mutable guard rejects both alias modes");
    *write = value.wrapping_add(1);
    assert!(*pin == neighbor_value, "unrelated live typed-cell loan is framed");
    drop(write);
    assert!(cx.count() == 1 && cx.completion() == Err(Error::Borrowed), "remaining neighbor loan keeps the completion fence closed");
    drop(pin);
    assert!(cx.count() == 0 && cx.completion() == Ok(()), "all actual guard Drops restore loan accounting");
    let final_read = reference.read(&access, &KEY).unwrap();
    assert!(*final_read == value.wrapping_add(1), "next read sees the same typed cell after dynamic borrow release");
    kani::cover!(*final_read != value, "real guarded write reached");
    drop(final_read);
    assert!(cx.count() == 0, "final reader releases its loan");
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_read_only_guards_and_preexisting_writer_refusal() {
    let value = kani::any::<u64>();
    let first = TypedOwner::new(value);
    let neighbor = TypedOwner::new(99);
    let (store, id, _) = directory(&first, &neighbor);
    let reference = bind(&store, &first, id);
    let cx = scope::Context::fixture_new(&store, true);
    let access = cx.fixture_read_scope();
    // This preexisting private-cell loan is a supplied native interruption state;
    // no typed Data reference is exposed while it exists, and no retirement runs.
    let cell = unsafe { &*first.pointer };
    let writer = cell.data.try_borrow_mut().unwrap();
    assert!(matches!(reference.read(&access, &KEY), Err(Error::Borrowed)) && cx.count() == 0, "query refuses a preexisting writer before exposing Data");
    drop(writer);
    let first_read = reference.read(&access, &KEY).unwrap();
    let second_read = reference.read(&access, &KEY).unwrap();
    let children = reference.children(&access, &KEY).unwrap();
    assert!(*first_read == value && *second_read == value && *children == (), "read-only aliases and children retain original typed values");
    assert!(cx.count() == 3 && cx.completion() == Err(Error::Borrowed), "query aliases and children retain their frame fence");
    kani::cover!(cx.count() == 3, "three read-only loans reached");
    drop(children);
    drop(first_read);
    drop(second_read);
    assert!(cx.count() == 0 && cx.completion() == Ok(()), "read-only and child guards restore the exact loan count");
}
