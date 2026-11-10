//! Fixed-message transport control. Each 192-byte record contains public-X32,
//! message32, signature64, public-Y32 and nonce-Y32, in that order. Descriptor
//! slices borrow the one received ByteBuf; all original cryptographic checks
//! and ordered transcript construction remain in the ordinary library.

use super::*;
use crate::api::PackedRadixQueryReport;

const RECORD_BYTES: usize = 192;

fn records(
    bytes: &[u8],
    maximum: usize,
) -> Result<Vec<schnorr_hints::HintedItem<'_>>, &'static str> {
    if bytes.is_empty() || bytes.len() % RECORD_BYTES != 0 || bytes.len() / RECORD_BYTES > maximum {
        return Err("packed records require complete 192-byte rows within the batch bound");
    }
    Ok(bytes
        .chunks_exact(RECORD_BYTES)
        .map(|row| schnorr_hints::HintedItem {
            item: batch::Item {
                public_key: &row[..32],
                message: &row[32..64],
                signature: &row[64..128],
            },
            public_y: &row[128..160],
            nonce_y: Some(&row[160..192]),
        })
        .collect())
}

#[inline(never)]
fn filter(bytes: &[u8], report: &mut PackedRadixQueryReport) -> Result<(), &'static str> {
    let descriptors = records(bytes, MAX_QUERY_RECORDS)?;
    let mut scratch = schnorr_hints::IndependentChunkWorkspace::default();
    report.filter_workspace_bytes = scratch.storage_bytes() as u64;
    let mut results = vec![Ok(false); descriptors.len()];
    schnorr_hints::verify_independent_chunk16(
        black_box(&descriptors),
        black_box(&mut scratch),
        &mut results,
    )
    .expect("bounded fresh packed cohort");
    report.accepted.reserve(bytes.len());
    for (index, result) in results.into_iter().enumerate() {
        report.individual_checks += 1;
        let (valid, error) = match black_box(result) {
            Ok(valid) => (valid, 0),
            Err(error) => (false, item_error(error)),
        };
        report.item_errors.push(error);
        if valid {
            report
                .accepted
                .extend_from_slice(&bytes[index * RECORD_BYTES..(index + 1) * RECORD_BYTES]);
        } else {
            report.rejected_indices.push(index as u16);
        }
    }
    Ok(())
}

