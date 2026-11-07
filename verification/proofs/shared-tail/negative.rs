#[kani::proof] #[kani::unwind(10)]
fn prefix_negative() {
    let observed = append_live([1, 2], [3, 4]);
    kani::cover!(true, "owning append reached prefix negative");
    assert!(observed.prefix == [3, 4], "NEGATIVE_CONTROL_SHARED_TAIL_PREFIX");
}
#[kani::proof] #[kani::unwind(10)]
fn count_negative() {
    let observed = append_live([1, 2], [3, 4]);
    kani::cover!(true, "owning append reached count negative");
    assert!(observed.count == 3, "NEGATIVE_CONTROL_SHARED_TAIL_COUNT");
}
#[kani::proof] #[kani::unwind(10)]
fn reset_negative() {
    let reset = cleanup_destination(0xa5);
    kani::cover!(true, "owning failed destination reached reset negative");
    assert!(reset == 0xa5, "NEGATIVE_CONTROL_SHARED_TAIL_RESET");
}
