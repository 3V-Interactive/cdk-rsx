use super::*;

#[kani::proof]
#[kani::unwind(36)]
fn actual_resolution_matches_admitted_metadata() {
    let namespace: u64 = kani::any();
    let generation: u64 = kani::any();
    kani::assume(namespace != 0 && generation <= u64::MAX - 2);
    let mut d = PhysicalDirectory::empty(namespace);
    d.slots.reserve_exact(2);
    d.next_generation = generation;
    let first = metadata_insert(&mut d, kani::any(), [11; 32]).unwrap();
    let second = metadata_insert(&mut d, kani::any(), [13; 32]).unwrap();
    let state: u64 = kani::any();
    kani::assume(state <= CONVERTING);
    d.slots[0].state = state;
    let query_namespace: u64 = kani::any();
    let query_slot: u32 = kani::any();
    let query_generation: u64 = kani::any();
    let pointer: usize = kani::any();
    let epoch: u64 = kani::any();
    let id = Identity { namespace: query_namespace, slot: query_slot as u64, generation: query_generation };
    let before = [d.slots[0], d.slots[1]];
    let result = metadata_resolve(&mut d, id, pointer, epoch);
    let selected = if query_slot < 2 { Some(before[query_slot as usize]) } else { None };
    let live = selected.is_some_and(|s| s.generation == query_generation && s.state != VACANT);
    let converting = selected.is_some_and(|s| s.state == CONVERTING);
    let bound = selected.is_some_and(|s| s.pointer == pointer && s.binding_epoch == epoch);
    let expected = match (query_namespace == namespace, live, converting, bound) {
        (false, _, _, _) => Err(Error::WrongNamespace),
        (true, false, _, _) => Err(Error::Stale),
        (true, true, true, _) => Err(Error::Borrowed),
        (true, true, false, false) => Err(Error::Stale),
        (true, true, false, true) => Ok(pointer),
    };
    assert!(result == expected);
    assert!(first.slot == 0 && second.slot == 1);
    assert!(first.generation == generation + 1 && second.generation == generation + 2);
    assert!(d.slots.len() == before.len() && d.next_generation == generation + 2 && d.free_head == 0);
    let q: u8 = kani::any();
    kani::assume(q < 32);
    assert!(d.slots[0].pointer == before[0].pointer && d.slots[1].pointer == before[1].pointer);
    assert!(d.slots[0].semantic[q as usize] == before[0].semantic[q as usize]
        && d.slots[1].physical[q as usize] == before[1].physical[q as usize]);
    kani::cover!(matches!(result, Ok(_)), "an actually inserted binding resolves");
    kani::cover!(result == Err(Error::WrongNamespace), "namespace rejection is reachable");
    kani::cover!(query_slot >= 2 && result == Err(Error::Stale), "missing slot rejection is reachable");
    kani::cover!(query_namespace == namespace && live && converting
        && !bound && result == Err(Error::Borrowed), "converting precedes pointer and epoch rejection");
    kani::cover!(query_namespace == namespace && live && !converting && !bound
        && result == Err(Error::Stale), "stale binding rejection is reachable");
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_epoch_transition_rejects_the_old_binding() {
    let mut bytes = Box::new([0xa5u8; 16]);
    let pointer = bytes.as_mut_ptr();
    let mut d = PhysicalDirectory::empty(17);
    d.slots.reserve_exact(2);
    let id = metadata_insert(&mut d, pointer.addr(), [11; 32]).unwrap();
    let neighbor = metadata_insert(&mut d, 0x2000, [13; 32]).unwrap();
    let old = metadata_slot(&mut d, id).unwrap();
    let adjacent = metadata_slot(&mut d, neighbor).unwrap();
    assert!(metadata_resolve(&mut d, id, old.pointer, old.binding_epoch) == Ok(pointer.addr()));
    let epoch = metadata_next_epoch(old).unwrap();
    assert!(epoch == 2);
    metadata_update(&mut d, id, metadata_begin).unwrap();
    assert!(metadata_resolve(&mut d, id, old.pointer, old.binding_epoch) == Err(Error::Borrowed));
    metadata_update(&mut d, id, |s| metadata_publish(s, pointer, epoch, [19; 32])).unwrap();
    metadata_update(&mut d, id, |s| metadata_finish(s, DETACHED)).unwrap();
    // The address is deliberately reused: only the epoch distinguishes this binding.
    assert!(metadata_resolve(&mut d, id, old.pointer, old.binding_epoch) == Err(Error::Stale));
    assert!(metadata_resolve(&mut d, id, pointer.addr(), epoch) == Ok(pointer.addr()));
    let after = metadata_slot(&mut d, neighbor).unwrap();
    assert!(after.generation == adjacent.generation && after.pointer == adjacent.pointer
        && after.binding_epoch == adjacent.binding_epoch && after.state == adjacent.state);
    assert!(after.semantic == adjacent.semantic && after.physical == adjacent.physical && after.parent == adjacent.parent);
    assert!(bytes[0] == 0xa5 && bytes[15] == 0xa5);
    kani::cover!(d.slots[0].binding_epoch == 2, "same-address epoch transition reaches the stale-binding check");
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_remove_reuse_changes_generation_and_frames_neighbor() {
    let generation = 0u64;
    let mut d = PhysicalDirectory::empty(23);
    d.slots.reserve_exact(2);
    d.next_generation = generation;
    let old = metadata_insert(&mut d, 0x1000, [11; 32]).unwrap();
    let neighbor = metadata_insert(&mut d, 0x2000, [13; 32]).unwrap();
    let adjacent = metadata_slot(&mut d, neighbor).unwrap();
    let removed = metadata_remove(&mut d, old).unwrap();
    assert!(removed.pointer == 0x1000 && d.free_head == 1 && d.slots[0].state == VACANT);
    assert!(metadata_resolve(&mut d, old, 0x1000, 1) == Err(Error::Stale));
    let reused = metadata_insert(&mut d, 0x1000, [17; 32]).unwrap();
    assert!(reused.slot == old.slot && reused.generation == generation + 3);
    assert!(metadata_resolve(&mut d, old, 0x1000, 1) == Err(Error::Stale));
    assert!(metadata_resolve(&mut d, reused, 0x1000, 1) == Ok(0x1000));
    assert!(d.slots.len() == 2 && d.free_head == 0);
    let after = metadata_slot(&mut d, neighbor).unwrap();
    assert!(after.generation == adjacent.generation && after.pointer == adjacent.pointer
        && after.binding_epoch == adjacent.binding_epoch && after.state == adjacent.state);
    assert!(after.semantic == adjacent.semantic && after.physical == adjacent.physical && after.parent == adjacent.parent);
    kani::cover!(reused.generation == 3, "actual insertion and removal construct a reusable canonical slot");
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_high_generation_retirement_and_reuse() {
    let generation: u64 = kani::any();
    kani::assume(3 <= generation && generation < u64::MAX);
    let mut d = PhysicalDirectory::empty(23);
    d.slots.reserve_exact(2);
    let mut old = metadata_insert(&mut d, 0x1000, [11; 32]).unwrap();
    let neighbor = metadata_insert(&mut d, 0x2000, [13; 32]).unwrap();
    // Admit an existing directory whose selected slot has been reused before.
    // This does not claim a history of generation allocations from an empty Store.
    d.slots[0].generation = generation;
    d.next_generation = generation;
    old.generation = generation;
    let adjacent = metadata_slot(&mut d, neighbor).unwrap();
    metadata_remove(&mut d, old).unwrap();
    let reused = metadata_insert(&mut d, 0x1000, [17; 32]).unwrap();
    assert!(reused.slot == old.slot && reused.generation == generation + 1);
    assert!(metadata_resolve(&mut d, old, 0x1000, 1) == Err(Error::Stale));
    assert!(metadata_resolve(&mut d, reused, 0x1000, 1) == Ok(0x1000));
    assert!(d.slots.len() == 2 && d.free_head == 0 && d.next_generation == generation + 1);
    let after = metadata_slot(&mut d, neighbor).unwrap();
    assert!(after.generation == adjacent.generation && after.pointer == adjacent.pointer
        && after.binding_epoch == adjacent.binding_epoch && after.state == adjacent.state);
    assert!(after.semantic == adjacent.semantic && after.physical == adjacent.physical && after.parent == adjacent.parent);
    kani::cover!(reused.generation == u64::MAX, "the final nonwrapping directory generation can be reused");
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_epoch_increment_matches_wider_arithmetic() {
    let epoch: u64 = kani::any();
    kani::assume(epoch > 0);
    let mut d = PhysicalDirectory::empty(29);
    d.slots.reserve_exact(1);
    let id = metadata_insert(&mut d, 0x1000, [11; 32]).unwrap();
    d.slots[0].binding_epoch = epoch;
    let before = metadata_slot(&mut d, id).unwrap();
    let result = metadata_next_epoch(before);
    let wide = epoch as u128 + 1;
    assert!(result == if wide > u64::MAX as u128 { Err(Error::GenerationExhausted) } else { Ok(wide as u64) });
    assert!(d.slots[0].binding_epoch == epoch && d.slots[0].pointer == before.pointer);
    kani::cover!(epoch == u64::MAX - 1 && result == Ok(u64::MAX), "the final epoch is representable");
    kani::cover!(epoch == u64::MAX && result == Err(Error::GenerationExhausted), "epoch exhaustion refuses before mutation");
}

#[kani::proof]
#[kani::unwind(36)]
fn actual_exhaustion_preserves_the_live_binding() {
    let mut d = PhysicalDirectory::empty(29);
    d.slots.reserve_exact(1);
    d.next_generation = u64::MAX - 1;
    let id = metadata_insert(&mut d, 0x1000, [11; 32]).unwrap();
    d.slots[0].binding_epoch = u64::MAX;
    let old = metadata_slot(&mut d, id).unwrap();
    assert!(metadata_insert(&mut d, 0x2000, [13; 32]) == Err(Error::GenerationExhausted));
    assert!(metadata_next_epoch(old) == Err(Error::GenerationExhausted));
    assert!(metadata_resolve(&mut d, id, old.pointer, old.binding_epoch) == Ok(0x1000));
    assert!(d.slots.len() == 1 && d.free_head == 0 && d.next_generation == u64::MAX);
    assert!(d.slots[0].binding_epoch == u64::MAX && d.slots[0].pointer == old.pointer);
    kani::cover!(id.generation == u64::MAX && old.binding_epoch == u64::MAX,
        "generation and epoch exhaustion are distinct reachable fields");
}
