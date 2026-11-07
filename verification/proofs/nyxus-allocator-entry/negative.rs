#[kani::proof] #[kani::unwind(20)]
fn zero_length_negative() {
    let length = zero_layouts(kani::any(), kani::any());
    kani::cover!(true, "actual zero owner completes before metadata negative");
    assert!(length == 1, "NEGATIVE_CONTROL_NYXUS_EMPTY_SLICE_LENGTH");
}
