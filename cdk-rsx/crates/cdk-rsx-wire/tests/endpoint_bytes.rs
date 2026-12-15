use cdk_rsx_wire::{
    DEFAULT_LIMITS, Error, LARGE_PAYLOAD_LIMITS, LimitKind, Limits, Registry, WireType,
    evolve::{Endpoint, Fixed, decode_payload, encode_payload, with_encoded_payload},
};
use ic_wire::Message;

type Upload = std::vec::Vec<u8>;

#[test]
fn ordinary_byte_slot_preserves_list_schema_and_postcard_bytes() {
    assert_eq!(
        Upload::wire_type(&mut Registry::default()),
        serde_json::json!({"k": "list", "item": {"k": "u", "bits": 8}})
    );
    for len in [0, 1, 126, 127, 128, 16_383, 16_384] {
        let value: Upload = (0..len).map(|i| i as u8).collect();
        let expected = encode_payload(&Message(Fixed(value.clone())), DEFAULT_LIMITS).unwrap();
        let actual = with_encoded_payload(
            Message(Endpoint(value.clone())),
            DEFAULT_LIMITS,
            <[u8]>::to_vec,
        )
        .unwrap();
        assert_eq!(actual, expected);
        let Message(Endpoint(decoded)) =
            decode_payload::<Message<Endpoint<Upload>>>(&expected, DEFAULT_LIMITS).unwrap();
        assert_eq!(decoded, value);
    }
}

#[test]
fn byte_slots_fill_the_frame_but_still_enforce_both_byte_caps() {
    for limits in [Limits::new(400 * 1024), DEFAULT_LIMITS] {
        // Three-byte Postcard length, payload, empty sparse extension block.
        let value: Upload = vec![0xa5; limits.bytes - 4];
        let frame =
            with_encoded_payload(Message(Endpoint(value.clone())), limits, <[u8]>::to_vec).unwrap();
        assert_eq!(frame.len(), limits.bytes);
        assert_eq!(&frame[3..frame.len() - 1], value);
        assert_eq!(frame.last(), Some(&0));
        let Message(Endpoint(decoded)) =
            decode_payload::<Message<Endpoint<Upload>>>(&frame, limits).unwrap();
        assert_eq!(decoded, value);

        let short = Limits::new(limits.bytes - 1);
        assert_eq!(
            with_encoded_payload(Message(Endpoint(value)), short, |_| panic!(
                "unexpected reply"
            )),
            Err::<(), _>(Error::Limit(LimitKind::Bytes))
        );
        assert!(matches!(
            decode_payload::<Message<Endpoint<Upload>>>(&frame, short),
            Err(Error::Limit(LimitKind::Bytes))
        ));
    }
}

#[test]
fn byte_slots_reject_truncation_trailing_bytes_and_impossible_lengths() {
    for bytes in [&[2, 1][..], &[1, 7], &[1, 7, 0, 0], &[0xff; 10]] {
        assert!(decode_payload::<Message<Endpoint<Upload>>>(bytes, DEFAULT_LIMITS).is_err());
    }
}

#[test]
fn other_slots_and_nested_byte_vectors_keep_ordinary_serde_limits() {
    let array = Message(Endpoint([1u8, 2, 3]));
    assert_eq!(
        encode_payload(&array, DEFAULT_LIMITS).unwrap(),
        [1, 2, 3, 0]
    );
    let Message(Endpoint(decoded)) =
        decode_payload::<Message<Endpoint<[u8; 3]>>>(&[1, 2, 3, 0], DEFAULT_LIMITS).unwrap();
    assert_eq!(decoded, [1, 2, 3]);

    let bytes = vec![1u8; 200_000];
    let nodes = Err(Error::Limit(LimitKind::Nodes));
    assert_eq!(
        encode_payload(&Message(Fixed(bytes.clone())), DEFAULT_LIMITS),
        nodes
    );
    assert_eq!(
        encode_payload(&Message(Endpoint(Some(bytes))), DEFAULT_LIMITS),
        nodes
    );
    assert_eq!(
        encode_payload(&Message(Endpoint(vec![1u16; 200_000])), DEFAULT_LIMITS),
        nodes
    );

    // A long block of zeroes is also a valid Postcard list of u16 values.
    let frame =
        encode_payload(&Message(Endpoint(vec![0u8; 600_000])), LARGE_PAYLOAD_LIMITS).unwrap();
    assert!(matches!(
        decode_payload::<Message<Fixed<Upload>>>(&frame, LARGE_PAYLOAD_LIMITS),
        Err(Error::Limit(LimitKind::Nodes))
    ));
    assert!(matches!(
        decode_payload::<Message<Endpoint<Vec<u16>>>>(&frame, LARGE_PAYLOAD_LIMITS),
        Err(Error::Limit(LimitKind::Nodes))
    ));
}

