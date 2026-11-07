#[kani::proof]
#[kani::unwind(12)]
fn negative_moved_pinned_neighbor_keeps_old_position() {
    let mut state = pair(kani::any(), kani::any());
    state.mark_dirty(FIRST, 1, 3);
    state.mark_dirty(SECOND, 2, 7);
    let pin = Rc::clone(state.segments.get(&SECOND).unwrap());
    let lent = pin.bytes();
    let victim = state.segments.remove(&FIRST).unwrap();
    state.remove_dirty(FIRST, &victim);
    assert_eq!(lent.len(), 8, "negative retains a real immutable pin");
    assert_eq!(pin.dirty_position.get(), 1, "NEGATIVE_CONTROL_WORKING_SET_PINNED_POSITION");
}
