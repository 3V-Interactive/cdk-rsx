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
