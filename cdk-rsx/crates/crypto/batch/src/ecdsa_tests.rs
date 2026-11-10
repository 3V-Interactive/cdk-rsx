use crate::tests::{
    FailedRng, TestRng, glv_pippenger, hex, jacobian_glv_pippenger, jacobian_pippenger, pippenger,
    signed_pippenger, with_workspace,
};
use crate::{ecdsa_explicit as e, *};
use cdk_rsx_crypto_secp256k1::{LowSPolicy as RootPolicy, experimental::ExplicitRSignature};
use k256::ProjectivePoint;
use k256::elliptic_curve::sec1::ToEncodedPoint;
use k256::elliptic_curve::{bigint::Encoding, group::Group};
use std::{vec, vec::Vec};

struct Row {
    key: Vec<u8>,
    digest: Vec<u8>,
    signature: Vec<u8>,
    expected: bool,
}
fn source() -> Vec<Row> {
    include_str!("../tests/vectors/independent-ecdsa.csv")
        .lines()
        .skip(1)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let f: Vec<_> = line.split(',').collect();
            Row {
                key: hex(f[1]),
                digest: hex(f[2]),
                signature: hex(f[3]),
                expected: f[4] == "true",
            }
        })
        .collect()
}
struct ExplicitRow {
    key: Vec<u8>,
    digest: Vec<u8>,
    signature: [u8; 65],
}
impl ExplicitRow {
    fn item(&self) -> e::Item<'_> {
        e::Item {
            public_key: &self.key,
            digest: &self.digest,
            signature: &self.signature,
        }
    }
}
fn good_rows() -> Vec<ExplicitRow> {
    source()
        .into_iter()
        .filter_map(|row| {
            let signature = ExplicitRSignature::from_standard(
                &row.key,
                &row.digest,
                &row.signature,
                RootPolicy::AllowHighS,
            )
            .ok()?;
            Some(ExplicitRow {
                key: row.key,
                digest: row.digest,
                signature: signature.to_bytes(),
            })
        })
        .collect()
}

#[test]
fn explicit_r_matches_all_independent_producer_verdicts_and_low_s_policy() {
    let rows = source();
    assert_eq!(rows.len(), 306);
    let mut reduced_x = 0;
    for (i, row) in rows.iter().enumerate() {
        let standard = cdk_rsx_crypto_secp256k1::verify_prehash(
            &row.key,
            &row.digest,
            &row.signature,
            RootPolicy::AllowHighS,
        );
        assert_eq!(matches!(standard, Ok(true)), row.expected, "ordinary {i}");
        let producer = ExplicitRSignature::from_standard(
            &row.key,
            &row.digest,
            &row.signature,
            RootPolicy::AllowHighS,
        );
        assert_eq!(producer.is_ok(), row.expected, "producer {i}");
        let Ok(producer) = producer else {
            continue;
        };
        let explicit = producer.to_bytes();
        if explicit[1..33] != row.signature[..32] {
            reduced_x += 1;
        }
        let item = e::Item {
            public_key: &row.key,
            digest: &row.digest,
            signature: &explicit,
        };
        for policy in [e::LowSPolicy::AllowHighS, e::LowSPolicy::RequireLowS] {
            let root_policy = if policy == e::LowSPolicy::AllowHighS {
                RootPolicy::AllowHighS
            } else {
                RootPolicy::RequireLowS
            };
            let expected = producer
                .verify_prehash(&row.key, &row.digest, root_policy)
                .unwrap();
            for algorithm in [
                pippenger(5),
                signed_pippenger(6),
                glv_pippenger(7),
                jacobian_pippenger(6),
                jacobian_glv_pippenger(7),
                msm::Algorithm::BinaryStraus,
            ] {
                with_workspace(1, |w| {
                    assert_eq!(
                        e::verify_single(item, w, algorithm, policy),
                        Ok(expected),
                        "single {i}"
                    );
                    assert_eq!(
                        e::verify_batch(&[item], w, algorithm, policy),
                        Ok(expected),
                        "batch {i}"
                    );
                    assert_eq!(
                        e::verify_batch_randomized(
                            &[item],
                            w,
                            algorithm,
                            policy,
                            &mut TestRng::new()
                        ),
                        Ok(expected),
                        "randomized {i}"
                    );
                });
            }
        }
    }
    assert_eq!(reduced_x, 4, "retain x>=n independent edge cases");
}

