use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn negative_retired_owner_remains_valid() {
    let mut state = authority_fixture(&[], 0, &[], 0);
    let owner = allocated_owner(&mut state); let id = owner.id; owner.retire(&mut state);
    kani::cover!(state.free_owners == 1, "selected owner retirement reaches stale-identity control");
    assert!(selected_validate(&state, 7, id).is_ok(), "NEGATIVE_CONTROL_MINIMA_STALE_OWNER");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_exhausted_owner_is_reused() {
    let mut state = authority_fixture(&[Owner { generation: u64::MAX - 1, next_free: 0 }, Owner { generation: 9, next_free: LIVE }], 1, &[], 0);
    let owner = allocated_owner(&mut state); owner.retire(&mut state);
    let next = allocated_owner(&mut state);
    kani::cover!(next.id.owner == 2, "exhausted owner is skipped by the selected next allocation");
    assert!(next.id.owner == 0, "NEGATIVE_CONTROL_MINIMA_OWNER_WRAP");
    next.retire(&mut state);
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_old_slot_generation_matches_reservation() {
    let mut state = authority_fixture(&[], 0, &[Slot { generation: 3, next_free: 0 }, Slot { generation: 9, next_free: LIVE }], 1);
    let image = supplied_physical_image();
    let bytes = &mut image[BLOCK_BYTES as usize..2 * BLOCK_BYTES as usize];
    let reserved = reserve_existing(&mut state, FreePage { physical: 1, generation: 3, bytes });
    kani::cover!(reserved.generation == 4, "selected metadata reservation advances the physical-slot generation");
    assert!(reserved.generation == 3, "NEGATIVE_CONTROL_MINIMA_STALE_SLOT");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_exhausted_physical_slot_is_linked() {
    let mut state = authority_fixture(&[Owner { generation: 1, next_free: LIVE }], 0,
        &[Slot { generation: u64::MAX, next_free: LIVE }, Slot { generation: 9, next_free: LIVE }], 0);
    let image = supplied_physical_image();
    let released = live_page(u64::MAX, &mut image[BLOCK_BYTES as usize..2 * BLOCK_BYTES as usize]).release(&mut state);
    kani::cover!(released.generation == u64::MAX, "selected exhausted Block retirement reaches free-list control");
    assert!(state.free == 1, "NEGATIVE_CONTROL_MINIMA_SLOT_WRAP");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_reservation_changes_neighbor() {
    let mut state = authority_fixture(&[], 0, &[Slot { generation: 3, next_free: 0 }, Slot { generation: 9, next_free: LIVE }], 1);
    let image = supplied_physical_image();
    let reserved = reserve_existing(&mut state, FreePage { physical: 1, generation: 3,
        bytes: &mut image[BLOCK_BYTES as usize..2 * BLOCK_BYTES as usize] });
    kani::cover!(reserved.generation == 4, "selected reservation reaches independent neighbor control");
    assert!(slot_neighbor(&state).0 == 10, "NEGATIVE_CONTROL_MINIMA_GENERATION_NEIGHBOR");
}
