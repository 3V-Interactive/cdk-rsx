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
