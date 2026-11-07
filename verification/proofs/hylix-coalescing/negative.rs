#[kani::proof]
#[kani::unwind(16)]
fn removed_free_bin_head_does_not_survive_coalescing() {
    let mut graph=fixture(false,7,11,13,17,19,3,41);
    let mut pending=graph.rows[1];pending.live-=1;
    graph.release_slab(4160,pending);
    assert!(graph.rows[1].span==1536,"NEGATIVE_REACHES_REAL_TWO_SIDED_MERGE");
    assert!(graph.allocator.get_mut().as_ref().unwrap().frees[9]==4096,"NEGATIVE_OLD_FREE_HEAD_STAYS_REGISTERED");
}
