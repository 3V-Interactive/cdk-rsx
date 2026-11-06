use super::*;

#[kani::proof]
#[kani::unwind(610)]
fn open_preserves_every_surviving_plane_byte() {
    let count = kani::any::<u8>() as usize;
    let index = kani::any::<u8>() as usize;
    let leaf = kani::any::<bool>();
    kani::assume(count <= 31 && index <= count);
    let raw: [u8; MAX_BYTES] = kani::any();
    let header = 3 + (kani::any::<u8>() % 5) as usize;
    let mut node = supplied_node(count, leaf, &raw);
    M::open_entry(&mut node, index);
    meta(&node, count + 1, leaf, raw[header], header);
    let query = kani::any::<u8>() as usize;
    kani::assume(query < count + 1);
    if query != index {
        let source = query - usize::from(query > index);
        assert!(row(&node, query) == old_row(&raw, count, source), "OPEN_ROW_SEQUENCE");
    }
    if !leaf {
        let child = kani::any::<u8>() as usize;
        let byte = (kani::any::<u8>() % 16) as usize;
        kani::assume(child <= count + 1);
        if child != index + 1 {
            let source = child - usize::from(child > index + 1);
            assert!(child_byte(&node, child, byte) == old_child(&raw, count, source, byte), "OPEN_CHILD_SEQUENCE");
        }
    }
    kani::cover!(count == 31 && index == 0 && !leaf, "open full branch at first entry");
    kani::cover!(count == 0 && leaf, "open empty leaf");
}

#[kani::proof]
#[kani::unwind(610)]
fn close_preserves_every_surviving_plane_byte() {
    let count = kani::any::<u8>() as usize;
    let index = kani::any::<u8>() as usize;
    let removed_child = kani::any::<u8>() as usize;
    let leaf = kani::any::<bool>();
    kani::assume(count >= 1 && count <= 32 && index < count && removed_child <= count);
    let raw: [u8; MAX_BYTES] = kani::any();
    let header = 3 + (kani::any::<u8>() % 5) as usize;
    let mut node = supplied_node(count, leaf, &raw);
    M::close_entry(&mut node, index, removed_child);
    meta(&node, count - 1, leaf, raw[header], header);
    if count > 1 {
        let query = kani::any::<u8>() as usize;
        kani::assume(query < count - 1);
        let source = query + usize::from(query >= index);
        assert!(row(&node, query) == old_row(&raw, count, source), "CLOSE_ROW_SEQUENCE");
    }
    if !leaf {
        let child = kani::any::<u8>() as usize;
        let byte = (kani::any::<u8>() % 16) as usize;
        kani::assume(child < count);
        let source = child + usize::from(child >= removed_child);
        assert!(child_byte(&node, child, byte) == old_child(&raw, count, source, byte), "CLOSE_CHILD_SEQUENCE");
    }
    kani::cover!(count == 32 && index == 0 && removed_child == 32 && !leaf, "close transient full branch");
    kani::cover!(count == 1 && leaf, "close last leaf entry");
}

#[kani::proof]
#[kani::unwind(610)]
fn truncate_preserves_exact_prefix() {
    let old = kani::any::<u8>() as usize;
    let count = kani::any::<u8>() as usize;
    let leaf = kani::any::<bool>();
    kani::assume(old <= 32 && count <= old);
    let raw: [u8; MAX_BYTES] = kani::any();
    let header = 3 + (kani::any::<u8>() % 5) as usize;
    let mut node = supplied_node(old, leaf, &raw);
    M::truncate_encoded(&mut node, count);
    meta(&node, count, leaf, raw[header], header);
    if count > 0 {
        let query = kani::any::<u8>() as usize;
        kani::assume(query < count);
        assert!(row(&node, query) == old_row(&raw, old, query), "TRUNCATE_ROW_PREFIX");
    }
    if !leaf {
        let child = kani::any::<u8>() as usize;
        let byte = (kani::any::<u8>() % 16) as usize;
        kani::assume(child <= count);
        assert!(child_byte(&node, child, byte) == old_child(&raw, old, child, byte), "TRUNCATE_CHILD_PREFIX");
    }
    kani::cover!(old == 32 && count == 16 && !leaf, "truncate split branch to degree");
    kani::cover!(old == 0 && count == 0 && leaf, "truncate empty leaf");
}

