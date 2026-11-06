// Constructive owning callers. No assumed node constructor or forgotten owner.
fn owning_planes() {
    proof_assert!(Native::CAPACITY == 31usize && Native::DEGREE == 16usize && Native::NODE_SIZE == 582usize);
    let neighbor = std::vec![0xa5u8; 7];
    let observed = &neighbor;
    let mut node = EncodedNode { bytes: std::vec![0u8; 8], count: 0, leaf: true };
    node.bytes[2] = 1;
    Native::open_entry_checked(&mut node, 0);
    node.bytes[8] = 11;
    node.bytes[9] = 17;
    Native::open_entry_checked(&mut node, 1);
    proof_assert!(node.bytes@[10] == 17u8);
    node.bytes[9] = 23;
    node.bytes[11] = 29;
    Native::close_entry_checked(&mut node, 0, 0);
    let mut target = EncodedNode { bytes: std::vec![0u8; 10], count: 1, leaf: true };
    target.bytes[0] = 1;
    target.bytes[2] = 1;
    Native::copy_entry_checked(&node, 0, &mut target, 0);
    proof_assert!(target.bytes@[8] == 23u8);
    proof_assert!(target.bytes@[9] == 29u8);
    Native::truncate_encoded_checked(&mut node, 0);
    proof_assert!(node.bytes@.len() == 8 && node.count == 0usize);
    proof_assert!(observed@[3] == 0xa5u8);
}

fn owning_children() {
    let mut source = EncodedNode { bytes: std::vec![0u8; 42], count: 1, leaf: false };
    source.bytes[0] = 1;
    source.bytes[10] = 3;
    source.bytes[18] = 1;
    source.bytes[26] = 7;
    source.bytes[34] = 1;
    let mut target = EncodedNode { bytes: std::vec![0u8; 42], count: 1, leaf: false };
    target.bytes[0] = 1;
    target.bytes[26] = 11;
    target.bytes[34] = 1;
    Native::copy_child_checked(&source, 1, &mut target, 0);
    proof_assert!(target.bytes@[10] == 7u8);
    proof_assert!(target.bytes@[26] == 11u8);
    proof_assert!(target.bytes@[18] == 1u8 && target.count == 1usize);
}
