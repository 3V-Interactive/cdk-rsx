//! The complete fixed action is the public record. Time and caller are not inputs to replay.
use cdk_rsx_rechain::{Chain, ChainConfig, Limits};

pub(crate) const CHAIN: u8 = 0;
pub(crate) const CAPACITY: u64 = 64;

#[cdk_rsx::dto]
pub(crate) struct ClosureNotice {
    pub(crate) number: u64,
    pub(crate) zone: u64,
    pub(crate) road: String,
    pub(crate) reason: String,
}

pub(crate) struct RoadClosures;

impl Chain for RoadClosures {
    const ID: u8 = CHAIN;
    type Action = ClosureNotice;
}

pub(crate) fn config(source: cdk_rsx::Principal) -> [ChainConfig<'static>; 1] {
    [ChainConfig::of::<RoadClosures>(
        "road-closures",
        "Public road closures in order of issue",
        Limits {
            record: true,
            max_payload_bytes: 1024,
            max_local_records: CAPACITY,
            max_local_bytes: 128 * 1024,
        },
    )
    .with_domain(source, [0x70; 32])]
}

#[cfg(test)]
pub(crate) fn original(bytes: &[u8]) -> ClosureNotice {
    cdk_rsx_rechain::block::decode(bytes).unwrap()
}
