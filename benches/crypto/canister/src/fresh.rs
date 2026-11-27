//! Complete fresh public-key verification; all mutable work is call-local.
use crate::{
    api::{FreshEcdsaItem, FreshEcdsaReport},
    driver::instructions,
};
use cdk_rsx_crypto_secp256k1::{
    self as secp, Error, LowSPolicy, NativeEcdsaVerificationConstants, NativePreparedEcdsaPublicKey,
};
use std::{collections::BTreeMap, hint::black_box};
mod batch;

const POLICY: LowSPolicy = LowSPolicy::RequireLowS;

// Backend0: direct GLV.1: fresh native table per record.2: diagnostic reuse
// within this call only.3/4/5: checked-hint arithmetic/placement candidates.
//6..11: fresh batch/packed Q preparation.12..15: fresh packed Q5 with G8/10/12/14.
//16..19 vary fresh Q width;20/21 use public SIMD128 fixed/dense G12 equations.
pub(crate) fn verify(items: &[FreshEcdsaItem], backend: u8, control: bool) -> FreshEcdsaReport {
    let mut report = FreshEcdsaReport {
        ok: false,
        error: String::new(),
        control,
        backend,
        logical_operations: 0,
        verified: Vec::new(),
        item_errors: Vec::new(),
        native_tables_built: 0,
        within_call_key_reuses: 0,
        batch_workspace_capacity: 0,
        batch_workspace_bytes: 0,
        batch_completed_tiles: 0,
        batch_error_index: None,
        batch_error_code: 0,
        fallback_used: false,
        body_instructions: 0,
    };
    if items.is_empty() || items.len() > 500 || backend > 21 {
        report.error = "fresh verification requires 1..500 records and backend 0..21".into();
        return report;
    }
    if backend == 15 && !cfg!(feature = "generator-window14") {
        report.error =
            "G14 is not compiled; generator-window14 is an isolated large-table experiment".into();
        return report;
    }
    let start = instructions();
    // Allocation, constants/table construction and destruction are inside this
    // interval. The Wire decoder and final reply remain in the endpoint total.
    let mut verified = vec![false; items.len()];
    let mut errors = vec![0; items.len()];
    let mut tables = BTreeMap::new();
    let constants = if backend == 5 && !control {
        Some(Box::new(NativeEcdsaVerificationConstants::new()))
    } else {
        None
    };
    let mut built = 0;
    let mut reused = 0;
    if backend >= 6 && !control {
        let outcome = batch::run(black_box(items), backend, &mut verified);
        report.batch_workspace_capacity = outcome.capacity;
        report.batch_workspace_bytes = outcome.bytes;
        report.batch_completed_tiles = outcome.completed;
        built = outcome.normalized;
        if let Err(error) = outcome.result {
            // The failing tile supplies no verdicts. Re-evaluate every row,
            // including any earlier successful tile, with matching arithmetic.
            // Failed preparation and this exact fallback are both inside time.
            report.batch_error_index = Some(error.index as u16);
            report.batch_error_code = if error.error == Error::InverseHint {
                1
            } else {
                2
            };
            report.fallback_used = true;
            if backend >= 20 {
                batch::simd4::fallback(items, backend, &mut verified, &mut errors, &mut built);
            } else if backend >= 16 {
                batch::qwindow::fallback(items, backend, &mut verified, &mut errors, &mut built);
            } else {
                let fallback = match backend {
                    12..=15 => backend,
                    _ => match (backend - 6) % 3 {
                        0 => 1,
                        1 => 3,
                        _ => 4,
                    },
                };
                kernel(
                    items,
                    fallback,
                    false,
                    &mut verified,
                    &mut errors,
                    &mut tables,
                    None,
                    &mut built,
                    &mut reused,
                );
            }
        }
    } else {
        kernel(
            black_box(items),
            backend,
            control,
            &mut verified,
            &mut errors,
            &mut tables,
            constants.as_deref(),
            &mut built,
            &mut reused,
        );
    }
    drop(tables);
    drop(constants);
    report.body_instructions = instructions() - start;
    report.logical_operations = items.len() as u16;
    report.verified = verified;
    report.item_errors = errors;
    report.native_tables_built = built;
    report.within_call_key_reuses = reused;
    report.ok = true;
    report
}

