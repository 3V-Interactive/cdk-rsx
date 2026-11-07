use core::cell::UnsafeCell;

// Empty allocations naturally own no physical run and require no installed
// Heap context. This noncopy owner keeps the actual returned slice metadata.
struct Empty { bytes: NonNull<[u8]>, layout: Layout }
impl Empty {
    fn construct_empty(layout: Layout, zeroed: bool) -> Self {
        assert!(layout.size() == 0);
        let bytes = if zeroed { Nyxus.allocate_zeroed(layout) } else { Nyxus.allocate(layout) }.unwrap();
        Self { bytes, layout }
    }
    fn resize_empty(mut self, new: Layout, zeroed: bool) -> Self {
        assert!(new.size() == 0);
        self.bytes = unsafe {
            if zeroed { Nyxus.grow_zeroed(self.bytes.cast(), self.layout, new) }
            else { Nyxus.grow(self.bytes.cast(), self.layout, new) }
        }.unwrap();
        assert!(self.bytes.len() == new.size());
        assert!((self.bytes.cast::<u8>().addr().get() & (new.align() - 1)) == 0);
        self.layout = new;
        self
    }
    fn shrink_empty(mut self, new: Layout) -> Self {
        assert!(new.size() == 0);
        self.bytes = unsafe { Nyxus.shrink(self.bytes.cast(), self.layout, new) }.unwrap();
        assert!(self.bytes.len() == new.size());
        assert!((self.bytes.cast::<u8>().addr().get() & (new.align() - 1)) == 0);
        self.layout = new;
        self
    }
}
impl Drop for Empty {
    fn drop(&mut self) { unsafe { Nyxus.deallocate(self.bytes.cast(), self.layout) }; }
}

fn zero_layouts(power: u8, next_power: u8) -> usize {
    let alignment = 1usize << (power % 64);
    let layout = Layout::from_size_align(0, alignment).unwrap();
    let plain = Empty::construct_empty(layout, false);
    let zeroed = Empty::construct_empty(layout, true);
    assert!((plain.bytes.cast::<u8>().addr().get() & (alignment - 1)) == 0);
    assert!((zeroed.bytes.cast::<u8>().addr().get() & (alignment - 1)) == 0);
    assert!(plain.bytes.len() == 0 && zeroed.bytes.len() == 0);
    let next = Layout::from_size_align(0, 1usize << (next_power % 64)).unwrap();
    let plain = plain.resize_empty(next, false).shrink_empty(layout);
    let zeroed = zeroed.resize_empty(next, true).shrink_empty(layout);
    assert!(plain.layout.size() == 0 && zeroed.layout.size() == 0);
    assert!(plain.bytes.len() == 0 && zeroed.bytes.len() == 0);
    assert!((plain.bytes.cast::<u8>().addr().get() & (alignment - 1)) == 0);
    assert!((zeroed.bytes.cast::<u8>().addr().get() & (alignment - 1)) == 0);
    let observed_length = zeroed.bytes.len();
    drop(plain); drop(zeroed);
    assert!(backend::inactive(), "zero-sized entry needs no physical context or storage");
    observed_length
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
