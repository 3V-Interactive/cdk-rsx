use super::*;

#[kani::proof]
#[kani::unwind(36)]
fn negative_old_epoch_remains_valid() {
    let mut d = PhysicalDirectory::empty(17);
    let id = metadata_insert(&mut d, 0x1000, [11; 32]).unwrap();
    let old = metadata_slot(&mut d, id).unwrap();
    let epoch = metadata_next_epoch(old).unwrap();
    metadata_update(&mut d, id, |s| s.binding_epoch = epoch).unwrap();
    kani::cover!(epoch == 2, "the actual epoch advance precedes the false validity claim");
    assert!(metadata_resolve(&mut d, id, old.pointer, old.binding_epoch).is_ok(),
        "NEGATIVE_CONTROL_STORE_OLD_EPOCH");
}

#[kani::proof]
#[kani::unwind(36)]
fn negative_old_generation_remains_valid() {
    let mut d = PhysicalDirectory::empty(17);
    let id = metadata_insert(&mut d, 0x1000, [11; 32]).unwrap();
    metadata_remove(&mut d, id).unwrap();
    let reused = metadata_insert(&mut d, 0x1000, [13; 32]).unwrap();
    kani::cover!(id.slot == reused.slot && id.generation != reused.generation,
        "actual same-address slot reuse precedes the false identity claim");
    assert!(metadata_resolve(&mut d, id, 0x1000, 1).is_ok(),
        "NEGATIVE_CONTROL_STORE_OLD_GENERATION");
}

#[kani::proof]
#[kani::unwind(36)]
fn negative_conversion_changes_the_neighbor() {
    let mut d = PhysicalDirectory::empty(17);
    let id = metadata_insert(&mut d, 0x1000, [11; 32]).unwrap();
    let neighbor = metadata_insert(&mut d, 0x2000, [13; 32]).unwrap();
    metadata_update(&mut d, id, metadata_begin).unwrap();
    let next = metadata_slot(&mut d, neighbor).unwrap();
    kani::cover!(d.slots[0].state == CONVERTING, "actual selected-cell conversion precedes neighbor control");
    assert!(next.pointer == 0x1000, "NEGATIVE_CONTROL_STORE_NEIGHBOR");
}
