//! Complete actual SDK heaps; inspect only bytes whose initialization is known.
#[path="../../../../cdk-rsx/ver1/crates/cdk-rsx-platform/src/allocation.rs"]
mod allocation;
#[path="../../../../cdk-rsx/ver1/crates/cdk-rsx-platform/src/transient.rs"]
mod transient;
use core::{mem::MaybeUninit, ptr::{self, NonNull}};
use std::alloc::{alloc, dealloc, Layout};
use transient::{AllocatorHeap, PageSource, PAGE};

mod fixture {
    use super::*;
    include!("../../../../verification/proofs/allocator/shared/resize_entry_source.rs");

    pub fn run<const BANDS: usize, const PAGE_BANDS: usize>(refuse: bool, priority: allocation::WritePriority) {
        let old_run = Layout::from_size_align(PAGE, PAGE).unwrap();
        let new_run = Layout::from_size_align(PAGE * 2, PAGE).unwrap();
        let old_base = unsafe { alloc(old_run) };
        let new_base = unsafe { alloc(new_run) };
        assert!(!old_base.is_null() && !new_base.is_null() && old_base != new_base);
        // Establish actual MaybeUninit image owners and the alignment admission
        // used by the deductive caller; end both references before raw callbacks.
        {
            let old_image = unsafe { core::slice::from_raw_parts_mut(old_base.cast::<MaybeUninit<u8>>(), PAGE) };
            let new_image = unsafe { core::slice::from_raw_parts_mut(new_base.cast::<MaybeUninit<u8>>(), PAGE * 2) };
            assert_eq!(old_image.as_mut_ptr().addr() & (PAGE - 1), 0);
            assert_eq!(new_image.as_mut_ptr().addr() & (PAGE - 1), 0);
        }
        // Most old logical bytes, old capacity and replacement capacity remain
        // uninitialized. Index 1 is deliberately initialized only in replacement;
        // copying it from the old run must not be followed by a typed read.
        for index in [0usize, 17, 36] {
            unsafe {
                old_base.add(index).write(index as u8 ^ 0xa5);
                new_base.add(index).write(0x3c);
            }
        }
        unsafe { new_base.add(1).write(0x66); }
        for index in [37usize, PAGE, PAGE * 2 - 1] {
            unsafe { new_base.add(index).write(0x3c); }
        }
        let mut source = ResizeSource {
            old_base, new_base, old_count: 1, new_count: 2,
            old_live: false, new_live: false, allocations: 0, calls: 0,
            refuse, releases: 0, released_base: ptr::null_mut(), released_count: 0,
        };
        let mut heap = AllocatorHeap::<BANDS, PAGE_BANDS>::empty();
        let old = Layout::from_size_align(37, PAGE).unwrap();
        let new = Layout::from_size_align(PAGE + 1, PAGE).unwrap();
        let pointer = unsafe { heap.allocate(&mut source, old, priority) };
        assert_eq!(pointer, old_base);
        assert_eq!((source.allocations, source.calls, source.releases), (1, 1, 0));
        let result = unsafe { heap.resize_layout(&mut source, pointer, old, new) };
        assert_eq!(source.calls, 2);
        if refuse {
            assert!(result.is_null() && source.old_live && !source.new_live);
            assert_eq!((source.allocations, source.releases), (1, 0));
            assert!(source.released_base.is_null() && source.released_count == 0);
            for index in [0usize, 17, 36] {
                assert_eq!(unsafe { old_base.add(index).read() }, index as u8 ^ 0xa5);
                assert_eq!(unsafe { new_base.add(index).read() }, 0x3c);
            }
            assert_eq!(unsafe { new_base.add(1).read() }, 0x66);
        } else {
            assert_eq!(result, new_base);
            assert!(!source.old_live && source.new_live);
            assert_eq!((source.allocations, source.releases), (2, 1));
            assert_eq!((source.released_base, source.released_count), (old_base, 1));
            // Poisoning happens during provider return. Preserved known bytes
            // therefore independently detect copy-before-retirement ordering.
            for index in [0usize, 17, 36] {
                assert_eq!(unsafe { result.add(index).read() }, index as u8 ^ 0xa5);
            }
            // All returned old bytes were initialized by the provider poison.
            assert!(unsafe { core::slice::from_raw_parts(source.old_base, PAGE) }.iter().all(|&b| b == 0xd9));
        }
        // These known initialized markers include provider capacity beyond the
        // requested new logical extent. Never read other uninitialized bytes.
        for index in [37usize, PAGE, PAGE * 2 - 1] {
            assert_eq!(unsafe { new_base.add(index).read() }, 0x3c);
        }
        // Fixture-domain teardown follows all client uses and retires both
        // physical owners; callbacks themselves cache rather than deallocate.
        unsafe { dealloc(old_base, old_run); dealloc(new_base, new_run); }
    }
}

fn main() {
    for refuse in [false, true] {
        for priority in [allocation::WritePriority::WRITE_HOT,
            allocation::WritePriority::MIXED, allocation::WritePriority::READ_MOSTLY] {
            fixture::run::<2, 1>(refuse, priority);
            fixture::run::<3, 2>(refuse, priority);
        }
    }
    println!("RESIZE_ENTRY_NATIVE_OK");
}
