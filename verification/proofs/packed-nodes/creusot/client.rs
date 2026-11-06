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

fn owning_merge() {
    let mut left = EncodedNode { bytes: std::vec![0u8; 42], count: 1, leaf: false };
    left.bytes[0] = 1;
    left.bytes[4] = 0xa5;
    left.bytes[8] = 10;
    left.bytes[9] = 11;
    left.bytes[10] = 5;
    left.bytes[18] = 1;
    left.bytes[26] = 6;
    left.bytes[34] = 1;
    let mut right = EncodedNode { bytes: std::vec![0u8; 42], count: 1, leaf: false };
    right.bytes[0] = 1;
    right.bytes[8] = 30;
    right.bytes[9] = 31;
    right.bytes[10] = 7;
    right.bytes[18] = 1;
    right.bytes[26] = 8;
    right.bytes[34] = 1;
    let mut parent = EncodedNode { bytes: std::vec![0u8; 42], count: 1, leaf: false };
    parent.bytes[0] = 1;
    parent.bytes[8] = 20;
    parent.bytes[9] = 21;
    parent.bytes[10] = 13;
    parent.bytes[18] = 1;
    parent.bytes[26] = 14;
    parent.bytes[34] = 1;
    Native::merge_encoded_checked(&mut left, &parent, 0, &right);
    proof_assert!(left.count == 3usize && left.bytes@.len() == 78);
    proof_assert!(key(left,0) == 10u8 && key(left,1) == 20u8 && key(left,2) == 30u8);
    proof_assert!(value(left,0) == 11u8 && value(left,1) == 21u8 && value(left,2) == 31u8);
    proof_assert!(forall<b:Int> 0<=b && b<16 ==> child(left,0,b)@ == if b==0{5}else if b==8{1}else{0});
    proof_assert!(forall<b:Int> 0<=b && b<16 ==> child(left,1,b)@ == if b==0{6}else if b==8{1}else{0});
    proof_assert!(forall<b:Int> 0<=b && b<16 ==> child(left,2,b)@ == if b==0{7}else if b==8{1}else{0});
    proof_assert!(forall<b:Int> 0<=b && b<16 ==> child(left,3,b)@ == if b==0{8}else if b==8{1}else{0});
    proof_assert!(forall<i:Int> 2<=i && i<8 ==> left.bytes@[i] == if i==4{0xa5u8}else{0u8});
    proof_assert!(right.bytes@[8] == 30u8 && parent.bytes@[8] == 20u8);
}
