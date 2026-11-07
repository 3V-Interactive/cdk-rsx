#[kani::proof]
#[kani::unwind(66)]
fn unpublished_release_invalidation_cannot_admit_old_token() {
    let (mut arena,_,_,released)=fixture(6200,91,7,11);
    let stale=token(RELEASED,released.base,11);
    let mut pending=released;pending.live-=1;
    arena.release_invalidation_prefix(RELEASED,pending);
    assert!(disk(&arena,RELEASED).first==11 && arena.dirty_slabs.get()==1,
        "INVALIDATION_IS_PENDING_WHILE_OLD_BACKING_DESCRIPTOR_IS_STILL_LIVE");
    assert!(arena.admitted_class(stale).is_ok(),"NEGATIVE_UNPUBLISHED_INVALIDATION_ADMITS_OLD_TOKEN");
    kani::cover!(arena.dirty_slabs.get()==1,"PENDING_INVALIDATION_REACHES_OLD_TOKEN_REFUSAL");
}
