#![feature(allocator_ext)]

use cdk_rsx_tripwire::{Error, SliceSource, Source, message};
use std::{
    alloc::{AllocError, Allocator, Global, Layout, System},
    cell::Cell,
    mem::MaybeUninit,
    panic::AssertUnwindSafe,
    ptr::NonNull,
};

#[message]
struct Upload {
    data: Bytes<1048576>,
}

#[derive(Default)]
struct Counts {
    allocations: Cell<usize>,
    deallocations: Cell<usize>,
    largest_request: Cell<usize>,
    refuse: Cell<bool>,
}

#[derive(Clone, Copy)]
struct Counted<'a>(&'a Counts);

// This explicit test allocator forwards unchanged layouts and pointers to
// System. It instruments only buffers that deliberately select it; the test
// harness and request builder keep their ordinary allocators.
unsafe impl Allocator for Counted<'_> {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        self.0.allocations.set(self.0.allocations.get() + 1);
        self.0
            .largest_request
            .set(self.0.largest_request.get().max(layout.size()));
        if self.0.refuse.get() {
            Err(AllocError)
        } else {
            System.allocate(layout)
        }
    }

    unsafe fn deallocate(&self, pointer: NonNull<u8>, layout: Layout) {
        self.0.deallocations.set(self.0.deallocations.get() + 1);
        // SAFETY: successful requests use System with this unchanged layout.
        unsafe { System.deallocate(pointer, layout) };
    }
}

struct Observed<'a> {
    bytes: &'a [u8],
    payload_copies: Cell<usize>,
    destination: Cell<usize>,
    fail_payload: bool,
}
impl Source for Observed<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }

    fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
        let end = offset.checked_add(output.len()).ok_or(Error::Bounds)?;
        let input = self.bytes.get(offset..end).ok_or(Error::Bounds)?;
        if offset >= Upload::HEADER_LEN {
            self.payload_copies.set(self.payload_copies.get() + 1);
            self.destination.set(output.as_mut_ptr() as usize);
            if self.fail_payload {
                if let Some(first) = output.first_mut() {
                    *first = 0xa5;
                }
                return Err(Error::Source);
            }
        }
        output.copy_from_slice(input);
        Ok(())
    }
}

#[test]
fn full_field_is_copied_once_into_the_selected_final_allocation() {
    let payload: Vec<u8> = (0..65536).map(|index| (index % 251) as u8).collect();
    let bytes = UploadArgs { data: &payload }.encode().unwrap();
    let source = Observed {
        bytes: &bytes,
        payload_copies: Cell::new(0),
        destination: Cell::new(0),
        fail_payload: false,
    };
    let counts = Counts::default();
    let result = Upload::with_source(&source, bytes.len(), |request| {
        request.data().unwrap().read_in(Counted(&counts))
    })
    .unwrap()
    .unwrap();
    assert_eq!(result.as_slice(), payload);
    assert_eq!(source.payload_copies.get(), 1);
    assert_eq!(source.destination.get(), result.as_ptr() as usize);
    assert!(std::ptr::eq(result.allocator().0, &counts));
    assert_eq!(counts.allocations.get(), 1);
    assert_eq!(counts.largest_request.get(), payload.len());
    assert_eq!(counts.deallocations.get(), 0);
    drop(result);
    assert_eq!(counts.deallocations.get(), 1);
}

#[test]
fn empty_fields_need_neither_an_allocation_nor_a_payload_copy() {
    let bytes = UploadArgs { data: b"" }.encode().unwrap();
    let source = Observed {
        bytes: &bytes,
        payload_copies: Cell::new(0),
        destination: Cell::new(0),
        fail_payload: false,
    };
    let counts = Counts::default();
    counts.refuse.set(true);
    let result = Upload::with_source(&source, bytes.len(), |request| {
        request.data().unwrap().read_in(Counted(&counts))
    })
    .unwrap()
    .unwrap();
    assert!(result.is_empty());
    assert_eq!(source.payload_copies.get(), 0);
    assert_eq!(counts.allocations.get(), 0);
    drop(result);
    assert_eq!(counts.deallocations.get(), 0);
}

