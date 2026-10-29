use cdk_rsx::tripwire::{Error, Source, message};
use std::{cell::RefCell, ops::Range};

#[message]
pub struct Payload {
    body: Bytes<8>,
}

#[message]
pub struct Envelope {
    gate: u8,
    first: Bytes<8>,
    nested: Bytes<64>,
    code: u32,
}

struct Observed<'a> {
    bytes: &'a [u8],
    copies: RefCell<Vec<Range<usize>>>,
}

impl Source for Observed<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }

    fn copy_range(&self, offset: usize, destination: &mut [u8]) -> Result<(), Error> {
        let end = offset.checked_add(destination.len()).ok_or(Error::Bounds)?;
        destination.copy_from_slice(self.bytes.get(offset..end).ok_or(Error::Bounds)?);
        self.copies.borrow_mut().push(offset..end);
        Ok(())
    }

    fn borrow_range(&self, offset: usize, length: usize) -> Option<&[u8]> {
        self.bytes.get(offset..offset.checked_add(length)?)
    }
}

#[test]
fn facade_builders_emit_compact_bytes_and_borrow_nested_payloads() {
    let payload = PayloadArgs {
        body: &[0, 127, 255],
    }
    .encode()
    .unwrap();
    assert_eq!(Payload::FIXED_LEN, 0);
    assert_eq!(payload, [0, 127, 255]);

    let encoded = EnvelopeArgs {
        gate: 7,
        first: b"ab",
        nested: &payload,
        code: 0x0403_0201,
    }
    .encode()
    .unwrap();
    assert_eq!(Envelope::FIXED_LEN, 9);
    assert_eq!(
        encoded,
        [7, 2, 0, 0, 0, 1, 2, 3, 4, b'a', b'b', 0, 127, 255]
    );
    let source = Observed {
        bytes: &encoded,
        copies: RefCell::new(Vec::new()),
    };
    Envelope::with_source(&source, 128, |request| {
        assert_eq!(request.gate(), 7);
        assert_eq!(request.code(), 0x0403_0201);
        let field = request.nested().unwrap();
        let expected = &encoded[Envelope::FIXED_LEN + 2..];
        assert_eq!(field.as_slice().unwrap().as_ptr(), expected.as_ptr());
        Payload::with_source(&field, 64, |nested| {
            let body = nested.body().unwrap();
            assert_eq!(body.as_slice(), Some(expected));
            assert_eq!(body.as_slice().unwrap().as_ptr(), expected.as_ptr());
        })
        .unwrap();
    })
    .unwrap();
    assert_eq!(source.copies.borrow().as_slice(), &[0..Envelope::FIXED_LEN]);
}

#[test]
fn facade_keeps_admission_and_early_rejection_before_payload_access() {
    let mut encoded = EnvelopeArgs {
        gate: 0,
        first: b"ab",
        nested: b"unused",
        code: 42,
    }
    .encode()
    .unwrap();
    let source = Observed {
        bytes: &encoded,
        copies: RefCell::new(Vec::new()),
    };
    assert_eq!(
        Envelope::with_source(&source, 128, |request| request.gate() != 0),
        Ok(false)
    );
    assert_eq!(source.copies.borrow().as_slice(), &[0..Envelope::FIXED_LEN]);
    source.copies.borrow_mut().clear();
    assert!(Envelope::with_source(&source, encoded.len() - 1, |_| ()).is_err());
    assert!(source.copies.borrow().is_empty());

    // Global structural admission precedes even a scalar-only handler path.
    encoded[1..5].copy_from_slice(&u32::MAX.to_le_bytes());
    let source = Observed {
        bytes: &encoded,
        copies: RefCell::new(Vec::new()),
    };
    assert_eq!(
        Envelope::with_source(&source, 128, |_| panic!("malformed directory admitted")),
        Err::<(), _>(Error::Bounds)
    );
    assert_eq!(source.copies.borrow().as_slice(), &[0..Envelope::FIXED_LEN]);
}
