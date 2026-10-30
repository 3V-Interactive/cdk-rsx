use cdk_rsx_tripwire::{Error, StackEncoded, message};
use std::cell::Cell;

#[message]
struct Empty {}
#[message]
struct ScalarReply {
    ready: bool,
    request: u64,
}
#[message]
struct Payload {
    body: Bytes<8>,
}
#[message]
struct Child {
    code: u8,
    label: Text<4>,
}
#[message]
struct Row {
    id: u16,
    enabled: bool,
}
#[message]
struct NestedReply {
    request: u64,
    child: Nested<Child>,
    rows: List<Row, 3>,
}

#[test]
fn zero_capacity_and_exact_scalar_capacity_keep_canonical_bytes() {
    let empty = EmptyArgs {}.encode_stack::<0>().unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.as_ref(), []);
    let reply = ScalarReplyArgs {
        ready: true,
        request: u64::MAX,
    }
    .encode_stack::<9>()
    .unwrap();
    assert_eq!(reply.len(), 9);
    assert!(!reply.is_empty());
    assert_eq!(reply.as_ref(), [1, 255, 255, 255, 255, 255, 255, 255, 255]);
    assert_eq!(reply.as_slice(), reply.as_ref());
}

#[test]
fn spare_capacity_is_not_published_and_empty_payload_needs_no_capacity() {
    let reply = PayloadArgs { body: b"abc" }.encode_stack::<32>().unwrap();
    assert_eq!(reply.len(), 3);
    assert_eq!(reply.as_ref(), b"abc");
    let empty = PayloadArgs { body: b"" }.encode_stack::<0>().unwrap();
    assert!(empty.as_ref().is_empty());
}

#[test]
fn dynamic_capacity_and_declared_field_bounds_keep_the_existing_errors() {
    assert!(matches!(
        PayloadArgs { body: b"abc" }.encode_stack::<2>(),
        Err(Error::BufferTooSmall)
    ));
    // Input bounds precede output capacity in the existing checked encoder.
    assert!(matches!(
        PayloadArgs { body: &[255; 9] }.encode_stack::<0>(),
        Err(Error::Limit)
    ));
    assert!(matches!(
        ChildArgs {
            code: 1,
            label: "ééé"
        }
        .encode_stack::<8>(),
        Err(Error::Limit)
    ));
}

#[test]
fn typed_children_and_lists_encode_the_same_exact_final_bytes() {
    let rows = [
        RowArgs {
            id: 0x1234,
            enabled: true,
        },
        RowArgs {
            id: 0xabcd,
            enabled: false,
        },
    ];
    let args = NestedReplyArgs {
        request: 0x0807_0605_0403_0201,
        child: ChildArgs {
            code: 7,
            label: "é",
        },
        rows: &rows,
    };
    let reply = args.encode_stack::<25>().unwrap();
    let mut expected = [0; 25];
    expected[..8].copy_from_slice(&0x0807_0605_0403_0201_u64.to_le_bytes());
    expected[8..12].copy_from_slice(&3_u32.to_le_bytes());
    expected[12..15].copy_from_slice(&[7, 0xc3, 0xa9]);
    expected[15..19].copy_from_slice(&2_u32.to_le_bytes());
    expected[19..].copy_from_slice(&[0x34, 0x12, 1, 0xcd, 0xab, 0]);
    assert_eq!(reply.as_ref(), expected);
    assert_eq!(reply.as_ref(), args.encode().unwrap());
    assert_eq!(args.encode_stack::<64>().unwrap().as_ref(), expected);
    assert!(matches!(
        args.encode_stack::<24>(),
        Err(Error::BufferTooSmall)
    ));
    let too_many = [
        RowArgs {
            id: 1,
            enabled: false,
        },
        RowArgs {
            id: 2,
            enabled: false,
        },
        RowArgs {
            id: 3,
            enabled: false,
        },
        RowArgs {
            id: 4,
            enabled: false,
        },
    ];
    assert!(matches!(
        NestedReplyArgs {
            request: 0,
            child: ChildArgs { code: 0, label: "" },
            rows: &too_many,
        }
        .encode_stack::<64>(),
        Err(Error::Limit)
    ));
}

#[test]
fn owned_output_outlives_borrowed_args_and_the_scoped_request_source() {
    let reply = {
        let bytes = [1, 2, 3];
        Payload::with_slice(&bytes, 8, |packet| {
            let field = packet.body()?;
            let body = field.as_slice().ok_or(Error::Source)?;
            PayloadArgs { body }.encode_stack::<8>()
        })
        .unwrap()
        .unwrap()
    };
    assert_eq!(reply.as_ref(), [1, 2, 3]);
}

#[test]
fn writer_runs_once_and_only_its_own_completed_prefix_can_be_published() {
    let calls = Cell::new(0);
    let reply = StackEncoded::<8>::encode_with(|output| {
        calls.set(calls.get() + 1);
        output[..3].copy_from_slice(b"abc");
        Ok(&output[..3])
    })
    .unwrap();
    assert_eq!(calls.get(), 1);
    assert_eq!(reply.as_ref(), b"abc");
    assert!(matches!(
        StackEncoded::<8>::encode_with(|output| Ok(&output[1..3])),
        Err(Error::Bounds)
    ));
    static FOREIGN: [u8; 9] = [255; 9];
    for length in [0, 3, 9] {
        assert!(matches!(
            StackEncoded::<8>::encode_with(|_| Ok(&FOREIGN[..length])),
            Err(Error::Bounds)
        ));
    }
    assert!(matches!(
        StackEncoded::<8>::encode_with(|output| {
            output[..3].copy_from_slice(b"abc");
            Err(Error::Limit)
        }),
        Err(Error::Limit)
    ));
}