#[inline(never)]
fn native_verify(
    key: &NativePreparedEcdsaPublicKey,
    row: &FreshEcdsaItem,
    backend: u8,
    constants: Option<&NativeEcdsaVerificationConstants>,
) -> Result<bool, Error> {
    match row.hint.as_ref() {
        None => key.verify_prehash(black_box(&row.digest), black_box(&row.signature), POLICY),
        Some(hint) => match backend {
            12..=15 => key.verify_prehash_with_hint_generator_window(
                black_box(&row.digest),
                black_box(&row.signature),
                black_box(hint),
                POLICY,
                batch::generator_window(backend),
            ),
            3 => key.verify_prehash_with_hint_jacobian(
                black_box(&row.digest),
                black_box(&row.signature),
                black_box(hint),
                POLICY,
            ),
            4 => key.verify_prehash_with_hint_jacobian_window8(
                black_box(&row.digest),
                black_box(&row.signature),
                black_box(hint),
                POLICY,
            ),
            5 => key.verify_prehash_with_hint_and_constants(
                black_box(&row.digest),
                black_box(&row.signature),
                black_box(hint),
                POLICY,
                constants.expect("backend5 constants"),
            ),
            _ => key.verify_prehash_with_hint(
                black_box(&row.digest),
                black_box(&row.signature),
                black_box(hint),
                POLICY,
            ),
        },
    }
}