#[test]
fn partially_modified_failed_copies_release_the_unpublished_allocation() {
    let bytes = UploadArgs { data: b"payload" }.encode().unwrap();
    let source = Observed {
        bytes: &bytes,
        payload_copies: Cell::new(0),
        destination: Cell::new(0),
        fail_payload: true,
    };
    let counts = Counts::default();
    let result = Upload::with_source(&source, bytes.len(), |request| {
        request.data().unwrap().read_in(Counted(&counts))
    })
    .unwrap();
    assert!(matches!(result, Err(Error::Source)));
    assert_eq!(source.payload_copies.get(), 1);
    assert_eq!(counts.allocations.get(), 1);
    assert_eq!(counts.deallocations.get(), 1);
}

#[test]
fn allocation_failure_precedes_payload_copy_and_preserves_its_error() {
    let bytes = UploadArgs { data: b"payload" }.encode().unwrap();
    let source = Observed {
        bytes: &bytes,
        payload_copies: Cell::new(0),
        destination: Cell::new(0),
        fail_payload: false,
    };
    let counts = Counts::default();
    counts.refuse.set(true);
    let result = Upload::with_source(&source, bytes.len(), |request| {
        request.data().unwrap().read_in(Counted(&counts))
    })
    .unwrap();
    assert!(matches!(result, Err(Error::Allocation)));
    assert_eq!(source.payload_copies.get(), 0);
    assert_eq!(counts.allocations.get(), 1);
    assert_eq!(counts.deallocations.get(), 0);
}

#[test]
fn selected_field_bounds_are_checked_before_allocator_or_payload_access() {
    let mut bytes = UploadArgs { data: b"payload" }.encode().unwrap();
    bytes[28..32].copy_from_slice(&1048577_u32.to_le_bytes());
    let source = Observed {
        bytes: &bytes,
        payload_copies: Cell::new(0),
        destination: Cell::new(0),
        fail_payload: false,
    };
    let counts = Counts::default();
    let result = Upload::with_source(&source, bytes.len(), |request| {
        request.data()?.read_in(Counted(&counts))
    })
    .unwrap();
    assert!(matches!(result, Err(Error::Limit)));
    assert_eq!(source.payload_copies.get(), 0);
    assert_eq!(counts.allocations.get(), 0);
}

#[test]
fn global_owned_bytes_can_outlive_both_the_callback_and_the_input() {
    let result: Vec<u8> = {
        let bytes = UploadArgs {
            data: b"owned after request",
        }
        .encode()
        .unwrap();
        Upload::with_source(&SliceSource::new(&bytes), bytes.len(), |request| {
            request.data().unwrap().read_in(Global)
        })
        .unwrap()
        .unwrap()
    };
    assert_eq!(result, b"owned after request");
}

#[test]
fn native_slice_source_initializes_owned_outputs_across_empty_and_large_lengths() {
    for length in [0, 1, 127, 128, 4096, 1048576] {
        let payload: Vec<_> = (0..length).map(|index| (index % 251) as u8).collect();
        let bytes = UploadArgs { data: &payload }.encode().unwrap();
        let counts = Counts::default();
        let result = Upload::with_source(&SliceSource::new(&bytes), bytes.len(), |request| {
            request.data().unwrap().read_in(Counted(&counts))
        })
        .unwrap()
        .unwrap();
        assert_eq!(result.as_slice(), payload);
        assert_eq!(counts.allocations.get(), usize::from(length != 0));
    }
    let input = SliceSource::new(b"slice copy");
    let mut destination = [MaybeUninit::uninit(); 5];
    let pointer = destination.as_mut_ptr().cast::<u8>();
    let initialized = input.copy_range_uninit(6, &mut destination).unwrap_err();
    assert_eq!(initialized, Error::Bounds);
    let initialized = input.copy_range_uninit(0, &mut destination).unwrap();
    assert_eq!(initialized, b"slice");
    assert_eq!(initialized.as_mut_ptr(), pointer);
}

