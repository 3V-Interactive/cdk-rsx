use super::*;
#[kani::proof]
#[kani::unwind(9)]
fn actual_child_separator_mapper_resource_join() {
    let fields: [u8; 5] = kani::any(); let added: u8 = kani::any();
    let reused = source_release_and_effectful_reuse(fields, added, kani::any());
    assert!(reused, "REUSE_PREFIX_FINISHED_SOURCE_REUSED_WITH_UNREAD_SIBLING");
    kani::cover!(fields[4] == 255 && added == 91,
        "the unread right subtree retains an arbitrary scalar while the mapper reuses the finished left leaf");
}

#[kani::proof]
#[kani::unwind(9)]
fn negative_no_reuse_with_unread_sibling() {
    let reused = source_release_and_effectful_reuse([1, 2, 3, 4, 255], 91, [79; 16]);
    assert!(!reused, "NEGATIVE_REUSE_NEVER_REUSES_RETIRED_SOURCE");
}

#[kani::proof]
fn byte_probe_before_cast_matches_native_width() {
    let q:u8=kani::any();
    assert!((q%3) as usize == q as usize%3 && (q%4) as usize == q as usize%4
        && (q%5) as usize == q as usize%5 && (q%16) as usize == q as usize%16,
        "REUSE_OBSERVER_WIDTH_SPECIALIZATION_IS_EQUIVALENT");
    kani::cover!(q==255,"the observer bridge reaches the largest byte query");
}
