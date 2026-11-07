#[kani::proof]
#[kani::unwind(4)]
fn negative_native_pending_retirement_follows_flush() {
    let facts=pending_completion(kani::any(),kani::any());
    assert!(!facts.retirement_before_flush, "NEGATIVE_CONTROL_STORE_FINALIZATION_LATE_RETIREMENT");
}
#[kani::proof]
#[kani::unwind(4)]
fn negative_complete_finalization_omits_dirty_write() {
    let facts=dirty_completion(kani::any(),kani::any());
    assert!(facts.writes==2, "NEGATIVE_CONTROL_STORE_FINALIZATION_OMITTED_FLUSH");
}
