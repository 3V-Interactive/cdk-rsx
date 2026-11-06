#[kani::proof]
#[kani::unwind(4)]
fn negative_table_growth_moves_cached_pointee() {
    let (before, after) = publication_growth(12);
    kani::cover!(before == after, "negative reaches actual stable cached pointee");
    assert!(before != after, "NEGATIVE_CONTROL_STORE_RECORD_MOVE");
}
