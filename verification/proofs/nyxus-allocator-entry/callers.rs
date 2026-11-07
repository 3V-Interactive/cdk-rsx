use core::cell::UnsafeCell;

fn zero_layouts(power: u8) {
    let alignment = 1usize << (power % 64);
    let layout = Layout::from_size_align(0, alignment).unwrap();
    let mut state = UnsafeCell::new(backend::State::new(0));
    let scope = backend::Scope::install(&mut state);
    let plain = scope.allocate(layout, false);
    let zeroed = scope.allocate(layout, true);
    assert!(plain.pointer.addr().get().is_multiple_of(alignment));
    assert!(zeroed.pointer.addr().get().is_multiple_of(alignment));
    assert!(scope.counts() == (0, 0), "zero-sized entry never acquires physical storage");
    let next = Layout::from_size_align(0, 1).unwrap();
    let plain = plain.resize(next, false).ok().unwrap();
    let zeroed = zeroed.resize(next, true).ok().unwrap();
    assert!(plain.layout.size() == 0 && zeroed.layout.size() == 0);
    drop(plain); drop(zeroed);
    assert!(scope.counts() == (0, 0));
    drop(scope);
}

fn direct_same_run(old_size: u8, next_size: u8, values: [u8; 16], mask: u16) {
    let old_size = 1 + old_size as usize % 8;
    let next_size = 1 + next_size as usize % 16;
    let old = Layout::from_size_align(old_size, 64).unwrap();
    let new = Layout::from_size_align(next_size, 128).unwrap();
    let mut state = UnsafeCell::new(backend::State::new(1));
    let scope = backend::Scope::install(&mut state);
    let allocation = scope.allocate(old, false);
    let origin = allocation.pointer;
    for i in 0..old_size {
        if mask & (1 << i) != 0 { unsafe { origin.as_ptr().add(i).write(values[i]) }; }
    }
    assert!(scope.counts() == (1, 0));
    let allocation = allocation.resize(new, true).ok().unwrap();
    assert!(allocation.pointer == origin && allocation.layout == new, "equal actual run geometry retains origin");
    assert!(allocation.pointer.addr().get().is_multiple_of(new.align()));
    assert!(scope.counts() == (1, 0), "in-place dispatch does not acquire or retire a run");
    for i in 0..old_size.min(next_size) {
        if mask & (1 << i) != 0 {
            assert!(unsafe { allocation.pointer.as_ptr().add(i).read() } == values[i], "initialized prefix value survives exact entry");
        }
    }
    for i in old_size..next_size {
        assert!(unsafe { allocation.pointer.as_ptr().add(i).read() } == 0, "grow_zeroed initializes every added logical byte");
    }
    // Every unselected old byte and all spare page capacity can remain
    // uninitialized. None is read as u8 merely to test its state.
    drop(allocation);
    assert!(scope.counts() == (1, 1), "final drop returns the one actual issued run");
    drop(scope);
}
