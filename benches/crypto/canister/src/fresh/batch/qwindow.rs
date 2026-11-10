//! Actual Wire Q16..19: constructor, fresh preparation, verification, tiling,
//! error fallback and destruction all run inside the enclosing body timer.
use super::{Outcome, tiled};
use crate::api::FreshEcdsaItem;
use cdk_rsx_crypto_secp256k1::{self as secp, Error};
use std::hint::black_box;

const CAPACITY: usize = 100;

pub(super) fn run(items: &[FreshEcdsaItem], backend: u8, output: &mut [bool]) -> Outcome {
    match backend {
        16 => run_in::<3, 2, 1>(items, output),
        17 => run_in::<4, 4, 3>(items, output),
        18 => run_in::<5, 8, 7>(items, output),
        19 => run_in::<6, 16, 15>(items, output),
        _ => unreachable!("Q-window backend admission"),
    }
}

// Isolate Default's width-specific temporary arrays from the verification frame.
// The ordinary typed constructor still runs inside the enclosing body timer.
#[inline(never)]
fn boxed_workspace<const W: usize, const O: usize, const T: usize>()
-> Box<secp::FreshEcdsaQWindowWorkspace<CAPACITY, W, O, T>> {
    Box::new(secp::FreshEcdsaQWindowWorkspace::<CAPACITY, W, O, T>::default())
}

#[inline(never)]
fn run_in<const W: usize, const O: usize, const T: usize>(
    items: &[FreshEcdsaItem],
    output: &mut [bool],
) -> Outcome {
    let descriptors = items
        .iter()
        .map(|row| secp::FreshEcdsaItem {
            public_key: &row.public_key,
            digest: &row.digest,
            signature: &row.signature,
            inverse_hint: row.hint.as_ref().map_or(&[][..], |hint| hint.as_slice()),
        })
        .collect::<Vec<_>>();
    let mut workspace = boxed_workspace::<W, O, T>();
    let bytes = workspace.storage_bytes() as u64;
    let (result, normalized, completed) =
        tiled::<CAPACITY>(&descriptors, output, |items, output| {
            secp::verify_fresh_qwindow_batch_prehash_with_hints(
                items,
                super::super::POLICY,
                &mut workspace,
                output,
            )
        });
    drop(workspace);
    drop(descriptors);
    Outcome {
        capacity: CAPACITY as u16,
        bytes,
        normalized,
        completed,
        result,
    }
}

/// Recheck every requested row, including earlier successful tiles. A malformed
/// singleton fails before its factory push/finish, so it builds zero native
/// tables. A well-formed false or high-S-rejected equation still builds one.
pub(in crate::fresh) fn fallback(
    items: &[FreshEcdsaItem],
    backend: u8,
    output: &mut [bool],
    errors: &mut [u8],
    built: &mut u16,
) {
    match backend {
        16 => fallback_in::<3, 2, 1>(items, output, errors, built),
        17 => fallback_in::<4, 4, 3>(items, output, errors, built),
        18 => fallback_in::<5, 8, 7>(items, output, errors, built),
        19 => fallback_in::<6, 16, 15>(items, output, errors, built),
        _ => unreachable!("Q-window fallback admission"),
    }
}

