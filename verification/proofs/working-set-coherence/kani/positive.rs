#[kani::proof]
#[kani::unwind(12)]
fn actual_mark_dirty_preserves_two_resident_relation() {
    let first: u64 = kani::any();
    let second: u64 = kani::any();
    let mut state = pair(first, second);
    let old = range(kani::any());
    let neighbor = range(kani::any());
    let old_dirty: bool = kani::any();
    let neighbor_dirty: bool = kani::any();
    let reverse: bool = kani::any();
    // Reachable predecessors, built by the exact method rather than an
    // assumed map/vector relationship. Both dirty insertion orders occur.
    if reverse && neighbor_dirty { state.mark_dirty(SECOND, neighbor.0, neighbor.1); }
    if old_dirty { state.mark_dirty(FIRST, old.0, old.1); }
    if !reverse && neighbor_dirty { state.mark_dirty(SECOND, neighbor.0, neighbor.1); }
    relation(&state);
    let pin = Rc::clone(state.segments.get(&SECOND).unwrap());
    let lent = pin.bytes();
    let pointer = lent.as_ptr();
    let start = (kani::any::<u8>() % 9) as usize;
    let end = start + (kani::any::<u8>() as usize % (9 - start));
    let before = state.dirty.len();
    let actual = state.mark_dirty(FIRST, start, end);
    let expected = if start == end {
        if old_dirty { Some(old) } else { None }
    } else if old_dirty {
        Some((old.0.min(start), old.1.max(end)))
    } else {
        Some((start, end))
    };
    assert_eq!(actual.range(), expected, "mark is exact dirty-span union");
    assert_eq!(actual.bytes(), first.to_ne_bytes(), "mark preserves target payload");
    assert_eq!(state.dirty.len(), before + usize::from(!old_dirty && start != end), "mark registers once");
    relation(&state);
    assert_eq!(lent.as_ptr(), pointer, "neighbor pin retains payload address");
    assert_eq!(lent, second.to_ne_bytes(), "neighbor immutable view survives mark");
    assert_eq!(pin.range(), if neighbor_dirty { Some(neighbor) } else { None }, "mark frames neighbor span");
    kani::cover!(!old_dirty && !neighbor_dirty && start == end, "empty mark keeps a clean state");
    kani::cover!(!old_dirty && neighbor_dirty && start < end, "new dirty identity beside pinned dirty neighbor");
    kani::cover!(old_dirty && neighbor_dirty && reverse && start < end, "existing dirty identity in reverse order");
    kani::cover!(old_dirty && !neighbor_dirty && start < end, "existing dirty identity beside clean pin");
}

#[kani::proof]
#[kani::unwind(12)]
fn actual_remove_dirty_repairs_pinned_moved_neighbor() {
    let first: u64 = kani::any();
    let second: u64 = kani::any();
    let a = range(kani::any());
    let b = range(kani::any());
    let mut state = pair(first, second);
    state.mark_dirty(FIRST, a.0, a.1);
    state.mark_dirty(SECOND, b.0, b.1);
    relation(&state);
    let remove_first: bool = kani::any();
    let (victim_key, neighbor_key, neighbor_range, neighbor_word) = if remove_first {
        (FIRST, SECOND, b, second)
    } else {
        (SECOND, FIRST, a, first)
    };
    let pin = Rc::clone(state.segments.get(&neighbor_key).unwrap());
    let lent = pin.bytes();
    let pointer = lent.as_ptr();
    // This is the real load caller's sequence: the victim is absent from the
    // resident map while remove_dirty repairs the last dirty entry's Cell.
    let victim = state.segments.remove(&victim_key).unwrap();
    state.remove_dirty(victim_key, &victim);
    assert_eq!(state.dirty.len(), 1, "remove consumes one dirty identity");
    assert_eq!(state.dirty[0], neighbor_key, "remaining dirty identity is exact");
    assert_eq!(pin.dirty_position.get(), 0, "pinned moved neighbor has repaired inverse");
    assert_eq!(pin.range(), Some(neighbor_range), "remove frames neighbor span");
    assert_eq!(victim.range(), None, "removed victim is clean");
    assert_eq!(state.segments.len(), 1, "remove frames resident membership");
    assert!(Rc::ptr_eq(state.segments.get(&neighbor_key).unwrap(), &pin), "remove preserves pinned control identity");
    assert_eq!(lent.as_ptr(), pointer, "remove preserves pinned payload address");
    assert_eq!(lent, neighbor_word.to_ne_bytes(), "remove preserves lent payload bytes");
    assert_eq!(Rc::strong_count(&pin), 2, "remove preserves neighbor pin count");
    assert_eq!(state.fifo.len(), 2, "dirty removal itself frames FIFO");
    kani::cover!(remove_first, "moved dirty neighbor has a live immutable view");
    kani::cover!(!remove_first, "tail dirty removal leaves pinned predecessor");
}
