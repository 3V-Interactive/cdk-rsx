#[kani::proof]
#[kani::unwind(40)]
fn negative_bulk_reused_page_overlaps_fresh_page() {
    let facts = mixed(RetainedVec::<Page>::with_capacity_in(3, Nyxus), kani::any(), kani::any());
    assert!(facts.overlap, "NEGATIVE_CONTROL_MINIMA_BULK_OVERLAP");
}
