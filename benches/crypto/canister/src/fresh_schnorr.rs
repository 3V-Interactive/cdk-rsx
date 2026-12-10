//! Fresh standard BIP340 bytes and checked even-Y hints, entirely call-local.
use crate::{
    api::{FreshSchnorrItem, FreshSchnorrReport},
    driver::instructions,
};
use cdk_rsx_crypto_batch::{
    self as batch,
    msm::{Algorithm, ProjectivePoint, PublicMsmPoint, Term, Window},
    schnorr_hints,
};
use std::{hint::black_box, mem::size_of};

#[cfg(feature = "wasm-schnorr-msm-simd")]
#[path = "fresh_schnorr_simd.rs"]
mod simd;

fn algorithm(backend: u8) -> Algorithm {
    let window = |bits| Window::new(bits).expect("fixed supported window");
    match backend {
        1 => Algorithm::Pippenger(window(5)),
        2 => Algorithm::JacobianPippenger(window(6)),
        3 => Algorithm::JacobianPippenger(window(7)),
        4 => Algorithm::JacobianGlvPippenger(window(7)),
        _ => Algorithm::JacobianGlvPippenger(window(8)),
    }
}

fn item(row: &FreshSchnorrItem) -> batch::Item<'_> {
    batch::Item {
        public_key: &row.public_x,
        message: &row.message,
        signature: &row.signature,
    }
}

fn error(error: schnorr_hints::Error) -> (u8, Option<u16>) {
    match error {
        schnorr_hints::Error::PublicY(i) | schnorr_hints::Error::NonceY(i) => (1, Some(i as u16)),
        schnorr_hints::Error::Input(batch::Error::PublicKey(i) | batch::Error::Signature(i)) => {
            (2, Some(i as u16))
        }
        _ => (3, None),
    }
}

#[inline(never)]
fn single(row: &FreshSchnorrItem) -> Result<bool, u8> {
    match black_box(row.public_y.as_ref()) {
        Some(public_y) => schnorr_hints::verify_single(schnorr_hints::HintedItem {
            item: item(row),
            public_y,
            nonce_y: row.nonce_y.as_ref().map(|v| v.as_slice()),
        })
        .map_err(|e| error(e).0),
        None if row.nonce_y.is_some() => Err(1),
        None => cdk_rsx_crypto_secp256k1::schnorr_verify(
            black_box(&row.public_x),
            black_box(&row.message),
            black_box(&row.signature),
        )
        .map_err(|_| 2),
    }
}

#[cfg(feature = "wasm-schnorr-msm-simd")]
#[inline(never)]
fn independent_simd_singles(items: &[FreshSchnorrItem], report: &mut FreshSchnorrReport) {
    // This separate frame is entered only for a complete hinted cohort.
    let mut workspace = schnorr_hints::IndependentSimdWorkspace::default();
    report.workspace_bytes += workspace.storage_bytes() as u64;
    let hinted: Vec<_> = items
        .iter()
        .map(|row| schnorr_hints::HintedItem {
            item: item(row),
            public_y: row.public_y.as_ref().expect("checked hint presence"),
            nonce_y: row.nonce_y.as_ref().map(|value| value.as_slice()),
        })
        .collect();
    let mut results = vec![Ok(false); items.len()];
    schnorr_hints::verify_independent(black_box(&hinted), black_box(&mut workspace), &mut results)
        .expect("outer admission checked1..500 records and exact output capacity");
    for (index, result) in results.into_iter().enumerate() {
        match black_box(result) {
            Ok(valid) => {
                report.verified[index] = valid;
                report.item_errors[index] = 0;
            }
            Err(cause) => {
                report.verified[index] = false;
                report.item_errors[index] = error(cause).0;
            }
        }
    }
    report.individual_checks += items.len() as u16;
}

