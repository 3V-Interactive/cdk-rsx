#[kani::proof]
#[kani::unwind(66)]
fn negative_flush_loses_dirty_byte() {
    let value: u8 = kani::any();
    let (mut working, first, second) = supplied(1023, 71, value, 29);
    working.selected_finish(|offset| if offset == 0 { &first } else { &second }).unwrap();
    assert!(working.memory.borrow().bytes[8] == value);
    kani::cover!(value != 0, "nonzero required dirty byte reaches authority");
    assert!(working.memory.borrow().bytes[8] != value, "NEGATIVE_CONTROL_HYLIX_FLUSH_EFFECT");
}
#[kani::proof]
#[kani::unwind(66)]
fn negative_flush_changes_clean_neighbor() {
    let value: u8 = kani::any();
    let (mut working, first, second) = supplied(1023, value, 17, 29);
    working.selected_finish(|offset| if offset == 0 { &first } else { &second }).unwrap();
    assert!(working.memory.borrow().bytes[1023] == value);
    kani::cover!(value != 0, "nonzero unrelated physical byte is live");
    assert!(working.memory.borrow().bytes[1023] != value, "NEGATIVE_CONTROL_HYLIX_FLUSH_NEIGHBOR");
}
