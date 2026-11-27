//! Stateless interoperability fixtures for PUBLIC LABORATORY SEEDS ONLY.
//! These benchmark-only endpoints return actual cryptographic bytes. They are
//! not application signing services and retain no keys, requests or results.
use cdk_rsx::wire::{Limits, bytes::ByteBuf};
use cdk_rsx_crypto_curves::{ed25519 as ed, x25519 as x};
use cdk_rsx_crypto_secp256k1 as secp;
use zeroize::Zeroize;

pub const MAX_RECORDS: usize = 500;
pub const MAX_MESSAGE: usize = 2048;
pub const MAX_BYTES: usize = 2 * 1024 * 1024;
// ByteBuf is one visited value regardless of byte length. The signature
// reply has at most 7*N+16 visits, including both Ed SIMD verdict vectors
// and the sparse envelope. Only the reply producer sizes and writes the data.
const VISITS: usize = 16 + 7 * MAX_RECORDS;
const NODES: usize = 4 * VISITS;
pub const LIMITS: Limits = Limits {
    bytes: MAX_BYTES,
    allocation: MAX_BYTES + 8 * (MAX_BYTES + NODES * 256),
    nodes: NODES,
    depth: 16,
};
pub const RESPONSE_LIMITS: Limits = Limits {
    nodes: 8 * VISITS,
    ..LIMITS
};

#[derive(
    Clone, Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct SignRow {
    pub seed: ByteBuf,
    pub auxiliary: ByteBuf,
    pub message: ByteBuf,
    pub reference_key: ByteBuf,
    pub reference_signature: ByteBuf,
}
impl Drop for SignRow {
    fn drop(&mut self) {
        self.seed.as_mut_slice().zeroize();
        self.auxiliary.as_mut_slice().zeroize();
    }
}
#[derive(Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct SignOutput {
    pub public_key: ByteBuf,
    pub signature: ByteBuf,
    pub reference_valid: bool,
    pub reference_error: bool,
}
#[derive(Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct SignReport {
    pub ok: bool,
    pub error: String,
    pub rows: Vec<SignOutput>,
    pub ed_fixed: Vec<bool>,
    pub ed_dense: Vec<bool>,
}

pub fn signatures(algorithm: u8, rows: Vec<SignRow>) -> SignReport {
    let mut report = SignReport {
        ok: false,
        error: String::new(),
        rows: Vec::new(),
        ed_fixed: Vec::new(),
        ed_dense: Vec::new(),
    };
    if algorithm > 2
        || rows.is_empty()
        || rows.len() > MAX_RECORDS
        || rows.iter().any(|r| {
            r.seed.len() != 32
                || r.auxiliary.len() != 32
                || r.message.len() > MAX_MESSAGE
                || r.reference_key.len() > 65
                || r.reference_signature.len() > 64
        })
    {
        report.error = "algorithm/count/input bounds".into();
        return report;
    }
    for row in &rows {
        let seed: &[u8; 32] = row.seed.as_slice().try_into().unwrap();
        let message = row.message.as_slice();
        let key = row.reference_key.as_slice();
        let signature = row.reference_signature.as_slice();
        let result = match algorithm {
            0 => secp::schnorr_public_key(seed)
                .and_then(|public| {
                    let auxiliary = row.auxiliary.as_slice().try_into().unwrap();
                    secp::schnorr_sign(seed, message, auxiliary).map(|signed| {
                        (
                            public.to_vec(),
                            signed.to_vec(),
                            secp::schnorr_verify(key, message, signature).map_err(|_| ()),
                        )
                    })
                })
                .map_err(|_| ()),
            1 => {
                let digest = secp::sha256(message);
                secp::public_key(seed)
                    .and_then(|public| {
                        secp::sign_prehash(seed, &digest).map(|signed| {
                            (
                                public.to_vec(),
                                signed.to_vec(),
                                secp::verify_prehash(
                                    key,
                                    &digest,
                                    signature,
                                    secp::LowSPolicy::RequireLowS,
                                )
                                .map_err(|_| ()),
                            )
                        })
                    })
                    .map_err(|_| ())
            }
            _ => {
                let signing = ed::SigningKey::from_seed(seed);
                let verdict = match (key.try_into(), signature.try_into()) {
                    (Ok(key), Ok(signature)) => ed::verify(key, message, signature).map_err(|_| ()),
                    _ => Err(()),
                };
                Ok((
                    signing.public_key().to_vec(),
                    signing.sign(message).to_vec(),
                    verdict,
                ))
            }
        };
        let Ok((public, signature, verdict)) = result else {
            report.error = "invalid laboratory signing scalar".into();
            return report;
        };
        report.rows.push(SignOutput {
            public_key: public.into(),
            signature: signature.into(),
            reference_valid: verdict == Ok(true),
            reference_error: verdict.is_err(),
        });
    }
    if algorithm == 2 {
        let keys: Vec<[u8; 32]> = rows
            .iter()
            .map(|r| r.reference_key.as_slice().try_into().unwrap_or([0; 32]))
            .collect();
        let signatures: Vec<[u8; 64]> = rows
            .iter()
            .map(|r| {
                r.reference_signature
                    .as_slice()
                    .try_into()
                    .unwrap_or([0; 64])
            })
            .collect();
        let items: Vec<_> = rows
            .iter()
            .enumerate()
            .map(|(i, r)| ed::VerificationItem {
                key: &keys[i],
                message: r.message.as_slice(),
                signature: &signatures[i],
            })
            .collect();
        let mut verdicts = vec![Ok(false); rows.len()];
        ed::verify_strict_simd128(&items, &mut verdicts).unwrap();
        report.ed_fixed = verdicts.iter().map(|v| *v == Ok(true)).collect();
        ed::verify_strict_simd128_dense(&items, &mut verdicts).unwrap();
        report.ed_dense = verdicts.iter().map(|v| *v == Ok(true)).collect();
    }
    report.ok = true;
    report
}

