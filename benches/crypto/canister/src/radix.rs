//! Stateless query filtering/proof production and fresh update verification.
//! This fixture owns no root, prepared keys, retained inputs or reply cache.
#[cfg(feature = "wasm-schnorr-msm-simd")]
pub(crate) mod packed;
use crate::{
    api::{FreshSchnorrItem, RadixQueryReport, RadixVerifyReport},
    driver::instructions,
};
use cdk_rsx::wire::bytes::ByteBuf;

#[cfg(feature = "wasm-schnorr-msm-simd")]
use {
    cdk_rsx_crypto_batch::{
        self as batch,
        msm::{Term, Window},
        radix_certificate::{self, Params, RadixWorkspace},
        schnorr_hints,
        simd_msm::{self, PublicSimdAffine, PublicSimdPoint},
    },
    std::{hint::black_box, mem::size_of},
};

const MAX_QUERY_RECORDS: usize = 105;
const MAX_UPDATE_RECORDS: usize = 100;

#[cfg(feature = "wasm-schnorr-msm-simd")]
fn parameters(
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
) -> Result<(Params, Window), String> {
    if !(2..=8).contains(&window_bits) {
        return Err("radix window must be in 2..8".into());
    }
    let params = Params::new(digit_bits, challenge_bits).map_err(|error| format!("{error:?}"))?;
    let window = Window::new(window_bits).map_err(|error| format!("{error:?}"))?;
    Ok((params, window))
}

#[cfg(feature = "wasm-schnorr-msm-simd")]
fn hinted(items: &[FreshSchnorrItem]) -> Vec<schnorr_hints::HintedItem<'_>> {
    items
        .iter()
        .map(|row| schnorr_hints::HintedItem {
            item: batch::Item {
                public_key: &row.public_x,
                message: &row.message,
                signature: &row.signature,
            },
            public_y: row.public_y.as_ref().expect("admitted P hint"),
            nonce_y: row.nonce_y.as_ref().map(|value| value.as_slice()),
        })
        .collect()
}

#[cfg(feature = "wasm-schnorr-msm-simd")]
fn item_error(error: schnorr_hints::Error) -> u8 {
    match error {
        schnorr_hints::Error::PublicY(_) | schnorr_hints::Error::NonceY(_) => 1,
        _ => 2,
    }
}

#[cfg(feature = "wasm-schnorr-msm-simd")]
#[inline(never)]
fn filter(items: &[FreshSchnorrItem], report: &mut RadixQueryReport) {
    // The same exact independent SIMD implementation serves backend0. Every
    // incoming row receives a verdict, including expensive false equations.
    let mut scratch = schnorr_hints::IndependentChunkWorkspace::default();
    report.filter_workspace_bytes = scratch.storage_bytes() as u64;
    let descriptors = hinted(items);
    let mut results = vec![Ok(false); items.len()];
    schnorr_hints::verify_independent_chunk16(
        black_box(&descriptors),
        black_box(&mut scratch),
        &mut results,
    )
    .expect("bounded fresh cohort and exact output length");
    report.accepted.reserve(items.len());
    report.rejected_indices.reserve(items.len());
    report.item_errors.reserve(items.len());
    for (index, result) in results.into_iter().enumerate() {
        report.individual_checks += 1;
        let (valid, error) = match black_box(result) {
            Ok(valid) => (valid, 0),
            Err(error) => (false, item_error(error)),
        };
        report.item_errors.push(error);
        if valid {
            report.accepted.push(items[index].clone());
        } else {
            report.rejected_indices.push(index as u16);
        }
    }
    // Decoded inputs remain borrowed; descriptors, results and independent
    // scratch retire before the filter counter and proof phase begin.
}

#[cfg(feature = "wasm-schnorr-msm-simd")]
#[derive(Clone, Copy)]
struct Storage {
    terms: u16,
    checks: u16,
    encodings: u16,
    affines: u16,
    buckets: u16,
    bytes: u64,
}

