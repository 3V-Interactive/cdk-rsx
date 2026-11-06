use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn negative_retired_owner_remains_valid() {
    let root = root_fixture(&[], 0, &[], 0);
    let owner = empty_owner(&root); let id = owner.authority.owner; drop(owner);
    kani::cover!(root.inner.authority.borrow().free_owners == 1, "actual owner retirement reaches stale-identity control");
    assert!(root.validate(id).is_ok(), "NEGATIVE_CONTROL_MINIMA_STALE_OWNER");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_exhausted_owner_is_reused() {
    let root = root_fixture(&[Owner { generation: u64::MAX - 1, next_free: 0 }, Owner { generation: 9, next_free: LIVE }], 1, &[], 0);
    let owner = empty_owner(&root); drop(owner);
    let next = empty_owner(&root);
    kani::cover!(next.authority.owner.owner == 2, "exhausted owner is skipped by the actual next allocation");
    assert!(next.authority.owner.owner == 0, "NEGATIVE_CONTROL_MINIMA_OWNER_WRAP");
    drop(next);
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_old_slot_generation_matches_reservation() {
    let root = root_fixture(&[], 0, &[Slot { generation: 3, next_free: 0 }, Slot { generation: 9, next_free: LIVE }], 1);
    let image = supplied_physical_image();
    let bytes = &mut image[BLOCK_BYTES as usize..2 * BLOCK_BYTES as usize];
    let reserved = reserve_existing(&root, FreePage { physical: 1, generation: 3, bytes });
    kani::cover!(reserved.generation == 4, "actual metadata reservation advances the physical-slot generation");
    assert!(reserved.generation == 3, "NEGATIVE_CONTROL_MINIMA_STALE_SLOT");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_exhausted_physical_slot_is_linked() {
    let root = root_fixture(&[Owner { generation: 1, next_free: LIVE }], 0,
        &[Slot { generation: u64::MAX, next_free: LIVE }, Slot { generation: 9, next_free: LIVE }], 0);
    let image = supplied_physical_image();
    let released = live_page(&root, u64::MAX, &mut image[BLOCK_BYTES as usize..2 * BLOCK_BYTES as usize]).release();
    kani::cover!(released.generation == u64::MAX, "actual exhausted Block retirement reaches free-list control");
    assert!(root.inner.authority.borrow().free == 1, "NEGATIVE_CONTROL_MINIMA_SLOT_WRAP");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_reservation_changes_neighbor() {
    let root = root_fixture(&[], 0, &[Slot { generation: 3, next_free: 0 }, Slot { generation: 9, next_free: LIVE }], 1);
    let image = supplied_physical_image();
    let reserved = reserve_existing(&root, FreePage { physical: 1, generation: 3,
        bytes: &mut image[BLOCK_BYTES as usize..2 * BLOCK_BYTES as usize] });
    kani::cover!(reserved.generation == 4, "selected reservation reaches independent neighbor control");
    assert!(slot_neighbor(&root).0 == 10, "NEGATIVE_CONTROL_MINIMA_GENERATION_NEIGHBOR");
}
