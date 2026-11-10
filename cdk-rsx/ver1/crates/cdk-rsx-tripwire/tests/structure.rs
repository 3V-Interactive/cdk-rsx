//! Whole-directory structural admission without fetching payload bytes.
use cdk_rsx_tripwire::{Error, Message, Request, SliceSource, Source, message};
use std::cell::Cell;

#[message]
struct Partition {
    id: u64,
    first: Bytes<8>,
    active: bool,
    middle: Bytes<8>,
    last: Bytes<8>,
}

struct Spy<'a> {
    bytes: &'a [u8],
    copies: Cell<usize>,
    copied_bytes: Cell<usize>,
    length_reads: Cell<usize>,
}
impl<'a> Spy<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            copies: Cell::new(0),
            copied_bytes: Cell::new(0),
            length_reads: Cell::new(0),
        }
    }
    fn assert_copies(&self, copies: usize, bytes: usize) {
        assert_eq!(self.copies.get(), copies);
        assert_eq!(self.copied_bytes.get(), bytes);
    }
}
impl Source for Spy<'_> {
    fn len(&self) -> usize {
        self.length_reads.set(self.length_reads.get() + 1);
        self.bytes.len()
    }
    fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
        SliceSource::new(self.bytes).copy_range(offset, output)?;
        self.copies.set(self.copies.get() + 1);
        self.copied_bytes
            .set(self.copied_bytes.get() + output.len());
        Ok(())
    }
    fn borrow_range(&self, offset: usize, length: usize) -> Option<&[u8]> {
        self.bytes.get(offset..offset.checked_add(length)?)
    }
}

// Stored ends [4, 2] with six payload bytes let nonadjacent selected fields
// overlap under pair-only validation: first="abcd", last="cdef".
const OVERLAPPING: [u8; 23] = [
    42, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 1, 2, 0, 0, 0, b'a', b'b', b'c', b'd', b'e', b'f',
];

fn frame(first: u32, middle: u32) -> Vec<u8> {
    let mut bytes = OVERLAPPING.to_vec();
    bytes[8..12].copy_from_slice(&first.to_le_bytes());
    bytes[13..17].copy_from_slice(&middle.to_le_bytes());
    bytes
}

#[test]
fn descending_ignored_interval_rejects_before_scalar_or_nonadjacent_reads() {
    for selection in 0..3 {
        let source = Spy::new(&OVERLAPPING);
        let entered = Cell::new(false);
        let result = Partition::with_source(&source, OVERLAPPING.len(), |request| {
            entered.set(true);
            match selection {
                0 => {
                    let _ = request.id();
                }
                1 => {
                    let _ = request.first().unwrap().as_slice();
                    let _ = request.last().unwrap().as_slice();
                }
                _ => {}
            }
        });
        assert_eq!(result, Err(Error::Bounds));
        assert!(!entered.get());
        source.assert_copies(1, Partition::FIXED_LEN);
    }
    assert_eq!(
        Partition::with_slice(&OVERLAPPING, OVERLAPPING.len(), |_| ()),
        Err(Error::Bounds)
    );
}

#[test]
fn every_admitted_end_pair_is_nondecreasing_and_inside_the_exact_payload() {
    for first in [0, 1, 2, 4, 6, 7, u32::MAX] {
        for middle in [0, 1, 2, 4, 6, 7, u32::MAX] {
            let bytes = frame(first, middle);
            let source = Spy::new(&bytes);
            let entered = Cell::new(false);
            let result = Partition::with_source(&source, bytes.len(), |request| {
                entered.set(true);
                assert_eq!(request.id(), 42);
                assert_eq!(request.active(), Ok(true));
                let lengths = [
                    request.first().unwrap().len(),
                    request.middle().unwrap().len(),
                    request.last().unwrap().len(),
                ];
                assert_eq!(lengths.iter().sum::<usize>(), 6);
            });
            if first <= middle && middle <= 6 {
                assert_eq!(result, Ok(()));
                assert!(entered.get());
            } else {
                assert_eq!(result, Err(Error::Bounds), "{first}/{middle}");
                assert!(!entered.get());
            }
            source.assert_copies(1, Partition::FIXED_LEN);
            assert_eq!(
                source.length_reads.get(),
                1,
                "directory uses admitted source length"
            );
        }
    }
}

