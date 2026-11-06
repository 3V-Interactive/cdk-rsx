use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn selected_empty_owner_allocation_and_retirement() {
    let mut state = authority_fixture(&[], 0, &[], 0);
    let owner = allocated_owner(&mut state);
    let id = owner.id;
    assert!(id.owner == 0 && id.generation == 1 && selected_validate(&state, 7, id).is_ok());
    owner.retire(&mut state);
    assert!(selected_validate(&state, 7, id).is_err());
    assert!(state.free_owners == 1 && state.owners[0].generation == 1 && state.owners[0].next_free == 0);
    assert!(state.slots.is_empty() && state.free == 0);
    kani::cover!(state.owners.len() == 1, "selected owner allocation and retirement update one owner");
}
#[kani::proof]
#[kani::unwind(40)]
fn selected_owner_reuse_and_exhaustion_preserve_neighbor() {
    let g: u64 = kani::any();
    let neighbor: u64 = kani::any();
    kani::assume(g > 0 && g < u64::MAX && neighbor > 0);
    let mut state = authority_fixture(&[Owner { generation: g, next_free: 0 }, Owner { generation: neighbor, next_free: LIVE }], 1, &[], 0);
    let owner = allocated_owner(&mut state);
    let old = owner.id;
    assert!(old.owner == 0 && old.generation == g + 1 && selected_validate(&state, 7, old).is_ok());
    owner.retire(&mut state);
    assert!(selected_validate(&state, 7, old).is_err());
    let next = allocated_owner(&mut state);
    let id = next.id;
    assert!(if g == u64::MAX - 1 { id.owner == 2 && id.generation == 1 }
            else { id.owner == 0 && id.generation == g + 2 });
    assert!(selected_validate(&state, 7, old).is_err() && selected_validate(&state, 7, id).is_ok());
    assert!(owner_neighbor(&state) == (neighbor, LIVE));
    kani::cover!(g == 1 && id.generation == 3, "selected owner reuse increments the selected generation");
    kani::cover!(g == u64::MAX - 1 && id.owner == 2, "exhausted owner is excluded and a fresh identity is allocated");
    next.retire(&mut state);
}
