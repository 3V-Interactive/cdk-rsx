#![feature(allocator_ext)]
use cdk_rsx_engine_nyxus::{Nyxus, contains};
use core::{alloc::Layout, ptr::NonNull};
use std::alloc::{Allocator, AllocatorClone, StaticAllocator};

fn range(pointer: NonNull<u8>, len: usize) -> core::ops::Range<usize> {
    pointer.addr().get()..pointer.addr().get() + len
}
#[test]
fn zero_size_and_alignment_changing_zeroed_resize_preserve_prefix() {
    fn traits<A: Allocator + AllocatorClone + StaticAllocator + Copy>() {}
    traits::<Nyxus>();
    let empty = Layout::from_size_align(0, 65536).unwrap();
    let zero = Nyxus.allocate_zeroed(empty).unwrap();
    assert_eq!(zero.len(), 0);
    assert_eq!(zero.cast::<u8>().addr().get() % 65536, 0);
    let first = Layout::from_size_align(73, 8).unwrap();
    // SAFETY: every operation uses this exact live allocation and actual layout.
    unsafe {
        let pointer = Nyxus.grow(zero.cast(), empty, first).unwrap().cast::<u8>();
        pointer.as_ptr().write_bytes(0x69, first.size());
        assert!(contains(range(pointer, first.size())));
        let larger = Layout::from_size_align(40000, 131072).unwrap();
        let grown = Nyxus
            .grow_zeroed(pointer, first, larger)
            .unwrap()
            .cast::<u8>();
        assert_eq!(grown.addr().get() % larger.align(), 0);
        assert!(contains(range(grown, larger.size())));
        assert_eq!(core::slice::from_raw_parts(grown.as_ptr(), 73), [0x69; 73]);
        assert!(
            core::slice::from_raw_parts(grown.as_ptr().add(73), larger.size() - 73)
                .iter()
                .all(|&v| v == 0)
        );
        let smaller = Layout::from_size_align(17, 262144).unwrap();
        let shrunk = Nyxus.shrink(grown, larger, smaller).unwrap().cast::<u8>();
        assert_eq!(shrunk.addr().get() % smaller.align(), 0);
        assert_eq!(core::slice::from_raw_parts(shrunk.as_ptr(), 17), [0x69; 17]);
        let zero = Nyxus.shrink(shrunk, smaller, empty).unwrap();
        assert_eq!(zero.len(), 0);
        assert_eq!(zero.cast::<u8>().addr().get() % empty.align(), 0);
        Nyxus.deallocate(zero.cast(), empty);
    }
}
#[test]
fn in_place_zeroed_growth_and_failed_growth_keep_existing_bytes() {
    let old = Layout::from_size_align(9, 8).unwrap();
    let new = Layout::from_size_align(16, 8).unwrap();
    unsafe {
        let pointer = Nyxus.allocate(old).unwrap().cast::<u8>();
        pointer.as_ptr().write_bytes(0x37, old.size());
        let grown = Nyxus.grow_zeroed(pointer, old, new).unwrap().cast::<u8>();
        assert_eq!(
            grown, pointer,
            "both lengths use the same qualified Heap class"
        );
        assert_eq!(core::slice::from_raw_parts(grown.as_ptr(), 9), [0x37; 9]);
        assert_eq!(
            core::slice::from_raw_parts(grown.as_ptr().add(9), 7),
            [0; 7]
        );
        let impossible = Layout::from_size_align(isize::MAX as usize - 7, 8).unwrap();
        assert!(Nyxus.grow(grown, new, impossible).is_err());
        assert_eq!(core::slice::from_raw_parts(grown.as_ptr(), 9), [0x37; 9]);
        assert!(contains(range(grown, new.size())));
        Nyxus.deallocate(grown, new);
    }
}
#[test]
fn retained_growth_is_independent_of_default_global_and_thread() {
    let transient = vec![11u64; 128];
    assert!(!contains(
        transient.as_ptr().addr()..transient.as_ptr().addr() + 128 * 8
    ));
    let mut retained = std::vec::Vec::new_in(Nyxus);
    retained.extend([1u64, 2, 3]);
    for value in 3..10000 {
        retained.push(value);
    }
    let retained = std::thread::spawn(move || {
        assert!(contains(
            retained.as_ptr().addr()..retained.as_ptr().addr() + retained.len() * 8
        ));
        for value in 10000..20000 {
            retained.push(value);
        }
        retained
    })
    .join()
    .unwrap();
    assert_eq!(retained.len(), 20000);
    assert_eq!(retained[0], 1);
    assert_eq!(retained[19999], 19999);
    // Dropping and reallocating on another thread names the same Heap authority.
    std::thread::spawn(move || drop(retained)).join().unwrap();
}
