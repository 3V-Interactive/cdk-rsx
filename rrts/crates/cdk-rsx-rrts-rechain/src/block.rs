//! Rechain V2 hash framing over exact canonical native Wire action bytes.

use sha2::{Digest, Sha256};

pub type Hash = [u8; 32];

#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct Block {
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub payload: Vec<u8>,
    pub phash: Option<Hash>,
}
impl Block {
    pub fn hash(&self) -> Hash {
        let mut hash = Sha256::new();
        hash.update(b"rc");
        hash.update([u8::from(self.phash.is_some())]);
        if let Some(parent) = self.phash {
            hash.update(parent);
        }
        hash.update(&self.payload);
        hash.finalize().into()
    }
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Deserialize, serde::Serialize)]
pub struct ServiceBlock {
    pub id: u64,
    pub block: Block,
}

/// Typed Wire values retain the action's semantic field set. Publishing the
/// final bytes uses the ordinary general heap, not the small codec locality pool.
pub fn encode<T: serde::Serialize>(action: &T) -> Result<Vec<u8>, String> {
    cdk_rsx_wire::encode(action, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).map_err(|e| e.to_string())
}
pub fn decode<T: serde::de::DeserializeOwned>(payload: &[u8]) -> Result<T, String> {
    cdk_rsx_wire::decode(payload, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).map_err(|e| e.to_string())
}
