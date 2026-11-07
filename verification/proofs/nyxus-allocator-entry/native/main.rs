#![feature(allocator_ext)]
use cdk_rsx_engine_nyxus::{Nyxus, contains};
use cdk_rsx_platform::transient::PAGE;
use core::{alloc::Layout, ptr::NonNull};
use std::alloc::Allocator;

struct Owned { pointer: NonNull<u8>, layout: Layout }
impl Owned {
    fn new(layout: Layout, zeroed: bool) -> Self {
        let allocation = if zeroed { Nyxus.allocate_zeroed(layout) } else { Nyxus.allocate(layout) }.unwrap();
        assert_eq!(allocation.len(), layout.size());
        Self { pointer: allocation.cast(), layout }
    }
    fn resize(mut self, layout: Layout, zeroed: bool) -> Result<Self, Self> {
        let result = unsafe {
            if layout.size() < self.layout.size() { Nyxus.shrink(self.pointer, self.layout, layout) }
            else if zeroed { Nyxus.grow_zeroed(self.pointer, self.layout, layout) }
            else { Nyxus.grow(self.pointer, self.layout, layout) }
        };
        match result {
            Ok(allocation) => {
                assert_eq!(allocation.len(), layout.size());
                assert_eq!(allocation.cast::<u8>().addr().get() % layout.align(), 0);
                self.pointer = allocation.cast(); self.layout = layout; Ok(self)
            }
            Err(_) => Err(self),
        }
    }
    fn write(&mut self, index: usize, value: u8) {
        assert!(index < self.layout.size());
        unsafe { self.pointer.as_ptr().add(index).write(value) };
    }
    unsafe fn known(&self, index: usize) -> u8 {
        assert!(index < self.layout.size());
        unsafe { self.pointer.as_ptr().add(index).read() }
    }
}
impl Drop for Owned {
    fn drop(&mut self) { unsafe { Nyxus.deallocate(self.pointer, self.layout) }; }
}

fn zero_entries() {
    for power in 0..usize::BITS {
        let layout = Layout::from_size_align(0, 1usize << power).unwrap();
        for zeroed in [false, true] {
            let owner = Owned::new(layout, zeroed);
            assert_eq!(owner.pointer.addr().get() & (layout.align() - 1), 0);
            let changed = owner.resize(Layout::from_size_align(0, 1).unwrap(), zeroed).ok().unwrap();
            let empty = changed.resize(layout, false).ok().unwrap();
            assert_eq!(empty.layout.size(), 0);
            drop(empty);
        }
    }
}

fn sparse(owner: &mut Owned) {
    // Every other logical byte remains uninitialized and is never read as u8.
    for i in [0, 2, 4, 8] { owner.write(i, i as u8 ^ 0xa5); }
}
fn check_sparse(owner: &Owned) {
    for i in [0, 2, 4, 8] {
        if i < owner.layout.size() { assert_eq!(unsafe { owner.known(i) }, i as u8 ^ 0xa5); }
    }
}
fn direct_same_run() {
    let mut owner = Owned::new(Layout::from_size_align(5, 64).unwrap(), false);
    for i in [0, 2, 4] { owner.write(i, i as u8 ^ 0xa5); }
    let origin = owner.pointer;
    let owner = owner.resize(Layout::from_size_align(13, 128).unwrap(), true).ok().unwrap();
    assert_eq!(owner.pointer, origin);
    for i in [0, 2, 4] { assert_eq!(unsafe { owner.known(i) }, i as u8 ^ 0xa5); }
    for i in 5..13 { assert_eq!(unsafe { owner.known(i) }, 0); }
    let owner = owner.resize(Layout::from_size_align(3, 64).unwrap(), false).ok().unwrap();
    assert_eq!(owner.pointer, origin);
    assert_eq!(unsafe { owner.known(0) }, 0xa5);
    assert_eq!(unsafe { owner.known(2) }, 0xa7);
    drop(owner);
}
fn neighbors_and_resize() {
    let first = Layout::from_size_align(9, 8).unwrap();
    let mut owner = Owned::new(first, false);
    let mut neighbor = Owned::new(first, false);
    sparse(&mut owner);
    for i in 0..first.size() { neighbor.write(i, 0xd1); }
    let origin = owner.pointer;
    let owner = owner.resize(Layout::from_size_align(16, 8).unwrap(), true).ok().unwrap();
    assert_eq!(owner.pointer, origin);
    check_sparse(&owner);
    for i in 9..16 { assert_eq!(unsafe { owner.known(i) }, 0); }
    for i in 0..9 { assert_eq!(unsafe { neighbor.known(i) }, 0xd1); }
    let large = owner.resize(Layout::from_size_align(40000, PAGE * 2).unwrap(), true).ok().unwrap();
    let large_start = large.pointer.addr().get();
    check_sparse(&large);
    for i in 9..large.layout.size() { assert_eq!(unsafe { large.known(i) }, 0); }
    for i in 0..9 { assert_eq!(unsafe { neighbor.known(i) }, 0xd1); }
    assert!(contains(large_start..large_start + large.layout.size()));
    let small = large.resize(Layout::from_size_align(3, PAGE * 4).unwrap(), false).ok().unwrap();
    assert_eq!(unsafe { small.known(0) }, 0xa5);
    assert_eq!(unsafe { small.known(2) }, 0xa7);
    assert!(!contains(large_start..large_start + 40000));
    let small_start = small.pointer.addr().get();
    let empty = small.resize(Layout::from_size_align(0, PAGE).unwrap(), false).ok().unwrap();
    assert!(!contains(small_start..small_start + 3));
    drop(empty);
    for i in 0..9 { assert_eq!(unsafe { neighbor.known(i) }, 0xd1); }
    drop(neighbor);
}

fn plain_move_and_refusal() {
    let first = Layout::from_size_align(9, 8).unwrap();
    let mut owner = Owned::new(first, false);
    sparse(&mut owner);
    let mut moved = owner.resize(Layout::from_size_align(40000, PAGE * 2).unwrap(), false).ok().unwrap();
    check_sparse(&moved);
    // The ordinary grow tail may be uninitialized: initialize before reading.
    moved.write(39999, 0x79);
    assert_eq!(unsafe { moved.known(39999) }, 0x79);
    drop(moved);
    let mut old = Owned::new(first, false);
    sparse(&mut old);
    let old_pointer = old.pointer;
    let impossible = Layout::from_size_align(isize::MAX as usize - 7, 8).unwrap();
    let old = old.resize(impossible, true).err().unwrap();
    assert_eq!(old.pointer, old_pointer);
    assert_eq!(old.layout, first);
    check_sparse(&old);
    assert!(contains(old.pointer.addr().get()..old.pointer.addr().get() + old.layout.size()));
    drop(old);
    let zeroed = Owned::new(first, true);
    for i in 0..first.size() { assert_eq!(unsafe { zeroed.known(i) }, 0); }
    drop(zeroed);
}
fn main() {
    zero_entries(); direct_same_run(); neighbors_and_resize(); plain_move_and_refusal();
    println!("NYXUS_ALLOCATOR_ENTRY_ACTUAL_NATIVE_OK");
}
