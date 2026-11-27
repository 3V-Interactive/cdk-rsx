use cdk_rsx_wire::{Error, LimitKind, Limits, bytes::Bytes, encode, with_encoded};
use core::cell::Cell;
use serde::{Serialize, Serializer};
use std::alloc::{GlobalAlloc, Layout, System};

thread_local! {
    static ALLOCATION: Cell<Option<(usize, bool)>> = const { Cell::new(None) };
}

struct TestAllocator;
#[global_allocator]
static ALLOCATOR: TestAllocator = TestAllocator;

fn refused() -> bool {
    ALLOCATION
        .try_with(|state| {
            if let Some((count, refuse)) = state.get() {
                state.set(Some((count + 1, refuse)));
                refuse
            } else {
                false
            }
        })
        .unwrap_or(false)
}

unsafe impl GlobalAlloc for TestAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if refused() {
            std::ptr::null_mut()
        } else {
            // SAFETY: forward the allocator's unchanged request.
            unsafe { System.alloc(layout) }
        }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if refused() {
            std::ptr::null_mut()
        } else {
            // SAFETY: forward the allocator's unchanged request.
            unsafe { System.alloc_zeroed(layout) }
        }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: all successful allocations use System with this layout.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        if refused() {
            std::ptr::null_mut()
        } else {
            // SAFETY: forward the live System allocation and requested new size.
            unsafe { System.realloc(ptr, layout, size) }
        }
    }
}

fn allocations<R>(refuse: bool, action: impl FnOnce() -> R) -> (R, usize) {
    ALLOCATION.with(|state| state.set(Some((0, refuse))));
    let value = action();
    let count = ALLOCATION.with(|state| state.take().unwrap().0);
    (value, count)
}

const LIMITS: Limits = Limits {
    bytes: 8192,
    allocation: 131_072,
    nodes: 65536,
    depth: 64,
};

#[test]
fn small_replies_need_no_allocation() {
    let value = (true, 817u64, 19u64, Some(0u8));
    let expected = encode(&value, LIMITS).unwrap();
    let mut scratch = [0; 128];
    let ((same, len), count) = allocations(true, || {
        with_encoded(&value, LIMITS, &mut scratch, |bytes| {
            (bytes == expected, bytes.len())
        })
        .unwrap()
    });
    assert!(same);
    assert_eq!(len, expected.len());
    assert_eq!(count, 0);
}

struct Counted<'a>(&'a Cell<usize>, &'a [u8]);
impl Serialize for Counted<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.set(self.0.get() + 1);
        serializer.serialize_bytes(self.1)
    }
}

#[test]
fn scratch_boundary_and_large_outputs_match_owned_bytes() {
    for length in [0, 1, 63, 64, 126, 127, 128, 129, 255, 512, 4096] {
        let payload = vec![0x91; length];
        let expected = encode(&Bytes::new(&payload), LIMITS).unwrap();
        let visits = Cell::new(0);
        let mut scratch = [0; 128];
        let (result, count) = allocations(false, || {
            with_encoded(&Counted(&visits, &payload), LIMITS, &mut scratch, |bytes| {
                bytes == expected
            })
        });
        assert_eq!(result, Ok(true), "payload length {length}");
        let fits_scratch = expected.len() <= scratch.len();
        // The owned fallback performs its own preflight after the scratch admission.
        assert_eq!(
            visits.get(),
            if fits_scratch { 2 } else { 3 },
            "payload length {length}"
        );
        assert_eq!(count == 0, fits_scratch, "payload length {length}");
    }
}

#[test]
fn large_scalar_reply_matches_owned_bytes() {
    let value: Vec<u64> = (0..256).map(|n| n * 1777).collect();
    let expected = encode(&value, LIMITS).unwrap();
    let mut scratch = [0; 128];
    assert!(expected.len() > 128);
    assert_eq!(
        with_encoded(&value, LIMITS, &mut scratch, |bytes| bytes == expected),
        Ok(true)
    );
}