enum Fault {
    Foreign,
    Short,
    PartialError,
    PartialPanic,
}

struct Untrusted<'a> {
    bytes: &'a [u8],
    fault: Fault,
}
impl Source for Untrusted<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }

    fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
        SliceSource::new(self.bytes).copy_range(offset, output)
    }

    // Deliberately a SAFE implementation: the owned-read boundary must not
    // assume this method's returned initialized slice names its destination.
    fn copy_range_uninit<'destination>(
        &self,
        _offset: usize,
        destination: &'destination mut [MaybeUninit<u8>],
    ) -> Result<&'destination mut [u8], Error> {
        match self.fault {
            Fault::Foreign => Ok(Box::leak(vec![0x95; destination.len()].into_boxed_slice())),
            Fault::Short => {
                let length = destination.len().saturating_sub(1);
                Ok(destination[..length].write_copy_of_slice(&self.bytes[..length]))
            }
            Fault::PartialError => {
                destination[0].write(0xa5);
                Err(Error::Source)
            }
            Fault::PartialPanic => {
                destination[0].write(0xa5);
                panic!("injected uninitialized-copy panic");
            }
        }
    }
}

#[test]
fn safe_sources_returning_foreign_or_short_initialized_spans_are_rejected() {
    let bytes = UploadArgs { data: b"payload" }.encode().unwrap();
    for fault in [Fault::Foreign, Fault::Short] {
        let source = Untrusted {
            bytes: &bytes,
            fault,
        };
        let counts = Counts::default();
        let result = Upload::with_source(&source, bytes.len(), |request| {
            request.data().unwrap().read_in(Counted(&counts))
        })
        .unwrap();
        assert!(matches!(result, Err(Error::Source)));
        assert_eq!(counts.allocations.get(), 1);
        assert_eq!(counts.deallocations.get(), 1);
    }
}

#[test]
fn failed_uninitialized_copy_never_publishes_partial_bytes() {
    let bytes = UploadArgs { data: b"payload" }.encode().unwrap();
    let source = Untrusted {
        bytes: &bytes,
        fault: Fault::PartialError,
    };
    let counts = Counts::default();
    let result = Upload::with_source(&source, bytes.len(), |request| {
        request.data().unwrap().read_in(Counted(&counts))
    })
    .unwrap();
    assert!(matches!(result, Err(Error::Source)));
    assert_eq!(counts.allocations.get(), 1);
    assert_eq!(counts.deallocations.get(), 1);
}

#[test]
fn panicking_uninitialized_copy_drops_the_allocation_without_publishing_bytes() {
    let bytes = UploadArgs { data: b"payload" }.encode().unwrap();
    let source = Untrusted {
        bytes: &bytes,
        fault: Fault::PartialPanic,
    };
    let counts = Counts::default();
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
        Upload::with_source(&source, bytes.len(), |request| {
            request.data().unwrap().read_in(Counted(&counts))
        })
    }));
    assert!(result.is_err());
    assert_eq!(counts.allocations.get(), 1);
    assert_eq!(counts.deallocations.get(), 1);
}

#[test]
fn default_uninitialized_copy_preserves_initialized_destination_for_custom_sources() {
    struct Inspect<'a> {
        bytes: &'a [u8],
        saw_zero: Cell<bool>,
    }
    impl Source for Inspect<'_> {
        fn len(&self) -> usize {
            self.bytes.len()
        }
        fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
            if offset >= Upload::HEADER_LEN {
                self.saw_zero.set(output.iter().all(|byte| *byte == 0));
            }
            SliceSource::new(self.bytes).copy_range(offset, output)
        }
    }
    let bytes = UploadArgs { data: b"payload" }.encode().unwrap();
    let source = Inspect {
        bytes: &bytes,
        saw_zero: Cell::new(false),
    };
    let result = Upload::with_source(&source, bytes.len(), |request| {
        request.data().unwrap().read_in(Global)
    })
    .unwrap()
    .unwrap();
    assert_eq!(result, b"payload");
    assert!(source.saw_zero.get());
}
