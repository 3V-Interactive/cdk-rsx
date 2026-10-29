use cdk_rsx_tripwire::{Error, SliceSource, Source, message};
use std::{cell::RefCell, ops::Range};

#[message]
pub struct Submit {
    user_id: u64,
    title: Text<128>,
    body: Bytes<1048576>,
}

struct Observed<'a> {
    bytes: &'a [u8],
    reads: RefCell<Vec<Range<usize>>>,
}
impl Source for Observed<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }
    fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
        let end = offset.checked_add(output.len()).ok_or(Error::Bounds)?;
        let input = self.bytes.get(offset..end).ok_or(Error::Bounds)?;
        output.copy_from_slice(input);
        self.reads.borrow_mut().push(offset..end);
        Ok(())
    }
}

#[test]
fn borrowed_builder_preserves_exact_header_and_payload_layout() {
    let body = [0, 127, 128, 255];
    let args = SubmitArgs {
        user_id: 0x0807_0605_0403_0201,
        title: "é🦀",
        body: &body,
    };
    assert_eq!(Submit::HEADER_LEN, 48);
    // Independent SHA-256 control for the frozen canonical descriptor below.
    assert_eq!(
        Submit::SCHEMA,
        [
            0x18, 0xc0, 0x19, 0x6b, 0x03, 0x2f, 0x00, 0xd1, 0x3c, 0x5a, 0xed, 0xa8, 0x91, 0x8e,
            0xfa, 0x5b
        ]
    );
    assert_eq!(args.encoded_len(), Ok(58));
    let encoded = args.encode().unwrap();
    let mut expected = b"TPW1".to_vec();
    expected.extend_from_slice(&48_u32.to_le_bytes());
    expected.extend_from_slice(&Submit::SCHEMA);
    expected.extend_from_slice(&0x0807_0605_0403_0201_u64.to_le_bytes());
    expected.extend_from_slice(&48_u32.to_le_bytes());
    expected.extend_from_slice(&6_u32.to_le_bytes());
    expected.extend_from_slice(&54_u32.to_le_bytes());
    expected.extend_from_slice(&4_u32.to_le_bytes());
    expected.extend_from_slice("é🦀".as_bytes());
    expected.extend_from_slice(&body);
    assert_eq!(encoded, expected);
    let mut storage = [0xa5; 64];
    assert_eq!(args.encode_into(&mut storage).unwrap(), encoded);
    assert_eq!(&storage[58..], &[0xa5; 6]);
    storage.fill(0xa5);
    assert_eq!(
        args.encode_into(&mut storage[..57]),
        Err(Error::BufferTooSmall)
    );
    assert_eq!(storage, [0xa5; 64]);
    assert_eq!(
        Submit::FIELDS,
        &[
            ("user_id", "u64", 24, 8),
            ("title", "text", 32, 128),
            ("body", "bytes", 40, 1048576)
        ]
    );
}

#[test]
fn named_getters_read_only_the_header_and_explicitly_requested_ranges() {
    let body: Vec<u8> = (0..1048576).map(|value| (value % 251) as u8).collect();
    let bytes = SubmitArgs {
        user_id: 7,
        title: "é🦀",
        body: &body,
    }
    .encode()
    .unwrap();
    let source = Observed {
        bytes: &bytes,
        reads: RefCell::new(Vec::new()),
    };
    let mut copied = [0; 17];
    let id = Submit::with_source(&source, bytes.len(), |request| {
        assert_eq!(source.reads.borrow().as_slice(), &[0..24, 24..48]);
        let id = request.user_id();
        let field = request.body().unwrap();
        assert_eq!(field.len(), body.len());
        assert_eq!(source.reads.borrow().len(), 2);
        assert_eq!(
            field.read_range_into(100..117, &mut copied).unwrap(),
            &body[100..117]
        );
        assert_eq!(source.reads.borrow().as_slice(), &[0..24, 24..48, 154..171]);
        let mut text = [0; 16];
        assert_eq!(request.title().unwrap().read_into(&mut text), Ok("é🦀"));
        id
    })
    .unwrap();
    assert_eq!(id, 7);
    assert_eq!(copied, body[100..117]);
    assert_eq!(source.reads.borrow().last(), Some(&(48..54)));
}

