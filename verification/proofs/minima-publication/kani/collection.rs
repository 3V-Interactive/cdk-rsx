use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn actual_claim_pages_clears_before_collection_directory_publication() {
    let generation: u64 = kani::any(); let other: u64 = kani::any();
    kani::assume(generation > 0 && generation < u64::MAX && other > 0);
    let mut slots = slots(generation, 0, other); let mut free = 1;
    let mut memory = Image::new(image()); let q: u16 = kani::any(); let q = q as usize;
    let old = memory.bytes[BLOCK_BYTES as usize + q];
    let header = memory.bytes[q]; let neighbor = memory.bytes[2 * BLOCK_BYTES as usize + q];
    let mut destination = Observed::new(PageDirectory::new(), memory.writes.clone());
    let result = Shared::<Image<'_>>::claim_pages(&mut slots, &mut free, &mut memory, &mut destination, 1);
    assert!(result.is_ok());
    assert!(destination.sink.len() == 1 && destination.sink[0].physical == 1 && destination.sink[0].generation == generation + 1);
    assert!(destination.pushes == 1 && destination.reserves == 1 && destination.writes_at_push == 16);
    assert!(memory.writes.get() == 16 && memory.grows.get() == 0 && memory.bytes[BLOCK_BYTES as usize + q] == 0);
    assert!(memory.bytes[q] == header && memory.bytes[2 * BLOCK_BYTES as usize + q] == neighbor);
    assert!(free == 0 && slots[0].generation == generation + 1 && slots[0].next_free == LIVE);
    assert!(slots[1].generation == other && slots[1].next_free == LIVE && slots.len() == 2);
    kani::cover!(old != 0, "collection publication follows actual clearing of a dirty reused page");
    kani::cover!(generation == u64::MAX - 1, "last admissible physical generation is published without wrapping");
}
