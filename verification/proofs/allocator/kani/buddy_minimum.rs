#[kani::proof]
fn minimum_matches_branch() {
    let left: usize = kani::any();
    let right: usize = kani::any();
    let result = left.min(right);
    assert!(result == if left <= right { left } else { right });
    kani::cover!(left == 0 && right == usize::MAX, "minimum spans complete native domain");
    kani::cover!(left == right, "equal operands retain their value");
}