#[test]
fn unselected_invalid_descriptor_and_text_do_not_block_scalar_admission() {
    let mut bytes = SubmitArgs {
        user_id: 0,
        title: "x",
        body: b"abc",
    }
    .encode()
    .unwrap();
    bytes[48] = 0xff;
    bytes[40..44].copy_from_slice(&u32::MAX.to_le_bytes());
    let source = Observed {
        bytes: &bytes,
        reads: RefCell::new(Vec::new()),
    };
    Submit::with_source(&source, bytes.len(), |request| {
        assert_eq!(request.user_id(), 0);
        assert_eq!(source.reads.borrow().len(), 2);
        assert!(matches!(request.body(), Err(Error::Bounds)));
        let title = request.title().unwrap();
        assert_eq!(source.reads.borrow().len(), 2);
        let mut storage = [0; 8];
        assert_eq!(title.read_into(&mut storage), Err(Error::Utf8));
    })
    .unwrap();
    assert_eq!(source.reads.borrow().as_slice(), &[0..24, 24..48, 48..49]);
}

#[test]
fn scalar_only_empty_and_inline_array_messages_need_no_payload() {
    #[message]
    struct Fixed {
        minimum: i128,
        maximum: u128,
        tiny: i8,
        flag: bool,
        hash: [u8; 32],
    }
    let bytes = FixedArgs {
        minimum: i128::MIN,
        maximum: u128::MAX,
        tiny: -1,
        flag: true,
        hash: [0x95; 32],
    }
    .encode()
    .unwrap();
    let source = SliceSource::new(&bytes);
    Fixed::with_source(&source, bytes.len(), |request| {
        assert_eq!(request.minimum(), i128::MIN);
        assert_eq!(request.maximum(), u128::MAX);
        assert_eq!(request.tiny(), -1);
        assert_eq!(request.flag(), Ok(true));
        assert_eq!(request.hash(), [0x95; 32]);
    })
    .unwrap();
    let mut invalid = bytes.clone();
    invalid[57] = 2;
    Fixed::with_source(&SliceSource::new(&invalid), invalid.len(), |request| {
        assert_eq!(request.minimum(), i128::MIN);
        assert_eq!(request.flag(), Err(Error::InvalidBool));
    })
    .unwrap();
    #[message]
    struct Empty {}
    let bytes = EmptyArgs {}.encode().unwrap();
    assert_eq!(bytes.len(), 24);
    assert_eq!(
        Empty::with_source(&SliceSource::new(&bytes), 24, |_| 7),
        Ok(7)
    );
}

#[test]
fn generated_builder_enforces_declared_bounds_before_writing() {
    let title = "x".repeat(129);
    let args = SubmitArgs {
        user_id: 7,
        title: &title,
        body: b"",
    };
    assert_eq!(args.encoded_len(), Err(Error::Limit));
    let mut storage = [0xa5; 256];
    assert_eq!(args.encode_into(&mut storage), Err(Error::Limit));
    assert_eq!(storage, [0xa5; 256]);
    #[message]
    struct Tiny {
        body: Bytes<3>,
        title: Text<0>,
    }
    assert_eq!(
        TinyArgs {
            body: b"four",
            title: ""
        }
        .encode(),
        Err(Error::Limit)
    );
    assert_eq!(
        TinyArgs {
            body: b"",
            title: "x"
        }
        .encode(),
        Err(Error::Limit)
    );
}

#[test]
fn request_cap_and_schema_mismatch_refuse_before_reading_header_suffix() {
    let bytes = SubmitArgs {
        user_id: 7,
        title: "",
        body: b"abc",
    }
    .encode()
    .unwrap();
    let source = Observed {
        bytes: &bytes,
        reads: RefCell::new(Vec::new()),
    };
    assert_eq!(
        Submit::with_source(&source, bytes.len() - 1, |_| panic!("refused request")),
        Err::<(), _>(Error::Limit)
    );
    assert!(source.reads.borrow().is_empty());
    let mut changed = bytes;
    changed[8] ^= 1;
    let source = Observed {
        bytes: &changed,
        reads: RefCell::new(Vec::new()),
    };
    assert_eq!(
        Submit::with_source(&source, changed.len(), |_| panic!("wrong schema")),
        Err::<(), _>(Error::Schema)
    );
    assert_eq!(source.reads.borrow().as_slice(), &[0..24]);
}