#[kani::proof]
#[kani::unwind(610)]
fn copy_entry_changes_only_selected_pair() {
    let a = kani::any::<u8>() as usize;
    let b = kani::any::<u8>() as usize;
    let from = kani::any::<u8>() as usize;
    let to = kani::any::<u8>() as usize;
    let query = kani::any::<u8>() as usize;
    let leaf = kani::any::<bool>();
    kani::assume(a > 0 && a <= 32 && b > 0 && b <= 32 && from < a && to < b && query < b);
    let source: [u8; MAX_BYTES] = kani::any();
    let target: [u8; MAX_BYTES] = kani::any();
    let mut dst = supplied_node(b, leaf, &target);
    let src = supplied_node(a, leaf, &source);
    M::copy_entry(&src, from, &mut dst, to);
    assert!(row(&dst, query) == if query == to { old_row(&source, a, from) } else { old_row(&target, b, query) }, "COPY_ENTRY_EXACT_PAIR");
    let header = 3 + (kani::any::<u8>() % 5) as usize;
    meta(&dst, b, leaf, target[header], header);
    if !leaf {
        let child = kani::any::<u8>() as usize;
        let byte = (kani::any::<u8>() % 16) as usize;
        kani::assume(child <= b);
        assert!(child_byte(&dst, child, byte) == old_child(&target, b, child, byte), "COPY_ENTRY_CHILD_FRAME");
    }
    kani::cover!(a == 32 && b == 1 && from == 31 && to == 0 && !leaf, "copy between different node counts");
}

#[kani::proof]
#[kani::unwind(610)]
fn copy_child_changes_only_selected_identity_bytes() {
    let a = kani::any::<u8>() as usize;
    let b = kani::any::<u8>() as usize;
    let from = kani::any::<u8>() as usize;
    let to = kani::any::<u8>() as usize;
    let query = kani::any::<u8>() as usize;
    let byte = (kani::any::<u8>() % 16) as usize;
    kani::assume(a <= 32 && b <= 32 && from <= a && to <= b && query <= b);
    let source: [u8; MAX_BYTES] = kani::any();
    let target: [u8; MAX_BYTES] = kani::any();
    let mut dst = supplied_node(b, false, &target);
    let src = supplied_node(a, false, &source);
    M::copy_child(&src, from, &mut dst, to);
    assert!(child_byte(&dst, query, byte) == if query == to { old_child(&source, a, from, byte) } else { old_child(&target, b, query, byte) }, "COPY_CHILD_EXACT_BYTES");
    if b > 0 {
        let row_index = kani::any::<u8>() as usize;
        kani::assume(row_index < b);
        assert!(row(&dst, row_index) == old_row(&target, b, row_index), "COPY_CHILD_ROW_FRAME");
    }
    let header = 3 + (kani::any::<u8>() % 5) as usize;
    meta(&dst, b, false, target[header], header);
    kani::cover!(a == 32 && b == 0 && from == 32 && to == 0, "copy last child to empty branch");
}

#[kani::proof]
#[kani::unwind(610)]
fn merge_preserves_concatenated_planes() {
    let a = kani::any::<u8>() as usize;
    let b = kani::any::<u8>() as usize;
    let parent_count = kani::any::<u8>() as usize;
    let parent_index = kani::any::<u8>() as usize;
    let leaf = kani::any::<bool>();
    kani::assume(a + 1 + b <= 31 && parent_count >= 1 && parent_count <= 31 && parent_index < parent_count);
    let left_raw: [u8; MAX_BYTES] = kani::any();
    let right_raw: [u8; MAX_BYTES] = kani::any();
    let parent_raw: [u8; MAX_BYTES] = kani::any();
    let mut left = supplied_node(a, leaf, &left_raw);
    let right = supplied_node(b, leaf, &right_raw);
    let parent = supplied_node(parent_count, false, &parent_raw);
    M::merge_encoded(&mut left, &parent, parent_index, &right);
    let query = kani::any::<u8>() as usize;
    kani::assume(query < a + 1 + b);
    let expected = if query < a { old_row(&left_raw, a, query) }
        else if query == a { old_row(&parent_raw, parent_count, parent_index) }
        else { old_row(&right_raw, b, query - a - 1) };
    assert!(row(&left, query) == expected, "MERGE_ROW_CONCATENATION");
    if !leaf {
        let child = kani::any::<u8>() as usize;
        let byte = (kani::any::<u8>() % 16) as usize;
        kani::assume(child <= a + 1 + b);
        let expected = if child <= a { old_child(&left_raw, a, child, byte) }
            else { old_child(&right_raw, b, child - a - 1, byte) };
        assert!(child_byte(&left, child, byte) == expected, "MERGE_CHILD_CONCATENATION");
    }
    let header = 3 + (kani::any::<u8>() % 5) as usize;
    meta(&left, a + 1 + b, leaf, left_raw[header], header);
    kani::cover!(a == 15 && b == 15 && !leaf, "merge two minimum branches");
    kani::cover!(a == 0 && b == 0 && leaf, "merge empty leaves and separator");
}
