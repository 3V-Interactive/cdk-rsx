fn exercise(q:usize, byte:u8, b:u32, c:u32) {
    let (mut arena,guard,left,released) = fixture(q,byte,b,c);
    let foreign = Box::new([byte;32]);
    let foreign_origin = foreign.as_ptr();
    let origin = arena.working.memory.borrow().bytes.as_ptr();
    let before = arena.working.memory.borrow().bytes[q];
    let old_free = disk(&arena,FREE);
    let stale = token(RELEASED,released.base,c);
    let live = token(GUARD,guard.base,3);
    assert!(Arena::<Image>::cache_slot(LEFT)==Arena::<Image>::cache_slot(RELEASED)
        && Arena::<Image>::cache_slot(GUARD)!=Arena::<Image>::cache_slot(LEFT),
        "ACTUAL_CACHE_GEOMETRY_HAS_COLLISION_AND_LIVE_NEIGHBOR");
    assert!(matches!(Arena::<Image>::validate_slab(stale,&released,512,8192),Ok(4)),
        "SOURCE_RELEASED_TOKEN_IS_INITIALLY_ADMITTED");
    assert!(same(arena.slab(LEFT).unwrap(),left) && disk(&arena,LEFT).counter==b-1,
        "INITIAL_COHERENT_DIRTY_OVERLAY_IS_CANONICAL_OVER_OLDER_BYTES");
    let mut pending = released; pending.live -= 1;
    arena.release_slab(RELEASED,pending);
    let left_next = if b<COUNTER_MAX {FREE}else{0};
    let after_left = if b<COUNTER_MAX {LEFT}else{FREE};
    let released_next = if c<COUNTER_MAX {after_left}else{0};
    let free_head = if c<COUNTER_MAX {RELEASED}else{after_left};
    let final_left = retired(b,left_next);
    let final_released = retired(c,released_next);
    let mut final_guard = guard; final_guard.after=0;
    assert!(same(arena.slab(LEFT).unwrap(),final_left)
        && same(arena.slab(RELEASED).unwrap(),final_released)
        && same(arena.slab(GUARD).unwrap(),final_guard),
        "ACTUAL_COALESCING_THROUGH_CACHE_HAS_EXACT_CANONICAL_GRAPH");
    assert!(arena.working.memory.borrow().writes==[(LEFT,64),(RELEASED,64),(LEFT,64)]
        && same(disk(&arena,LEFT),final_left) && disk(&arena,RELEASED).first==0,
        "COLLIDING_COALESCING_PUBLISHES_DIRTY_VICTIMS_BEFORE_REPLACEMENT");
    assert!(arena.dirty_slabs.get()==3 && arena.slab_cache.borrow()[0].unwrap().0==RELEASED,
        "DIRTY_COLLISION_READS_CANNOT_EVICT_FINAL_CANONICAL_DESCRIPTOR");
    {
        let allocator=arena.allocator.borrow();let allocator=allocator.as_ref().unwrap();
        assert!(allocator.end==6656 && allocator.tail==GUARD && allocator.descriptor_free==free_head,
            "TAIL_RETREAT_AND_RETIRED_STACK_MATCH_EXACT_GRAPH");
        assert!(allocator.free_mask==0 && allocator.frees[9]==0 && allocator.dirty_frees==1<<9
            && allocator.dirty_common && allocator.dirty_bins==0,
            "REMOVED_LAST_FREE_EXTENT_UPDATES_ACTUAL_HEAD_MASK_AND_DIRTY_STATE");
        assert!(allocator.descriptor_cursor==5184 && allocator.descriptor_limit==5632,
            "PROTECTED_DESCRIPTOR_ISLAND_CURSOR_IS_FRAMED");
    }
    arena.publish_slabs();
    assert!(same(disk(&arena,LEFT),final_left) && same(disk(&arena,RELEASED),final_released)
        && same(disk(&arena,GUARD),final_guard) && same(disk(&arena,FREE),old_free),
        "ACTUAL_PUBLICATION_HAS_EXACT_RETIRED_GRAPH_AND_FREE_SUFFIX_FRAME");
    assert!(arena.working.memory.borrow().writes==[(LEFT,64),(RELEASED,64),(LEFT,64),(RELEASED,64),(GUARD,64)]
        && arena.dirty_slabs.get()==0,
        "COMPLETE_COLLISION_AND_PUBLICATION_TRACE_WRITES_ONLY_OWNED_METADATA");
    assert!(Arena::<Image>::validate_slab(stale,&arena.slab(RELEASED).unwrap(),512,8192).is_err(),
        "RETIRED_CANONICAL_DESCRIPTOR_REFUSES_OLD_TOKEN_AFTER_PUBLICATION");
    assert!(matches!(Arena::<Image>::validate_slab(live,&arena.slab(GUARD).unwrap(),512,6656),Ok(4)),
        "EXTERIOR_LIVE_ALLOCATION_REMAINS_ADMITTED_AFTER_TAIL_RETREAT");
    let image=arena.working.memory.borrow();
    let expected=if (LEFT as usize..LEFT as usize+64).contains(&q) {final_left.encode()[q-LEFT as usize]}
        else if (RELEASED as usize..RELEASED as usize+64).contains(&q) {final_released.encode()[q-RELEASED as usize]}
        else if (GUARD as usize..GUARD as usize+64).contains(&q) {final_guard.encode()[q-GUARD as usize]}
        else {before};
    assert!(image.bytes.as_ptr()==origin && image.bytes[q]==expected,
        "EVERY_OBSERVED_IMAGE_BYTE_HAS_EXACT_METADATA_EFFECT_OR_EXTERIOR_FRAME");
    assert!(foreign.as_ptr()==foreign_origin && foreign[q&31]==byte,
        "SEPARATE_FOREIGN_OWNER_IDENTITY_AND_BYTES_ARE_FRAMED");
}
