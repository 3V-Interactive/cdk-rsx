#[kani::proof]
#[kani::unwind(66)]
fn actual_slab_codec_round_trip() {
    let value = Slab { base: kani::any(), span: kani::any(), before: kani::any(), after: kani::any(),
        prev: kani::any(), next: kani::any(), first: kani::any(), counter: kani::any(),
        class: kani::any(), live: kani::any(), cursor: kani::any(), free: kani::any() };
    let result = Slab::decode(&value.encode());
    assert!(same_slab(result, value), "all descriptor fields survive the actual positional codec");
    kani::cover!(value.free != 0 && value.counter > 0, "nonempty symbolic descriptor round trip");
}

#[kani::proof]
#[kani::unwind(66)]
fn actual_descriptor_collision_preserves_pending_and_publishes_before_reuse() {
    let mut arena = fixture(true, true);
    let old = slab(kani::any());
    let mut changed = old;
    changed.base ^= 1;
    let other = slab(kani::any());
    let mut replacement = other;
    replacement.counter ^= 1;
    let neighbor = slab(kani::any());
    seed(arena.working.memory.get_mut(), FIRST, old);
    seed(arena.working.memory.get_mut(), COLLISION, other);
    seed(arena.working.memory.get_mut(), NEIGHBOR, neighbor);
    let observed = arena.slab(FIRST).unwrap();
    let beside = arena.slab(NEIGHBOR).unwrap();
    assert!(same_slab(observed, old) && same_slab(beside, neighbor), "actual misses decode the supplied owning bytes");
    arena.save_slab(FIRST, changed);
    assert!(writes(&arena) == 0 && arena.dirty_slabs.get() == 1, "active save retains pending metadata without publication");
    let collision_read = arena.slab(COLLISION).unwrap();
    assert!(same_slab(collision_read, other), "immutable collision reads the requested disk descriptor");
    let (key, value) = cached(&arena, FIRST);
    assert!(key == FIRST && same_slab(value, changed) && writes(&arena) == 0, "immutable collision cannot displace dirty canonical metadata");
    arena.save_slab(COLLISION, replacement);
    assert!(writes(&arena) == 1 && same_slab(disk(&arena, FIRST), changed), "dirty victim is published before its cache slot is replaced");
    let (key, value) = cached(&arena, COLLISION);
    assert!(key == COLLISION && same_slab(value, replacement) && arena.dirty_slabs.get() == 1, "replacement is the unique pending descriptor in its slot");
    assert!(same_slab(disk(&arena, COLLISION), other), "new pending descriptor is not prematurely published");
    let (key, value) = cached(&arena, NEIGHBOR);
    assert!(key == NEIGHBOR && same_slab(value, neighbor) && same_slab(disk(&arena, NEIGHBOR), neighbor), "colliding replacement preserves another actual cache slot and its bytes");
    arena.publish_slabs();
    assert!(writes(&arena) == 2 && arena.dirty_slabs.get() == 0, "actual publication consumes the dirty bitmap exactly once");
    assert!(same_slab(disk(&arena, FIRST), changed) && same_slab(disk(&arena, COLLISION), replacement), "both descriptors retain their final values at their exact origins");
    let image = arena.working.memory.borrow();
    assert!(image.writes[0] == (FIRST, 64) && image.writes[1] == (COLLISION, 64), "the publication trace names the complete exact descriptors in order");
    kani::cover!(changed.base != old.base && replacement.counter != other.counter, "dirty immutable and mutable collision completed");
}

#[kani::proof]
#[kani::unwind(66)]
fn actual_unscoped_save_hits_clean_cache() {
    let mut arena = fixture(false, false);
    let value = slab(kani::any());
    arena.save_slab(FIRST, value);
    assert!(writes(&arena) == 1 && arena.dirty_slabs.get() == 0 && same_slab(disk(&arena, FIRST), value), "unscoped save publishes immediately and leaves a clean cache");
    let before = reads(&arena);
    let result = arena.slab(FIRST).unwrap();
    assert!(same_slab(result, value) && reads(&arena) == before, "exact clean hit needs no backing read");
    kani::cover!(writes(&arena) == 1, "raw descriptor save and clean hit completed");
}

#[kani::proof]
#[kani::unwind(66)]
fn actual_invalid_descriptor_reads_reject_before_io() {
    let arena = fixture(false, false);
    let bad: u64 = kani::any();
    let invalid = bad < ANCHOR_BYTES || !bad.is_multiple_of(DESCRIPTOR_BYTES)
        || bad.checked_add(DESCRIPTOR_BYTES).is_none_or(|end| end > 8192);
    if invalid {
        let result = arena.slab(bad);
        assert!(matches!(result, Err(Error::Corrupt(_))), "invalid descriptor misses refuse before byte access");
        assert!(reads(&arena) == 0 && writes(&arena) == 0, "invalid descriptor miss preserves provider operations");
        kani::cover!(bad == u64::MAX, "overflowing descriptor rejected");
    }
}

