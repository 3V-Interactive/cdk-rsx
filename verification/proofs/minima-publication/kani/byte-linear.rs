use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn actual_claim_pages_clears_before_hylix_linear_publication() {
    let generation: u64 = kani::any(); let other: u64 = kani::any();
    kani::assume(generation > 0 && generation < u64::MAX && other > 0);
    let mut slots = slots(generation, 0, other); let mut free = 1;
    let mut memory = Image::new(image()); let q: u16 = kani::any(); let q = q as usize;
    let old = memory.bytes[BLOCK_BYTES as usize + q];
    let header = memory.bytes[q]; let neighbor = memory.bytes[2 * BLOCK_BYTES as usize + q];
    let mut linear = RetainedVec::with_capacity_in(4, Nyxus);
    linear.push(Page { physical: 2, generation: other });
    let mut destination = Observed::new(linear, memory.writes.clone());
    let result = Shared::<Image<'_>>::claim_pages(&mut slots, &mut free, &mut memory, &mut destination, 1);
    assert!(result.is_ok());
    assert!(destination.sink.len() == 2 && destination.sink[1].physical == 1 && destination.sink[1].generation == generation + 1);
    assert!(destination.sink[0].physical == 2 && destination.sink[0].generation == other);
    assert!(destination.pushes == 1 && destination.reserves == 1 && destination.writes_at_push == 16);
    assert!(memory.writes.get() == 16 && memory.grows.get() == 0 && memory.bytes[BLOCK_BYTES as usize + q] == 0);
    assert!(memory.bytes[q] == header && memory.bytes[2 * BLOCK_BYTES as usize + q] == neighbor);
    assert!(free == 0 && slots[0].generation == generation + 1 && slots[0].next_free == LIVE);
    assert!(slots[1].generation == other && slots[1].next_free == LIVE && slots.len() == 2);
    kani::cover!(old != 0, "Hylix linear publication follows the same reused-page clearing execution");
    kani::cover!(generation == u64::MAX - 1 && q == u16::MAX as usize, "Hylix publication retains full generation width and page tail");
}
