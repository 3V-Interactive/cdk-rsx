use cdk_rsx_tripwire::{Error, SliceSource, Source, message};
use std::{cell::RefCell, ops::Range};

#[message]
pub struct Submit {
    user_id: u64,
    title: Text<128>,
    body: Bytes<1048576>,
}

// Low-level adapters can use positions in const evaluation on every target.
const SUBMIT_USER_ID_OFFSET: usize = Submit::SCALAR_OFFSETS[0].expect("scalar field");
const _: () = {
    assert!(SUBMIT_USER_ID_OFFSET == 0);
    assert!(Submit::SCALAR_OFFSETS[1].is_none());
    assert!(Submit::SCALAR_OFFSETS[2].is_none());
};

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
fn borrowed_builder_preserves_exact_fixed_and_payload_layout() {
    let body = [0, 127, 128, 255];
    let args = SubmitArgs {
        user_id: 0x0807_0605_0403_0201,
        title: "é🦀",
        body: &body,
    };
    assert_eq!(Submit::FIXED_LEN, 12);
    for (offset, field) in Submit::SCALAR_OFFSETS.iter().zip(Submit::FIELDS) {
        assert_eq!(*offset, field.2.map(|offset| offset as usize));
    }
    assert_eq!(
        Submit::DESCRIPTOR,
        r#"{"format":"tripwire-compact-1","name":"Submit","fixed_len":12,"fields":[{"name":"user_id","kind":"u64","offset":0,"bound":8},{"name":"title","kind":"text","boundary_offset":8,"bound":128},{"name":"body","kind":"bytes","boundary_offset":null,"bound":1048576}]}"#
    );
    // Independent SHA-256 control over native metadata, never transmitted.
    assert_eq!(
        Submit::SCHEMA,
        [
            0xd5, 0x81, 0x2f, 0x46, 0xdd, 0xa4, 0x2b, 0xaf, 0x03, 0x5f, 0xcf, 0xd6, 0xa8, 0x4b,
            0x33, 0xe3
        ]
    );
    assert_eq!(args.encoded_len(), Ok(22));
    let encoded = args.encode().unwrap();
    let mut expected = 0x0807_0605_0403_0201_u64.to_le_bytes().to_vec();
    expected.extend_from_slice(&6_u32.to_le_bytes());
    expected.extend_from_slice("é🦀".as_bytes());
    expected.extend_from_slice(&body);
    assert_eq!(encoded, expected);
    let mut storage = [0xa5; 64];
    assert_eq!(args.encode_into(&mut storage).unwrap(), encoded);
    assert_eq!(&storage[22..], &[0xa5; 42]);
    storage.fill(0xa5);
    assert_eq!(
        args.encode_into(&mut storage[..21]),
        Err(Error::BufferTooSmall)
    );
    assert_eq!(storage, [0xa5; 64]);
    assert_eq!(
        Submit::FIELDS,
        &[
            ("user_id", "u64", Some(0), None, 8),
            ("title", "text", None, Some(8), 128),
            ("body", "bytes", None, None, 1048576)
        ]
    );
}

#[test]
fn named_getters_read_only_fixed_area_and_explicitly_requested_ranges() {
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
        assert_eq!(source.reads.borrow().as_slice(), &[0..12]);
        let id = request.user_id();
        let field = request.body().unwrap();
        assert_eq!(field.len(), body.len());
        assert_eq!(source.reads.borrow().len(), 1);
        assert_eq!(
            field.read_range_into(100..117, &mut copied).unwrap(),
            &body[100..117]
        );
        assert_eq!(source.reads.borrow().as_slice(), &[0..12, 118..135]);
        let mut text = [0; 16];
        assert_eq!(request.title().unwrap().read_into(&mut text), Ok("é🦀"));
        id
    })
    .unwrap();
    assert_eq!(id, 7);
    assert_eq!(copied, body[100..117]);
    assert_eq!(source.reads.borrow().last(), Some(&(12..18)));
}

