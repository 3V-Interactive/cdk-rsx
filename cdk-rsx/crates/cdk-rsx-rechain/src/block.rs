//! V3 records separate original-body commitment from the public header chain.
use crate::settings::{CommitmentMode, MAX_READ_POLICY_BYTES, RecordContract};
use blake3::Hasher;
pub type Hash = [u8; 32];
#[cfg(not(feature = "tripwire-workload"))]
pub const HASH_FORMAT: &str = "blake3-header-body-v3";
#[cfg(feature = "tripwire-workload")]
pub const HASH_FORMAT: &str = "blake3-tripwire-header-body-v3";
pub const RECORD_FORMAT: u16 = 3;
#[cfg(feature = "tripwire-workload")]
mod tripwire;
#[cfg(all(feature = "tripwire-workload", not(target_family = "wasm")))]
pub use tripwire::header_layout;
#[cfg(feature = "tripwire-workload")]
pub use tripwire::{decode_header, encode_header};
#[cfg(not(feature = "tripwire-workload"))]
pub fn encode_header(value: &RecordHeader) -> Result<Vec<u8>, String> {
    encode(value)
}
#[cfg(not(feature = "tripwire-workload"))]
pub fn decode_header(bytes: &[u8]) -> Result<RecordHeader, String> {
    decode(bytes)
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub struct RecordContext {
    pub source: cdk_rsx::Principal,
    pub genesis: Hash,
    pub chain: u8,
    pub index: u64,
    pub phash: Option<Hash>,
    pub committed_at_ns: u64,
    pub contract: RecordContract,
    pub blinding_epoch: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub struct RecordHeader {
    pub format: u16,
    pub context: RecordContext,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub read_policy: Vec<u8>,
}
pub struct RecordedPayload {
    pub bytes: Vec<u8>,
    pub read_policy: Vec<u8>,
}
impl RecordedPayload {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self {
            bytes,
            read_policy: Vec::new(),
        }
    }
}
/// Trusted host context, never decoded from a user's method arguments.
#[derive(Clone, Copy, Debug)]
pub struct ReadContext {
    pub caller: cdk_rsx::Principal,
    pub now_ns: u64,
}
impl ReadContext {
    pub fn from_system() -> Self {
        Self {
            caller: cdk_rsx::api::msg_caller(),
            now_ns: cdk_rsx::api::time(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadDecision {
    Original,
    Redacted(Vec<u8>),
    Restricted,
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub enum Disclosure {
    Original {
        #[serde(with = "cdk_rsx::wire::bytes")]
        payload: Vec<u8>,
        opening: Hash,
    },
    Redacted {
        #[serde(with = "cdk_rsx::wire::bytes")]
        payload: Vec<u8>,
    },
    Restricted,
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub struct Block {
    pub header: RecordHeader,
    #[serde(with = "cdk_rsx::wire::bytes")]
    pub payload: Vec<u8>,
    pub opening: Hash,
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub struct ReadBlock {
    pub header: RecordHeader,
    pub payload_commitment: Hash,
    pub disclosure: Disclosure,
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub struct ServiceBlock {
    pub id: u64,
    pub block: ReadBlock,
}
#[derive(Clone, Debug, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub struct OriginalServiceBlock {
    pub id: u64,
    pub block: Block,
}
pub fn validate_parts(header: &RecordHeader, payload: &[u8], opening: &Hash) -> Result<(), String> {
    let c = &header.context;
    if header.format != RECORD_FORMAT
        || header.read_policy.len() > MAX_READ_POLICY_BYTES
        || payload.len() > 1_000_000
        || (c.index == 0) != c.phash.is_none()
    {
        return Err("invalid record framing".into());
    }
    match c.contract.commitment {
        CommitmentMode::Public if c.blinding_epoch != 0 || *opening != [0; 32] => {
            Err("invalid public record opening".into())
        }
        CommitmentMode::Blinded if c.blinding_epoch == 0 => {
            Err("missing record blinding epoch".into())
        }
        _ => Ok(()),
    }
}
pub fn payload_commitment(payload: &[u8], opening: &Hash) -> Hash {
    let mut hash = Hasher::new();
    hash.update(b"rechain/body-commitment/v3\0");
    hash.update(opening);
    hash.update(&(payload.len() as u64).to_le_bytes());
    hash.update(payload);
    *hash.finalize().as_bytes()
}
pub fn header_hash(header: &RecordHeader, commitment: &Hash) -> Hash {
    let mut hash = Hasher::new();
    hash.update(b"rechain/header-chain/v3\0");
    #[cfg(feature = "tripwire-workload")]
    tripwire::with_header(header, |bytes| {
        hash.update(bytes);
    });
    #[cfg(not(feature = "tripwire-workload"))]
    cdk_rsx_wire::with_encoded(
        header,
        cdk_rsx_reactor::wire::PAYLOAD_LIMITS,
        &mut [0; 128],
        |bytes| {
            // The V3 commitment owns the fixed header bytes. The Wire helper
            // writes an empty message extension block after that exact core.
            let header = bytes.strip_suffix(&[0]).expect("empty header extensions");
            hash.update(header);
        },
    )
    .expect("validated bounded record header");
    hash.update(commitment);
    *hash.finalize().as_bytes()
}
pub fn read_parts(
    header: &RecordHeader,
    payload: &[u8],
    opening: &Hash,
    decision: ReadDecision,
) -> ReadBlock {
    let disclosure = match decision {
        ReadDecision::Original => Disclosure::Original {
            payload: payload.to_vec(),
            opening: *opening,
        },
        ReadDecision::Redacted(payload) => Disclosure::Redacted { payload },
        ReadDecision::Restricted => Disclosure::Restricted,
    };
    ReadBlock {
        header: header.clone(),
        payload_commitment: payload_commitment(payload, opening),
        disclosure,
    }
}
impl Block {
    pub fn validate(&self) -> Result<(), String> {
        validate_parts(&self.header, &self.payload, &self.opening)
    }
    pub fn payload_commitment(&self) -> Hash {
        payload_commitment(&self.payload, &self.opening)
    }
    pub fn hash(&self) -> Hash {
        header_hash(&self.header, &self.payload_commitment())
    }
    pub fn read_view(&self, decision: ReadDecision) -> ReadBlock {
        read_parts(&self.header, &self.payload, &self.opening, decision)
    }
}
impl ReadBlock {
    pub fn hash(&self) -> Hash {
        header_hash(&self.header, &self.payload_commitment)
    }
    pub fn into_original(self) -> Result<Block, String> {
        let Disclosure::Original { payload, opening } = self.disclosure else {
            return Err("record is not disclosed for replay".into());
        };
        let block = Block {
            header: self.header,
            payload,
            opening,
        };
        block.validate()?;
        if block.payload_commitment() != self.payload_commitment {
            return Err("record opening does not match commitment".into());
        }
        Ok(block)
    }
}
pub fn encode<T: serde::Serialize>(action: &T) -> Result<Vec<u8>, String> {
    cdk_rsx_wire::encode(action, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).map_err(|e| e.to_string())
}
pub fn decode<T: serde::de::DeserializeOwned>(payload: &[u8]) -> Result<T, String> {
    cdk_rsx_wire::decode(payload, cdk_rsx_reactor::wire::PAYLOAD_LIMITS).map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn block() -> Block {
        Block {
            header: RecordHeader {
                format: RECORD_FORMAT,
                context: RecordContext {
                    source: cdk_rsx::Principal::anonymous(),
                    genesis: [7; 32],
                    chain: 0,
                    index: 0,
                    phash: None,
                    committed_at_ns: 10,
                    contract: RecordContract::IDENTITY,
                    blinding_epoch: 0,
                },
                read_policy: Vec::new(),
            },
            payload: vec![1, 2, 3],
            opening: [0; 32],
        }
    }
    #[test]
    fn restricted_and_redacted_views_keep_verifiable_original_header_hash() {
        let original = block();
        for decision in [
            ReadDecision::Original,
            ReadDecision::Redacted(vec![9]),
            ReadDecision::Restricted,
        ] {
            let view = original.read_view(decision.clone());
            assert_eq!(view.hash(), original.hash());
            if decision == ReadDecision::Original {
                assert_eq!(view.into_original().unwrap(), original);
            } else {
                assert!(view.into_original().is_err());
            }
        }
    }
    #[test]
    fn body_opening_and_header_context_are_bound() {
        let original = block();
        let mut view = original.read_view(ReadDecision::Original);
        if let Disclosure::Original { payload, .. } = &mut view.disclosure {
            payload[0] ^= 1;
        }
        assert!(view.into_original().is_err());
        let mut other = original.clone();
        other.header.context.committed_at_ns += 1;
        assert_ne!(other.hash(), original.hash());
        other = original.clone();
        other.header.read_policy.push(1);
        assert_ne!(other.hash(), original.hash());
        other = original.clone();
        other.header.context.genesis[0] ^= 1;
        assert_ne!(other.hash(), original.hash());
    }
    #[test]
    fn v3_hash_framing_is_explicit_and_restricted_tail_is_verifiable() {
        let original = block();
        let mut body = Vec::from(b"rechain/body-commitment/v3\0".as_slice());
        body.extend_from_slice(&original.opening);
        body.extend_from_slice(&(original.payload.len() as u64).to_le_bytes());
        body.extend_from_slice(&original.payload);
        let expected_commitment = *blake3::hash(&body).as_bytes();
        let mut public = Vec::from(b"rechain/header-chain/v3\0".as_slice());
        let header = encode_header(&original.header).unwrap();
        #[cfg(not(feature = "tripwire-workload"))]
        let header = header.strip_suffix(&[0]).unwrap();
        public.extend_from_slice(&header);
        public.extend_from_slice(&expected_commitment);
        let expected_hash = *blake3::hash(&public).as_bytes();
        let restricted = original.read_view(ReadDecision::Restricted);
        assert_eq!(restricted.payload_commitment, expected_commitment);
        assert_eq!(restricted.hash(), expected_hash);
        assert_eq!(original.hash(), expected_hash);
    }
}