#[test]
fn packed_u32_preserves_every_word_and_enforces_the_element_bound() {
    type Words = cdk_rsx_wire::Packed<u32, 200_000>;
    let mut registry = Registry::default();
    let schema = Words::wire_type(&mut registry);
    assert_eq!(
        registry.types[schema["name"].as_str().unwrap()],
        serde_json::json!({"k": "packed", "word": "u32", "max": 200_000})
    );
    let values: Vec<u32> = (1..=200_000).collect();
    let frame = with_encoded_payload(
        Message(Endpoint(Words::new(values.clone()).unwrap())),
        DEFAULT_LIMITS,
        <[u8]>::to_vec,
    )
    .unwrap();
    assert_eq!(frame.len(), 800_004);
    assert_eq!(&frame[3..7], &1u32.to_le_bytes());
    assert_eq!(&frame[799_999..800_003], &200_000u32.to_le_bytes());
    let Message(Endpoint(decoded)) =
        decode_payload::<Message<Endpoint<Words>>>(&frame, DEFAULT_LIMITS).unwrap();
    assert_eq!(decoded.as_slice(), values);
    assert!(Words::new(vec![1; 200_001]).is_err());
    type Fewer = cdk_rsx_wire::Packed<u32, 199_999>;
    assert!(decode_payload::<Message<Endpoint<Fewer>>>(&frame, DEFAULT_LIMITS).is_err());
}

#[test]
fn dense_replies_keep_the_list_format_and_a_bound_on_each_pass() {
    for values in [
        vec![1u32; 200_000],
        (1..=200_000).collect(),
        vec![u32::MAX; 200_000],
    ] {
        let reply = Message(Endpoint(values.clone()));
        let mut reference = vec![0; DEFAULT_LIMITS.bytes];
        let reference = ic_wire::encode_to_slice(
            &reply,
            ic_wire::Encoding::Payload,
            DEFAULT_LIMITS,
            &mut reference,
        )
        .unwrap();
        let frame = with_encoded_payload(reply, DEFAULT_LIMITS, <[u8]>::to_vec).unwrap();
        assert_eq!(frame, reference);
        let Message(Fixed(decoded)) =
            decode_payload::<Message<Fixed<Vec<u32>>>>(&frame, DEFAULT_LIMITS).unwrap();
        assert_eq!(decoded, values);
        assert_eq!(
            with_encoded_payload(
                Message(Endpoint(values)),
                Limits::new(frame.len() - 1),
                |_| panic!("unexpected partial frame")
            ),
            Err::<(), _>(Error::Limit(LimitKind::Bytes))
        );
    }
    assert_eq!(
        with_encoded_payload(
            Message(Endpoint(vec![1u32; 300_000])),
            DEFAULT_LIMITS,
            |_| { panic!("excessive traversal emitted bytes") }
        ),
        Err::<(), _>(Error::Limit(LimitKind::Nodes))
    );
}

#[test]
fn inconsistent_reply_serializer_cannot_expose_an_unwritten_suffix() {
    #[derive(serde::Deserialize)]
    struct Changing(std::cell::Cell<u8>);
    impl serde::Serialize for Changing {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            let pass = self.0.get();
            self.0.set(pass + 1);
            // The stack attempt and the length pass agree. The write shrinks.
            serializer.serialize_bytes(&[7; 256][..if pass < 2 { 256 } else { 200 }])
        }
    }

    assert_eq!(
        with_encoded_payload(
            Message(Endpoint(Changing(std::cell::Cell::new(0)))),
            DEFAULT_LIMITS,
            |_| panic!("inconsistent size reached the consumer"),
        ),
        Err::<(), _>(Error::Malformed)
    );
}
