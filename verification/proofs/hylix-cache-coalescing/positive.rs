#[kani::proof]
#[kani::unwind(66)]
fn actual_one_write_invalidation_refuses_old_token_while_backing_is_live() {
    let (mut arena,_,_,released)=fixture(6200,91,7,11);
    let stale=token(RELEASED,released.base,11);
    assert!(matches!(arena.admitted_class(stale),Ok(4)),"SOURCE_TOKEN_IS_ACTUALLY_ADMITTED_BEFORE_INVALIDATION");
    let mut pending=released;pending.live-=1;
    arena.release_invalidation_prefix(RELEASED,pending);
    assert!(disk(&arena,RELEASED).first==11 && arena.dirty_slabs.get()==1,
        "INVALIDATION_IS_PENDING_WHILE_OLD_BACKING_DESCRIPTOR_IS_STILL_LIVE");
    kani::cover!(arena.dirty_slabs.get()==1,"PENDING_INVALIDATION_REACHES_OLD_TOKEN_REFUSAL");
    assert!(arena.admitted_class(stale).is_err(),"ACTUAL_UNPUBLISHED_INVALIDATION_REFUSES_OLD_TOKEN");
}