#[cfg(feature = "wasm-schnorr-msm-simd")]
#[inline(never)]
fn independent_chunk16_singles(items: &[FreshSchnorrItem], report: &mut FreshSchnorrReport) {
    // This separate frame is entered only for a complete hinted cohort.
    let mut workspace = schnorr_hints::IndependentChunkWorkspace::default();
    report.workspace_bytes += workspace.storage_bytes() as u64;
    let hinted: Vec<_> = items
        .iter()
        .map(|row| schnorr_hints::HintedItem {
            item: item(row),
            public_y: row.public_y.as_ref().expect("checked hint presence"),
            nonce_y: row.nonce_y.as_ref().map(|value| value.as_slice()),
        })
        .collect();
    let mut results = vec![Ok(false); items.len()];
    schnorr_hints::verify_independent_chunk16(
        black_box(&hinted),
        black_box(&mut workspace),
        &mut results,
    )
    .expect("outer admission checked1..500 records and exact output capacity");
    for (index, result) in results.into_iter().enumerate() {
        match black_box(result) {
            Ok(valid) => {
                report.verified[index] = valid;
                report.item_errors[index] = 0;
            }
            Err(cause) => {
                report.verified[index] = false;
                report.item_errors[index] = error(cause).0;
            }
        }
    }
    report.individual_checks += items.len() as u16;
}

fn singles(items: &[FreshSchnorrItem], report: &mut FreshSchnorrReport) {
    #[cfg(feature = "wasm-schnorr-msm-simd")]
    if items.len() >= 16
        && items
            .iter()
            .all(|row| row.public_y.is_some() && row.nonce_y.is_some())
    {
        independent_chunk16_singles(items, report);
        return;
    }
    #[cfg(feature = "wasm-schnorr-msm-simd")]
    if items.len() >= 4
        && items
            .iter()
            .all(|row| row.public_y.is_some() && row.nonce_y.is_some())
    {
        independent_simd_singles(items, report);
        return;
    }
    for (i, row) in items.iter().enumerate() {
        match black_box(single(black_box(row))) {
            Ok(verdict) => {
                report.verified[i] = verdict;
                report.item_errors[i] = 0;
            }
            Err(error) => {
                report.verified[i] = false;
                report.item_errors[i] = error;
            }
        }
        report.individual_checks += 1;
    }
}