#[test]
fn malformed_structure_rejects_before_callback_while_text_remains_lazy() {
    let mut bytes = SubmitArgs {
        user_id: 0,
        title: "x",
        body: b"abc",
    }
    .encode()
    .unwrap();
    bytes[12] = 0xff;
    let source = Observed {
        bytes: &bytes,
        reads: RefCell::new(Vec::new()),
    };
    Submit::with_source(&source, bytes.len(), |request| {
        assert_eq!(request.user_id(), 0);
        let title = request.title().unwrap();
        assert_eq!(source.reads.borrow().as_slice(), &[0..12]);
        let mut storage = [0; 8];
        assert_eq!(title.read_into(&mut storage), Err(Error::Utf8));
    })
    .unwrap();
    assert_eq!(source.reads.borrow().as_slice(), &[0..12, 12..13]);
    bytes[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    let source = Observed {
        bytes: &bytes,
        reads: RefCell::new(Vec::new()),
    };
    assert_eq!(
        Submit::with_source(&source, bytes.len(), |_| panic!(
            "malformed structure admitted"
        )),
        Err::<(), _>(Error::Bounds)
    );
    assert_eq!(source.reads.borrow().as_slice(), &[0..12]);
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
    invalid[33] = 2;
    Fixed::with_source(&SliceSource::new(&invalid), invalid.len(), |request| {
        assert_eq!(request.minimum(), i128::MIN);
        assert_eq!(request.flag(), Err(Error::InvalidBool));
    })
    .unwrap();
    #[message]
    struct Empty {}
    let bytes = EmptyArgs {}.encode().unwrap();
    assert_eq!(bytes.len(), 0);
    assert_eq!(
        Empty::with_source(&SliceSource::new(&bytes), 0, |_| 7),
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
fn request_cap_and_truncation_refuse_before_reading_fixed_area() {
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
    for length in 0..Submit::FIXED_LEN {
        let source = Observed {
            bytes: &bytes[..length],
            reads: RefCell::new(Vec::new()),
        };
        assert_eq!(
            Submit::with_source(&source, bytes.len(), |_| panic!("truncated request")),
            Err::<(), _>(Error::Truncated)
        );
        assert!(source.reads.borrow().is_empty());
    }
}

#[test]
fn zero_fixed_area_opens_bytes_only_and_empty_records_without_source_reads() {
    #[message]
    struct BytesOnly {
        body: Bytes<7>,
    }
    #[message]
    struct Empty {}
    for payload in [&b""[..], &b"payload"[..]] {
        let encoded = BytesOnlyArgs { body: payload }.encode().unwrap();
        assert_eq!(BytesOnly::FIXED_LEN, 0);
        assert_eq!(encoded, payload);
        let source = Observed {
            bytes: &encoded,
            reads: RefCell::new(Vec::new()),
        };
        BytesOnly::with_source(&source, encoded.len(), |request| {
            assert_eq!(request.body().unwrap().len(), payload.len());
            assert!(source.reads.borrow().is_empty());
        })
        .unwrap();
    }
    let source = Observed {
        bytes: &[],
        reads: RefCell::new(Vec::new()),
    };
    assert_eq!(Empty::FIXED_LEN, 0);
    assert_eq!(Empty::with_source(&source, 0, |_| 9), Ok(9));
    assert!(source.reads.borrow().is_empty());
}

#[test]
fn mixed_declarations_keep_scalar_positions_and_payload_order_without_a_tail_boundary() {
    #[message]
    struct Mixed {
        first: Bytes<3>,
        flag: bool,
        second: Text<4>,
        count: u16,
        last: Bytes<2>,
        sentinel: u32,
    }
    let encoded = MixedArgs {
        first: b"abc",
        flag: true,
        second: "é",
        count: u16::MAX,
        last: b"z",
        sentinel: u32::MAX,
    }
    .encode()
    .unwrap();
    assert_eq!(Mixed::FIXED_LEN, 15);
    assert_eq!(
        encoded,
        [
            3, 0, 0, 0, 1, 5, 0, 0, 0, 255, 255, 255, 255, 255, 255, b'a', b'b', b'c', 0xc3, 0xa9,
            b'z'
        ]
    );
    Mixed::with_slice(&encoded, encoded.len(), |request| {
        assert_eq!(request.flag(), Ok(true));
        assert_eq!(request.count(), u16::MAX);
        assert_eq!(request.sentinel(), u32::MAX);
        assert_eq!(request.first().unwrap().as_slice(), Some(&b"abc"[..]));
        let mut scratch = [0; 4];
        assert_eq!(request.second().unwrap().read_into(&mut scratch), Ok("é"));
        assert_eq!(request.last().unwrap().as_slice(), Some(&b"z"[..]));
    })
    .unwrap();
}

#[test]
fn zero_width_arrays_and_maximum_fixed_area_use_the_full_compiled_domain() {
    #[message]
    struct EmptyArrays {
        before: [u8; 0],
        body: Bytes<1>,
        after: [u8; 0],
    }
    let bytes = EmptyArraysArgs {
        before: [],
        body: b"x",
        after: [],
    }
    .encode()
    .unwrap();
    assert_eq!(EmptyArrays::FIXED_LEN, 0);
    EmptyArrays::with_slice(&bytes, bytes.len(), |request| {
        assert_eq!(request.before(), []);
        assert_eq!(request.after(), []);
        assert_eq!(request.body().unwrap().as_slice(), Some(&b"x"[..]));
    })
    .unwrap();

    #[message]
    struct Maximum {
        bytes: [u8; 2048],
        empty: [u8; 0],
    }
    let bytes = MaximumArgs {
        bytes: [0x95; 2048],
        empty: [],
    }
    .encode()
    .unwrap();
    assert_eq!(Maximum::FIXED_LEN, 2048);
    assert_eq!(bytes, [0x95; 2048]);
    Maximum::with_slice(&bytes, bytes.len(), |request| {
        assert_eq!(request.bytes(), [0x95; 2048]);
        assert_eq!(request.empty(), []);
    })
    .unwrap();
}

#[test]
fn all_declared_integer_widths_keep_extreme_values_and_fixed_getters() {
    #[message]
    struct Integers {
        a: u8,
        b: u16,
        c: u32,
        d: u64,
        e: u128,
        f: i8,
        g: i16,
        h: i32,
        i: i64,
        j: i128,
    }
    let bytes = IntegersArgs {
        a: u8::MAX,
        b: u16::MAX,
        c: u32::MAX,
        d: u64::MAX,
        e: u128::MAX,
        f: i8::MIN,
        g: i16::MIN,
        h: i32::MIN,
        i: i64::MIN,
        j: i128::MIN,
    }
    .encode()
    .unwrap();
    assert_eq!(Integers::FIXED_LEN, 62);
    Integers::with_slice(&bytes, bytes.len(), |request| {
        assert_eq!(request.a(), u8::MAX);
        assert_eq!(request.b(), u16::MAX);
        assert_eq!(request.c(), u32::MAX);
        assert_eq!(request.d(), u64::MAX);
        assert_eq!(request.e(), u128::MAX);
        assert_eq!(request.f(), i8::MIN);
        assert_eq!(request.g(), i16::MIN);
        assert_eq!(request.h(), i32::MIN);
        assert_eq!(request.i(), i64::MIN);
        assert_eq!(request.j(), i128::MIN);
    })
    .unwrap();
}
