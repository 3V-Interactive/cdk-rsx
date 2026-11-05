#[kani::proof]
fn negative_minimum_uses_larger_operand() {
    let left: usize = kani::any();
    let right: usize = kani::any();
    kani::assume(left < right);
    kani::cover!(left == 0 && right == usize::MAX, "wrong minimum branch witness");
    assert!(left.min(right) == right, "NEGATIVE_CONTROL_BUDDY_MINIMUM_LARGER");
}