#[inline(never)]
fn aggregate(items: &[FreshSchnorrItem], backend: u8, report: &mut FreshSchnorrReport) {
    let algorithm = black_box(algorithm(backend));
    let count = 2 * items.len() + 1;
    let mut terms = vec![Term::ZERO; count];
    let mut encodings = vec![[0; batch::msm::ENCODING_BYTES]; algorithm.encodings(count)];
    let mut buckets = vec![
        ProjectivePoint::IDENTITY;
        if algorithm.uses_jacobian() {
            0
        } else {
            algorithm.buckets()
        }
    ];
    let mut jacobian = vec![
        PublicMsmPoint::IDENTITY;
        if algorithm.uses_jacobian() {
            algorithm.buckets()
        } else {
            0
        }
    ];
    report.workspace_terms = count as u16;
    report.workspace_encodings = encodings.len() as u16;
    report.workspace_buckets = algorithm.buckets() as u16;
    report.workspace_bytes = (terms.len() * size_of::<Term>()
        + encodings.len() * size_of::<batch::msm::EncodedScalar>()
        + buckets.len() * size_of::<ProjectivePoint>()
        + jacobian.len() * size_of::<PublicMsmPoint>()) as u64;
    let mut workspace = batch::Workspace {
        terms: &mut terms,
        msm: batch::msm::Workspace {
            encodings: &mut encodings,
            buckets: &mut buckets,
            jacobian_buckets: &mut jacobian,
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
            black_box(schnorr_hints::verify_batch(
                black_box(&hinted),
                &mut workspace,
                algorithm,
            ))
            .map_err(error)
        }
    } else {
        let raw = items.iter().map(item).collect::<Vec<_>>();
        black_box(batch::verify_bip340_batch(
            black_box(&raw),
            &mut workspace,
            algorithm,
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
    // Descriptors, terms, scalar encodings and both bucket vectors all drop
    // before the outer counter ends, including on failed aggregate/fallback.
}

pub(crate) fn verify(items: &[FreshSchnorrItem], backend: u8, control: bool) -> FreshSchnorrReport {
    let mut report = FreshSchnorrReport {
        ok: false,
        error: String::new(),
        control,
        backend,
        logical_operations: 0,
        verified: Vec::new(),
        item_errors: Vec::new(),
        aggregate_attempts: 0,
        aggregate_accepted: None,
        aggregate_error_code: 0,
        aggregate_error_index: None,
        individual_checks: 0,
        fallback_used: false,
        supplied_public_hints: 0,
        supplied_nonce_hints: 0,
        prior_call_preparation: false,
        workspace_terms: 0,
        workspace_encodings: 0,
        workspace_buckets: 0,
        workspace_bytes: 0,
        body_instructions: 0,
    };
    let start = instructions();
    let last_backend = if cfg!(feature = "wasm-schnorr-msm-simd") {
        8
    } else {
        5
    };
    if items.is_empty() || items.len() > 500 || backend > last_backend {
        report.error = "fresh Schnorr requires1..500 records and a supported backend".into();
        report.body_instructions = instructions() - start;
        return report;
    }
    report.verified = vec![false; items.len()];
    report.item_errors = vec![0; items.len()];
    for row in items {
        report.supplied_public_hints += u16::from(row.public_y.is_some());
        report.supplied_nonce_hints += u16::from(row.nonce_y.is_some());
    }
    if control {
        for (i, row) in items.iter().enumerate() {
            black_box(row);
            report.verified[i] = black_box(false);
            report.item_errors[i] = black_box(0);
        }
    } else if backend == 0 {
        singles(black_box(items), &mut report);
    } else {
        #[cfg(feature = "wasm-schnorr-msm-simd")]
        if backend >= 6 {
            simd::aggregate(black_box(items), backend, &mut report);
        } else {
            aggregate(black_box(items), backend, &mut report);
        }
        #[cfg(not(feature = "wasm-schnorr-msm-simd"))]
        aggregate(black_box(items), backend, &mut report);
    }
    report.body_instructions = instructions() - start;
    report.logical_operations = items.len() as u16;
    report.ok = true;
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hex(text: &str) -> Vec<u8> {
        text.as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }
    fn fixture_rows() -> Vec<FreshSchnorrItem> {
        include_str!("../../../../cdk-rsx/crates/crypto/batch/tests/vectors/bip340.csv")
            .lines()
            .skip(1)
            .take(3)
            .map(|line| {
                let fields = line.split(',').collect::<Vec<_>>();
                let signature = hex(fields[5]);
                let public = hex(fields[2]);
                FreshSchnorrItem {
                    public_x: public.clone().try_into().unwrap(),
                    message: hex(fields[4]).try_into().unwrap(),
                    public_y: schnorr_hints::derive_even_y(&public),
                    nonce_y: schnorr_hints::derive_even_y(&signature[..32]),
                    signature,
                }
            })
            .collect()
    }
    #[test]
    fn schnorr_wire_all_backends_and_hint_modes_use_fresh_inputs() {
        for backend in 0..=5 {
            for mode in 0..=2 {
                let mut rows = fixture_rows();
                if mode == 0 {
                    for row in &mut rows {
                        row.public_y = None;
                    }
                }
                if mode < 2 {
                    for row in &mut rows {
                        row.nonce_y = None;
                    }
                }
                for _ in 0..2 {
                    let r = verify(&rows, backend, false);
                    assert!(r.ok && r.verified.iter().all(|v| *v));
                    assert_eq!(r.individual_checks, if backend == 0 { 3 } else { 0 });
                    assert_eq!(r.aggregate_attempts, if backend == 0 { 0 } else { 1 });
                    assert!(!r.fallback_used && !r.prior_call_preparation);
                }
                let control = verify(&rows, backend, true);
                assert!(!control.verified.iter().any(|v| *v));
                assert_eq!(control.individual_checks, 0);
                assert_eq!(control.workspace_bytes, 0);
            }
        }
    }
    #[test]
    fn schnorr_wire100_people_and_bad_hints_preserve_all_row_verdicts() {
        let mut rows = (1u16..=100)
            .map(|i| {
                let mut secret = [0; 32];
                secret[30..].copy_from_slice(&i.to_be_bytes());
                let mut message = [0; 32];
                message[30..].copy_from_slice(&i.to_be_bytes());
                let key = cdk_rsx_crypto_secp256k1::SchnorrSigningKey::from_bytes(&secret).unwrap();
                let signature = key.sign(&message, &[9; 32]).unwrap().to_vec();
                let public_x = key.public_key();
                FreshSchnorrItem {
                    public_x,
                    message,
                    public_y: schnorr_hints::derive_even_y(&public_x),
                    nonce_y: schnorr_hints::derive_even_y(&signature[..32]),
                    signature,
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(
            rows.iter()
                .map(|r| r.public_x)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            100
        );
        let r = verify(&rows, 5, false);
        assert!(r.verified.iter().all(|v| *v));
        assert_eq!(r.workspace_terms, 201);
        assert_eq!(r.aggregate_accepted, Some(true));
        rows[37].public_y = Some([0; 32]);
        rows[98].signature[32..].copy_from_slice(&hex(
            "fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141",
        ));
        rows[99].message[0] ^= 1;
        let r = verify(&rows, 5, false);
        assert!(r.fallback_used);
        assert_eq!(r.individual_checks, 100);
        assert_eq!(r.aggregate_error_code, 1);
        assert_eq!(r.aggregate_error_index, Some(37));
        assert_eq!(r.item_errors[37], 1);
        assert_eq!(r.item_errors[98], 2);
        assert_eq!(r.item_errors[99], 0);
        assert_eq!(r.verified.iter().filter(|v| **v).count(), 97);
        rows[37] = fixture_rows()[0].clone();
        rows[37].public_y = None;
        rows[37].nonce_y = Some([0; 32]);
        let r = verify(&rows, 5, false);
        assert_eq!(r.individual_checks, 100);
        assert_eq!(r.item_errors[37], 1);
    }
    #[test]
    fn schnorr_wire500_full_width_records_fit_exact_visitor_budget() {
        use cdk_rsx::wire::{self, Error, LimitKind, Limits};

        let request = (
            vec![
                FreshSchnorrItem {
                    public_x: [255; 32],
                    message: [255; 32],
                    signature: vec![255; 64],
                    public_y: Some([255; 32]),
                    nonce_y: Some([255; 32])
                };
                500
            ],
            255u8,
            true,
        );
        // The standalone producer shares its budget across sizing and writing.
        let producer = Limits {
            allocation: crate::SCHNORR_REQUEST.bytes + 16 * (500 * 1732 + 148),
            nodes: 8 * (500 * 200 + 6),
            ..crate::SCHNORR_REQUEST
        };
        assert_eq!(
            wire::encode(&request, Limits { nodes: producer.nodes - 1, ..producer }),
            Err(Error::Limit(LimitKind::Nodes))
        );
        assert_eq!(
            wire::encode(&request, Limits { allocation: producer.allocation - 1, ..producer }),
            Err(Error::Limit(LimitKind::Allocation))
        );
        let bytes = wire::encode(&request, producer).unwrap();
        assert_eq!(bytes.len(), 97505);
        // Decoding has a smaller exact traversal allowance than encoding.
        // Retain its independent boundary instead of testing encoder slack.
        let decode_allocation = crate::SCHNORR_REQUEST.bytes + 8 * (500 * 1076 + 196);
        let less_allocation = cdk_rsx::wire::Limits {
            allocation: decode_allocation - 1,
            ..crate::SCHNORR_REQUEST
        };
        assert!(matches!(
            wire::decode::<(Vec<FreshSchnorrItem>, u8, bool)>(&bytes, less_allocation),
            Err(Error::Limit(LimitKind::Allocation))
        ));
        let exact_decode = cdk_rsx::wire::Limits {
            allocation: decode_allocation,
            ..crate::SCHNORR_REQUEST
        };
        let (exact, _, _): (Vec<FreshSchnorrItem>, u8, bool) =
            cdk_rsx::wire::decode(&bytes, exact_decode).unwrap();
        assert_eq!(exact.len(), 500);
        let (decoded, _, _): (Vec<FreshSchnorrItem>, u8, bool) =
            cdk_rsx::wire::decode(&bytes, crate::SCHNORR_REQUEST).unwrap();
        assert_eq!(decoded.len(), 500);
        let mut reply = verify(&[], 0, true);
        reply.verified = vec![true; 500];
        reply.item_errors = vec![255; 500];
        reply.workspace_bytes = u64::MAX;
        reply.body_instructions = u64::MAX;
        let encoded = cdk_rsx::wire::encode(&reply, crate::BULK_RESPONSE).unwrap();
        let decoded: FreshSchnorrReport =
            cdk_rsx::wire::decode(&encoded, crate::BULK_RESPONSE).unwrap();
        assert_eq!(decoded.verified.len(), 500);
        assert_eq!(decoded.item_errors.len(), 500);
    }
}
