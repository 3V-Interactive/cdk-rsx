use super::*;
#[kani::proof]
#[kani::unwind(40)]
fn negative_complete_clear_leaves_a_dirty_byte() {
    let mut memory = Image::new(image()); let q: u16 = kani::any(); let q = q as usize;
    Shared::<Image<'_>>::clear(&mut memory, 1);
    kani::cover!(q == u16::MAX as usize, "uncleared-byte control reaches the complete page tail");
    assert!(memory.bytes[BLOCK_BYTES as usize + q] != 0, "NEGATIVE_CONTROL_MINIMA_UNCLEARED_BYTE");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_complete_clear_changes_neighbor() {
    let mut memory = Image::new(image()); let q: u16 = kani::any(); let q = q as usize;
    let before = memory.bytes[2 * BLOCK_BYTES as usize + q];
    Shared::<Image<'_>>::clear(&mut memory, 1);
    kani::cover!(before != 0, "neighbor control uses an arbitrary dirty neighboring byte");
    assert!(memory.bytes[2 * BLOCK_BYTES as usize + q] != before, "NEGATIVE_CONTROL_MINIMA_PUBLICATION_NEIGHBOR");
}
#[kani::proof]
#[kani::unwind(40)]
fn negative_collection_publication_precedes_clear() {
    let mut slots = slots(7, 0, 9); let mut free = 1;
    let mut memory = Image::new(image());
    let mut destination = Observed::new(PageDirectory::new(), memory.writes.clone());
    let result = Shared::<Image<'_>>::claim_pages(&mut slots, &mut free, &mut memory, &mut destination, 1);
    assert!(result.is_ok() && destination.pushes == 1);
    kani::cover!(destination.sink[0].physical == 1, "ordering control observes the real collection push");
    assert!(destination.writes_at_push < 16, "NEGATIVE_CONTROL_MINIMA_PREMATURE_PUBLICATION");
}