#[kani::proof]
#[kani::unwind(66)]
fn actual_header_slot_one_exact_keys_and_invalidation() {
    let generation = header_generation_in_slot_one();
    let mut arena = fixture(true, true);
    let a = block(6144, generation);
    let collision = block(6208, generation ^ (1 << 12));
    let neighbor = block(6272, generation ^ 4);
    let header = Header { generation, len: kani::any::<u64>() & LENGTH_MASK, class: 3 };
    let beside = Header { generation: neighbor.generation, len: kani::any::<u32>() as u64, class: 1 };
    assert!(Arena::<Image>::header_cache_slot(a) == 1 && Arena::<Image>::header_cache_slot(neighbor) == 5, "the bounded constructor reaches the declared actual slots");
    arena.cache_header(a, header);
    arena.cache_header(neighbor, beside);
    assert!(Arena::<Image>::header_cache_slot(a) == Arena::<Image>::header_cache_slot(collision), "declared different tokens collide in the actual slot function");
    assert!(arena.cached_header(collision).is_none(), "matching slot alone cannot authorize another token");
    assert!(arena.cached_header(block(a.offset + 32, generation)).is_none(), "the cached allocation offset is part of exact identity");
    arena.invalidate_header(collision);
    assert!(same_header(arena.cached_header(a).unwrap(), header), "invalidation of a colliding token preserves the live exact key");
    arena.invalidate_header(a);
    assert!(arena.cached_header(a).is_none(), "retirement invalidates the exact cached token");
    assert!(same_header(arena.cached_header(neighbor).unwrap(), beside), "exact invalidation preserves another live cache slot");
    assert!(writes(&arena) == 0, "header metadata transitions never publish bytes");
    kani::cover!(arena.cached_header(a).is_none(), "exact header collision and invalidation completed");
}

#[kani::proof]
#[kani::unwind(66)]
fn actual_header_slot_one_publication_and_generation_reuse() {
    let generation = header_generation_in_slot_one();
    let mut arena = fixture(true, true);
    let a = block(6144, generation);
    let old = Header { generation, len: kani::any::<u64>() & LENGTH_MASK, class: 3 };
    arena.cache_header(a, old);
    let collision = block(6208, generation ^ (1 << 12));
    let replacement = block(a.offset, collision.generation);
    let next = Header { generation: replacement.generation, len: kani::any::<u64>() & LENGTH_MASK, class: 4 };
    assert!(Arena::<Image>::header_cache_slot(a) == 1 && Arena::<Image>::header_cache_slot(replacement) == 1, "publication reuses the declared actual slot");
    arena.save_header(replacement, next);
    assert!(arena.cached_header(a).is_none() && same_header(arena.cached_header(replacement).unwrap(), next), "reused offset exposes only the new generation");
    let image = arena.working.memory.borrow();
    let at = replacement.offset as usize - HEADER_BYTES as usize;
    assert!(u64::from_le_bytes(image.bytes[at..at+8].try_into().unwrap()) == next.generation, "header generation is published at its exact byte origin");
    assert!(u64::from_le_bytes(image.bytes[at+8..at+16].try_into().unwrap()) == LIVE | (next.class as u64) << 56 | next.len, "header length and class are published before cache observation");
    assert!(image.writes.len() == 1 && image.writes[0] == (replacement.offset - HEADER_BYTES, 16), "save header issues one complete exact write");
    kani::cover!(next.len != old.len, "old generation invalidated and different header installed");
}

#[kani::proof]
#[kani::unwind(66)]
fn actual_header_hash_geometry_for_all_words() {
    let generation: u64 = kani::any();
    let token = block(kani::any(), generation);
    let slot = Arena::<Image>::header_cache_slot(token);
    assert!(slot < HEADER_CACHE_ENTRIES, "every full-width generation selects an actual cache slot");
    assert!(slot == Arena::<Image>::header_cache_slot(block(kani::any(), generation)), "offsets cannot substitute for the exact-key comparison");
    assert!(slot == Arena::<Image>::header_cache_slot(block(token.offset, generation ^ (1 << 12))), "the declared generation change collides for every input word");
    assert!(slot != Arena::<Image>::header_cache_slot(block(token.offset, generation ^ 4)), "the neighbor perturbation selects a distinct slot for every input word");
    kani::cover!(generation > u64::MAX / 2 && slot == 15, "full-width high generations reach the last actual slot");
}

#[kani::proof]
#[kani::unwind(66)]
fn actual_discard_clears_pending_caches_without_publication() {
    let mut arena = fixture(true, true);
    let value = slab(kani::any());
    arena.save_slab(FIRST, value);
    let token = block(6144, kani::any::<u64>() | 1);
    arena.cache_header(token, Header { generation: token.generation, len: 17, class: 1 });
    assert!(arena.dirty_slabs.get() != 0 && arena.cached_header(token).is_some(), "discard starts with pending descriptors and cached headers");
    arena.frame_discard();
    assert!(writes(&arena) == 0 && arena.dirty_slabs.get() == 0, "discard never publishes pending decoded metadata");
    assert!(arena.slab_cache.borrow().iter().all(Option::is_none), "discard clears all actual descriptor slots");
    assert!(arena.header_cache.borrow().iter().all(Option::is_none), "discard clears all actual header slots");
    assert!(!arena.working.active() && !arena.working.writable(), "supplied provider discard ends its active frame");
    kani::cover!(arena.dirty_slabs.get() == 0, "populated caches discarded without writes");
}
