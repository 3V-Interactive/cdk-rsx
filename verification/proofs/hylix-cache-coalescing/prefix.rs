// This client calls the source-exact invalidation prefix through its first
// save_slab, ending immediately before release_slab's first neighbor branch.
// The coalescing remainder is intentionally absent from this formal caller.
fn release_prefix_client(byte:u8,b:u32,c:u32) {
    let (mut arena,guard,left,released)=fixture(6200,byte,b,c);
    let foreign=Box::new([byte;32]);let foreign_origin=foreign.as_ptr();
    let origin=arena.working.memory.borrow().bytes.as_ptr();
    let stale=token(RELEASED,released.base,c);
    let live=token(GUARD,guard.base,3);
    assert!(Arena::<Image>::cache_slot(LEFT)==Arena::<Image>::cache_slot(RELEASED),
        "INITIAL_PROTECTED_DESCRIPTOR_KEYS_COLLIDE_IN_ACTUAL_CACHE");
    assert!(matches!(arena.admitted_class(stale),Ok(4)) && matches!(arena.admitted_class(live),Ok(4)),
        "ACTUAL_ADMISSION_ACCEPTS_SOURCE_AND_EXTERIOR_LIVE_TOKENS_BEFORE_RELEASE");
    assert!(same(arena.slab(LEFT).unwrap(),left) && disk(&arena,LEFT).counter==b-1,
        "INITIAL_DIRTY_NEIGHBOR_IS_CANONICAL_OVER_OLDER_BACKING_COUNTER");
    let mut pending=released;pending.live-=1;
    arena.release_invalidation_prefix(RELEASED,pending);
    let invalid=Slab {first:0,live:0,cursor:0,free:0,..released};
    assert!(same(arena.slab(RELEASED).unwrap(),invalid) && arena.admitted_class(stale).is_err(),
        "ACTUAL_PREFIX_INVALIDATES_CANONICAL_METADATA_AND_IMMEDIATELY_REFUSES_OLD_TOKEN");
    assert!(arena.working.memory.borrow().writes==[(LEFT,64)] && same(disk(&arena,LEFT),left)
        && same(disk(&arena,RELEASED),released),
        "DIRTY_NEIGHBOR_WRITEBACK_PRECEDES_PENDING_INVALIDATION_WITHOUT_PREMATURE_PUBLICATION");
    assert!(same(arena.slab(LEFT).unwrap(),left) && arena.slab_cache.borrow()[0].unwrap().0==RELEASED
        && arena.dirty_slabs.get()==1 && arena.admitted_class(stale).is_err(),
        "IMMUTABLE_COLLISION_READ_PRESERVES_UNPUBLISHED_CANONICAL_TOKEN_REFUSAL");
    assert!(matches!(arena.admitted_class(live),Ok(4)) && same(disk(&arena,GUARD),guard),
        "EXTERIOR_LIVE_TOKEN_AND_DESCRIPTOR_SURVIVE_PREFIX_COLLISION");
    arena.publish_slabs();
    assert!(same(disk(&arena,LEFT),left) && same(disk(&arena,RELEASED),invalid)
        && same(disk(&arena,GUARD),guard) && arena.dirty_slabs.get()==0,
        "ACTUAL_PUBLICATION_PERSISTS_EXACT_INVALIDATION_AND_PRESERVES_NEIGHBORS");
    assert!(arena.working.memory.borrow().writes==[(LEFT,64),(RELEASED,64)] && arena.admitted_class(stale).is_err(),
        "COMPLETE_PREFIX_PUBLICATION_TRACE_PRESERVES_OLD_TOKEN_REFUSAL");
    {
        let a=arena.allocator.borrow();let a=a.as_ref().unwrap();
        assert!(a.end==7680 && a.tail==RELEASED && a.descriptor_free==FREE && a.free_mask==1<<9
            && a.frees[9]==LEFT && !a.dirty_common && a.dirty_frees==0 && a.dirty_bins==0,
            "INVALIDATION_PREFIX_DOES_NOT_CLAIM_COALESCING_OR_MUTATE_ALLOCATOR_FRONTIER");
    }
    assert!(arena.working.memory.borrow().bytes.as_ptr()==origin && arena.working.memory.borrow().bytes[6200]==byte,
        "LIVE_PAYLOAD_BYTE_AND_PHYSICAL_IMAGE_IDENTITY_SURVIVE_ACTUAL_PREFIX");
    assert!(foreign.as_ptr()==foreign_origin && foreign[24]==byte,
        "SEPARATE_FOREIGN_OWNER_BYTES_AND_IDENTITY_SURVIVE_ACTUAL_PREFIX");
}
