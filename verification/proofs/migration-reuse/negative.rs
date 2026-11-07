use super::*;
#[kani::proof]
#[kani::unwind(9)]
fn negative_no_source_slot_is_reused() {
    let out = joined::<1000>([11, 29, 57, 113, 239], [1, 2, 3, 4, 255], 7, [79; 16]);
    assert!(!out.reused, "NEGATIVE_REUSE_NEVER_REUSES_RETIRED_SOURCE");
}