#[cfg(feature = "wasm-schnorr-msm-simd")]
#[inline(never)]
fn with_workspace<T>(
    count: usize,
    params: Params,
    window: Window,
    prover_mode: u8,
    run: impl FnOnce(&mut RadixWorkspace<'_>) -> T,
) -> (T, Storage) {
    let original_count = 2 * count + 1;
    let check_count = original_count + params.columns();
    let scratch_count = if prover_mode == 1 {
        check_count.max(4 * original_count)
    } else {
        check_count
    };
    let bucket_count = (1usize << (window.bits() - 1)) * if prover_mode > 0 { 4 } else { 1 };
    let mut terms = vec![Term::ZERO; original_count];
    let mut checks = vec![Term::ZERO; check_count];
    // The bounded checker uses one encoding per term, without GLV expansion.
    // The same backing is sufficient for each small-digit prover column.
    let mut encodings = vec![[0; batch::msm::ENCODING_BYTES]; scratch_count];
    let mut affine = vec![PublicSimdAffine::IDENTITY; scratch_count];
    let mut buckets = vec![PublicSimdPoint::IDENTITY; bucket_count];
    let storage = Storage {
        terms: original_count as u16,
        checks: check_count as u16,
        encodings: scratch_count as u16,
        affines: scratch_count as u16,
        buckets: bucket_count as u16,
        bytes: (terms.len() * size_of::<Term>()
            + checks.len() * size_of::<Term>()
            + encodings.len() * size_of::<batch::msm::EncodedScalar>()
            + affine.len() * size_of::<PublicSimdAffine>()
            + buckets.len() * size_of::<PublicSimdPoint>()) as u64,
    };
    let mut workspace = RadixWorkspace {
        terms: &mut terms,
        checks: &mut checks,
        msm: simd_msm::Workspace {
            encodings: &mut encodings,
            affine: &mut affine,
            buckets: &mut buckets,
        },
    };
    let result = run(black_box(&mut workspace));
    (result, storage)
    // All vectors drop inside the surrounding body/phase counters.
}

fn query_impl(
    items: &[FreshSchnorrItem],
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
    filter_only: bool,
    prover_mode: u8,
    fast: bool,
) -> RadixQueryReport {
    let start = instructions();
    let mut report = RadixQueryReport {
        ok: false,
        error: String::new(),
        filter_only,
        prover_mode,
        digit_bits,
        challenge_bits,
        window_bits,
        columns: 0,
        coefficient_bits: 0,
        logical_operations: items.len() as u16,
        individual_checks: 0,
        aggregate_attempts: 0,
        accepted: Vec::new(),
        rejected_indices: Vec::new(),
        item_errors: Vec::new(),
        proof: ByteBuf::new(),
        proof_generated: false,
        proof_bytes: 0,
        prior_call_preparation: false,
        filter_workspace_bytes: 0,
        workspace_terms: 0,
        workspace_checks: 0,
        workspace_encodings: 0,
        workspace_affines: 0,
        workspace_buckets: 0,
        workspace_bytes: 0,
        filter_instructions: 0,
        proof_instructions: 0,
        body_instructions: 0,
    };
    if prover_mode > if fast { 2 } else { 1 } {
        report.error = if fast {
            "radix prover mode must be in 0..2"
        } else {
            "radix prover mode must be 0 or 1"
        }
        .into();
    } else if items.is_empty() || items.len() > MAX_QUERY_RECORDS {
        report.error = "radix query requires 1..105 fresh records".into();
    } else if items
        .iter()
        .any(|row| row.public_y.is_none() || row.nonce_y.is_none())
    {
        report.error = "radix query requires both P/R coordinate hints on every record".into();
    } else {
        #[cfg(feature = "wasm-schnorr-msm-simd")]
        match parameters(digit_bits, challenge_bits, window_bits) {
            Err(error) => report.error = error,
            Ok((params, window)) => {
                report.columns = params.columns() as u16;
                report.coefficient_bits = params.coefficient_bits() as u16;
                let filter_start = instructions();
                filter(black_box(items), &mut report);
                report.filter_instructions = instructions() - filter_start;
                if filter_only {
                    report.ok = true;
                } else if report.accepted.is_empty() || report.accepted.len() > MAX_UPDATE_RECORDS {
                    report.error = "radix proof requires 1..100 accepted records".into();
                } else {
                    let proof_start = instructions();
                    let descriptors = hinted(&report.accepted);
                    let extended = fast && prover_mode == 2;
                    let bytes = if extended {
                        radix_certificate::checkpoints::proof_bytes(params)
                    } else {
                        params.proof_bytes()
                    };
                    let mut proof = vec![0; bytes];
                    let (result, storage) = with_workspace(
                        report.accepted.len(),
                        params,
                        window,
                        u8::from(prover_mode > 0),
                        |workspace| {
                            if extended {
                                return radix_certificate::checkpoints::prove_grouped(
                                    black_box(&descriptors),
                                    params,
                                    &mut proof,
                                    workspace,
                                    window,
                                );
                            }
                            if prover_mode > 0 {
                                let prove = if fast {
                                    radix_certificate::prove_grouped
                                } else {
                                    radix_certificate::prove
                                };
                                prove(
                                    black_box(&descriptors),
                                    params,
                                    &mut proof,
                                    workspace,
                                    window,
                                )
                            } else {
                                radix_certificate::prove_reference_columns(
                                    black_box(&descriptors),
                                    params,
                                    &mut proof,
                                    workspace,
                                    window,
                                )
                            }
                        },
                    );
                    drop(descriptors);
                    report.workspace_terms = storage.terms;
                    report.workspace_checks = storage.checks;
                    report.workspace_encodings = storage.encodings;
                    report.workspace_affines = storage.affines;
                    report.workspace_buckets = storage.buckets;
                    report.workspace_bytes = storage.bytes;
                    match result {
                        Ok(()) => {
                            report.proof_bytes = proof.len() as u32;
                            report.proof = ByteBuf::from(proof);
                            report.proof_generated = true;
                            report.ok = true;
                        }
                        Err(error) => report.error = format!("{error:?}"),
                    }
                    report.proof_instructions = instructions() - proof_start;
                }
            }
        }
        #[cfg(not(feature = "wasm-schnorr-msm-simd"))]
        {
            report.error = "radix fixture requires wasm-schnorr-msm-simd".into();
        }
    }
    report.body_instructions = instructions() - start;
    report
}

fn verify_impl(
    items: &[FreshSchnorrItem],
    proof: &[u8],
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
    fast: bool,
) -> RadixVerifyReport {
    let start = instructions();
    let mut report = RadixVerifyReport {
        ok: false,
        error: String::new(),
        verified: false,
        digit_bits,
        challenge_bits,
        window_bits,
        columns: 0,
        coefficient_bits: 0,
        logical_operations: items.len() as u16,
        proof_bytes: proof.len() as u32,
        certificate_attempts: 0,
        individual_checks: 0,
        prior_call_preparation: false,
        workspace_terms: 0,
        workspace_checks: 0,
        workspace_encodings: 0,
        workspace_affines: 0,
        workspace_buckets: 0,
        workspace_bytes: 0,
        body_instructions: 0,
    };
    if items.is_empty() || items.len() > MAX_UPDATE_RECORDS {
        report.error = "radix update requires 1..100 fresh records".into();
    } else if items
        .iter()
        .any(|row| row.public_y.is_none() || row.nonce_y.is_none())
    {
        report.error = "radix update requires both P/R coordinate hints on every record".into();
    } else {
        #[cfg(feature = "wasm-schnorr-msm-simd")]
        match parameters(digit_bits, challenge_bits, window_bits) {
            Err(error) => report.error = error,
            Ok((params, window)) => {
                report.columns = params.columns() as u16;
                report.coefficient_bits = params.coefficient_bits() as u16;
                let descriptors = hinted(items);
                report.certificate_attempts = 1;
                let (result, storage) =
                    with_workspace(items.len(), params, window, 0, |workspace| {
                        let verify = if fast
                            && proof.len() == radix_certificate::checkpoints::proof_bytes(params)
                        {
                            radix_certificate::checkpoints::verify
                        } else if fast {
                            radix_certificate::verify_grouped
                        } else {
                            radix_certificate::verify
                        };
                        verify(
                            black_box(&descriptors),
                            params,
                            black_box(proof),
                            workspace,
                            window,
                        )
                    });
                drop(descriptors);
                report.workspace_terms = storage.terms;
                report.workspace_checks = storage.checks;
                report.workspace_encodings = storage.encodings;
                report.workspace_affines = storage.affines;
                report.workspace_buckets = storage.buckets;
                report.workspace_bytes = storage.bytes;
                match result {
                    Ok(verified) => {
                        report.ok = true;
                        report.verified = verified;
                    }
                    Err(error) => report.error = format!("{error:?}"),
                }
            }
        }
        #[cfg(not(feature = "wasm-schnorr-msm-simd"))]
        {
            report.error = "radix fixture requires wasm-schnorr-msm-simd".into();
        }
    }
    report.body_instructions = instructions() - start;
    report
}

pub(crate) fn query(
    items: &[FreshSchnorrItem],
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
    filter_only: bool,
    prover_mode: u8,
) -> RadixQueryReport {
    query_impl(
        items,
        digit_bits,
        challenge_bits,
        window_bits,
        filter_only,
        prover_mode,
        false,
    )
}
pub(crate) fn fast_query(
    items: &[FreshSchnorrItem],
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
    filter_only: bool,
    prover_mode: u8,
) -> RadixQueryReport {
    query_impl(
        items,
        digit_bits,
        challenge_bits,
        window_bits,
        filter_only,
        prover_mode,
        true,
    )
}
pub(crate) fn verify(
    items: &[FreshSchnorrItem],
    proof: &[u8],
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
) -> RadixVerifyReport {
    verify_impl(items, proof, digit_bits, challenge_bits, window_bits, false)
}
pub(crate) fn fast_verify(
    items: &[FreshSchnorrItem],
    proof: &[u8],
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
) -> RadixVerifyReport {
    verify_impl(items, proof, digit_bits, challenge_bits, window_bits, true)
}

#[cfg(all(test, feature = "wasm-schnorr-msm-simd"))]
mod tests {
    use super::*;

    fn rows(count: usize) -> Vec<FreshSchnorrItem> {
        (1..=count)
            .map(|i| {
                let mut secret = [0; 32];
                secret[28..].copy_from_slice(&(i as u32).to_be_bytes());
                let message = cdk_rsx_crypto_secp256k1::sha256(&(i as u32).to_le_bytes());
                let key = cdk_rsx_crypto_secp256k1::SchnorrSigningKey::from_bytes(&secret).unwrap();
                let signature = key.sign(&message, &[37; 32]).unwrap().to_vec();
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
    fn actual_query105_filters_five_false_equations_and_update_rechecks_full100() {
        let mut source = rows(105);
        for row in &mut source[100..] {
            row.message[0] ^= 1;
        }
        let report = query(&source, 16, 128, 7, false, 0);
        assert!(report.ok, "{}", report.error);
        assert_eq!(report.individual_checks, 105);
        assert_eq!(report.aggregate_attempts, 0);
        assert_eq!(report.accepted.len(), 100);
        assert_eq!(report.rejected_indices, vec![100, 101, 102, 103, 104]);
        assert_eq!(report.item_errors, vec![0; 105]);
        assert_eq!(report.workspace_terms, 201);
        assert_eq!(report.workspace_checks, 217);
        assert_eq!(report.proof_bytes, 1026);
        assert!(report.proof_generated && !report.prior_call_preparation);
        let checked = verify(&report.accepted, &report.proof, 16, 128, 7);
        assert!(checked.ok && checked.verified, "{}", checked.error);
        assert_eq!(checked.logical_operations, 100);
        assert_eq!(checked.individual_checks, 0);
        assert_eq!(checked.certificate_attempts, 1);
        let filtered = query(&source, 16, 128, 7, true, 0);
        assert!(filtered.ok && filtered.filter_only && !filtered.proof_generated);
        assert_eq!(filtered.individual_checks, 105);
        assert_eq!(filtered.rejected_indices, report.rejected_indices);
        assert_eq!(filtered.accepted.len(), 100);
        assert!(filtered.proof.is_empty());
        assert_eq!(filtered.workspace_bytes, 0);
        let mut changed = report.accepted.clone();
        changed[37].message[0] ^= 1;
        let changed_result = verify(&changed, &report.proof, 16, 128, 7);
        assert!(!changed_result.verified);
        let mut proof = report.proof.to_vec();
        proof[0] ^= 1;
        assert!(!verify(&report.accepted, &proof, 16, 128, 7).verified);
        assert!(!verify(&report.accepted, &proof[..proof.len() - 1], 16, 128, 7).verified);
    }

    #[test]
    fn all_query_producers_return_identical_proofs_with_independent_update_window() {
        let source = rows(5);
        let reference = query(&source, 16, 128, 7, false, 0);
        assert!(reference.ok, "{}", reference.error);
        for mode in 0..=1 {
            for window in 2..=8 {
                let report = query(&source, 16, 128, window, false, mode);
                assert!(report.ok, "mode{mode}/window{window}: {}", report.error);
                assert_eq!(report.individual_checks, 5);
                assert_eq!(report.proof, reference.proof);
                let originals = 11;
                let checks = originals + 16;
                assert_eq!(
                    report.workspace_encodings,
                    if mode == 1 { 4 * originals } else { checks }
                );
                assert_eq!(
                    report.workspace_affines,
                    if mode == 1 { 4 * originals } else { checks }
                );
                let checked = verify(&report.accepted, &report.proof, 16, 128, 7);
                assert!(checked.ok && checked.verified, "{}", checked.error);
                assert_eq!(checked.workspace_affines, checks);
            }
        }
        assert!(!query(&source, 16, 128, 7, false, 2).ok);
    }

    #[test]
    fn wire_limits_admit_full105_query_rows_and_largest_certificate() {
        let items = vec![
            FreshSchnorrItem {
                public_x: [255; 32],
                message: [255; 32],
                signature: vec![255; 64],
                public_y: Some([255; 32]),
                nonce_y: Some([255; 32]),
            };
            105
        ];
        let query = (items.clone(), 32u8, 160u16, 7u8, true, 1u8);
        let producer = cdk_rsx::wire::Limits {
            nodes: 8 * (105 * 200 + 9),
            ..crate::RADIX_REQUEST
        };
        let bytes = cdk_rsx::wire::encode(&query, producer).unwrap();
        let (decoded, _, _, _, _, _): (Vec<FreshSchnorrItem>, u8, u16, u8, bool, u8) =
            cdk_rsx::wire::decode(&bytes, crate::RADIX_REQUEST).unwrap();
        assert_eq!(decoded.len(), 105);
        let update = (
            items[..100].to_vec(),
            ByteBuf::from(vec![255; 2052]),
            8u8,
            160u16,
            7u8,
        );
        let bytes = cdk_rsx::wire::encode(&update, producer).unwrap();
        let (_, proof, _, _, _): (Vec<FreshSchnorrItem>, ByteBuf, u8, u16, u8) =
            cdk_rsx::wire::decode(&bytes, crate::RADIX_REQUEST).unwrap();
        assert_eq!(proof.len(), 2052);
        let mut reply = super::query(&[], 8, 160, 7, true, 0);
        reply.accepted = items;
        reply.item_errors = vec![255; 105];
        reply.rejected_indices = vec![u16::MAX; 105];
        reply.proof = proof;
        use cdk_rsx::wire::{self, evolve::Fixed};

        #[derive(wire::upstream::Wire)]
        #[wire(crate = "::cdk_rsx::wire::upstream")]
        struct Reply(Fixed<RadixQueryReport>);

        let bytes = wire::evolve::with_encoded_payload(
            Reply(Fixed(reply)),
            crate::RADIX_QUERY_RESPONSE,
            <[u8]>::to_vec,
        )
        .unwrap();
        let Reply(Fixed(decoded)) =
            wire::evolve::decode_payload(&bytes, crate::RADIX_QUERY_RESPONSE).unwrap();
        assert_eq!(decoded.accepted.len(), 105);

        #[derive(wire::upstream::Wire)]
        #[wire(crate = "::cdk_rsx::wire::upstream")]
        struct PackedReply(Fixed<crate::api::PackedRadixQueryReport>);

        let mut packed = super::packed::query(&[], 8, 160, 7, true, 0);
        packed.accepted = ByteBuf::from(vec![255; 100 * 192]);
        packed.proof = ByteBuf::from(vec![255; 3976]);
        packed.item_errors = vec![255; 105];
        packed.rejected_indices = vec![u16::MAX; 5];
        let bytes = wire::evolve::with_encoded_payload(
            PackedReply(Fixed(packed)),
            crate::PACKED_QUERY_RESPONSE,
            <[u8]>::to_vec,
        )
        .unwrap();
        let PackedReply(Fixed(decoded)) =
            wire::evolve::decode_payload(&bytes, crate::PACKED_QUERY_RESPONSE).unwrap();
        assert_eq!(decoded.accepted.len(), 100 * 192);
        assert_eq!(decoded.proof.len(), 3976);
    }
    #[test]
    fn fresh_checkpoint_query_and_update_keep_all_records_and_full_checks() {
        let mut incoming = rows(105);
        for row in &mut incoming[100..] {
            row.message[0] ^= 1;
        }
        let report = fast_query(&incoming, 16, 128, 6, false, 2);
        assert!(report.ok, "{}", report.error);
        assert_eq!(report.individual_checks, 105);
        assert_eq!(report.accepted.len(), 100);
        assert_eq!(report.proof_bytes, 1924);
        let result = fast_verify(&report.accepted, &report.proof, 16, 128, 7);
        assert!(result.ok && result.verified, "{}", result.error);
    }
}
