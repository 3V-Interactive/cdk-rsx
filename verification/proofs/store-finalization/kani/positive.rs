#[kani::proof]
#[kani::unwind(4)]
fn actual_clean_homogeneous_context_naturally_finishes() {
    clean_completion(kani::any(),kani::any());
}
#[kani::proof]
#[kani::unwind(4)]
fn actual_dirty_homogeneous_context_naturally_finishes() {
    dirty_completion(kani::any(),kani::any());
}
#[kani::proof]
#[kani::unwind(4)]
fn actual_pending_native_owner_precedes_dirty_finalization() {
    pending_completion(kani::any(),kani::any());
}

#[kani::proof]
#[kani::unwind(4)]
fn actual_cache_take_precedes_reuse_and_complete_finish() {
    reuse_completion(kani::any(),kani::any());
}
