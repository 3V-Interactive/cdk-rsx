use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn actual_capacity_preflight_refuses_before_any_reserve_clear_or_publication() {
    let generation: u64 = kani::any();
    kani::assume(generation > 0 && generation < u64::MAX);
    let mut slots = slots(generation, 0, 9);
    let mut free = 1; let mut memory = MemoryCalls::new();
    let mut destination = Observed::new(PageDirectory::new(), memory.writes.clone());
    let result = Shared::<MemoryCalls>::claim_pages(&mut slots, &mut free, &mut memory, &mut destination, (u64::MAX / NODES_PER_BLOCK + 1) as usize);
    assert!(matches!(result, Err(Error::Capacity)));
    assert!(destination.sink.len() == 0 && destination.pushes == 0 && destination.reserves == 0);
    assert!(memory.writes.get() == 0 && memory.grows == 0);
    assert!(free == 1 && slots[0].generation == generation && slots[0].next_free == 0);
    assert!(slots[1].generation == 9 && slots[1].next_free == LIVE);
    kani::cover!(generation == 1, "capacity preflight rejects a valid free-list request before any reserve, write or publication");
}
