use cdk_rsx_wire::{Error, LimitKind, Limits, evolve};

const ROWS: usize = 8;
const TITLE_BYTES: usize = 112;
const AUTHOR_BYTES: usize = 32;

// Use this same constant for the endpoint's `response_limits`.
const REPLY_LIMITS: Limits = Limits::new(2_048);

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

    let tight = Limits::new(encoded.len() - 1);
    assert_eq!(
        evolve::with_encoded_payload(largest_reply(), tight, |_| {
            panic!("a refused reply must not emit bytes")
        }),
        Err::<(), _>(Error::Limit(LimitKind::Bytes)),
    );
    assert_eq!(
        evolve::decode_payload::<ListReply>(&encoded, tight),
        Err(Error::Limit(LimitKind::Bytes)),
    );
}