#[inline(never)]
fn fallback_in<const W: usize, const O: usize, const T: usize>(
    items: &[FreshEcdsaItem],
    output: &mut [bool],
    errors: &mut [u8],
    built: &mut u16,
) {
    let mut workspace = secp::FreshEcdsaQWindowWorkspace::<1, W, O, T>::default();
    for (index, row) in items.iter().enumerate() {
        let row = black_box(row);
        let Some(hint) = row.hint.as_ref() else {
            // Keep the existing Wire distinction between missing and wrong hint.
            output[index] = black_box(false);
            errors[index] = black_box(3);
            continue;
        };
        let item = secp::FreshEcdsaItem {
            public_key: &row.public_key,
            digest: &row.digest,
            signature: &row.signature,
            inverse_hint: hint,
        };
        let result = secp::verify_fresh_qwindow_batch_prehash_with_hints(
            black_box(&[item]),
            super::super::POLICY,
            &mut workspace,
            &mut output[index..index + 1],
        );
        match black_box(result) {
            Ok(()) => {
                *built += 1;
                errors[index] = black_box(0);
                black_box(output[index]);
            }
            Err(error) => {
                output[index] = black_box(false);
                errors[index] = black_box(if error.error == Error::InverseHint {
                    1
                } else {
                    2
                });
            }
        }
    }
    drop(workspace);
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
    fn records(uncompressed: bool) -> Vec<FreshEcdsaItem> {
        include_str!("../../../../../../cdk-rsx/ver1/crates/crypto/secp256k1/tests/vectors/fresh-many-keys100.csv")
            .lines()
            .skip(1)
            .map(|line| {
                let fields: Vec<_> = line.split(',').collect();
                let compressed = hex(fields[0]);
                let public_key = if uncompressed {
                    secp::EcdsaPublicKey::from_sec1(&compressed)
                        .unwrap()
                        .to_uncompressed()
                        .to_vec()
                } else {
                    compressed
                };
                FreshEcdsaItem {
                    public_key,
                    digest: hex(fields[1]).try_into().unwrap(),
                    signature: hex(fields[2]),
                    hint: Some(hex(fields[3]).try_into().unwrap()),
                }
            })
            .collect()
    }

    #[test]
    fn q16_through19_verify_all_hundred_incoming_keys_encodings_patterns_and_controls() {
        for backend in 16..=19 {
            for uncompressed in [false, true] {
                let original = records(uncompressed);
                assert_eq!(original.len(), 100);
                let unique: std::collections::BTreeSet<_> =
                    original.iter().map(|row| row.public_key.clone()).collect();
                assert_eq!(unique.len(), 100);
                for pattern in 0..3 {
                    let mut items = original.clone();
                    for (index, row) in items.iter_mut().enumerate() {
                        if pattern == 1 || pattern == 2 && index % 2 == 1 {
                            row.digest[0] ^= 1;
                        }
                    }
                    for _ in 0..2 {
                        let report = crate::fresh::verify(&items, backend, false);
                        assert!(report.ok);
                        assert_eq!(report.logical_operations, 100);
                        assert_eq!(report.native_tables_built, 100);
                        assert_eq!(report.within_call_key_reuses, 0);
                        assert_eq!(report.batch_workspace_capacity, 100);
                        assert!(report.batch_workspace_bytes > 0);
                        assert_eq!(report.batch_completed_tiles, 1);
                        assert!(!report.fallback_used);
                        assert_eq!(report.batch_error_index, None);
                        assert_eq!(report.batch_error_code, 0);
                        for (index, &valid) in report.verified.iter().enumerate() {
                            assert_eq!(valid, pattern == 0 || pattern == 2 && index % 2 == 0);
                            assert_eq!(report.item_errors[index], 0);
                        }
                    }
                    let control = crate::fresh::verify(&items, backend, true);
                    assert!(control.ok && control.control);
                    assert_eq!(control.logical_operations, 100);
                    assert_eq!(control.native_tables_built, 0);
                    assert_eq!(control.batch_workspace_capacity, 0);
                    assert_eq!(control.batch_workspace_bytes, 0);
                    assert_eq!(control.batch_completed_tiles, 0);
                    assert!(!control.fallback_used);
                    assert_eq!(control.verified, [false; 100]);
                    assert_eq!(control.item_errors, [0; 100]);
                }
            }
        }
    }

    #[test]
    fn all_wrong_hints_build_zero_tables_but_return_every_error_and_recover() {
        for backend in 16..=19 {
            let mut items = records(false);
            for row in &mut items {
                row.hint = Some([0; 32]);
            }
            let report = crate::fresh::verify(&items, backend, false);
            assert!(report.ok && report.fallback_used);
            assert_eq!(report.logical_operations, 100);
            assert_eq!(report.verified, [false; 100]);
            assert_eq!(report.item_errors, [1; 100]);
            assert_eq!(report.native_tables_built, 0);
            assert_eq!(report.batch_workspace_capacity, 100);
            assert_eq!(report.batch_completed_tiles, 0);
            assert_eq!(report.batch_error_index, Some(0));
            assert_eq!(report.batch_error_code, 1);
            let recovered = crate::fresh::verify(&records(false), backend, false);
            assert_eq!(recovered.verified, [true; 100]);
            assert_eq!(recovered.native_tables_built, 100);
            assert!(!recovered.fallback_used);
        }
    }

    #[test]
    fn q500_tiles_and_later_bad_hint_charge_full_all_row_fallback() {
        for backend in 16..=19 {
            let original = records(true);
            let mut items: Vec<_> = (0..500).map(|i| original[i % 100].clone()).collect();
            let report = crate::fresh::verify(&items, backend, false);
            assert!(report.ok);
            assert_eq!(report.batch_workspace_capacity, 100);
            assert_eq!(report.batch_completed_tiles, 5);
            assert_eq!(report.native_tables_built, 500);
            assert_eq!(report.verified, [true; 500]);
            assert!(!report.fallback_used);
            items[137].hint = Some([0; 32]);
            let report = crate::fresh::verify(&items, backend, false);
            assert!(report.ok && report.fallback_used);
            assert_eq!(report.logical_operations, 500);
            assert_eq!(report.batch_error_index, Some(137));
            assert_eq!(report.batch_error_code, 1);
            assert_eq!(report.batch_completed_tiles, 1);
            assert_eq!(report.native_tables_built, 599);
            assert_eq!(report.verified.iter().filter(|&&valid| valid).count(), 499);
            for i in 0..500 {
                assert_eq!(report.verified[i], i != 137);
                assert_eq!(report.item_errors[i], u8::from(i == 137));
            }
        }
    }

    #[test]
    fn q_fallback_rechecks_later_rows_and_counts_no_malformed_or_missing_hint_table() {
        for backend in 16..=19 {
            let mut items = records(false);
            items[0].public_key[0] = 255;
            items[17].hint = Some([0; 32]);
            items[37].hint = None;
            items[99].digest[0] ^= 1;
            let report = crate::fresh::verify(&items, backend, false);
            assert!(report.ok && report.fallback_used);
            assert_eq!(report.logical_operations, 100);
            assert_eq!(report.batch_error_index, Some(0));
            assert_eq!(report.batch_error_code, 2);
            assert_eq!(report.native_tables_built, 97);
            assert_eq!(report.item_errors[0], 2);
            assert_eq!(report.item_errors[17], 1);
            assert_eq!(report.item_errors[37], 3);
            assert_eq!(report.item_errors[99], 0);
            assert_eq!(report.verified.iter().filter(|&&valid| valid).count(), 96);
            assert!(!report.verified[99]);
        }
    }
}
