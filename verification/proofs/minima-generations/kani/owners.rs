use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn actual_full_width_owner_validation_frames_tables() {
    let g: u64 = kani::any();
    let other: u64 = kani::any();
    kani::assume(g > 0 && other > 0);
    let root = root_fixture(&[Owner { generation: g, next_free: LIVE }, Owner { generation: other, next_free: LIVE }], 0, &[], 0);
    let id = CollectionId { domain: kani::any(), owner: kani::any(), generation: kani::any() };
    let expected = id.domain == 7 && ((id.owner == 0 && id.generation == g) || (id.owner == 1 && id.generation == other));
    assert!(root.validate(id).is_ok() == expected);
    let state = root.inner.authority.borrow();
    assert!(state.owners.len() == 2 && state.free_owners == 0);
    assert!(state.owners[0].generation == g && state.owners[0].next_free == LIVE);
    assert!(state.owners[1].generation == other && state.owners[1].next_free == LIVE);
    assert!(state.slots.is_empty() && state.free == 0 && state.linear.is_empty());
    kani::cover!(id.owner == 0 && expected, "canonical live owner validates");
    kani::cover!(id.owner == u64::MAX && !expected, "full-width outside owner rejects without a table mutation");
}
#[kani::proof]
#[kani::unwind(40)]
fn actual_empty_owner_allocation_and_retirement() {
    let root = root_fixture(&[], 0, &[], 0);
    let owner = empty_owner(&root);
    let id = owner.authority.owner;
    assert!(id.owner == 0 && id.generation == 1 && root.validate(id).is_ok());
    drop(owner);
    assert!(root.validate(id).is_err());
    let state = root.inner.authority.borrow();
    assert!(state.free_owners == 1 && state.owners[0].generation == 1 && state.owners[0].next_free == 0);
    assert!(state.slots.is_empty() && state.free == 0);
    kani::cover!(state.owners.len() == 1, "actual empty Collection allocation and Drop retire one owner");
}
#[kani::proof]
#[kani::unwind(40)]
fn actual_owner_reuse_and_exhaustion_preserve_neighbor() {
    let g: u64 = kani::any();
    let neighbor: u64 = kani::any();
    kani::assume(g > 0 && g < u64::MAX && neighbor > 0);
    let root = root_fixture(&[Owner { generation: g, next_free: 0 }, Owner { generation: neighbor, next_free: LIVE }], 1, &[], 0);
    let owner = empty_owner(&root);
    let old = owner.authority.owner;
    assert!(old.owner == 0 && old.generation == g + 1 && root.validate(old).is_ok());
    drop(owner);
    assert!(root.validate(old).is_err());
    let next = empty_owner(&root);
    let id = next.authority.owner;
    assert!(if g == u64::MAX - 1 { id.owner == 2 && id.generation == 1 }
            else { id.owner == 0 && id.generation == g + 2 });
    assert!(root.validate(old).is_err() && root.validate(id).is_ok());
    assert!(owner_neighbor(&root) == (neighbor, LIVE));
    kani::cover!(g == 1 && id.generation == 3, "actual owner reuse increments the selected generation");
    kani::cover!(g == u64::MAX - 1 && id.owner == 2, "exhausted owner is excluded and a fresh identity is allocated");
    drop(next);
}
