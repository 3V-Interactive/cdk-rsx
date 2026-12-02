use cdk_rsx::wire::{Limits as WireLimits, evolve};
use cdk_rsx_rechain::{
    Chain, ChainConfig, Limits, RecordContext, RecordContract, RecordedPayload, block,
};
use serde::Serialize;

pub(crate) const CHAIN: u8 = 0;
const CLOSURE_KIND: u8 = 1;
const MAX_RECORD_BYTES: u32 = 1024;
const NOTICE_LIMITS: WireLimits = WireLimits {
    bytes: 992,
    allocation: 32_768,
    nodes: 32_768,
    depth: 8,
};

#[derive(ic_wire::Wire, Serialize)]
pub(crate) struct ClosureNotice {
    pub(crate) number: u64,
    pub(crate) road: String,
    pub(crate) reason: String,
}

#[derive(cdk_rsx::WireType, Serialize)]
struct ClosureEnvelope {
    kind: u8,
    #[serde(with = "cdk_rsx::wire::bytes")]
    payload: Vec<u8>,
}

pub(crate) struct RoadClosures;

impl Chain for RoadClosures {
    const ID: u8 = CHAIN;
    type Action = ClosureNotice;
    const CONTRACT: RecordContract = RecordContract {
        schema_id: [0x61; 32],
        record_hook_id: [0x62; 32],
        ..RecordContract::IDENTITY
    };

    fn record(
        action: &ClosureNotice,
        _: &RecordContext,
        _: &[u8],
    ) -> Result<RecordedPayload, String> {
        let payload =
            evolve::encode_payload(action, NOTICE_LIMITS).map_err(|error| error.to_string())?;
        block::encode(&ClosureEnvelope {
            kind: CLOSURE_KIND,
            payload,
        })
        .map(RecordedPayload::new)
    }
}

pub(crate) fn config(source: cdk_rsx::Principal) -> [ChainConfig<'static>; 1] {
    [ChainConfig::of::<RoadClosures>(
        "road-closures",
        "Public road closures in order of issue",
        Limits {
            record: true,
            max_payload_bytes: MAX_RECORD_BYTES,
            max_local_records: 64,
            max_local_bytes: 128 * 1024,
        },
    )
    .with_domain(source, [0x60; 32])]
}

#[cfg(not(target_family = "wasm"))]
mod descriptor {
    use super::*;
    use cdk_rsx::{
        interface::{PayloadType, inventory},
        wire::WireType,
    };

    const PACKAGE: &str = concat!(
        env!("CARGO_PKG_NAME"),
        "@",
        env!("CARGO_PKG_VERSION"),
        ":",
        env!("CARGO_MANIFEST_DIR")
    );

    inventory::submit! {
        PayloadType { package: PACKAGE, name: "ClosureEnvelope", schema: ClosureEnvelope::wire_type }
    }
    inventory::submit! {
        PayloadType { package: PACKAGE, name: "ClosureNotice", schema: evolve::schema_for::<ClosureNotice> }
    }
}
