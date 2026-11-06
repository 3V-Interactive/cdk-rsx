use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn negative_complete_clear_skips_the_last_node() {
    let mut memory = MemoryCalls::new();
    Shared::<MemoryCalls>::clear(&mut memory, 1);
    kani::cover!(memory.writes.get() == 16, "missing-node control reaches all complete-clear calls");
    assert!(memory.writes.get() < 16, "NEGATIVE_CONTROL_MINIMA_CLEAR_NODE_OMISSION");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_claim_changes_neighbor_generation() {
    let mut slots = slots(7, 0, 9); let mut free = 1;
    let mut memory = MemoryCalls::new();
    let mut destination = Observed::new(PageDirectory::new(), memory.writes.clone());
    let result = Shared::<MemoryCalls>::claim_pages(&mut slots, &mut free, &mut memory, &mut destination, 1);
    assert!(result.is_ok() && destination.pushes == 1);
    kani::cover!(slots[1].generation == 9, "neighbor control retains the already-live physical slot");
    assert!(slots[1].generation != 9, "NEGATIVE_CONTROL_MINIMA_PUBLICATION_NEIGHBOR");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_collection_publication_precedes_clear() {
    let mut slots = slots(7, 0, 9); let mut free = 1;
    let mut memory = MemoryCalls::new();
    let mut destination = Observed::new(PageDirectory::new(), memory.writes.clone());
    let result = Shared::<MemoryCalls>::claim_pages(&mut slots, &mut free, &mut memory, &mut destination, 1);
    assert!(result.is_ok() && destination.pushes == 1);
    kani::cover!(destination.sink[0].physical == 1, "ordering control observes the real collection push");
    assert!(destination.writes_at_push < 16, "NEGATIVE_CONTROL_MINIMA_PREMATURE_PUBLICATION");
}
