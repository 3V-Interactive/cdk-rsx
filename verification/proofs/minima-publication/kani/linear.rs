use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn actual_claim_pages_calls_clear_before_hylix_publication() {
    let generation: u64 = kani::any(); let other: u64 = kani::any(); let node: u8 = kani::any();
    kani::assume(generation > 0 && generation < u64::MAX && other > 0 && node < 16);
    let mut slots = slots(generation, 0, other); let mut free = 1;
    let mut memory = MemoryCalls::new();
    let mut linear = RetainedVec::with_capacity_in(4, Nyxus);
    linear.push(Page { physical: 2, generation: other });
    let mut destination = Observed::new(linear, memory.writes.clone());
    let result = Shared::<MemoryCalls>::claim_pages(&mut slots, &mut free, &mut memory, &mut destination, 1);
    assert!(result.is_ok());
    assert!(destination.sink.len() == 2 && destination.sink[1].physical == 1 && destination.sink[1].generation == generation + 1);
    assert!(destination.sink[0].physical == 2 && destination.sink[0].generation == other);
    assert!(destination.pushes == 1 && destination.reserves == 1 && destination.writes_at_push == 16);
    assert!(memory.writes.get() == 16 && memory.grows == 0);
    assert!(memory.offsets[node as usize] == BLOCK_BYTES + node as u64 * NODE_BYTES as u64 && memory.sizes[node as usize] == NODE_BYTES);
    assert!(free == 0 && slots[0].generation == generation + 1 && slots[0].next_free == LIVE);
    assert!(slots[1].generation == other && slots[1].next_free == LIVE && slots.len() == 2);
    kani::cover!(generation == 1 && node == 0, "Hylix directory preserves its live neighbor and receives the reused page");
    kani::cover!(generation == u64::MAX - 1 && node == 15, "Hylix publication admits the last generation after the final clear call");
}
