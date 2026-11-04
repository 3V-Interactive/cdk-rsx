include!("capacity.rs");

#[kani::proof]
#[kani::stub_verified(growth)]
fn negative_bad_consumer() {
    let o = growth(0, PAGE, None);
    assert!(o.1 >= PAGE, "NEGATIVE_CONTROL_STABLE_FAILED_GROWTH");
}