#[test]
fn explicit_r_valid_and_failed_cohorts_match_every_individual_at_1_to_500() {
    let rows = good_rows();
    for count in [1, 8, 32, 100, 128, 500] {
        let mut signatures: Vec<_> = (0..count).map(|i| rows[i % rows.len()].signature).collect();
        let items: Vec<_> = signatures
            .iter()
            .enumerate()
            .map(|(i, signature)| e::Item {
                public_key: &rows[i % rows.len()].key,
                digest: &rows[i % rows.len()].digest,
                signature,
            })
            .collect();
        let mut verdicts = vec![false; count];
        with_workspace(count, |w| {
            assert_eq!(
                e::verify_batch(&items, w, pippenger(5), e::LowSPolicy::AllowHighS),
                Ok(true)
            );
            assert_eq!(
                e::verify_batch_randomized(
                    &items,
                    w,
                    pippenger(5),
                    e::LowSPolicy::AllowHighS,
                    &mut TestRng::new()
                ),
                Ok(true)
            );
            let report = e::verify_batch_with_fallback(
                &items,
                w,
                pippenger(5),
                e::LowSPolicy::AllowHighS,
                &mut verdicts,
            )
            .unwrap();
            assert!(report.aggregate_accepted);
            assert_eq!(report.individual_checks, 0);
            assert!(verdicts.iter().all(|v| *v));
        });
        drop(items);
        for (i, signature) in signatures.iter_mut().enumerate() {
            if i % 3 == 0 || i == count - 1 {
                let s = Option::<Scalar>::from(Scalar::from_repr(
                    <[u8; 32]>::try_from(&signature[33..]).unwrap().into(),
                ))
                .unwrap();
                signature[33..].copy_from_slice(&(s + Scalar::ONE).to_bytes());
            }
        }
        let items: Vec<_> = signatures
            .iter()
            .enumerate()
            .map(|(i, signature)| e::Item {
                public_key: &rows[i % rows.len()].key,
                digest: &rows[i % rows.len()].digest,
                signature,
            })
            .collect();
        with_workspace(count, |w| {
            assert_eq!(
                e::verify_batch(&items, w, pippenger(5), e::LowSPolicy::AllowHighS),
                Ok(false)
            );
            let report = e::verify_batch_with_fallback(
                &items,
                w,
                pippenger(5),
                e::LowSPolicy::AllowHighS,
                &mut verdicts,
            )
            .unwrap();
            assert_eq!(report.individual_checks, count);
            assert_eq!(report.aggregate_attempts, 1);
            assert!(!report.aggregate_accepted);
            for (i, actual) in verdicts.iter().enumerate() {
                let expected = i % 3 != 0 && i != count - 1;
                assert_eq!(*actual, expected, "N{count}, i{i}");
                let control = ExplicitRSignature::from_bytes(items[i].signature)
                    .unwrap()
                    .verify_prehash(items[i].public_key, items[i].digest, RootPolicy::AllowHighS)
                    .unwrap();
                assert_eq!(*actual, control);
            }
            assert_eq!(report.invalid, verdicts.iter().filter(|v| !**v).count());
            assert_eq!(
                e::verify_batch_randomized_with_fallback(
                    &items,
                    w,
                    pippenger(5),
                    e::LowSPolicy::AllowHighS,
                    &mut TestRng::new(),
                    &mut verdicts
                ),
                Ok(report)
            );
        });
    }
}

