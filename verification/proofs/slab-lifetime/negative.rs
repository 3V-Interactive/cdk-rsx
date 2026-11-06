#[kani::proof] #[kani::unwind(40)]
fn wrong_origin() {
    let result = lifecycle::<3, 2>(kani::any(), kani::any(), kani::any(), kani::any());
    kani::cover!(true, "valid same-span return precedes wrong-origin control");
    assert!(!result.same_origin, "NEGATIVE_CONTROL_SLAB_LIFETIME_WRONG_ORIGIN");
}
#[kani::proof] #[kani::unwind(40)]
fn changed_neighbor() {
    let result = lifecycle::<3, 2>(kani::any(), kani::any(), kani::any(), kani::any());
    kani::cover!(true, "valid framed neighbors precede frame control");
    assert!(!result.neighbors, "NEGATIVE_CONTROL_SLAB_LIFETIME_CHANGED_NEIGHBOR");
}
#[kani::proof] #[kani::unwind(40)]
fn duplicate_return() {
    let result = lifecycle::<3, 2>(kani::any(), kani::any(), kani::any(), kani::any());
    kani::cover!(true, "valid consumed owner precedes duplicate-return control");
    assert!(result.returns == 2, "NEGATIVE_CONTROL_SLAB_LIFETIME_DUPLICATE_RETURN");
}