#[derive(
    Clone, Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType,
)]
#[serde(crate = "cdk_rsx::serde")]
pub struct DhRow {
    pub seed: ByteBuf,
    pub peer: ByteBuf,
}
impl Drop for DhRow {
    fn drop(&mut self) {
        self.seed.as_mut_slice().zeroize();
    }
}
#[derive(Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct DhOutput {
    pub public_key: ByteBuf,
    pub shared: ByteBuf,
    pub valid: bool,
}
#[derive(Debug, cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct DhReport {
    pub ok: bool,
    pub error: String,
    pub rows: Vec<DhOutput>,
    pub global_shared: ByteBuf,
    pub global_valid: Vec<bool>,
    pub global_public: ByteBuf,
    pub per_four_shared: ByteBuf,
    pub per_four_valid: Vec<bool>,
    pub per_four_public: ByteBuf,
}
pub fn agreements(rows: Vec<DhRow>) -> DhReport {
    let mut report = DhReport {
        ok: false,
        error: String::new(),
        rows: Vec::new(),
        global_shared: ByteBuf::new(),
        global_valid: Vec::new(),
        global_public: ByteBuf::new(),
        per_four_shared: ByteBuf::new(),
        per_four_valid: Vec::new(),
        per_four_public: ByteBuf::new(),
    };
    if rows.is_empty()
        || rows.len() > MAX_RECORDS
        || rows
            .iter()
            .any(|r| r.seed.len() != 32 || r.peer.len() != 32)
    {
        report.error = "count/input bounds".into();
        return report;
    }
    let mut private: Vec<[u8; 32]> = rows
        .iter()
        .map(|r| r.seed.as_slice().try_into().unwrap())
        .collect();
    let peers: Vec<[u8; 32]> = rows
        .iter()
        .map(|r| r.peer.as_slice().try_into().unwrap())
        .collect();
    for (seed, peer) in private.iter().zip(&peers) {
        let key = x::SecretKey::from_bytes(*seed);
        let shared = key.agree(&x::PublicKey::from_bytes(*peer));
        report.rows.push(DhOutput {
            public_key: key.public_key().as_bytes().to_vec().into(),
            shared: shared
                .as_ref()
                .map(|s| s.as_bytes().to_vec())
                .unwrap_or(vec![0; 32])
                .into(),
            valid: shared.is_ok(),
        });
    }
    let mut base = [0; 32];
    base[0] = 9;
    let basepoints = vec![base; rows.len()];
    for inversion in [
        x::simd128::Inversion::Global,
        x::simd128::Inversion::PerFour,
    ] {
        let mut output = vec![[0; 32]; rows.len()];
        let mut valid = vec![false; rows.len()];
        let mut scratch: Vec<_> = (0..x::simd128::scratch_len(rows.len(), inversion))
            .map(|_| x::simd128::Scratch::default())
            .collect();
        x::simd128::agree_independent(
            &private,
            &peers,
            &mut output,
            &mut valid,
            &mut scratch,
            inversion,
        )
        .unwrap();
        let shared = ByteBuf::from(
            output
                .iter()
                .flat_map(|r| r.iter().copied())
                .collect::<Vec<_>>(),
        );
        x::simd128::agree_independent(
            &private,
            &basepoints,
            &mut output,
            &mut vec![false; rows.len()],
            &mut scratch,
            inversion,
        )
        .unwrap();
        let public = ByteBuf::from(
            output
                .iter()
                .flat_map(|r| r.iter().copied())
                .collect::<Vec<_>>(),
        );
        output.zeroize();
        match inversion {
            x::simd128::Inversion::Global => {
                report.global_shared = shared;
                report.global_valid = valid;
                report.global_public = public;
            }
            x::simd128::Inversion::PerFour => {
                report.per_four_shared = shared;
                report.per_four_valid = valid;
                report.per_four_public = public;
            }
        }
    }
    private.zeroize();
    report.ok = true;
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_wire_admits_all500_maximum_messages_and_real_output_carriers() {
        let rows: Vec<_> = (0..MAX_RECORDS)
            .map(|_| SignRow {
                seed: vec![7; 32].into(),
                auxiliary: vec![8; 32].into(),
                message: vec![9; MAX_MESSAGE].into(),
                reference_key: vec![10; 65].into(),
                reference_signature: vec![11; 64].into(),
            })
            .collect();
        let producer = Limits {
            nodes: 8 * (5 + 6 * MAX_RECORDS),
            ..LIMITS
        };
        let encoded = cdk_rsx::wire::encode(&(1u8, rows), producer).unwrap();
        assert!(encoded.len() <= MAX_BYTES);
        let (_, rows): (u8, Vec<SignRow>) = cdk_rsx::wire::decode(&encoded, LIMITS).unwrap();
        assert_eq!(rows.len(), MAX_RECORDS);
        let report = SignReport {
            ok: true,
            error: String::new(),
            rows: (0..MAX_RECORDS)
                .map(|_| SignOutput {
                    public_key: vec![12; 33].into(),
                    signature: vec![13; 64].into(),
                    reference_valid: true,
                    reference_error: false,
                })
                .collect(),
            ed_fixed: vec![true; MAX_RECORDS],
            ed_dense: vec![true; MAX_RECORDS],
        };
        #[derive(cdk_rsx::wire::upstream::Wire)]
        #[wire(crate = "::cdk_rsx::wire::upstream")]
        struct Reply(cdk_rsx::wire::evolve::Fixed<SignReport>);

        let encoded = cdk_rsx::wire::evolve::with_encoded_payload(
            Reply(cdk_rsx::wire::evolve::Fixed(report)),
            RESPONSE_LIMITS,
            <[u8]>::to_vec,
        )
        .unwrap();
        let Reply(cdk_rsx::wire::evolve::Fixed(decoded)) =
            cdk_rsx::wire::evolve::decode_payload(&encoded, RESPONSE_LIMITS).unwrap();
        assert_eq!(decoded.rows.len(), MAX_RECORDS);
    }
    #[test]
    fn bounds_and_mixed_dh_preserve_every_record() {
        assert!(!signatures(0, Vec::new()).ok);
        let rows = vec![
            DhRow {
                seed: vec![7; 32].into(),
                peer: vec![9; 32].into(),
            },
            DhRow {
                seed: vec![8; 32].into(),
                peer: vec![0; 32].into(),
            },
        ];
        let report = agreements(rows);
        assert!(report.ok);
        assert!(report.rows[0].valid);
        assert!(!report.rows[1].valid);
        assert_eq!(report.global_valid, [true, false]);
        assert_eq!(report.per_four_valid, [true, false]);
        assert_eq!(report.global_shared, report.per_four_shared);
        assert_eq!(
            &report.global_shared.as_slice()[..32],
            report.rows[0].shared.as_slice()
        );
    }
}
