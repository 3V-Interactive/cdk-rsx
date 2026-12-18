//! Internal chat peer DTOs; public actor contracts remain in api.rs.
use cdk_rsx::wire::{Int, Nat};
use serde::{Deserialize, Serialize};

// A peer without expiry-aware admission must never accept this protocol.
#[cfg(feature = "expiry-pilot")]
pub const DELIVER_ROUTE: &str = "chat.deliver.expiring";
#[cfg(not(feature = "expiry-pilot"))]
pub const DELIVER_ROUTE: &str = "chat.deliver";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeliverInput {
    pub sender: Nat,
    pub target: Nat,
    pub nonce: Nat,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub body: Vec<u8>,
    pub timestamp: Int,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Delivered {
    pub sequence: Nat,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum DeliverOutput {
    #[serde(rename = "ok")]
    Ok(Delivered),
    #[serde(rename = "err")]
    Err(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_takt::{decode_message, encode_message};

    #[test]
    fn peer_wire_preserves_arbitrary_numeric_values_before_domain_checks() {
        let huge = Nat::from_le_bytes(vec![255; 33]).unwrap();
        let input = DeliverInput {
            sender: u128::MAX.into(),
            target: huge.clone(),
            nonce: huge,
            body: vec![7; 4096],
            timestamp: Int::from(-1i64),
        };
        let bytes = encode_message(&input).unwrap();
        assert!(!bytes.starts_with(b"DIDL"));
        let decoded: DeliverInput = decode_message(&bytes).unwrap();
        assert_eq!(decoded.sender.try_to_u128(), Some(u128::MAX));
        assert_eq!(decoded.target.try_to_u128(), None);
        assert_eq!(decoded.nonce.try_to_u128(), None);
        assert_eq!(decoded.timestamp.try_to_u64(), None);
        assert_eq!(decoded.body, input.body);
        assert_eq!(encode_message(&decoded).unwrap(), bytes);
        let mut trailing = bytes;
        trailing.push(0);
        assert!(decode_message::<DeliverInput>(&trailing).is_err());
    }

    #[test]
    fn public_send_uses_the_shared_bounded_wire_codec() {
        let input = crate::api::SendInput {
            #[cfg(feature = "expiry-pilot")]
            expires_at: 60_000_000_001,
            sender: u128::MAX.into(),
            target: 3u64.into(),
            nonce: 4u64.into(),
            body: vec![5; 32],
        };
        let bytes = cdk_rsx_takt::encode_message(&input).unwrap();
        assert!(!bytes.starts_with(b"DIDL"));
        let decoded: crate::api::SendInput = cdk_rsx_takt::decode_message(&bytes).unwrap();
        assert_eq!(decoded.sender, input.sender);
        #[cfg(feature = "expiry-pilot")]
        assert_eq!(decoded.expires_at, input.expires_at);
        assert_eq!(decoded.body, input.body);
        assert!(decode_message::<DeliverInput>(&bytes).is_err());
    }
}
