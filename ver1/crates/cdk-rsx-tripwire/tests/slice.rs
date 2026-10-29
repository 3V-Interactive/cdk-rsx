#![feature(allocator_ext)]

use cdk_rsx_tripwire::{BytesView, Error, SliceSource, Source, message};
use std::{alloc::Global, cell::RefCell, ops::Range};

#[message]
struct Packet {
    id: u64,
    body: Bytes<128>,
    title: Text<128>,
}

fn message() -> Vec<u8> {
    PacketArgs {
        id: 7,
        body: b"selected bytes",
        title: "text",
    }
    .encode()
    .unwrap()
}

#[test]
fn explicit_slice_fields_borrow_original_bytes_and_keep_checked_subranges() {
    let bytes = message();
    Packet::with_slice(&bytes, bytes.len(), |request| {
        assert_eq!(request.id(), 7);
        let body = request.body().unwrap();
        let borrowed = body.as_slice().unwrap();
        assert_eq!(borrowed, b"selected bytes");
        assert_eq!(borrowed.as_ptr(), bytes[Packet::HEADER_LEN..].as_ptr());

        let child = body.slice(2..7).unwrap();
        assert_eq!(child.as_slice(), Some(&b"lected bytes"[..5]));
        assert_eq!(child.as_slice().unwrap().as_ptr(), borrowed[2..].as_ptr());
        assert!(body.slice(7..2).is_err());
        assert!(body.slice(0..body.len() + 1).is_err());
        let empty = body.slice(body.len()..body.len()).unwrap();
        assert_eq!(empty.as_slice(), Some(&b""[..]));

        let mut copied = [0; 14];
        assert_eq!(body.read_into(&mut copied), Ok(borrowed));
        assert_eq!(body.read_in(Global).unwrap(), borrowed);
        let mut text = [0; 4];
        assert_eq!(request.title().unwrap().read_into(&mut text), Ok("text"));
    })
    .unwrap();
}

struct Observed<'a> {
    bytes: &'a [u8],
    reads: RefCell<Vec<Range<usize>>>,
}

impl Source for Observed<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }

    fn copy_range(&self, offset: usize, destination: &mut [u8]) -> Result<(), Error> {
        let end = offset.checked_add(destination.len()).ok_or(Error::Bounds)?;
        let bytes = self.bytes.get(offset..end).ok_or(Error::Bounds)?;
        destination.copy_from_slice(bytes);
        self.reads.borrow_mut().push(offset..end);
        Ok(())
    }
}

#[test]
fn custom_source_does_not_borrow_or_fetch_payload_implicitly() {
    let bytes = message();
    let source = Observed {
        bytes: &bytes,
        reads: RefCell::new(Vec::new()),
    };
    Packet::with_source(&source, bytes.len(), |request| {
        let body = request.body().unwrap();
        assert!(body.as_slice().is_none());
        assert_eq!(source.reads.borrow().as_slice(), &[0..24, 24..48]);
        assert_eq!(body.read_in(Global).unwrap(), b"selected bytes");
    })
    .unwrap();
    assert_eq!(source.reads.borrow().as_slice(), &[0..24, 24..48, 48..62]);
}

#[test]
fn original_slice_source_borrows_checked_ranges_without_representing_a_new_source_kind() {
    let bytes = message();
    let source = SliceSource::new(&bytes);
    assert_eq!(source.borrow_range(bytes.len(), 0), Some(&b""[..]));
    for (offset, length) in [
        (bytes.len(), 1),
        (bytes.len() + 1, 0),
        (usize::MAX, 1),
        (1, usize::MAX),
    ] {
        assert!(source.borrow_range(offset, length).is_none());
    }
    Packet::with_source(&source, bytes.len(), |request| {
        let body = request.body().unwrap();
        assert_eq!(
            body.as_slice().unwrap().as_ptr(),
            bytes[Packet::HEADER_LEN..].as_ptr()
        );
        assert_eq!(body.borrow_range(2, 5), Some(&b"lected bytes"[..5]));
        assert_eq!(body.borrow_range(body.len(), 0), Some(&b""[..]));
        for (offset, length) in [
            (body.len(), 1),
            (body.len() + 1, 0),
            (usize::MAX, 1),
            (1, usize::MAX),
        ] {
            assert!(body.borrow_range(offset, length).is_none());
        }
    })
    .unwrap();
}

#[test]
fn byte_views_keep_the_original_trait_object_layout() {
    assert_eq!(
        core::mem::size_of::<BytesView<'_, 128>>(),
        core::mem::size_of::<&dyn Source>() + 2 * core::mem::size_of::<usize>(),
    );
}

#[test]
fn slice_admission_and_selected_bounds_match_the_source_path() {
    let bytes = message();
    assert_eq!(
        Packet::with_slice(&bytes, bytes.len() - 1, |_| ()),
        Err(Error::Limit)
    );
    for length in 0..Packet::HEADER_LEN {
        assert_eq!(
            Packet::with_slice(&bytes[..length], bytes.len(), |_| ()),
            Err(Error::Truncated)
        );
    }
    for index in 8..24 {
        let mut changed = bytes.clone();
        changed[index] ^= 1;
        assert_eq!(
            Packet::with_slice(&changed, changed.len(), |_| ()),
            Err(Error::Schema)
        );
    }
    for (start, length, error) in [
        (0_u32, 1_u32, Error::Bounds),
        (48, 129, Error::Limit),
        (u32::MAX, 2, Error::Bounds),
        (48, 19, Error::Bounds),
    ] {
        let mut changed = bytes.clone();
        changed[32..36].copy_from_slice(&start.to_le_bytes());
        changed[36..40].copy_from_slice(&length.to_le_bytes());
        Packet::with_slice(&changed, changed.len(), |request| {
            assert_eq!(request.id(), 7);
            assert_eq!(request.body().err(), Some(error));
        })
        .unwrap();
    }
}

#[test]
fn nested_message_opens_on_an_explicitly_borrowed_field() {
    let inner = message();
    let outer = PacketArgs {
        id: 8,
        body: &inner,
        title: "",
    }
    .encode()
    .unwrap();
    Packet::with_slice(&outer, outer.len(), |request| {
        let body = request.body().unwrap();
        Packet::with_source(&body, body.len(), |nested| {
            assert_eq!(nested.id(), 7);
            assert_eq!(
                nested.body().unwrap().as_slice(),
                Some(&b"selected bytes"[..])
            );
        })
        .unwrap();
    })
    .unwrap();
}
