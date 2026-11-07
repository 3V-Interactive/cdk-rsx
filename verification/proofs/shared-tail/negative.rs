#[kani::proof] #[kani::unwind(10)]
fn prefix_negative() {
    let observed = append_live([1, 2], [3, 4]);
    assert!(observed.prefix == [3, 4], "NEGATIVE_CONTROL_SHARED_TAIL_PREFIX");
    kani::cover!(true, "owning append reached prefix negative");
}
#[kani::proof] #[kani::unwind(10)]
fn count_negative() {
    let observed = append_live([1, 2], [3, 4]);
    assert!(observed.count == 3, "NEGATIVE_CONTROL_SHARED_TAIL_COUNT");
    kani::cover!(true, "owning append reached count negative");
}
#[kani::proof] #[kani::unwind(10)]
fn reset_negative() {
    let reset = cleanup_destination(0xa5);
    assert!(reset == 0xa5, "NEGATIVE_CONTROL_SHARED_TAIL_RESET");
    kani::cover!(true, "owning failed destination reached reset negative");
}
