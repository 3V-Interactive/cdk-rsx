#[kani::proof]
#[kani::unwind(66)]
fn selected_finish_publishes_exact_owned_bytes() {
    let q = (kani::any::<u16>() & 1023) as usize;
    let old: u8 = kani::any();
    let left: u8 = kani::any();
    let right: u8 = kani::any();
    let (mut working, first, second) = supplied(q, old, left, right);
    let pin = Rc::clone(&first);
    let neighbor = pin.bytes();
    let pointer = neighbor.as_ptr();
    assert!(working.selected_finish(|offset| if offset == 0 { &first } else { &second }).is_ok());
    let state = working.state.borrow();
    let image = working.memory.borrow();
    assert!(image.count == 2 && image.writes == [(536, 1), (8, 1)]);
    assert!(image.bytes[8] == left && image.bytes[536] == right);
    let expected = if q == 8 { left } else if q == 536 { right } else { old };
    assert!(image.bytes[q] == expected);
    assert!(state.dirty.is_empty() && first.range().is_none() && second.range().is_none());
    assert!(!working.active() && !working.writable() && working.views.get() == 0);
    assert!(neighbor.as_ptr() == pointer && neighbor[8] == left && Rc::strong_count(&first) == 2);
    assert!(neighbor[7] == if q == 7 { old } else { 0 });
    let expected_neighbor = if q < 512 && q != 8 { old } else { left };
    assert!(neighbor[if q < 512 && q != 8 { q } else { 8 }] == expected_neighbor);
    kani::cover!(q == 8 && left != old, "first dirty byte changes physical authority");
    kani::cover!(q == 536 && right != old, "second dirty byte changes physical authority");
    kani::cover!(q == 1023 && old != 0, "nonzero clean tail survives final flush");
}