fn cancel_pair(rows: &[ExplicitRow]) -> [[u8; 65]; 2] {
    let mut signatures = [rows[0].signature; 2];
    let s = Option::<Scalar>::from(Scalar::from_repr(
        <[u8; 32]>::try_from(&signatures[0][33..]).unwrap().into(),
    ))
    .unwrap();
    signatures[0][33..].copy_from_slice(&(s + Scalar::ONE).to_bytes());
    signatures[1][33..].copy_from_slice(&(s - Scalar::ONE).to_bytes());
    signatures
}

#[test]
fn explicit_r_independent_weights_reject_duplicate_and_adversarial_key_cancellation() {
    let rows = good_rows();
    let signatures = cancel_pair(&rows);
    let items = signatures.each_ref().map(|signature| e::Item {
        public_key: &rows[0].key,
        digest: &rows[0].digest,
        signature,
    });
    // The two invalid equations have exactly opposite nonzero residuals, so a
    // common weight for both would accept for every possible common value.
    let signature = ExplicitRSignature::from_bytes(&rows[0].signature).unwrap();
    assert_eq!(
        signature.verify_prehash(&rows[0].key, &rows[0].digest, RootPolicy::AllowHighS),
        Ok(true)
    );
    for item in items {
        assert_eq!(
            ExplicitRSignature::from_bytes(item.signature)
                .unwrap()
                .verify_prehash(item.public_key, item.digest, RootPolicy::AllowHighS),
            Ok(false)
        );
    }
    with_workspace(2, |w| {
        assert_eq!(
            e::verify_batch(&items, w, pippenger(5), e::LowSPolicy::AllowHighS),
            Ok(false)
        );
        assert_eq!(
            e::verify_batch_randomized(
                &items,
                w,
                msm::Algorithm::BinaryStraus,
                e::LowSPolicy::AllowHighS,
                &mut TestRng::new()
            ),
            Ok(false)
        );
    });
    let q = PublicKey::from_sec1_bytes(&rows[0].key)
        .unwrap()
        .to_projective();
    let a = ProjectivePoint::GENERATOR * Scalar::from(17u64);
    let keys = [q + a, q - a].map(|q| {
        PublicKey::from_affine(q.to_affine())
            .unwrap()
            .to_encoded_point(true)
    });
    let keyed = keys.each_ref().map(|key| e::Item {
        public_key: key.as_bytes(),
        digest: &rows[0].digest,
        signature: &rows[0].signature,
    });
    with_workspace(2, |w| {
        for item in keyed {
            assert_eq!(
                e::verify_single(item, w, pippenger(5), e::LowSPolicy::AllowHighS),
                Ok(false)
            );
        }
        assert_eq!(
            e::verify_batch(&keyed, w, pippenger(5), e::LowSPolicy::AllowHighS),
            Ok(false)
        );
        let r = <Scalar as Reduce<U256>>::reduce_bytes(
            (&<[u8; 32]>::try_from(&rows[0].signature[1..33]).unwrap()).into(),
        );
        let residual = a * r;
        assert!(!bool::from(residual.is_identity()));
        for coefficient in [Scalar::ONE, Scalar::from(7u64), -Scalar::ONE] {
            assert!(bool::from(
                (residual * coefficient - residual * coefficient).is_identity()
            ));
        }
    });
}

