use cdk_rsx::wire::{Limits, evolve};

#[cfg(not(feature = "evolution-v2"))]
mod v1;
#[cfg(feature = "evolution-v2")]
mod v2;

#[cfg(not(feature = "evolution-v2"))]
use v1 as current;
#[cfg(feature = "evolution-v2")]
use v2 as current;

pub use current::Transfer;
#[cfg(feature = "evolution-v2")]
pub use v2::{fee, invalid_transfer, note};

const BODY_LIMITS: Limits = Limits {
    bytes: 24,
    allocation: 32 * 1024,
    nodes: 32,
    depth: 8,
};

const ECONOMIC: u8 = 1;
const AUXILIARY: u8 = 2;
pub const TRANSFER: u8 = 1;

/// These core fields describe one stable record family. Only the auxiliary
/// category promises unfamiliar records have no effect on the transfer view.
#[cdk_rsx::dto]
pub struct Envelope {
    group: u8,
    kind: u8,
    #[serde(with = "cdk_rsx::wire::bytes")]
    body: Vec<u8>,
}

pub fn transfer(value: &Transfer) -> Result<Envelope, String> {
    encode(ECONOMIC, TRANSFER, value)
}

fn encode<'de, T: ic_wire::evolution::Evolving<'de>>(
    group: u8,
    kind: u8,
    value: &T,
) -> Result<Envelope, String> {
    let body = evolve::encode_payload(value, BODY_LIMITS).map_err(|error| error.to_string())?;
    Ok(Envelope { group, kind, body })
}

impl Envelope {
    fn decode<'de, T: ic_wire::evolution::Evolving<'de>>(&'de self) -> Result<T, String> {
        evolve::decode_payload(&self.body, BODY_LIMITS)
            .map_err(|error| format!("malformed action {}: {error}", self.kind))
    }

    pub fn project(&self) -> Result<Option<(u8, u64)>, String> {
        if self.body.len() > BODY_LIMITS.bytes {
            return Err("action body exceeds its bound".into());
        }
        let value = current::project(self)?;
        if value.is_none() && self.group != AUXILIARY {
            return Err(format!("unsupported required action {}", self.kind));
        }
        Ok(value.map(|value| (self.kind, value)))
    }
}

#[cfg(not(target_family = "wasm"))]
cdk_rsx::interface::inventory::submit! {
    cdk_rsx::interface::PayloadType {
        package: concat!(env!("CARGO_PKG_NAME"), "@", env!("CARGO_PKG_VERSION"), ":", env!("CARGO_MANIFEST_DIR")),
        name: "FixtureRecord",
        schema: <Envelope as cdk_rsx::wire::WireType>::wire_type,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_a_full_width_transfer_within_the_published_limits() {
        let value = Transfer {
            amount: u64::MAX,
            #[cfg(feature = "evolution-v2")]
            memo: Some(u32::MAX),
        };
        let record = transfer(&value).unwrap();
        assert_eq!(record.project().unwrap(), Some((TRANSFER, u64::MAX)));
    }
}

#[cfg(not(target_family = "wasm"))]
cdk_rsx::interface::inventory::submit! {
    cdk_rsx::interface::PayloadType {
        package: concat!(env!("CARGO_PKG_NAME"), "@", env!("CARGO_PKG_VERSION"), ":", env!("CARGO_MANIFEST_DIR")),
        name: "FixtureTransfer",
        schema: evolve::schema_for::<Transfer>,
    }
}
