use super::*;

#[kani::proof]
fn negative_exact_size_class() {
    let size: u8 = kani::any();
    kani::assume(size > 0 && size <= 128);
    let layout = Layout::from_size_align(size as usize, 1).unwrap();
    let class = small_class(layout).unwrap();
    assert!(
        stride(class) == size as usize,
        "NEGATIVE_CONTROL_EXACT_STRIDE"
    );
}
