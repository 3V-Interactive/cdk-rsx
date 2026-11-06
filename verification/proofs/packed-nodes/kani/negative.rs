use super::*;

#[kani::proof]
#[kani::unwind(610)]
fn negative_open_does_not_shift_rows() {
    let raw: [u8; MAX_BYTES] = kani::any();
    let mut node = supplied_node(2, false, &raw);
    M::open_entry(&mut node, 0);
    assert!(node.count == 3, "negative open true metadata");
    kani::cover!(raw[8] != raw[9], "negative distinct row keys");
    assert!(row(&node, 1) == old_row(&raw, 2, 1), "NEGATIVE_PACKED_OPEN_UNSHIFTED_ROW");
}

#[kani::proof]
#[kani::unwind(610)]
fn negative_copy_uses_adjacent_value() {
    let raw: [u8; MAX_BYTES] = kani::any();
    let source = supplied_node(2, true, &raw);
    let mut target = M::empty_encoded(true);
    M::open_entry(&mut target, 0);
    M::copy_entry(&source, 1, &mut target, 0);
    assert!(target.count == 1, "negative copy true metadata");
    kani::cover!(raw[10] != raw[11], "negative distinct source values");
    assert!(row(&target, 0).1 == raw[10], "NEGATIVE_PACKED_COPY_WRONG_VALUE");
}

#[kani::proof]
#[kani::unwind(610)]
fn negative_merge_duplicates_first_right_child() {
    let a: [u8; MAX_BYTES] = kani::any();
    let b: [u8; MAX_BYTES] = kani::any();
    let mut left = supplied_node(1, false, &a);
    let right = supplied_node(1, false, &b);
    let parent = supplied_node(1, true, &a);
    M::merge_encoded(&mut left, &parent, 0, &right);
    assert!(left.count == 3, "negative merge true metadata");
    kani::cover!(b[10] != b[26], "negative distinct right child bytes");
    assert!(child_byte(&left, 3, 0) == old_child(&b, 1, 0, 0), "NEGATIVE_PACKED_MERGE_DUPLICATE_CHILD");
}
