#[kani::proof]
#[kani::unwind(4)]
fn negative_table_growth_moves_cached_pointee() {
    let (before, after) = publication_growth(12);
    kani::cover!(before == after, "negative reaches actual stable cached pointee");
    assert!(before != after, "NEGATIVE_CONTROL_STORE_RECORD_MOVE");
}

#[kani::proof]
#[kani::unwind(5)]
fn negative_successful_flush_keeps_dirty_snapshot() {
    let pending = flush_row(42, true);
    kani::cover!(!pending, "successful dirty flush reaches its completed state");
    assert!(pending, "NEGATIVE_CONTROL_STORE_RECORD_DIRTY");
}

#[kani::proof]
#[kani::unwind(5)]
fn negative_transferred_record_allocation_survives_reuse() {
    let retired = transfer_row(42);
    kani::cover!(retired == 1, "old record allocation retires before reuse");
    assert!(retired == 0, "NEGATIVE_CONTROL_STORE_RECORD_REUSE");
}