pub(crate) fn query(
    bytes: &[u8],
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
    filter_only: bool,
    prover_mode: u8,
) -> PackedRadixQueryReport {
    let start = instructions();
    let mut report = PackedRadixQueryReport {
        ok: false,
        error: String::new(),
        filter_only,
        prover_mode,
        digit_bits,
        challenge_bits,
        window_bits,
        columns: 0,
        coefficient_bits: 0,
        logical_operations: (bytes.len() / RECORD_BYTES) as u16,
        individual_checks: 0,
        aggregate_attempts: 0,
        accepted: ByteBuf::new(),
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
    if prover_mode > 2 {
        report.error = "packed prover mode must be in 0..2".into();
    } else {
        match parameters(digit_bits, challenge_bits, window_bits) {
            Err(error) => report.error = error,
            Ok((params, window)) => {
                report.columns = params.columns() as u16;
                report.coefficient_bits = params.coefficient_bits() as u16;
                let filter_start = instructions();
                let result = filter(bytes, &mut report);
                report.filter_instructions = instructions() - filter_start;
                match result {
                    Err(error) => report.error = error.into(),
                    Ok(()) if filter_only => report.ok = true,
                    Ok(()) => {
                        let proof_start = instructions();
                        match records(&report.accepted, MAX_UPDATE_RECORDS) {
                            Err(error) => report.error = error.into(),
                            Ok(descriptors) => {
                                let extended = prover_mode == 2;
                                let length = if extended {
                                    radix_certificate::checkpoints::proof_bytes(params)
                                } else {
                                    params.proof_bytes()
                                };
                                let mut proof = vec![0; length];
                                let (result, storage) = with_workspace(
                                    descriptors.len(),
                                    params,
                                    window,
                                    u8::from(prover_mode > 0),
                                    |workspace| {
                                        if extended {
                                            return radix_certificate::checkpoints::prove_grouped(
                                                &descriptors,
                                                params,
                                                &mut proof,
                                                workspace,
                                                window,
                                            );
                                        }
                                        if prover_mode == 0 {
                                            radix_certificate::prove_reference_columns(
                                                &descriptors,
                                                params,
                                                &mut proof,
                                                workspace,
                                                window,
                                            )?;
                                        } else {
                                            radix_certificate::prove_grouped(
                                                &descriptors,
                                                params,
                                                &mut proof,
                                                workspace,
                                                window,
                                            )?;
                                        }
                                        Ok::<(), radix_certificate::Error>(())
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
                            }
                        }
                        report.proof_instructions = instructions() - proof_start;
                    }
                }
            }
        }
    }
    report.body_instructions = instructions() - start;
    report
}

pub(crate) fn verify(
    bytes: &[u8],
    proof: &[u8],
    digit_bits: u8,
    challenge_bits: u16,
    window_bits: u8,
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
        logical_operations: (bytes.len() / RECORD_BYTES) as u16,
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
    match parameters(digit_bits, challenge_bits, window_bits) {
        Err(error) => report.error = error,
        Ok((params, window)) => {
            report.columns = params.columns() as u16;
            report.coefficient_bits = params.coefficient_bits() as u16;
            match records(bytes, MAX_UPDATE_RECORDS) {
                Err(error) => report.error = error.into(),
                Ok(descriptors) => {
                    report.certificate_attempts = 1;
                    let (result, storage) =
                        with_workspace(descriptors.len(), params, window, 0, |workspace| {
                            let verify = if proof.len()
                                == radix_certificate::checkpoints::proof_bytes(params)
                            {
                                radix_certificate::checkpoints::verify
                            } else {
                                radix_certificate::verify_grouped
                            };
                            verify(&descriptors, params, proof, workspace, window)
                        });
                    drop(descriptors);
                    report.workspace_terms = storage.terms;
                    report.workspace_checks = storage.checks;
                    report.workspace_encodings = storage.encodings;
                    report.workspace_affines = storage.affines;
                    report.workspace_buckets = storage.buckets;
                    report.workspace_bytes = storage.bytes;
                    match result {
                        Ok(valid) => {
                            report.ok = true;
                            report.verified = valid;
                        }
                        Err(error) => report.error = format!("{error:?}"),
                    }
                }
            }
        }
    }
    report.body_instructions = instructions() - start;
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::FreshSchnorrItem;

    fn rows(count: usize) -> Vec<FreshSchnorrItem> {
        (0..count)
            .map(|i| {
                let mut secret = [0; 32];
                secret[31] = (1 + i % 17) as u8;
                let key = cdk_rsx_crypto_secp256k1::SchnorrSigningKey::from_bytes(&secret).unwrap();
                let message = cdk_rsx_crypto_secp256k1::sha256(&(i as u32).to_le_bytes());
                let signature = key.sign(&message, &[23; 32]).unwrap().to_vec();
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
    fn pack(rows: &[FreshSchnorrItem]) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(RECORD_BYTES * rows.len());
        for row in rows {
            bytes.extend_from_slice(&row.public_x);
            bytes.extend_from_slice(&row.message);
            bytes.extend_from_slice(&row.signature);
            bytes.extend_from_slice(row.public_y.as_ref().unwrap());
            bytes.extend_from_slice(row.nonce_y.as_ref().unwrap());
        }
        bytes
    }
    #[test]
    fn fixed_records_borrow_the_received_payload_and_enforce_complete_rows() {
        let source = rows(2);
        let bytes = pack(&source);
        let descriptors = records(&bytes, 2).unwrap();
        assert_eq!(descriptors[0].item.public_key.as_ptr(), bytes.as_ptr());
        assert_eq!(
            descriptors[1].item.signature.as_ptr(),
            bytes[RECORD_BYTES + 64..].as_ptr()
        );
        assert_eq!(descriptors[1].item.signature, source[1].signature);
        assert!(records(&bytes[..bytes.len() - 1], 2).is_err());
        assert!(records(&bytes, 1).is_err());
        assert!(records(&[], 2).is_err());
    }
    #[test]
    fn packed_and_record_calls_have_identical_input_checks_proofs_and_verdicts() {
        let mut source = rows(105);
        for row in &mut source[100..] {
            row.message[0] ^= 1;
        }
        let bytes = pack(&source);
        for mode in [1, 2] {
            let expected = super::super::fast_query(&source, 16, 128, 6, false, mode);
            let actual = query(&bytes, 16, 128, 6, false, mode);
            assert!(actual.ok, "{}", actual.error);
            assert!(expected.ok);
            assert_eq!(actual.accepted.as_ref(), pack(&expected.accepted));
            assert_eq!(actual.proof, expected.proof);
            assert_eq!(actual.item_errors, expected.item_errors);
            assert_eq!(actual.individual_checks, 105);
            assert_eq!(actual.rejected_indices, expected.rejected_indices);
            assert!(verify(&actual.accepted, &actual.proof, 16, 128, 6).verified);
            let mut changed = actual.accepted.to_vec();
            changed[RECORD_BYTES * 37 + 32] ^= 1;
            assert!(!verify(&changed, &actual.proof, 16, 128, 6).verified);
        }
        // A later invalid hint for a previously seen key is still rejected.
        source[17].public_y = Some([0; 32]);
        let expected = super::super::fast_query(&source, 16, 128, 6, true, 1);
        let actual = query(&pack(&source), 16, 128, 6, true, 1);
        assert_eq!(actual.item_errors, expected.item_errors);
        assert_eq!(actual.item_errors[17], 1);
        assert_eq!(actual.rejected_indices, expected.rejected_indices);
        assert!(!verify(&bytes[..100 * RECORD_BYTES - 1], &[], 16, 128, 6).ok);
        assert!(!verify(&bytes[..101 * RECORD_BYTES], &[], 16, 128, 6).ok);
    }
}