#[test]
fn explicit_r_transcript_strict_ranges_low_s_and_failure_recovery() {
    let rows = good_rows();
    let row = &rows[0];
    let item = row.item();
    let digest = e::transcript_hash(&[item], e::LowSPolicy::AllowHighS).unwrap();
    assert_ne!(
        digest,
        e::transcript_hash(&[item], e::LowSPolicy::RequireLowS).unwrap()
    );
    assert_ne!(
        digest,
        e::transcript_hash(&[item, item], e::LowSPolicy::AllowHighS).unwrap()
    );
    let other = rows
        .iter()
        .find(|r| r.signature != row.signature)
        .unwrap()
        .item();
    assert_ne!(
        e::transcript_hash(&[item, other], e::LowSPolicy::AllowHighS),
        e::transcript_hash(&[other, item], e::LowSPolicy::AllowHighS)
    );
    let mut changed = row.signature;
    changed[0] ^= 1;
    assert_ne!(
        digest,
        e::transcript_hash(
            &[e::Item {
                signature: &changed,
                ..item
            }],
            e::LowSPolicy::AllowHighS
        )
        .unwrap()
    );
    with_workspace(2, |w| {
        for s in [
            [0u8; 32],
            U256::from_be_hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141")
                .to_be_bytes(),
        ] {
            changed = row.signature;
            changed[33..].copy_from_slice(&s);
            assert_eq!(
                e::verify_batch(
                    &[e::Item {
                        signature: &changed,
                        ..item
                    }],
                    w,
                    pippenger(5),
                    e::LowSPolicy::AllowHighS
                ),
                Err(e::Error::Signature(0))
            );
        }
        changed = row.signature;
        changed[1..33].copy_from_slice(&FIELD_P.to_be_bytes());
        assert_eq!(
            e::verify_batch(
                &[e::Item {
                    signature: &changed,
                    ..item
                }],
                w,
                pippenger(5),
                e::LowSPolicy::AllowHighS
            ),
            Err(e::Error::Signature(0))
        );
        assert_eq!(
            e::verify_batch(
                &[e::Item {
                    signature: &row.signature[1..],
                    ..item
                }],
                w,
                pippenger(5),
                e::LowSPolicy::AllowHighS
            ),
            Err(e::Error::Signature(0))
        );
        let mut rng = TestRng::new();
        assert_eq!(
            e::verify_batch_randomized(
                &[e::Item {
                    public_key: &[],
                    ..item
                }],
                w,
                pippenger(5),
                e::LowSPolicy::AllowHighS,
                &mut rng
            ),
            Err(e::Error::PublicKey(0))
        );
        assert_eq!(rng.calls, 0);
        assert_eq!(
            e::verify_batch_randomized(
                &[item],
                w,
                pippenger(5),
                e::LowSPolicy::AllowHighS,
                &mut FailedRng
            ),
            Err(e::Error::Randomness)
        );
        assert_eq!(
            e::verify_batch(&[item], w, pippenger(5), e::LowSPolicy::AllowHighS),
            Ok(true)
        );
        assert_eq!(
            e::verify_batch(&[], w, pippenger(5), e::LowSPolicy::AllowHighS),
            Err(e::Error::BatchSize)
        );
        assert_eq!(
            e::verify_batch(&vec![item; 501], w, pippenger(5), e::LowSPolicy::AllowHighS),
            Err(e::Error::BatchSize)
        );
        let mut verdicts = [false; 2];
        let malformed = [
            e::Item {
                digest: &[],
                ..item
            },
            item,
        ];
        let report = e::verify_batch_with_fallback(
            &malformed,
            w,
            pippenger(5),
            e::LowSPolicy::AllowHighS,
            &mut verdicts,
        )
        .unwrap();
        assert_eq!(report.individual_checks, 2);
        assert_eq!(verdicts, [false, true]);
        assert_eq!(
            e::verify_batch_with_fallback(
                &[item],
                w,
                pippenger(5),
                e::LowSPolicy::AllowHighS,
                &mut []
            ),
            Err(e::Error::Workspace)
        );
        let old_len = w.terms.len();
        let mut tiny = Workspace {
            terms: &mut w.terms[..2],
            msm: msm::Workspace {
                encodings: &mut *w.msm.encodings,
                buckets: &mut *w.msm.buckets,
                jacobian_buckets: &mut [],
            },
        };
        assert!(old_len >= 3);
        assert_eq!(
            e::verify_batch(&[item], &mut tiny, pippenger(5), e::LowSPolicy::AllowHighS),
            Err(e::Error::Workspace)
        );
    });
}
