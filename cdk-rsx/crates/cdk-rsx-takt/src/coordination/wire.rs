//! Peer projections for scheduling and committed-event notifications.
//!
//! Topic identities and the local event handoff use the domain records in the
//! parent module. These projections own only the bytes carried by Reactor.
use super::{Notice, Request, Topic, WireAddress};
use crate::Result;
use cdk_rsx::{
    Principal,
    wire::{
        evolve::Fixed,
        upstream::{ByteBuf, Wire},
    },
};
use cdk_rsx_reactor::typed::{decode_evolving, encode_evolving};

#[derive(Wire)]
#[wire(crate = "cdk_rsx::wire::upstream")]
struct TopicPayload {
    chain: u8,
    key: ByteBuf,
}

#[derive(Wire)]
#[wire(crate = "cdk_rsx::wire::upstream")]
struct AddressPayload {
    canister: Fixed<Principal>,
    id: u64,
}

#[derive(Wire)]
#[wire(crate = "cdk_rsx::wire::upstream")]
struct RequestPayload {
    workflow: String,
    version: u32,
    input: ByteBuf,
    topic: TopicPayload,
    target: AddressPayload,
}

#[derive(Wire)]
#[wire(crate = "cdk_rsx::wire::upstream")]
struct NoticePayload {
    chain: u8,
    block: u64,
    topic: ByteBuf,
    payload: ByteBuf,
}

pub(super) fn encode_request(request: Request) -> Result<Vec<u8>> {
    let payload = RequestPayload {
        workflow: request.workflow,
        version: request.version,
        input: request.input.into(),
        topic: TopicPayload {
            chain: request.topic.chain,
            key: request.topic.key.into(),
        },
        target: AddressPayload {
            canister: Fixed(request.target.canister),
            id: request.target.id,
        },
    };
    encode_evolving(&payload, &mut [])
}

pub(super) fn decode_request(bytes: &[u8]) -> Option<Request> {
    let payload = decode_evolving::<RequestPayload>(bytes).ok()?;
    Some(Request {
        workflow: payload.workflow,
        version: payload.version,
        input: payload.input.into_vec(),
        topic: Topic {
            chain: payload.topic.chain,
            key: payload.topic.key.into_vec(),
        },
        target: WireAddress {
            canister: payload.target.canister.0,
            id: payload.target.id,
        },
    })
}

pub(super) fn encode_notice(notice: Notice) -> Result<Vec<u8>> {
    let payload = NoticePayload {
        chain: notice.chain,
        block: notice.block,
        topic: notice.topic.into(),
        payload: notice.payload.into(),
    };
    encode_evolving(&payload, &mut [])
}

pub(super) fn decode_notice(bytes: &[u8]) -> Option<Notice> {
    let payload = decode_evolving::<NoticePayload>(bytes).ok()?;
    Some(Notice {
        chain: payload.chain,
        block: payload.block,
        topic: payload.topic.into_vec(),
        payload: payload.payload.into_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Wire)]
    #[wire(crate = "cdk_rsx::wire::upstream")]
    struct NextTopic {
        chain: u8,
        key: ByteBuf,
        #[wire(id = 2)]
        partition: Option<u16>,
    }

    #[derive(Wire)]
    #[wire(crate = "cdk_rsx::wire::upstream")]
    struct NextAddress {
        canister: Fixed<Principal>,
        id: u64,
        #[wire(id = 3)]
        generation: Option<u32>,
    }

    #[derive(Wire)]
    #[wire(crate = "cdk_rsx::wire::upstream")]
    struct NextRequest {
        workflow: String,
        version: u32,
        input: ByteBuf,
        topic: NextTopic,
        target: NextAddress,
        #[wire(id = 4)]
        trace: Option<u64>,
    }

    #[derive(Wire)]
    #[wire(crate = "cdk_rsx::wire::upstream")]
    struct NextNotice {
        chain: u8,
        block: u64,
        topic: ByteBuf,
        payload: ByteBuf,
        #[wire(id = 5)]
        observed_at: Option<u64>,
    }

    #[test]
    fn request_evolves_at_root_and_both_nested_records() {
        let request = Request {
            workflow: "child".into(),
            version: 7,
            input: vec![1, 2, 3],
            topic: Topic {
                chain: 4,
                key: vec![5, 6],
            },
            target: WireAddress {
                canister: Principal::from_slice(&[7, 8]),
                id: u64::MAX,
            },
        };
        let old = encode_request(request.clone()).unwrap();
        let mut next = decode_evolving::<NextRequest>(&old).unwrap();
        assert_eq!(next.trace, None);
        assert_eq!(next.topic.partition, None);
        assert_eq!(next.target.generation, None);
        next.trace = Some(u64::MAX);
        next.topic.partition = Some(69);
        next.target.generation = Some(72);
        let new = encode_evolving(&next, &mut [0; 64]).unwrap();
        assert_eq!(decode_request(&new), Some(request));
    }

    #[test]
    fn notice_skips_optional_fields_and_rejects_a_truncated_extension() {
        let notice = Notice {
            chain: 4,
            block: 9,
            topic: vec![5, 6],
            payload: vec![7; 257],
        };
        let old = encode_notice(notice.clone()).unwrap();
        let mut next = decode_evolving::<NextNotice>(&old).unwrap();
        assert_eq!(next.observed_at, None);
        next.observed_at = Some(17);
        let mut new = encode_evolving(&next, &mut [0; 16]).unwrap();
        assert_eq!(decode_notice(&new), Some(notice));
        new.pop();
        assert_eq!(decode_notice(&new), None);
    }
}
