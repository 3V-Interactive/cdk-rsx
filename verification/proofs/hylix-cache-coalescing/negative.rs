#[kani::proof]
#[kani::unwind(66)]
fn colliding_coalescing_does_not_preserve_old_descriptor_counter() {
    let (mut arena,_,_,released)=fixture(6200,91,7,11);
    let mut pending=released;pending.live-=1;
    arena.release_slab(RELEASED,pending);
    assert!(disk(&arena,LEFT).counter==7,"COLLISION_PUBLISHES_CANONICAL_COUNTER_BEFORE_RETIREMENT");
    assert!(disk(&arena,LEFT).counter==6,"NEGATIVE_COLLIDING_COALESCING_KEEPS_OLDER_BACKING_COUNTER");
    kani::cover!(arena.dirty_slabs.get()==3,"COLLIDING_RELEASE_REACHES_PENDING_FINAL_PUBLICATION");
}
