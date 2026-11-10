//! Frozen replay-key interpretation: framed exact selected request bytes.
use super::MetadataRef;
use blake3::Hasher;
use cdk_rsx::Principal;
pub const FINGERPRINT_FORMAT: &str = "rechain:idempotency:blake3:v1";
pub fn fingerprint(caller: Principal, metadata: MetadataRef<'_>, identity: &[u8]) -> [u8; 32] {
    fn framed(hash: &mut Hasher, bytes: &[u8]) {
        hash.update(&(bytes.len() as u64).to_be_bytes());
        hash.update(bytes);
    }
    fn number(hash: &mut Hasher, n: Option<u64>) {
        hash.update(&[u8::from(n.is_some())]);
        if let Some(n) = n {
            hash.update(&n.to_be_bytes());
        }
    }
    let mut hash = Hasher::new();
    hash.update(FINGERPRINT_FORMAT.as_bytes());
    framed(&mut hash, caller.as_slice());
    hash.update(&[u8::from(metadata.memo.is_some())]);
    if let Some(memo) = metadata.memo {
        framed(&mut hash, memo)
    }
    number(&mut hash, metadata.created_at_time);
    number(&mut hash, metadata.expire_at);
    framed(&mut hash, identity);
    *hash.finalize().as_bytes()
}

#[cfg(test)]
mod hash_tests {
    use super::*;
    use crate::idempotency::Metadata;

    // @noble/hashes 1.8.0 vectors use a separately concatenated literal domain,
    // length-prefixed caller/memo/identity and BE-u64 option values.
    #[test]
    fn independent_blake3_replay_vectors_preserve_field_framing() {
        assert_eq!(FINGERPRINT_FORMAT, "rechain:idempotency:blake3:v1");
        for (memo, created_at_time, expire_at, expected) in [
            (
                None,
                None,
                None,
                "37c23df2f5b6ba7834068c336dc211ef45a13de77b1fbb4e270631185aa43447",
            ),
            (
                Some(vec![]),
                None,
                None,
                "6d6fb78315f1bb5fbcc6c80ba32d75479b127dcd582af8c53088c0d1dbdb619c",
            ),
            (
                None,
                Some(0),
                None,
                "612dd21400b5a35ff107a0eb41c39e9d799775362a94c50dafb8b4316a113ee5",
            ),
            (
                None,
                None,
                Some(0),
                "f3d8ab9fa2ff74a41900754c1a9d8ad75672a13d281939c54b982a48a51a117d",
            ),
        ] {
            let metadata = Metadata {
                memo,
                created_at_time,
                expire_at,
            };
            assert_eq!(
                hex::encode(fingerprint(Principal::anonymous(), metadata.as_ref(), &[])),
                expected
            );
        }
        let caller = Principal::from_slice(&[1, 2, 3]);
        let identity: Vec<_> = (0..1030).map(|i| (i % 251) as u8).collect();
        let metadata = Metadata {
            memo: Some(vec![0, 255, 0, 128]),
            created_at_time: Some(0x0102_0304_0506_0708),
            expire_at: Some(u64::MAX),
        };
        assert_eq!(
            hex::encode(fingerprint(caller, metadata.as_ref(), &identity)),
            "f3fe8b8c4e6f9cf231fd378eaaae15259b81f51889134e3b9b70976fee2828e0"
        );
        let metadata = Metadata {
            memo: None,
            created_at_time: None,
            expire_at: None,
        };
        assert_eq!(
            hex::encode(fingerprint(caller, metadata.as_ref(), &[])),
            "3b2e8bb3eba7fde93ae47dd34758768653a441f1c01893fcdba50189aca0024d"
        );
    }
}
