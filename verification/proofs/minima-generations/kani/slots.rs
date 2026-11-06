use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn actual_block_retirement_preserves_owned_page_and_neighbor() {
    let g: u64 = kani::any(); let neighbor: u64 = kani::any();
    kani::assume(g > 0 && neighbor > 0);
    let root = root_fixture(&[Owner { generation: 1, next_free: LIVE }], 0,
        &[Slot { generation: g, next_free: LIVE }, Slot { generation: neighbor, next_free: LIVE }], 0);
    let image = supplied_physical_image();
    let q: u16 = kani::any();
    let before = image[BLOCK_BYTES as usize + q as usize];
    let (header, rest) = image.split_at_mut(BLOCK_BYTES as usize);
    let (bytes, adjacent) = rest.split_at_mut(BLOCK_BYTES as usize);
    let header_byte = header[q as usize]; let adjacent_byte = adjacent[q as usize];
    let pointer = bytes.as_ptr();
    let released = live_page(&root, g, bytes).release();
    assert!(released.physical == 1 && released.generation == g);
    assert!(released.bytes.as_ptr() == pointer && released.bytes[q as usize] == before);
    assert!(header[q as usize] == header_byte && adjacent[q as usize] == adjacent_byte);
    let state = root.inner.authority.borrow();
    assert!(state.slots[0].generation == g && state.slots[0].next_free == 0);
    assert!(state.free == if g == u64::MAX { 0 } else { 1 });
    assert!(state.slots[1].generation == neighbor && state.slots[1].next_free == LIVE);
    assert!(state.owners[0].generation == 1 && state.owners[0].next_free == LIVE && state.free_owners == 0);
    kani::cover!(g == 1 && q == 0, "actual Block Drop releases a supplied owned physical page");
    kani::cover!(g == u64::MAX && q == u16::MAX, "exhausted physical generation is not linked and page tail is framed");
}
#[kani::proof]
#[kani::unwind(40)]
fn selected_reuse_reserves_metadata_without_publishing_zeroed_bytes() {
    let g: u64 = kani::any(); let neighbor: u64 = kani::any();
    kani::assume(g > 0 && g < u64::MAX && neighbor > 0);
    let root = root_fixture(&[Owner { generation: 1, next_free: LIVE }], 0,
        &[Slot { generation: g, next_free: 0 }, Slot { generation: neighbor, next_free: LIVE }], 1);
    let image = supplied_physical_image(); let q: u16 = kani::any();
    let before = image[BLOCK_BYTES as usize + q as usize];
    let bytes = &mut image[BLOCK_BYTES as usize..2 * BLOCK_BYTES as usize];
    let pointer = bytes.as_ptr();
    let reserved = reserve_existing(&root, FreePage { physical: 1, generation: g, bytes });
    assert!(reserved.physical == 1 && reserved.generation == g + 1);
    assert!(reserved.bytes.as_ptr() == pointer && reserved.bytes[q as usize] == before);
    let state = root.inner.authority.borrow();
    assert!(state.free == 0 && state.slots[0].generation == g + 1 && state.slots[0].next_free == LIVE);
    assert!(state.slots[0].generation != g);
    assert!(state.slots[1].generation == neighbor && state.slots[1].next_free == LIVE);
    assert!(state.owners[0].generation == 1 && state.owners[0].next_free == LIVE);
    kani::cover!(g == u64::MAX - 1, "last admissible slot generation is reserved without wrapping");
    kani::cover!(before != 0, "metadata reservation does not claim reused payload has been cleared");
}

#[kani::proof]
#[kani::unwind(40)]
fn actual_exhausted_slot_release_selects_fresh_prefix() {
    let root = root_fixture(&[Owner { generation: 1, next_free: LIVE }], 0,
        &[Slot { generation: u64::MAX, next_free: LIVE }, Slot { generation: 9, next_free: LIVE }], 0);
    let image = supplied_physical_image();
    let released = live_page(&root, u64::MAX, &mut image[BLOCK_BYTES as usize..2 * BLOCK_BYTES as usize]).release();
    let state = root.inner.authority.borrow();
    let plan = selected_claim_prefix(&state).unwrap();
    assert!(!plan.0 && plan.1 == 3 && plan.2 == 1);
    assert!(state.slots[0].generation == u64::MAX && state.slots[0].next_free == 0 && state.free == 0);
    assert!(released.generation == u64::MAX && slot_neighbor(&root) == (9, LIVE));
    kani::cover!(plan.1 == 3, "exhausted physical slot remains excluded from the next claim prefix");
}
