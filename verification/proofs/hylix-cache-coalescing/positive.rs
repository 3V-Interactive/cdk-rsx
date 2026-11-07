#[kani::proof]
#[kani::unwind(66)]
fn actual_release_invalidation_prefix_collision_publication_and_token_boundary() {
    let byte:u8=kani::any();
    let b=(kani::any::<u32>()&COUNTER_MAX).max(1);
    let c=(kani::any::<u32>()&COUNTER_MAX).max(1);
    release_prefix_client(byte,b,c);
    kani::cover!(b==COUNTER_MAX && c==COUNTER_MAX && byte!=0,
        "EXHAUSTED_COUNTERS_REACH_ACTUAL_UNPUBLISHED_INVALIDATION");
    kani::cover!(b<COUNTER_MAX && c<COUNTER_MAX && byte!=0,
        "REUSABLE_COUNTERS_REACH_ACTUAL_INVALIDATION_PUBLICATION");
}
