use super::*;

#[kani::proof]
#[kani::unwind(610)]
fn overflow_split_and_rejoin_preserve_source_order() {
    let leaf = kani::any::<bool>();
    let raw: [u8; MAX_BYTES] = kani::any();
    let source = supplied_node(32, leaf, &raw);
    let mut storage = Captured::new();
    let promotion = M::split_overflow(&mut storage, Block { offset: 1, generation: 1 }, source).unwrap();
    assert!(storage.allocated == Some(582) && storage.writes == 2, "SPLIT_ALLOCATE_THEN_TWO_WRITES");
    assert!(promotion.right.offset == 2 && promotion.right.generation == 1, "SPLIT_RIGHT_IDENTITY");
    assert!(promotion.entry[..] == [raw[8 + 16], raw[8 + 32 + 16]], "SPLIT_SEPARATOR_PAIR");
    let mut left = EncodedNode { bytes: storage.left.take().unwrap(), count: 16, leaf };
    let right = EncodedNode { bytes: storage.right.take().unwrap(), count: 15, leaf };
    let header = 3 + (kani::any::<u8>() % 5) as usize;
    meta(&left, 16, leaf, raw[header], header);
    meta(&right, 15, leaf, 0, header);
    let query = kani::any::<u8>() as usize;
    kani::assume(query < 32);
    let moved = if query < 16 { row(&left, query) }
        else if query == 16 { (promotion.entry[0], promotion.entry[1]) }
        else { row(&right, query - 17) };
    assert!(moved == old_row(&raw, 32, query), "SPLIT_PARTITION_ROW_SEQUENCE");
    if !leaf {
        let child = kani::any::<u8>() as usize;
        let byte = (kani::any::<u8>() % 16) as usize;
        kani::assume(child <= 32);
        let moved = if child <= 16 { child_byte(&left, child, byte) }
            else { child_byte(&right, child - 17, byte) };
        assert!(moved == old_child(&raw, 32, child, byte), "SPLIT_PARTITION_CHILD_SEQUENCE");
    }
    // A 32-row workspace cannot be persisted or merged into capacity31.
    // Return row0/child0, then rejoin the other31 through the actual helpers.
    let returned = row(&left, 0);
    M::close_entry(&mut left, 0, 0);
    let mut parent = M::empty_encoded(false);
    M::open_entry(&mut parent, 0);
    M::encode_entry(&mut parent, 0, &promotion.entry[0], &promotion.entry[1]);
    let at = M::children_at(parent.count);
    Block { offset: 1, generation: 1 }.encode(&mut parent.bytes[at..at + 16]);
    promotion.right.encode(&mut parent.bytes[at + 16..at + 32]);
    M::merge_encoded(&mut left, &parent, 0, &right);
    assert!(returned == old_row(&raw, 32, 0), "REJOIN_RETURNED_ROW");
    let query = kani::any::<u8>() as usize;
    kani::assume(query < 31);
    assert!(row(&left, query) == old_row(&raw, 32, query + 1), "REJOIN_SURVIVING_ROW_SEQUENCE");
    if !leaf {
        let child = kani::any::<u8>() as usize;
        let byte = (kani::any::<u8>() % 16) as usize;
        kani::assume(child <= 31);
        assert!(child_byte(&left, child, byte) == old_child(&raw, 32, child + 1, byte), "REJOIN_SURVIVING_CHILD_SEQUENCE");
    }
    meta(&left, 31, leaf, raw[header], header);
    kani::cover!(!leaf && query == 15, "branch rejoin includes promoted separator");
    kani::cover!(leaf && query == 30, "leaf rejoin includes final source row");
}
