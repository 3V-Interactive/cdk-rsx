#[kani::proof]
#[kani::unwind(66)]
fn negative_header_slot_is_enough_for_identity() {
    let arena = fixture(true, true);
    let a = block(6144, header_generation_in_slot_one());
    let collision = block(a.offset + 32, a.generation);
    arena.cache_header(a, Header { generation: a.generation, len: 17, class: 1 });
    assert!(arena.cached_header(a).is_some(), "retained positive exact key is present");
    kani::cover!(Arena::<Image>::header_cache_slot(a) == Arena::<Image>::header_cache_slot(collision), "different header tokens collide");
    assert!(arena.cached_header(collision).is_some(), "NEGATIVE_CONTROL_HYLIX_CACHE_EXACT_KEY");
}
#[kani::proof]
#[kani::unwind(66)]
fn negative_retired_header_remains_cached() {
    let mut arena = fixture(true, true);
    let a = block(6144, header_generation_in_slot_one());
    arena.cache_header(a, Header { generation: a.generation, len: 17, class: 1 });
    arena.invalidate_header(a);
    assert!(arena.cached_header(a).is_none(), "actual retirement removes its exact key");
    kani::cover!(arena.cached_header(a).is_none(), "exact retirement path completed");
    assert!(arena.cached_header(a).is_some(), "NEGATIVE_CONTROL_HYLIX_CACHE_INVALIDATION");
}
#[kani::proof]
#[kani::unwind(66)]
fn negative_dirty_victim_was_not_published() {
    let mut arena = fixture(true, true);
    let old = slab(kani::any());
    let mut next = old;
    next.base ^= 1;
    seed(arena.working.memory.get_mut(), FIRST, old);
    arena.save_slab(FIRST, next);
    arena.save_slab(COLLISION, slab(13));
    assert!(writes(&arena) == 1 && same_slab(disk(&arena, FIRST), next), "actual dirty eviction publishes its victim");
    kani::cover!(writes(&arena) == 1, "dirty victim replacement completed");
    assert!(same_slab(disk(&arena, FIRST), old), "NEGATIVE_CONTROL_HYLIX_CACHE_DIRTY_EVICTION");
}
