use super::*;
use crate::{EcdsaPublicKey, Signature, digest_scalar, public_key, sha256};
use k256::elliptic_curve::{
    bigint::U256,
    group::Group,
    ops::{LinearCombination, Reduce},
    point::AffineCoordinates,
};
use k256::{ProjectivePoint, Scalar};
use std::{boxed::Box, vec, vec::Vec};

#[path = "../../../../vendor/k256/src/arithmetic/prepared/fresh_qwindow_recode.rs"]
mod recode;

fn hex(text: &str) -> Vec<u8> {
    text.as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(core::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}
fn secret(i: u64) -> [u8; 32] {
    let mut s = [0; 32];
    s[24..].copy_from_slice(&i.to_be_bytes());
    s
}

fn oracle<const W: usize, const O: usize, const T: usize>() {
    let mut workspace = FreshEcdsaQWindowWorkspace::<1, W, O, T>::default();
    let mut count = 0;
    for row in include_str!("../../../tests/vectors/independent-ecdsa.csv")
        .lines()
        .skip(1)
    {
        let f: Vec<_> = row.split(',').collect();
        let key = hex(f[1]);
        let digest = hex(f[2]);
        let signature = hex(f[3]);
        let hint = Signature::from_bytes(&signature)
            .map(|s| s.inverse_hint().to_bytes())
            .unwrap_or(secret(1));
        let item = FreshEcdsaItem {
            public_key: &key,
            digest: &digest,
            signature: &signature,
            inverse_hint: &hint,
        };
        let expected = match f[4] {
            "true" => Ok(true),
            "false" => Ok(false),
            "error:PublicKey" => Err(Error::PublicKey),
            "error:Digest" => Err(Error::Digest),
            "error:Signature" => Err(Error::Signature),
            x => panic!("{x}"),
        };
        let mut output = [true; 2];
        let actual = verify_fresh_qwindow_batch_prehash_with_hints(
            &[item],
            LowSPolicy::AllowHighS,
            &mut workspace,
            &mut output,
        );
        match expected {
            Ok(valid) => {
                assert_eq!(actual, Ok(()), "W{W} {}", f[0]);
                assert_eq!(output, [valid, true]);
            }
            Err(error) => {
                assert_eq!(actual, Err(BatchError { index: 0, error }), "W{W} {}", f[0]);
                assert_eq!(output, [true; 2]);
            }
        }
        count += 1;
    }
    assert_eq!(count, 306);
    for row in include_str!("../../../tests/vectors/ecdsa-rfc6979.csv")
        .lines()
        .skip(1)
    {
        let f: Vec<_> = row.split(',').collect();
        let key = hex(f[5]);
        let digest = hex(f[1]);
        let low = hex(f[2]);
        let low_hint = Signature::from_bytes(&low)
            .unwrap()
            .inverse_hint()
            .to_bytes();
        for (signature, low_s) in [(low, true), (hex(f[3]), false)] {
            let hint = Signature::from_bytes(&signature)
                .unwrap()
                .inverse_hint()
                .to_bytes();
            let item = FreshEcdsaItem {
                public_key: &key,
                digest: &digest,
                signature: &signature,
                inverse_hint: &hint,
            };
            for policy in [LowSPolicy::AllowHighS, LowSPolicy::RequireLowS] {
                let mut output = [true];
                verify_fresh_qwindow_batch_prehash_with_hints(
                    &[item],
                    policy,
                    &mut workspace,
                    &mut output,
                )
                .unwrap();
                assert_eq!(output, [low_s || policy == LowSPolicy::AllowHighS]);
                for invalid in [&[0; 32][..], &[0xff; 32][..], &hint[..31]] {
                    assert_eq!(
                        verify_fresh_qwindow_batch_prehash_with_hints(
                            &[FreshEcdsaItem {
                                inverse_hint: invalid,
                                ..item
                            }],
                            policy,
                            &mut workspace,
                            &mut output
                        ),
                        Err(BatchError {
                            index: 0,
                            error: Error::InverseHint
                        })
                    );
                }
                if !low_s {
                    assert_eq!(
                        verify_fresh_qwindow_batch_prehash_with_hints(
                            &[FreshEcdsaItem {
                                inverse_hint: &low_hint,
                                ..item
                            }],
                            policy,
                            &mut workspace,
                            &mut output
                        ),
                        Err(BatchError {
                            index: 0,
                            error: Error::InverseHint
                        })
                    );
                }
            }
        }
    }
}

#[test]
fn all_306_oracles_s_policies_and_bad_hints_for_all_q_windows() {
    oracle::<3, 2, 1>();
    oracle::<4, 4, 3>();
    oracle::<5, 8, 7>();
    oracle::<6, 16, 15>();
}

struct Record {
    key: Vec<u8>,
    digest: Vec<u8>,
    signature: Vec<u8>,
    hint: Vec<u8>,
}
fn corpus() -> Vec<Record> {
    include_str!("../../../tests/vectors/fresh-many-keys100.csv")
        .lines()
        .skip(1)
        .map(|row| {
            let f: Vec<_> = row.split(',').collect();
            Record {
                key: hex(f[0]),
                digest: hex(f[1]),
                signature: hex(f[2]),
                hint: hex(f[3]),
            }
        })
        .collect()
}

fn hundred<const W: usize, const O: usize, const T: usize>() -> (usize, usize) {
    let records = corpus();
    assert_eq!(records.len(), 100);
    let mut workspace = Box::new(FreshEcdsaQWindowWorkspace::<100, W, O, T>::default());
    let mut g = 0;
    let mut q = 0;
    for uncompressed in [false, true] {
        let keys: Vec<Vec<u8>> = records
            .iter()
            .map(|r| {
                if uncompressed {
                    EcdsaPublicKey::from_sec1(&r.key)
                        .unwrap()
                        .to_uncompressed()
                        .to_vec()
                } else {
                    r.key.clone()
                }
            })
            .collect();
        for pattern in 0..3 {
            let mut digests: Vec<_> = records.iter().map(|r| r.digest.clone()).collect();
            for (i, digest) in digests.iter_mut().enumerate() {
                if pattern == 1 || pattern == 2 && i % 2 == 1 {
                    digest[0] ^= 1;
                }
            }
            let items: Vec<_> = (0..100)
                .map(|i| FreshEcdsaItem {
                    public_key: &keys[i],
                    digest: &digests[i],
                    signature: &records[i].signature,
                    inverse_hint: &records[i].hint,
                })
                .collect();
            let mut output = [false; 101];
            verify_fresh_qwindow_batch_prehash_with_hints(
                &items,
                LowSPolicy::RequireLowS,
                &mut workspace,
                &mut output,
            )
            .unwrap();
            for (i, &actual) in output[..100].iter().enumerate() {
                assert_eq!(actual, pattern == 0 || pattern == 2 && i % 2 == 0);
            }
            assert!(!output[100]);
            if !uncompressed && pattern == 0 {
                for i in 0..100 {
                    let e = workspace.equations[i].as_ref().unwrap();
                    let c = workspace
                        .tables
                        .table(i)
                        .unwrap()
                        .operation_counts(&e.u1, &e.u2);
                    assert_eq!(c.scheduled_doublings, 129);
                    g += c.generator_additions;
                    q += c.public_key_additions;
                }
            }
            // Any malformed row aborts atomically, invalidates the prior ready
            // tables, and cannot turn the next complete run into a cache hit.
            let mut malformed = items.clone();
            malformed[37].public_key = &[0];
            let before = output;
            assert_eq!(
                verify_fresh_qwindow_batch_prehash_with_hints(
                    &malformed,
                    LowSPolicy::RequireLowS,
                    &mut workspace,
                    &mut output
                ),
                Err(BatchError {
                    index: 37,
                    error: Error::PublicKey
                })
            );
            assert_eq!(output, before);
            verify_fresh_qwindow_batch_prehash_with_hints(
                &items,
                LowSPolicy::RequireLowS,
                &mut workspace,
                &mut output,
            )
            .unwrap();
            assert_eq!(output, before);
        }
    }
    let reversed: Vec<_> = records
        .iter()
        .rev()
        .map(|r| FreshEcdsaItem {
            public_key: &r.key,
            digest: &r.digest,
            signature: &r.signature,
            inverse_hint: &r.hint,
        })
        .collect();
    let mut reversed_output = [false; 100];
    verify_fresh_qwindow_batch_prehash_with_hints(
        &reversed,
        LowSPolicy::RequireLowS,
        &mut workspace,
        &mut reversed_output,
    )
    .unwrap();
    assert_eq!(reversed_output, [true; 100]);
    std::println!(
        "QW{W}: N=100 native_scratch={} scheduled_doubles=12900 G_additions={g} Q_additions={q} prep_doubles=100 prep_projective_additions={} normalized_Zs={} field_inversions=1 sweep_affine_beta_fieldM={}",
        workspace.storage_bytes(),
        100 * T,
        100 * T,
        100 * (5 * T + O)
    );
    (g, q)
}

#[test]
fn exact_archived_many_key_corpus_both_sec1_formats_patterns_counts_and_recovery() {
    let a = hundred::<3, 2, 1>();
    let b = hundred::<4, 4, 3>();
    let c = hundred::<5, 8, 7>();
    let d = hundred::<6, 16, 15>();
    assert_eq!([a.0, b.0, c.0, d.0], [a.0; 4]);
    assert!(a.1 > b.1 && b.1 > c.1 && c.1 > d.1);
}

fn table_entries<const W: usize, const O: usize, const T: usize>() {
    let keys: Vec<_> = [1, 2, 17]
        .into_iter()
        .map(|i| k256::PublicKey::from_sec1_bytes(&public_key(&secret(i)).unwrap()).unwrap())
        .collect();
    let mut workspace = k256::FreshQWindowBatchWorkspace::<3, W, O, T>::default();
    for key in &keys {
        assert!(workspace.push_public_key(key));
    }
    workspace.finish();
    let lambda = crate::nonzero_scalar(
        &hex("5363ad4cc05c30e0a5261c028812645a122e22ea20816678df02967c1b23bd72"),
        Error::Scalar,
    )
    .unwrap();
    let scalars = [
        Scalar::ZERO,
        Scalar::ONE,
        Scalar::from(2u64),
        -Scalar::ONE,
        <Scalar as Reduce<U256>>::reduce_bytes(&sha256(b"Q random").into()),
    ];
    for (i, key) in keys.iter().enumerate() {
        let point = ProjectivePoint::from(*key.as_affine());
        let table = workspace.table(i).unwrap();
        for odd in (1..2 * O).step_by(2) {
            for l in [
                Scalar::from(odd as u64),
                -Scalar::from(odd as u64),
                lambda * Scalar::from(odd as u64),
                -(lambda * Scalar::from(odd as u64)),
            ] {
                let reference = point * l;
                let r = <Scalar as Reduce<U256>>::reduce_bytes(&reference.to_affine().x());
                assert!(table.lincomb_generator_x_matches_vartime(&Scalar::ZERO, &l, &r));
            }
        }
        for k in &scalars {
            for l in &scalars {
                let p = ProjectivePoint::lincomb(&ProjectivePoint::GENERATOR, k, &point, l);
                let r = <Scalar as Reduce<U256>>::reduce_bytes(&p.to_affine().x());
                assert_eq!(
                    table.lincomb_generator_x_matches_vartime(k, l, &r),
                    !bool::from(p.is_identity())
                );
                assert!(!table.lincomb_generator_x_matches_vartime(k, l, &(r + Scalar::ONE)));
            }
        }
    }
}

#[test]
fn every_q_table_entry_both_signs_beta_and_identity_full_width_equations() {
    table_entries::<3, 2, 1>();
    table_entries::<4, 4, 3>();
    table_entries::<5, 8, 7>();
    table_entries::<6, 16, 15>();
}

fn boundary<const W: usize>() {
    let mut cases = vec![
        (0, 0),
        (1, 0),
        (63, 0),
        (64, 0),
        (127, 0),
        (128, 0),
        (u64::MAX, 0),
        (0, 1),
        (u64::MAX, 1),
        (0, 1 << 63),
        (u64::MAX, u64::MAX),
    ];
    for i in 0..64 {
        let h = sha256(&[i]);
        cases.push((
            u64::from_be_bytes(h[..8].try_into().unwrap()),
            u64::from_be_bytes(h[8..16].try_into().unwrap()),
        ));
    }
    for (lo, hi) in cases {
        for negative in [false, true] {
            let mut ds = [0; 129];
            recode::recode::<W>(lo, hi, negative, &mut ds);
            let mut bytes = [0; 32];
            bytes[16..24].copy_from_slice(&hi.to_be_bytes());
            bytes[24..].copy_from_slice(&lo.to_be_bytes());
            let input = digest_scalar(&bytes).unwrap();
            let mut got = Scalar::ZERO;
            let mut power = Scalar::ONE;
            let mut last = None;
            for (i, &d) in ds.iter().enumerate() {
                if d != 0 {
                    assert!(d.unsigned_abs() < (1 << (W - 1)));
                    assert_eq!(d & 1, 1);
                    if let Some(last) = last {
                        assert!(i - last >= W);
                    }
                    last = Some(i);
                    let mag = Scalar::from(d.unsigned_abs() as u64);
                    got += (if d < 0 { -mag } else { mag }) * power;
                }
                power += power;
            }
            assert_eq!(got, if negative { -input } else { input });
            if lo == u64::MAX && hi == u64::MAX {
                assert_eq!(ds[0], if negative { 1 } else { -1 });
                assert_eq!(ds[128], if negative { -1 } else { 1 });
                assert!(ds[1..128].iter().all(|&d| d == 0));
            }
        }
    }
}
#[test]
fn exact_private_recoder_reconstructs_all_widths_and_128_bit_signed_carries() {
    boundary::<3>();
    boundary::<4>();
    boundary::<5>();
    boundary::<6>();
}

#[test]
fn empty_capacity_and_output_suffix_are_preserved() {
    let mut empty = FreshEcdsaQ3Workspace::<0>::default();
    let mut output = [true];
    verify_fresh_qwindow_batch_prehash_with_hints(
        &[],
        LowSPolicy::RequireLowS,
        &mut empty,
        &mut output,
    )
    .unwrap();
    assert_eq!(output, [true]);
    let records = corpus();
    let r = &records[0];
    let item = FreshEcdsaItem {
        public_key: &r.key,
        digest: &r.digest,
        signature: &r.signature,
        inverse_hint: &r.hint,
    };
    let mut small = FreshEcdsaQ6Workspace::<1>::default();
    assert_eq!(
        verify_fresh_qwindow_batch_prehash_with_hints(
            &[item, item],
            LowSPolicy::RequireLowS,
            &mut small,
            &mut [true; 2]
        ),
        Err(BatchError {
            index: 2,
            error: Error::BatchCapacity
        })
    );
    assert_eq!(
        verify_fresh_qwindow_batch_prehash_with_hints(
            &[item],
            LowSPolicy::RequireLowS,
            &mut small,
            &mut []
        ),
        Err(BatchError {
            index: 1,
            error: Error::BatchCapacity
        })
    );
}
