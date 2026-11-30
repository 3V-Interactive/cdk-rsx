//! Installed known-answer and refusal checks for optimized registry crypto.
#![cfg_attr(not(target_family = "wasm"), allow(dead_code))]

mod root;

use cdk_rsx_crypto_curves::ed25519::{self, VerificationItem};

const MAX_MESSAGE_BYTES: usize = 8_192;

#[cdk_rsx::dto]
struct SignedMessage {
    public_key: [u8; 32],
    #[serde(with = "cdk_rsx::wire::bytes")]
    message: Vec<u8>,
    #[serde(with = "cdk_rsx::wire::bytes")]
    signature: Vec<u8>,
}

impl SignedMessage {
    fn item(&self) -> Option<VerificationItem<'_>> {
        if self.message.len() > MAX_MESSAGE_BYTES {
            return None;
        }
        Some(VerificationItem {
            key: &self.public_key,
            message: &self.message,
            signature: self.signature.as_slice().try_into().ok()?,
        })
    }
}

#[cdk_rsx::dto]
enum Verdict {
    Accepted,
    WrongEquation,
    InvalidPublicKey,
    InvalidSignature,
    Bounds,
}

impl From<Result<bool, ed25519::Error>> for Verdict {
    fn from(result: Result<bool, ed25519::Error>) -> Self {
        match result {
            Ok(true) => Self::Accepted,
            Ok(false) => Self::WrongEquation,
            Err(ed25519::Error::InvalidPublicKey) => Self::InvalidPublicKey,
            Err(ed25519::Error::InvalidSignature) => Self::InvalidSignature,
            Err(ed25519::Error::NonPrimeOrder | ed25519::Error::Bounds) => Self::Bounds,
        }
    }
}

#[cdk_rsx::query]
fn verify_prepared(signed: SignedMessage) -> Verdict {
    let Some(item) = signed.item() else {
        return Verdict::Bounds;
    };
    ed25519::PreparedPublicKey::from_bytes(item.key)
        .and_then(|key| key.verify(item.message, item.signature))
        .into()
}

#[cdk_rsx::query]
fn verify_simd128(signed: [SignedMessage; 4]) -> Option<[Verdict; 4]> {
    let [first, second, third, fourth] = signed.each_ref().map(SignedMessage::item);
    let items = [first?, second?, third?, fourth?];
    let mut results = [Ok(false); 4];
    ed25519::verify_strict_simd128(&items, &mut results).ok()?;
    Some(results.map(Verdict::from))
}

#[cdk_rsx::dto]
struct Message {
    #[serde(with = "cdk_rsx::wire::bytes")]
    bytes: Vec<u8>,
}

#[cdk_rsx::dto]
struct HashAnswer {
    digest: [u8; 32],
    portable_digest: [u8; 32],
    simd_degree: u32,
}

#[cdk_rsx::query]
fn blake3_hash(message: Message) -> Option<HashAnswer> {
    use cdk_rsx_crypto_hash::blake3;

    if message.bytes.len() > MAX_MESSAGE_BYTES {
        return None;
    }
    Some(HashAnswer {
        digest: *blake3::hash(&message.bytes).as_bytes(),
        portable_digest: *blake3::hash_portable(&message.bytes).as_bytes(),
        simd_degree: blake3::platform::Platform::detect().simd_degree() as u32,
    })
}