#[test]
fn byte_traversal_and_allocation_allowances_never_expose_partial_reply() {
    for length in [0, 1, 126, 127, 128, 129, 4096] {
        let payload = vec![13; length];
        let value = Bytes::new(&payload);
        let mut scratch = [0; 128];
        let encoded_size = encode(&value, LIMITS).unwrap().len();
        let exact = Limits {
            bytes: encoded_size,
            allocation: encoded_size
                + if encoded_size <= scratch.len() { 1 } else { 2 }
                    * (4 * size_of::<(&&Bytes, &[u8])>() + length)
                    * 8,
            ..LIMITS
        };
        assert_eq!(
            with_encoded(value, exact, &mut scratch, |bytes| bytes.len()),
            Ok(exact.bytes)
        );
        for (limits, kind) in [
            (
                Limits {
                    bytes: exact.bytes - 1,
                    ..exact
                },
                LimitKind::Bytes,
            ),
            (Limits { nodes: 0, ..exact }, LimitKind::Nodes),
            (Limits { depth: 0, ..exact }, LimitKind::Depth),
            (
                Limits {
                    allocation: exact.allocation - 1,
                    ..exact
                },
                LimitKind::Allocation,
            ),
        ] {
            let consumed = Cell::new(false);
            assert_eq!(
                with_encoded(value, limits, &mut scratch, |_| consumed.set(true)),
                Err(Error::Limit(kind))
            );
            assert!(!consumed.get());
        }
        assert_eq!(
            with_encoded(
                value,
                Limits {
                    allocation: exact.bytes,
                    ..exact
                },
                &mut scratch,
                |_| ()
            ),
            Err(Error::Limit(LimitKind::Allocation))
        );
    }
}

#[test]
fn failed_heap_fallback_reports_allocation_after_preflight() {
    let payload = [7; 1024];
    let visits = Cell::new(0);
    let consumed = Cell::new(false);
    let mut scratch = [0; 128];
    let (result, count) = allocations(true, || {
        with_encoded(&Counted(&visits, &payload), LIMITS, &mut scratch, |_| {
            consumed.set(true)
        })
    });
    assert_eq!(result, Err(Error::Allocation));
    assert_eq!(count, 1);
    assert_eq!(visits.get(), 2);
    assert!(!consumed.get());
}

#[test]
fn serializer_failure_on_the_write_pass_does_not_publish_bytes() {
    struct Fails<'a>(&'a Cell<u32>, &'a [u8], u32);
    impl Serialize for Fails<'_> {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            self.0.set(self.0.get() + 1);
            let result = serializer.serialize_bytes(self.1)?;
            if self.0.get() == self.2 {
                Err(serde::ser::Error::custom(
                    "failure after output was written",
                ))
            } else {
                Ok(result)
            }
        }
    }
    for length in [16, 1024] {
        let payload = vec![3; length];
        let visits = Cell::new(0);
        let consumed = Cell::new(false);
        let mut scratch = [0; 128];
        let write_pass = if length < scratch.len() { 2 } else { 3 };
        assert_eq!(
            with_encoded(
                Fails(&visits, &payload, write_pass),
                LIMITS,
                &mut scratch,
                |_| consumed.set(true)
            ),
            Err(Error::Malformed)
        );
        assert_eq!(visits.get(), write_pass);
        assert!(!consumed.get());
        assert_eq!(
            with_encoded(&9u8, LIMITS, &mut scratch, |bytes| bytes == [9, 0]),
            Ok(true)
        );
    }
}

struct OwnedReply<'a> {
    payload: Vec<u8>,
    dropped: &'a Cell<bool>,
    panic_on_drop: bool,
}
impl Serialize for OwnedReply<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bytes(&self.payload)
    }
}
impl Drop for OwnedReply<'_> {
    fn drop(&mut self) {
        self.dropped.set(true);
        self.payload.fill(0);
        assert!(!self.panic_on_drop, "deliberate owned reply Drop failure");
    }
}

#[test]
fn owned_reply_is_dropped_before_consuming_scratch_and_fallback_bytes() {
    for len in [16, 1024] {
        let payload = vec![0x91; len];
        let expected = encode(&Bytes::new(&payload), LIMITS).unwrap();
        let dropped = Cell::new(false);
        let mut scratch = [0; 128];
        let result = with_encoded(
            OwnedReply {
                payload,
                dropped: &dropped,
                panic_on_drop: false,
            },
            LIMITS,
            &mut scratch,
            |bytes| (dropped.get(), bytes == expected),
        );
        assert_eq!(result, Ok((true, true)));
        assert!(dropped.get());
    }
}

#[test]
fn panicking_owned_reply_drop_never_calls_the_consumer() {
    for len in [16, 1024] {
        let dropped = Cell::new(false);
        let consumed = Cell::new(false);
        let mut scratch = [0; 128];
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            with_encoded(
                OwnedReply {
                    payload: vec![0x91; len],
                    dropped: &dropped,
                    panic_on_drop: true,
                },
                LIMITS,
                &mut scratch,
                |_| consumed.set(true),
            )
        }));
        assert!(result.is_err());
        assert!(dropped.get());
        assert!(!consumed.get());
    }
}