#[test]
fn size_and_truncation_refuse_before_any_fixed_copy() {
    let bytes = frame(2, 4);
    let source = Spy::new(&bytes);
    assert_eq!(
        Partition::with_source(&source, bytes.len() - 1, |_| ()),
        Err(Error::Limit)
    );
    source.assert_copies(0, 0);
    for length in 0..Partition::FIXED_LEN {
        let source = Spy::new(&bytes[..length]);
        assert_eq!(
            Partition::with_source(&source, bytes.len(), |_| ()),
            Err(Error::Truncated)
        );
        source.assert_copies(0, 0);
    }
}

#[test]
fn zero_or_one_variable_has_no_directory_work_and_keeps_lazy_limits() {
    #[message]
    struct Empty {}
    #[message]
    struct Scalar {
        flag: bool,
    }
    #[message]
    struct One {
        bytes: Bytes<0>,
    }
    let source = Spy::new(b"unselected");
    assert_eq!(Empty::with_source(&source, 10, |_| 7), Ok(7));
    source.assert_copies(0, 0);
    assert_eq!(EmptyArgs {}.encode().unwrap(), b"");
    let source = Spy::new(&[2, 99]);
    Scalar::with_source(&source, 2, |record| {
        assert_eq!(record.flag(), Err(Error::InvalidBool))
    })
    .unwrap();
    source.assert_copies(1, Scalar::FIXED_LEN);
    let source = Spy::new(b"payload");
    One::with_source(&source, 7, |record| {
        assert_eq!(record.bytes().err(), Some(Error::Limit))
    })
    .unwrap();
    source.assert_copies(0, 0);
}

#[test]
fn well_formed_structure_does_not_eagerly_validate_max_bool_or_utf8() {
    #[message]
    struct Lazy {
        flag: bool,
        first: Bytes<1>,
        text: Text<3>,
        last: Bytes<1>,
    }
    let mut bytes = vec![2, 3, 0, 0, 0, 6, 0, 0, 0];
    bytes.extend_from_slice(b"abc\xff\xff\xffz");
    let source = Spy::new(&bytes);
    Lazy::with_source(&source, bytes.len(), |record| {
        assert_eq!(record.flag(), Err(Error::InvalidBool));
        assert_eq!(record.first().err(), Some(Error::Limit));
        let text = record.text().unwrap();
        assert_eq!(record.last().unwrap().as_slice(), Some(&b"z"[..]));
        source.assert_copies(1, Lazy::FIXED_LEN);
        let mut scratch = [0; 3];
        assert_eq!(text.read_into(&mut scratch), Err(Error::Utf8));
        source.assert_copies(2, Lazy::FIXED_LEN + 3);
    })
    .unwrap();
}

#[test]
fn nested_open_uses_exact_child_length_and_only_copies_child_fixed_bytes() {
    #[message]
    struct Outer {
        prefix: Bytes<16>,
        child: Bytes<128>,
        trailer: Bytes<16>,
    }
    for (first, middle, expected) in [
        (2, 4, Ok(())),
        (4, 2, Err(Error::Bounds)),
        (2, 9, Err(Error::Bounds)),
    ] {
        let child = frame(first, middle);
        let bytes = OuterArgs {
            prefix: b"prefix",
            child: &child,
            trailer: b"tail",
        }
        .encode()
        .unwrap();
        let source = Spy::new(&bytes);
        let mut entered = false;
        let result = Outer::with_source(&source, bytes.len(), |outer| {
            let child = outer.child().unwrap();
            let inner = <Partition<'static> as Message>::open_window(child.window(), child.len())?;
            entered = true;
            assert_eq!(inner.last().unwrap().as_slice(), Some(&b"ef"[..]));
            Ok(())
        })
        .unwrap();
        assert_eq!(result, expected);
        assert_eq!(entered, expected.is_ok());
        source.assert_copies(2, Outer::FIXED_LEN + Partition::FIXED_LEN);
    }
}

#[test]
fn raw_request_still_requires_its_callers_own_directory_contract() {
    let source = Spy::new(&OVERLAPPING);
    let request = Request::<17>::open(&source, OVERLAPPING.len()).unwrap();
    assert_eq!(
        request.bytes::<8>(None, Some(8)).unwrap().as_slice(),
        Some(&b"abcd"[..])
    );
    assert_eq!(
        request.bytes::<8>(Some(13), None).unwrap().as_slice(),
        Some(&b"cdef"[..])
    );
    assert_eq!(
        request.bytes::<8>(Some(8), Some(13)).err(),
        Some(Error::Bounds)
    );
    source.assert_copies(1, 17);
}
