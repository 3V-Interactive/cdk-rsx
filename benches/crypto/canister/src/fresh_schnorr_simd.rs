//! Feature-gated SIMD128 curve/MSM comparison on the existing incoming Wire
//! contract. All parsing, coordinate/GLV scratch, lane packing and destruction
//! occur within the parent body counter. Failed aggregates recheck every row.

#[cfg(all(target_family = "wasm", not(target_feature = "simd128")))]
compile_error!("wasm-schnorr-msm-simd requires the existing Wasm SIMD128 target feature");

use super::{
    FreshSchnorrItem, FreshSchnorrReport, batch, black_box, error, item, schnorr_hints, singles,
};
use batch::{
    msm::{Term, Window},
    simd_msm::{self, Config, PublicSimdAffine, PublicSimdPoint},
};
use std::mem::size_of;

fn config(backend: u8) -> Config {
    let (bits, glv) = match backend {
        6 => (7, true),
        7 => (8, true),
        _ => (6, false),
    };
    Config {
        window: Window::new(bits).expect("fixed supported window"),
        glv,
    }
}

pub(super) fn aggregate(items: &[FreshSchnorrItem], backend: u8, report: &mut FreshSchnorrReport) {
    let config = black_box(config(backend));
    let count = 2 * items.len() + 1;
    let slots = config.encodings(count);
    let mut terms = vec![Term::ZERO; count];
    let mut encodings = vec![[0; batch::msm::ENCODING_BYTES]; slots];
    let mut affine = vec![PublicSimdAffine::IDENTITY; slots];
    let mut buckets = vec![PublicSimdPoint::IDENTITY; config.buckets()];
    report.workspace_terms = count as u16;
    report.workspace_encodings = slots as u16;
    report.workspace_buckets = config.buckets() as u16;
    report.workspace_bytes = (terms.len() * size_of::<Term>()
        + encodings.len() * size_of::<batch::msm::EncodedScalar>()
        + affine.len() * size_of::<PublicSimdAffine>()
        + buckets.len() * size_of::<PublicSimdPoint>()) as u64;
    let mut workspace = simd_msm::BatchWorkspace {
        terms: &mut terms,
        msm: simd_msm::Workspace {
            encodings: &mut encodings,
            affine: &mut affine,
            buckets: &mut buckets,
        },
    };
    let any_hint = items
        .iter()
        .any(|row| row.public_y.is_some() || row.nonce_y.is_some());
    let answer = if any_hint {
        if let Some(index) = items.iter().position(|row| row.public_y.is_none()) {
            Err((1, Some(index as u16)))
        } else {
            let hinted = items
                .iter()
                .map(|row| schnorr_hints::HintedItem {
                    item: item(row),
                    public_y: row.public_y.as_ref().expect("checked every P hint"),
                    nonce_y: row.nonce_y.as_ref().map(|v| v.as_slice()),
                })
                .collect::<Vec<_>>();
            black_box(simd_msm::verify_hinted_batch(
                black_box(&hinted),
                &mut workspace,
                config,
            ))
            .map_err(error)
        }
    } else {
        let raw = items.iter().map(item).collect::<Vec<_>>();
        black_box(simd_msm::verify_bip340_batch(
            black_box(&raw),
            &mut workspace,
            config,
        ))
        .map_err(|e| error(schnorr_hints::Error::Input(e)))
    };
    report.aggregate_attempts = 1;
    report.aggregate_accepted = Some(matches!(answer, Ok(true)));
    match answer {
        Ok(true) => report.verified.fill(true),
        Ok(false) => {
            report.fallback_used = true;
            singles(items, report);
        }
        Err((code, index)) => {
            report.aggregate_error_code = code;
            report.aggregate_error_index = index;
            report.fallback_used = true;
            singles(items, report);
        }
    }
    // Every descriptor, prepared coordinate, GLV image and vector backing drops
    // before the outer parent counter ends, including failed-batch fallback.
}

#[cfg(test)]
mod tests {
    use super::super::verify;
    use super::*;
    fn rows() -> Vec<FreshSchnorrItem> {
        (1u32..=100)
            .map(|i| {
                let mut secret = [0; 32];
                secret[28..].copy_from_slice(&i.to_be_bytes());
                let message = cdk_rsx_crypto_secp256k1::sha256(&i.to_le_bytes());
                let key = cdk_rsx_crypto_secp256k1::SchnorrSigningKey::from_bytes(&secret).unwrap();
                let signature = key.sign(&message, &[19; 32]).unwrap().to_vec();
                let public_x = key.public_key();
                FreshSchnorrItem {
                    public_x,
                    message,
                    public_y: schnorr_hints::derive_even_y(&public_x),
                    nonce_y: schnorr_hints::derive_even_y(&signature[..32]),
                    signature,
                }
            })
            .collect()
    }
    #[test]
    fn simd_wire100_distinct_incoming_people_and_every_hint_mode_match_scalar() {
        let source = rows();
        assert_eq!(
            source
                .iter()
                .map(|r| r.public_x)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            100
        );
        for mode in 0..3 {
            let mut rows = source.clone();
            for row in &mut rows {
                if mode == 0 {
                    row.public_y = None;
                }
                if mode < 2 {
                    row.nonce_y = None;
                }
            }
            let expected = verify(&rows, 4, false);
            for backend in 6..=8 {
                let actual = verify(&rows, backend, false);
                assert!(actual.ok && !actual.prior_call_preparation && !actual.fallback_used);
                assert_eq!(actual.verified, expected.verified);
                assert_eq!(actual.item_errors, expected.item_errors);
                assert_eq!(actual.logical_operations, 100);
                assert_eq!(actual.individual_checks, 0);
                assert_eq!(actual.aggregate_attempts, 1);
                assert_eq!(actual.aggregate_accepted, Some(true));
                assert_eq!(actual.workspace_terms, 201);
                assert!(actual.workspace_bytes > expected.workspace_bytes);
                let control = verify(&rows, backend, true);
                assert!(control.ok && control.control && control.workspace_bytes == 0);
                assert_eq!(control.logical_operations, 100);
            }
        }
    }
    #[test]
    fn simd_wire_invalid_mixed_and_malformed_hints_always_recheck_all100() {
        let source = rows();
        for backend in 6..=8 {
            for mixed in [false, true] {
                let mut rows = source.clone();
                for (i, row) in rows.iter_mut().enumerate() {
                    if !mixed || i % 2 != 0 {
                        row.message[0] ^= 1;
                    }
                }
                let report = verify(&rows, backend, false);
                assert!(report.ok && report.fallback_used);
                assert_eq!(report.individual_checks, 100);
                for (i, valid) in report.verified.iter().enumerate() {
                    assert_eq!(*valid, mixed && i % 2 == 0);
                }
                assert_eq!(report.item_errors, vec![0; 100]);
            }
            let mut rows = source.clone();
            rows[37].public_y = Some([0; 32]);
            rows[98].signature[32..].fill(255);
            rows[99].message[0] ^= 1;
            let report = verify(&rows, backend, false);
            assert_eq!(report.aggregate_error_code, 1);
            assert_eq!(report.aggregate_error_index, Some(37));
            assert_eq!(report.individual_checks, 100);
            assert_eq!(report.item_errors[37], 1);
            assert_eq!(report.item_errors[98], 2);
            assert_eq!(report.verified.iter().filter(|v| **v).count(), 97);
        }
    }
}
