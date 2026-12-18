use cdk_rsx_wire::{Error, LimitKind, Limits, evolve};

#[test]
fn evolving_method_frames_match_the_client_at_each_byte_boundary() {
    use cdk_rsx_wire::{DEFAULT_LIMITS, Registry, Schema, bytes::ByteBuf, upstream::Message};

    #[derive(Debug, PartialEq, ic_wire::Wire)]
    struct V1 {
        id: u8,
    }

    #[derive(Debug, PartialEq, ic_wire::Wire)]
    struct V2 {
        id: u8,
        #[wire(id = 7)]
        body: Option<evolve::Fixed<ByteBuf>>,
    }

    #[derive(serde::Deserialize)]
    struct Frame {
        size: usize,
        count: usize,
        prefix: Vec<u8>,
    }
    #[derive(serde::Deserialize)]
    struct Vectors {
        schema: Schema,
        frames: Vec<Frame>,
    }
    // The generated JS runtime consumes these same schema and frame recipes.
    let vectors: Vectors = serde_json::from_str(include_str!("evolving_frames.json")).unwrap();
    let mut registry = Registry::default();
    let root = evolve::schema_for::<V2>(&mut registry);
    assert_eq!(
        registry.types[root["name"].as_str().unwrap()],
        vectors.schema
    );
    let old = Limits {
        bytes: 400 * 1024,
        ..DEFAULT_LIMITS
    };
    let first = Message(V1 { id: 42 });
    assert_eq!(evolve::encode_payload(&first, old).unwrap(), [42, 0, 0]);
    assert_eq!(
        evolve::decode_payload::<Message<V2>>(&[42, 0, 0], DEFAULT_LIMITS).unwrap(),
        Message(V2 { id: 42, body: None })
    );
    for Frame {
        size,
        count,
        mut prefix,
    } in vectors.frames
    {
        // A tagged byte buffer followed by the outer tuple's empty extension block.
        let body = vec![0xa5; count];
        prefix.extend_from_slice(&body);
        prefix.push(0);
        assert_eq!(prefix.len(), size);
        let value = Message(V2 {
            id: 42,
            body: Some(evolve::Fixed(ByteBuf::from(body))),
        });
        let exact = Limits {
            bytes: size,
            ..DEFAULT_LIMITS
        };
        assert_eq!(
            evolve::decode_payload::<Message<V2>>(&prefix, exact).unwrap(),
            value
        );
        if size <= old.bytes {
            assert_eq!(
                evolve::decode_payload::<Message<V1>>(&prefix, old).unwrap(),
                first
            );
        } else {
            assert_eq!(
                evolve::decode_payload::<Message<V1>>(&prefix, old),
                Err(Error::Limit(LimitKind::Bytes))
            );
        }
        if size > DEFAULT_LIMITS.bytes {
            assert_eq!(
                evolve::encode_payload(&value, DEFAULT_LIMITS),
                Err(Error::Limit(LimitKind::Bytes))
            );
            assert_eq!(
                evolve::decode_payload::<Message<V2>>(&prefix, DEFAULT_LIMITS),
                Err(Error::Limit(LimitKind::Bytes))
            );
        }
        evolve::with_encoded_payload(value, exact, |actual| assert_eq!(actual, prefix)).unwrap();
    }
}

const ROWS: usize = 8;
const TITLE_BYTES: usize = 112;
const AUTHOR_BYTES: usize = 32;

// Use this same constant for the endpoint's `response_limits`.
const REPLY_LIMITS: Limits = Limits {
    bytes: 2_048,
    allocation: 64 * 1024,
    nodes: 512,
    depth: 12,
};

#[derive(Debug, PartialEq, ic_wire::Wire)]
struct Topic {
    id: u64,
    title: String,
    author: String,
    #[wire(id = 1)]
    reply_count: Option<u32>,
}

#[derive(Debug, PartialEq, ic_wire::Wire)]
struct TopicPage {
    entries: Vec<Topic>,
    next: Option<u64>,
}

// A typed `evolve_reply` endpoint wraps its return value in a one-slot tuple.
#[derive(Debug, PartialEq, ic_wire::Wire)]
struct ListReply(TopicPage);

fn largest_reply() -> ListReply {
    ListReply(TopicPage {
        entries: (0..ROWS)
            .map(|index| Topic {
                id: u64::MAX - index as u64,
                title: "é".repeat(TITLE_BYTES / 2),
                author: "é".repeat(AUTHOR_BYTES / 2),
                reply_count: Some(u32::MAX),
            })
            .collect(),
        next: Some(u64::MAX),
    })
}

#[test]
fn full_reply_fits_byte_and_visitor_limits() {
    let encoded = evolve::with_encoded_payload(largest_reply(), REPLY_LIMITS, <[u8]>::to_vec)
        .expect("the maximum legal reply must encode");
    assert!(encoded.len() > 128 && encoded.len() <= REPLY_LIMITS.bytes);
    let decoded = evolve::decode_payload::<ListReply>(&encoded, REPLY_LIMITS)
        .expect("the maximum legal reply must also decode");
    assert_eq!(decoded, largest_reply());

    for (limits, reason) in [
        (
            Limits {
                nodes: 1,
                ..REPLY_LIMITS
            },
            LimitKind::Nodes,
        ),
        (
            Limits {
                allocation: REPLY_LIMITS.bytes,
                ..REPLY_LIMITS
            },
            LimitKind::Allocation,
        ),
    ] {
        assert_eq!(
            evolve::with_encoded_payload(largest_reply(), limits, |_| {
                panic!("a refused reply must not emit bytes")
            }),
            Err::<(), _>(Error::Limit(reason)),
        );
    }
}

#[test]
fn compact_integer_replies_reach_the_byte_limit_without_changing_format() {
    use cdk_rsx_wire::{DEFAULT_LIMITS, evolve::Fixed, upstream::Message};

    // The generated single-slot reply is a count, unsigned varints, and an
    // empty extension block. Check the actual bytes as well as a round trip.
    for (count, value, word) in [
        (200_000, u32::MAX, &[0xff, 0xff, 0xff, 0xff, 0x0f][..]),
        (2_097_148, 1, &[1][..]),
        (1_048_574, 1000, &[0xe8, 0x07][..]),
        (419_429, u32::MAX, &[0xff, 0xff, 0xff, 0xff, 0x0f][..]),
    ] {
        let reply = Message(Fixed(vec![value; count]));
        let bytes = evolve::with_encoded_payload(reply, DEFAULT_LIMITS, <[u8]>::to_vec).unwrap();
        assert_eq!(bytes.len(), 3 + count * word.len() + 1);
        assert!(
            bytes[3..bytes.len() - 1]
                .chunks_exact(word.len())
                .all(|w| w == word)
        );
        assert_eq!(bytes.last(), Some(&0));
        let Message(Fixed(decoded)) =
            evolve::decode_payload::<Message<Fixed<Vec<u32>>>>(&bytes, DEFAULT_LIMITS).unwrap();
        assert_eq!(decoded, vec![value; count]);
        assert_eq!(
            cdk_rsx_wire::encode(&(decoded,), DEFAULT_LIMITS).unwrap(),
            bytes
        );
    }

    let too_large = Message(Fixed(vec![1u32; DEFAULT_LIMITS.bytes - 3]));
    assert_eq!(
        evolve::with_encoded_payload(too_large, DEFAULT_LIMITS, |_| panic!("partial reply")),
        Err::<(), _>(Error::Limit(LimitKind::Bytes))
    );
}
