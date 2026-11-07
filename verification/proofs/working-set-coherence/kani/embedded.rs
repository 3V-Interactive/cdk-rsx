#[kani::proof]
#[kani::unwind(10)]
fn selected_mark_tracks_resident_and_preserves_pin() {
    let mut state = State::default();
    let mut first = segment(kani::any());
    let second = segment(kani::any());
    let old = range(kani::any());
    let next = range(kani::any());
    let was_dirty: bool = kani::any();
    if was_dirty { state.selected_mark_dirty(FIRST, old.0, old.1, &mut first); }
    let pin = Rc::clone(&second);
    let lent = pin.bytes();
    let pointer = lent.as_ptr();
    let byte = lent[(kani::any::<u8>() & 7) as usize];
    let q = (kani::any::<u8>() & 7) as usize;
    let original = lent[q];
    let segment = state.selected_mark_dirty(FIRST, next.0, next.1, &mut first);
    let expected = if was_dirty { (old.0.min(next.0), old.1.max(next.1)) } else { next };
    assert_eq!(segment.range(), Some(expected), "selected mark computes exact range union");
    assert_eq!(segment.dirty_position.get(), 0, "selected mark inverse position is exact");
    assert_eq!(state.dirty.len(), 1, "selected mark registers one resident once");
    assert_eq!(state.dirty[0], FIRST, "selected mark registers supplied exact identity");
    assert_eq!(lent.as_ptr(), pointer, "selected mark preserves pinned neighbor address");
    assert_eq!(lent[q], original, "selected mark preserves pinned neighbor bytes");
    assert_eq!(Rc::strong_count(&second), 2, "selected mark preserves neighbor Rc count");
    let _ = byte;
    kani::cover!(!was_dirty, "selected first mark is reachable");
    kani::cover!(was_dirty && next.0 < old.0, "selected mark expands dirty range left");
    kani::cover!(was_dirty && next.1 > old.1, "selected mark expands dirty range right");
}

#[kani::proof]
#[kani::unwind(10)]
fn selected_remove_repairs_live_pinned_cell() {
    let mut state = State::default();
    let mut first = segment(kani::any());
    let mut second = segment(kani::any());
    let a = range(kani::any());
    let b = range(kani::any());
    state.selected_mark_dirty(FIRST, a.0, a.1, &mut first);
    state.selected_mark_dirty(SECOND, b.0, b.1, &mut second);
    let pin = Rc::clone(&second);
    let lent = pin.bytes();
    let q = (kani::any::<u8>() & 7) as usize;
    let old = lent[q];
    let pointer = lent.as_ptr();
    state.selected_remove_dirty(FIRST, &first, |key| {
        if *key == SECOND { Some(&second) } else { None }
    });
    assert_eq!(state.dirty.len(), 1, "selected remove consumes one dirty identity");
    assert_eq!(state.dirty[0], SECOND, "selected remove preserves exact remaining identity");
    assert_eq!(pin.dirty_position.get(), 0, "selected remove repairs pinned inverse position");
    assert_eq!(pin.range(), Some(b), "selected remove frames neighbor range");
    assert_eq!(first.range(), None, "selected remove clears victim range");
    assert_eq!(lent.as_ptr(), pointer, "selected remove preserves lent payload address");
    assert_eq!(lent[q], old, "selected remove preserves lent payload byte");
    assert_eq!(Rc::strong_count(&second), 2, "selected remove preserves neighbor Rc count");
    kani::cover!(pin.dirty_position.get() == 0 && lent[q] == old, "live pinned neighbor observes independent metadata repair");
}

#[kani::proof]
#[kani::unwind(10)]
fn negative_selected_pin_keeps_old_position() {
    let mut state = State::default();
    let mut first = segment(7);
    let mut second = segment(11);
    state.selected_mark_dirty(FIRST, 1, 3, &mut first);
    state.selected_mark_dirty(SECOND, 2, 7, &mut second);
    let pin = Rc::clone(&second);
    let lent = pin.bytes();
    state.selected_remove_dirty(FIRST, &first, |key| {
        if *key == SECOND { Some(&second) } else { None }
    });
    assert_eq!(lent[0], 11, "selected negative keeps a real byte pin");
    assert_eq!(pin.dirty_position.get(), 1, "NEGATIVE_CONTROL_WORKING_SET_SELECTED_PIN_POSITION");
}
