//! Frozen replay-key interpretation: framed exact selected request bytes.
use super::Metadata;
use cdk_rsx::Principal;
use sha2::{Digest, Sha256};
pub const FINGERPRINT_FORMAT: &str = "rechain:idempotency:v3";
pub fn fingerprint(caller: Principal, metadata: &Metadata, identity: &[u8]) -> [u8; 32] {
    fn framed(hash: &mut Sha256, bytes: &[u8]) {
        hash.update((bytes.len() as u64).to_be_bytes());
        hash.update(bytes)
    }
    fn number(hash: &mut Sha256, n: Option<u64>) {
        hash.update([u8::from(n.is_some())]);
        if let Some(n) = n {
            hash.update(n.to_be_bytes())
        }
    }
    let mut hash = Sha256::new();
    hash.update(FINGERPRINT_FORMAT.as_bytes());
    framed(&mut hash, caller.as_slice());
    hash.update([u8::from(metadata.memo.is_some())]);
    if let Some(memo) = &metadata.memo {
        framed(&mut hash, memo)
    }
    number(&mut hash, metadata.created_at_time);
    number(&mut hash, metadata.expire_at);
    framed(&mut hash, identity);
    hash.finalize().into()
}