#[inline(never)]
fn kernel(
    items: &[FreshEcdsaItem],
    backend: u8,
    control: bool,
    verified: &mut [bool],
    errors: &mut [u8],
    tables: &mut BTreeMap<Vec<u8>, NativePreparedEcdsaPublicKey>,
    constants: Option<&NativeEcdsaVerificationConstants>,
    built: &mut u16,
    reused: &mut u16,
) {
    for (index, row) in items.iter().enumerate() {
        if control {
            black_box(row);
            verified[index] = black_box(false);
            errors[index] = black_box(0);
            continue;
        }
        if backend >= 3 && row.hint.is_none() {
            errors[index] = 3;
            continue;
        }
        let result = if backend == 0 {
            match black_box(row.hint.as_ref()) {
                Some(hint) => secp::verify_prehash_with_hint(
                    black_box(&row.public_key),
                    black_box(&row.digest),
                    black_box(&row.signature),
                    black_box(hint),
                    POLICY,
                ),
                None => secp::verify_prehash(
                    black_box(&row.public_key),
                    black_box(&row.digest),
                    black_box(&row.signature),
                    POLICY,
                ),
            }
        } else if backend == 2 {
            // Exact encoded bytes are reused only in this message. Every record
            // still parses signature/scalars and checks s*w==1 independently.
            if tables.contains_key(&row.public_key) {
                *reused += 1;
                native_verify(&tables[&row.public_key], row, backend, constants)
            } else {
                match NativePreparedEcdsaPublicKey::from_sec1(black_box(&row.public_key)) {
                    Err(error) => Err(error),
                    Ok(table) => {
                        *built += 1;
                        let answer = native_verify(&table, row, backend, constants);
                        tables.insert(row.public_key.clone(), table);
                        answer
                    }
                }
            }
        } else {
            // Rolling temporary: a many-key call does not retain100 tables
            // merely for placement. Its current record's table drops here.
            match NativePreparedEcdsaPublicKey::from_sec1(black_box(&row.public_key)) {
                Err(error) => Err(error),
                Ok(table) => {
                    *built += 1;
                    native_verify(&table, row, backend, constants)
                }
            }
        };
        match black_box(result) {
            Ok(answer) => {
                verified[index] = answer;
                errors[index] = 0;
            }
            Err(Error::InverseHint) => {
                verified[index] = false;
                errors[index] = 1;
            }
            Err(_) => {
                verified[index] = false;
                errors[index] = 2;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hex(value: &str) -> Vec<u8> {
        value
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }
    fn item() -> FreshEcdsaItem {
        let row = include_str!(
            "../../../../cdk-rsx/crates/crypto/secp256k1/tests/vectors/independent-ecdsa.csv"
        )
        .lines()
        .nth(1)
        .unwrap();
        let fields: Vec<_> = row.split(',').collect();
        let signature = hex(fields[3]);
        FreshEcdsaItem {
            public_key: hex(fields[1]),
            digest: hex(fields[2]).try_into().unwrap(),
            hint: Some(
                secp::Signature::from_bytes(&signature)
                    .unwrap()
                    .inverse_hint()
                    .to_bytes(),
            ),
            signature,
        }
    }
    fn many_items(count: usize, uncompressed: bool) -> Vec<FreshEcdsaItem> {
        (0..count)
            .map(|index| {
                let mut secret = [0; 32];
                secret[24..].copy_from_slice(&(index as u64 + 1).to_be_bytes());
                let key = secp::public_key(&secret).unwrap();
                let public_key = if uncompressed {
                    secp::EcdsaPublicKey::from_sec1(&key)
                        .unwrap()
                        .to_uncompressed()
                        .to_vec()
                } else {
                    key.to_vec()
                };
                let digest = secp::sha256(&(index as u64).to_be_bytes());
                let signature = secp::sign_prehash(&secret, &digest).unwrap();
                let hint = secp::Signature::from_bytes(&signature)
                    .unwrap()
                    .inverse_hint()
                    .to_bytes();
                FreshEcdsaItem {
                    public_key,
                    digest,
                    signature: signature.to_vec(),
                    hint: Some(hint),
                }
            })
            .collect()
    }
    #[test]
    fn fresh_all_backends_process100_without_cross_call_state_and_do_not_skip_after_errors() {
        for backend in (0..=15).filter(|&b| b != 15 || cfg!(feature = "generator-window14")) {
            let input = vec![item(); 100];
            for _ in 0..2 {
                let result = verify(&input, backend, false);
                assert!(result.ok);
                assert_eq!(result.logical_operations, 100);
                assert!(result.verified.iter().all(|v| *v));
                assert!(result.item_errors.iter().all(|v| *v == 0));
                assert_eq!(
                    result.native_tables_built,
                    if backend == 0 {
                        0
                    } else if backend == 2 {
                        1
                    } else {
                        100
                    }
                );
                assert_eq!(
                    result.within_call_key_reuses,
                    if backend == 2 { 99 } else { 0 }
                );
                assert!(!result.fallback_used);
                if backend >= 6 {
                    assert_eq!(result.batch_workspace_capacity, 100);
                    assert!(result.batch_workspace_bytes > 0);
                }
            }
            let mut input = input;
            input[0].public_key[0] = 255;
            input[50].hint = Some([1; 32]);
            input[99].digest[0] ^= 1;
            let result = verify(&input, backend, false);
            assert_eq!(result.item_errors[0], 2);
            assert_eq!(result.item_errors[50], 1);
            assert!(!result.verified[99]);
            assert_eq!(result.verified.iter().filter(|v| **v).count(), 97);
            if backend >= 6 {
                assert!(result.fallback_used);
                assert_eq!(result.batch_error_index, Some(0));
                assert_eq!(result.batch_error_code, 2);
            }
            let control = verify(&input, backend, true);
            assert!(control.ok && control.control);
            assert_eq!(control.logical_operations, 100);
            assert_eq!(control.native_tables_built, 0);
        }
    }
    #[test]
    fn fresh_hundred_unrelated_keys_both_encodings_complete_every_backend_in_this_call() {
        for uncompressed in [false, true] {
            let input = many_items(100, uncompressed);
            assert_eq!(
                input
                    .iter()
                    .map(|row| &row.public_key)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                100
            );
            assert_eq!(
                input
                    .iter()
                    .map(|row| &row.signature)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                100
            );
            for backend in (0..=15).filter(|&b| b != 15 || cfg!(feature = "generator-window14")) {
                let result = verify(&input, backend, false);
                assert!(result.ok, "backend{backend}:{}", result.error);
                assert_eq!(result.logical_operations, 100);
                assert_eq!(result.verified, vec![true; 100]);
                assert_eq!(result.item_errors, vec![0; 100]);
                assert_eq!(
                    result.native_tables_built,
                    if backend == 0 { 0 } else { 100 }
                );
                assert_eq!(result.within_call_key_reuses, 0);
                assert!(!result.fallback_used);
                assert_eq!(
                    result.batch_completed_tiles,
                    if backend >= 6 { 1 } else { 0 }
                );
                let control = verify(&input, backend, true);
                assert!(control.ok && control.control);
                assert_eq!(control.verified, vec![false; 100]);
                assert_eq!(control.native_tables_built, 0);
                assert_eq!(control.batch_workspace_capacity, 0);
            }
        }
        for count in [1, 8, 32] {
            for backend in (12..=15).filter(|&b| b != 15 || cfg!(feature = "generator-window14")) {
                let report = verify(&many_items(count, true), backend, false);
                assert!(report.ok);
                assert_eq!(report.logical_operations, count as u16);
                assert_eq!(report.batch_workspace_capacity, 100);
                assert_eq!(report.batch_completed_tiles, 1);
                assert!(report.verified.iter().all(|answer| *answer));
            }
        }
    }
    #[cfg(not(feature = "generator-window14"))]
    #[test]
    fn uncompiled_g14_backend_rejects_without_aliasing_a_smaller_window() {
        let result = verify(&[item()], 15, false);
        assert!(!result.ok);
        assert!(result.error.contains("G14"));
        assert_eq!(result.native_tables_built, 0);
    }
    #[test]
    fn fresh_wire_full500_max_width_inputs_fit_exact_visitor_bound() {
        use cdk_rsx::wire::{self, Error, LimitKind, Limits};

        let items = vec![
            FreshEcdsaItem {
                public_key: vec![255; 65],
                digest: [255; 32],
                signature: vec![255; 64],
                hint: Some([255; 32])
            };
            500
        ];
        let request = (items, u8::MAX, true);
        // The standalone producer shares its budget across sizing and writing.
        let producer = Limits {
            allocation: crate::FRESH_REQUEST.bytes + 16 * (500 * 2498 + 148),
            nodes: 8 * (500 * 199 + 6),
            ..crate::FRESH_REQUEST
        };
        assert_eq!(
            wire::encode(&request, Limits { nodes: producer.nodes - 1, ..producer }),
            Err(Error::Limit(LimitKind::Nodes))
        );
        assert_eq!(
            wire::encode(&request, Limits { allocation: producer.allocation - 1, ..producer }),
            Err(Error::Limit(LimitKind::Allocation))
        );
        let encoded = wire::encode(&request, producer).unwrap();
        assert_eq!(encoded.len(), 98005);
        let (rows, _, _): (Vec<FreshEcdsaItem>, u8, bool) =
            cdk_rsx::wire::decode(&encoded, crate::FRESH_REQUEST).unwrap();
        assert_eq!(rows.len(), 500);
    }
    #[test]
    fn fresh500_uses100_row_tiles_and_rechecks_every_row_after_later_atomic_failure() {
        let input = many_items(500, true);
        for backend in [8, 11, 12, 13, 14, 15]
            .into_iter()
            .filter(|&b| b != 15 || cfg!(feature = "generator-window14"))
        {
            let mut rows = input.clone();
            let result = verify(&rows, backend, false);
            assert_eq!(result.batch_workspace_capacity, 100);
            assert_eq!(result.batch_completed_tiles, 5);
            assert_eq!(result.native_tables_built, 500);
            assert!(!result.fallback_used);
            assert!(result.verified.iter().all(|answer| *answer));
            rows[137].hint = Some([1; 32]);
            let result = verify(&rows, backend, false);
            assert!(result.fallback_used);
            assert_eq!(result.batch_error_index, Some(137));
            assert_eq!(result.batch_completed_tiles, 1);
            assert_eq!(result.native_tables_built, 600); // completed100 + all500 fallback tables
            assert_eq!(result.item_errors[137], 1);
            assert_eq!(
                result.verified.iter().filter(|answer| **answer).count(),
                499
            );
        }
    }
}
