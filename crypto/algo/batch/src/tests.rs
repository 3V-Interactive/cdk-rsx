use super::*;
use k256::elliptic_curve::{bigint::Encoding, group::Group};
use msm::{ProjectivePoint, Term, Window, weighted_msm_vartime};
use std::{vec, vec::Vec};

#[test]
fn fixed_challenge_tag_matches_literal_hash_and_original_challenge() {
    let expected_tag: [u8; 32] = Sha256::digest(b"BIP0340/challenge").into();
    assert_eq!(CHALLENGE_TAG, expected_tag);
    let prefix = challenge_prefix();
    for len in [0, 1, 32, 55, 56, 57, 63, 64, 65, 119, 120, 121, 256, 2048] {
        let message = vec![37; len];
        let digest = tagged(b"BIP0340/challenge")
            .chain_update([11; 32])
            .chain_update([29; 32])
            .chain_update(&message)
            .finalize();
        let expected = <Scalar as Reduce<U256>>::reduce_bytes(&digest);
        assert_eq!(
            challenge_with_prefix(&prefix, &[29; 32], &[11; 32], &message),
            expected
        );
    }
}

#[test]
fn fixed32_challenge_midstate_and_digest_match_streaming_at_all_boundaries() {
    let mut state = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut block = sha2::digest::core_api::Block::<Sha256>::default();
    block[..32].copy_from_slice(&CHALLENGE_TAG);
    block[32..].copy_from_slice(&CHALLENGE_TAG);
    sha2::compress256(&mut state, core::slice::from_ref(&block));
    assert_eq!(state, CHALLENGE_MIDSTATE);
    for seed in 0..256u32 {
        let public: [u8; 32] = Sha256::digest(seed.to_le_bytes()).into();
        let r: [u8; 32] = Sha256::digest(public).into();
        for len in [
            0, 1, 31, 32, 33, 55, 56, 57, 63, 64, 65, 119, 120, 121, 255, 256, 257, 511, 512, 513,
            2048, 8192,
        ] {
            if seed >= 8 && len != 32 {
                continue;
            }
            let message = vec![seed as u8; len];
            let digest = tagged(b"BIP0340/challenge")
                .chain_update(r)
                .chain_update(public)
                .chain_update(&message)
                .finalize();
            let expected = <Scalar as Reduce<U256>>::reduce_bytes(&digest);
            assert_eq!(challenge_fresh(&public, &r, &message), expected);
            assert_eq!(
                challenge_with_prefix(&challenge_prefix(), &public, &r, &message),
                expected
            );
            if len == 32 {
                let actual = challenge_hash32(&public, &r, message.as_slice().try_into().unwrap());
                assert_eq!(actual[..], digest[..]);
                if seed < 16 {
                    let encoded = actual
                        .iter()
                        .map(|byte| std::format!("{byte:02x}"))
                        .collect::<std::string::String>();
                    std::println!("fixed32_noble {seed} {encoded}");
                }
            }
        }
    }
}

struct Vector {
    public: Vec<u8>,
    message: Vec<u8>,
    signature: Vec<u8>,
    valid: bool,
}
pub(crate) fn hex(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|b| u8::from_str_radix(core::str::from_utf8(b).unwrap(), 16).unwrap())
        .collect()
}
fn vectors() -> Vec<Vector> {
    include_str!("../tests/vectors/bip340.csv")
        .lines()
        .skip(1)
        .filter(|s| !s.is_empty())
        .map(|line| {
            let fields: Vec<_> = line.split(',').collect();
            Vector {
                public: hex(fields[2]),
                message: hex(fields[4]),
                signature: hex(fields[5]),
                valid: fields[6] == "TRUE",
            }
        })
        .collect()
}
fn item(vector: &Vector) -> Item<'_> {
    Item {
        public_key: &vector.public,
        message: &vector.message,
        signature: &vector.signature,
    }
}
pub(crate) fn pippenger(bits: u8) -> Algorithm {
    Algorithm::Pippenger(Window::new(bits).unwrap())
}
pub(crate) fn signed_pippenger(bits: u8) -> Algorithm {
    Algorithm::SignedPippenger(Window::new(bits).unwrap())
}
pub(crate) fn glv_pippenger(bits: u8) -> Algorithm {
    Algorithm::GlvPippenger(Window::new(bits).unwrap())
}
pub(crate) fn jacobian_pippenger(bits: u8) -> Algorithm {
    Algorithm::JacobianPippenger(Window::new(bits).unwrap())
}
pub(crate) fn jacobian_glv_pippenger(bits: u8) -> Algorithm {
    Algorithm::JacobianGlvPippenger(Window::new(bits).unwrap())
}
pub(crate) fn with_workspace<T>(count: usize, f: impl FnOnce(&mut Workspace<'_>) -> T) -> T {
    let mut terms = vec![Term::ZERO; 2 * count + 1];
    let mut encodings = vec![[0; msm::ENCODING_BYTES]; 2 * (2 * count + 1)];
    let mut buckets = vec![ProjectivePoint::IDENTITY; 255];
    let mut jacobian_buckets = vec![msm::PublicMsmPoint::IDENTITY; 128];
    f(&mut Workspace {
        terms: &mut terms,
        msm: msm::Workspace {
            encodings: &mut encodings,
            buckets: &mut buckets,
            jacobian_buckets: &mut jacobian_buckets,
        },
    })
}

// Test-only deterministic entropy. No real key/nonce provisioning uses it.
pub(crate) struct TestRng {
    stream: ChaCha20,
    pub(crate) calls: usize,
}
impl TestRng {
    pub(crate) fn new() -> Self {
        Self {
            stream: ChaCha20::new((&[42u8; 32]).into(), (&[7u8; 12]).into()),
            calls: 0,
        }
    }
}
impl CryptoRng for TestRng {}
impl RngCore for TestRng {
    fn next_u32(&mut self) -> u32 {
        let mut b = [0; 4];
        self.fill_bytes(&mut b);
        u32::from_le_bytes(b)
    }
    fn next_u64(&mut self) -> u64 {
        let mut b = [0; 8];
        self.fill_bytes(&mut b);
        u64::from_le_bytes(b)
    }
    fn fill_bytes(&mut self, out: &mut [u8]) {
        self.try_fill_bytes(out).unwrap()
    }
    fn try_fill_bytes(&mut self, out: &mut [u8]) -> Result<(), rand_core::Error> {
        self.calls += 1;
        out.fill(0);
        self.stream.apply_keystream(out);
        Ok(())
    }
}
pub(crate) struct FailedRng;
impl CryptoRng for FailedRng {}
impl RngCore for FailedRng {
    fn next_u32(&mut self) -> u32 {
        panic!("unused")
    }
    fn next_u64(&mut self) -> u64 {
        panic!("unused")
    }
    fn fill_bytes(&mut self, _: &mut [u8]) {
        panic!("unused")
    }
    fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), rand_core::Error> {
        Err(rand_core::Error::from(
            core::num::NonZeroU32::new(rand_core::Error::CUSTOM_START).unwrap(),
        ))
    }
}

#[test]
fn every_official_bip340_vector_matches_single_and_both_batch_engines() {
    let rows = vectors();
    assert_eq!(rows.len(), 19);
    for (i, row) in rows.iter().enumerate() {
        let reference =
            cdk_rsx_crypto_secp256k1::schnorr_verify(&row.public, &row.message, &row.signature);
        assert_eq!(matches!(reference, Ok(true)), row.valid, "single vector{i}");
        for algorithm in [
            pippenger(5),
            signed_pippenger(6),
            glv_pippenger(7),
            jacobian_pippenger(6),
            jacobian_glv_pippenger(7),
            Algorithm::BinaryStraus,
        ] {
            with_workspace(1, |w| {
                let actual = verify_bip340_batch(&[item(row)], w, algorithm);
                assert_eq!(
                    matches!(actual, Ok(true)),
                    row.valid,
                    "batch vector{i}: {actual:?}"
                );
                let actual =
                    verify_bip340_batch_randomized(&[item(row)], w, algorithm, &mut TestRng::new());
                assert_eq!(
                    matches!(actual, Ok(true)),
                    row.valid,
                    "randomized vector{i}: {actual:?}"
                );
            });
        }
    }
}

#[test]
fn valid_batches_and_one_invalid_in_first_middle_or_last_position() {
    let source = vectors();
    let good: Vec<_> = source.iter().filter(|v| v.valid).collect();
    for count in [1, 8, 32, 100, 128, 500] {
        let items: Vec<_> = (0..count).map(|i| item(good[i % good.len()])).collect();
        with_workspace(count, |w| {
            assert_eq!(verify_bip340_batch(&items, w, pippenger(5)), Ok(true));
            assert_eq!(
                verify_bip340_batch_randomized(&items, w, pippenger(5), &mut TestRng::new()),
                Ok(true)
            );
        });
    }
    let mut bad = good[0].signature.clone();
    let s_bytes: [u8; 32] = bad[32..].try_into().unwrap();
    let s = Option::<Scalar>::from(Scalar::from_repr(s_bytes.into())).unwrap();
    bad[32..].copy_from_slice(&(s + Scalar::ONE).to_bytes());
    for position in [0, 15, 31] {
        let mut items: Vec<_> = (0..32).map(|i| item(good[i % good.len()])).collect();
        items[position] = Item {
            public_key: &good[0].public,
            message: &good[0].message,
            signature: &bad,
        };
        with_workspace(32, |w| {
            assert_eq!(verify_bip340_batch(&items, w, pippenger(5)), Ok(false));
            assert_eq!(
                verify_bip340_batch_randomized(
                    &items,
                    w,
                    Algorithm::BinaryStraus,
                    &mut TestRng::new()
                ),
                Ok(false)
            );
        });
    }
}

#[test]
fn failed_batch_fallback_checks_every_record_and_has_bounded_cost() {
    let source = vectors();
    let good: Vec<_> = source.iter().filter(|v| v.valid).collect();
    let mut bad = good[0].signature.clone();
    let s = Option::<Scalar>::from(Scalar::from_repr(
        <[u8; 32]>::try_from(&bad[32..]).unwrap().into(),
    ))
    .unwrap();
    bad[32..].copy_from_slice(&(s + Scalar::ONE).to_bytes());
    for count in [1, 8, 32, 100, 128, 500] {
        let mut items: Vec<_> = (0..count).map(|i| item(good[i % good.len()])).collect();
        let mut verdicts = vec![false; count];
        with_workspace(count, |w| {
            let report =
                verify_bip340_batch_with_fallback(&items, w, pippenger(5), &mut verdicts).unwrap();
            assert_eq!(
                report,
                BatchReport {
                    aggregate_accepted: true,
                    aggregate_attempts: 1,
                    individual_checks: 0,
                    invalid: 0,
                }
            );
            assert!(verdicts.iter().all(|valid| *valid));
            // A deterministic mixed batch, including bad records after the
            // first failure. The N=1 case is deliberately all invalid.
            for (i, row) in items.iter_mut().enumerate() {
                if i % 3 == 0 || i == count - 1 {
                    *row = Item {
                        public_key: &good[0].public,
                        message: &good[0].message,
                        signature: &bad,
                    };
                }
            }
            let report =
                verify_bip340_batch_with_fallback(&items, w, pippenger(5), &mut verdicts).unwrap();
            assert!(!report.aggregate_accepted);
            assert_eq!(report.aggregate_attempts, 1);
            assert_eq!(report.individual_checks, count);
            for (i, valid) in verdicts.iter().enumerate() {
                assert_eq!(*valid, i % 3 != 0 && i != count - 1, "N={count}, i={i}");
            }
            assert_eq!(report.invalid, verdicts.iter().filter(|v| !**v).count());
            let randomized = verify_bip340_batch_randomized_with_fallback(
                &items,
                w,
                pippenger(5),
                &mut TestRng::new(),
                &mut verdicts,
            )
            .unwrap();
            assert_eq!(randomized, report);
        });
    }
    // Malformed encodings also trigger complete fallback and exact verdicts;
    // an entropy failure is a caller error, never a fabricated invalid batch.
    let mut items: Vec<_> = (0..8).map(|i| item(good[i % good.len()])).collect();
    items[1].signature = &[];
    items[6].public_key = &[];
    with_workspace(8, |w| {
        let mut verdicts = [false; 8];
        let report =
            verify_bip340_batch_with_fallback(&items, w, pippenger(5), &mut verdicts).unwrap();
        assert_eq!(report.individual_checks, 8);
        assert_eq!(report.invalid, 2);
        assert_eq!(verdicts, [true, false, true, true, true, true, false, true]);
        assert_eq!(
            verify_bip340_batch_with_fallback(&items, w, pippenger(5), &mut [false; 7]),
            Err(Error::Workspace)
        );
        assert_eq!(
            verify_bip340_batch_randomized_with_fallback(
                &[item(good[0])],
                w,
                pippenger(5),
                &mut FailedRng,
                &mut verdicts,
            ),
            Err(Error::Randomness)
        );
    });
}

fn msm_reference(terms: &[Term]) -> ProjectivePoint {
    terms.iter().fold(ProjectivePoint::IDENTITY, |acc, term| {
        acc + term.point * term.scalar
    })
}

#[test]
fn unsigned_pippenger_all_windows_and_binary_straus_match_naive_public_msm() {
    for count in [0, 1, 2, 17, 67, 1001] {
        let terms: Vec<_> = (0..count)
            .map(|i| {
                let digest = Sha256::digest((i as u64).to_le_bytes());
                let mut scalar = <Scalar as Reduce<U256>>::reduce_bytes(&digest);
                if i % 11 == 0 {
                    scalar = Scalar::ZERO
                }
                if i % 13 == 0 {
                    scalar = -Scalar::ONE
                }
                let mut point = ProjectivePoint::GENERATOR * Scalar::from((i as u64) % 29 + 1);
                if i % 7 == 0 {
                    point = -point
                }
                if i % 19 == 0 {
                    point = ProjectivePoint::IDENTITY
                }
                Term {
                    point: point.to_affine(),
                    scalar,
                }
            })
            .collect();
        let expected = msm_reference(&terms);
        let mut bytes = vec![[0; msm::ENCODING_BYTES]; 2 * count];
        let mut buckets = vec![ProjectivePoint::IDENTITY; 255];
        let mut jacobian_buckets = vec![msm::PublicMsmPoint::IDENTITY; 128];
        let mut scratch = msm::Workspace {
            encodings: &mut bytes,
            buckets: &mut buckets,
            jacobian_buckets: &mut jacobian_buckets,
        };
        for width in 2..=8 {
            assert_eq!(
                weighted_msm_vartime(&terms, &mut scratch, pippenger(width)),
                Ok(expected),
                "count{count}, width{width}"
            );
            assert_eq!(
                weighted_msm_vartime(&terms, &mut scratch, signed_pippenger(width)),
                Ok(expected),
                "signed count{count}, width{width}"
            );
            assert_eq!(
                weighted_msm_vartime(&terms, &mut scratch, glv_pippenger(width)),
                Ok(expected),
                "GLV count{count}, width{width}"
            );
            for algorithm in [jacobian_pippenger(width), jacobian_glv_pippenger(width)] {
                assert_eq!(
                    weighted_msm_vartime(&terms, &mut scratch, algorithm),
                    Ok(expected),
                    "Jacobian count{count}, width{width}"
                );
                assert_eq!(
                    msm::weighted_msm_is_identity_vartime(&terms, &mut scratch, algorithm),
                    Ok(bool::from(expected.is_identity())),
                    "Jacobian identity count{count}, width{width}"
                );
            }
        }
        assert_eq!(
            weighted_msm_vartime(&terms, &mut scratch, Algorithm::BinaryStraus),
            Ok(expected)
        );
    }
}

#[test]
fn public_jacobian_addition_handles_identity_equal_opposite_and_long_chains() {
    use msm::PublicMsmPoint;
    let points: Vec<_> = [0u64, 1, 2, 3, 7, 17]
        .into_iter()
        .flat_map(|i| {
            let point = (ProjectivePoint::GENERATOR * Scalar::from(i)).to_affine();
            [point, -point]
        })
        .collect();
    for left in &points {
        let a = PublicMsmPoint::IDENTITY.add_affine(left, false).double();
        let reference_a = ProjectivePoint::from(*left).double();
        for right in &points {
            let b = PublicMsmPoint::IDENTITY.add_affine(right, false).double();
            let actual = a.add(&b);
            let expected = reference_a + ProjectivePoint::from(*right).double();
            assert_eq!(actual.to_projective(), expected);
            assert_eq!(actual.is_identity(), bool::from(expected.is_identity()));
        }
    }
    let mut actual = PublicMsmPoint::IDENTITY;
    let mut expected = ProjectivePoint::IDENTITY;
    for i in 0..2048 {
        let point = points[i % points.len()];
        let negative = i % 3 == 0;
        if i % 5 == 0 {
            actual = actual.double();
            expected = expected.double();
        } else if i % 2 == 0 {
            actual = actual.add_affine(&point, negative);
            expected += if negative { -point } else { point };
        } else {
            let other = PublicMsmPoint::IDENTITY
                .add_affine(&point, negative)
                .double();
            actual = actual.add(&other);
            expected += ProjectivePoint::from(if negative { -point } else { point }).double();
        }
        assert_eq!(actual.to_projective(), expected, "chain{i}");
    }
}

#[test]
fn signed_pippenger_preserves_long_carries_at_every_scalar_bit() {
    let mut terms = Vec::new();
    let mut power = Scalar::ONE;
    let mut sum = Scalar::ZERO;
    for _ in 0..256 {
        for scalar in [power, power - Scalar::ONE, power + Scalar::ONE] {
            terms.push(Term {
                point: AffinePoint::GENERATOR,
                scalar,
            });
            sum += scalar;
        }
        power += power;
    }
    terms.push(Term {
        point: AffinePoint::GENERATOR,
        scalar: -Scalar::ONE,
    });
    sum -= Scalar::ONE;
    let expected = ProjectivePoint::GENERATOR * sum;
    let mut encodings = vec![[0; msm::ENCODING_BYTES]; terms.len()];
    let mut buckets = vec![ProjectivePoint::IDENTITY; 128];
    let mut workspace = msm::Workspace {
        encodings: &mut encodings,
        buckets: &mut buckets,
        jacobian_buckets: &mut [],
    };
    for width in 2..=8 {
        assert_eq!(
            weighted_msm_vartime(&terms, &mut workspace, signed_pippenger(width)),
            Ok(expected),
            "width{width}"
        );
    }
}

fn unit_or_fixed_weight_equation(items: &[Item<'_>], weight: Scalar) -> bool {
    with_workspace(items.len(), |w| {
        prepare(items, w, pippenger(5)).unwrap();
        let mut generator = Scalar::ZERO;
        for i in 0..items.len() {
            let a = if i == 0 { Scalar::ONE } else { weight };
            generator += a * w.terms[2 * i].scalar;
            w.terms[2 * i].scalar = -a;
            w.terms[2 * i + 1].scalar *= -a;
        }
        w.terms[2 * items.len()] = Term {
            point: AffinePoint::GENERATOR,
            scalar: generator,
        };
        bool::from(msm_reference(&w.terms[..2 * items.len() + 1]).is_identity())
    })
}

#[test]
fn cancellation_attacks_defeat_unit_or_fixed_coefficients_but_not_bound_coefficients() {
    let rows = vectors();
    let good = &rows[0];
    let s_bytes: [u8; 32] = good.signature[32..].try_into().unwrap();
    let s = Option::<Scalar>::from(Scalar::from_repr(s_bytes.into())).unwrap();
    for fixed in [Scalar::ONE, Scalar::from(7u64)] {
        let mut first = good.signature.clone();
        let mut second = good.signature.clone();
        first[32..].copy_from_slice(&(s + fixed).to_bytes());
        second[32..].copy_from_slice(&(s - Scalar::ONE).to_bytes());
        let items = [
            Item {
                public_key: &good.public,
                message: &good.message,
                signature: &first,
            },
            Item {
                public_key: &good.public,
                message: &good.message,
                signature: &second,
            },
        ];
        assert!(
            !cdk_rsx_crypto_secp256k1::schnorr_verify(&good.public, &good.message, &first).unwrap()
        );
        assert!(
            !cdk_rsx_crypto_secp256k1::schnorr_verify(&good.public, &good.message, &second)
                .unwrap()
        );
        assert!(unit_or_fixed_weight_equation(&items, fixed));
        for algorithm in [
            pippenger(2),
            pippenger(5),
            pippenger(8),
            signed_pippenger(6),
            glv_pippenger(7),
            jacobian_pippenger(6),
            jacobian_glv_pippenger(7),
            Algorithm::BinaryStraus,
        ] {
            with_workspace(2, |w| {
                assert_eq!(verify_bip340_batch(&items, w, algorithm), Ok(false));
                assert_eq!(
                    verify_bip340_batch_randomized(&items, w, algorithm, &mut TestRng::new()),
                    Ok(false)
                );
            });
        }
    }
}

#[test]
fn framing_commits_every_field_count_order_and_message_boundary() {
    let rows = vectors();
    let a = &rows[0];
    let b = &rows[1];
    let first = [item(a), item(b)];
    let original = transcript_hash(&first).unwrap();
    assert_ne!(original, transcript_hash(&[item(b), item(a)]).unwrap());
    assert_ne!(original, transcript_hash(&[item(a)]).unwrap());
    let mut signature = a.signature.clone();
    signature[0] ^= 1;
    assert_ne!(
        original,
        transcript_hash(&[
            Item {
                signature: &signature,
                ..item(a)
            },
            item(b)
        ])
        .unwrap()
    );
    let mut public = a.public.clone();
    public[0] ^= 1;
    assert_ne!(
        original,
        transcript_hash(&[
            Item {
                public_key: &public,
                ..item(a)
            },
            item(b)
        ])
        .unwrap()
    );
    let left = [
        Item {
            message: b"a",
            ..item(a)
        },
        Item {
            message: b"bc",
            ..item(a)
        },
    ];
    let right = [
        Item {
            message: b"ab",
            ..item(a)
        },
        Item {
            message: b"c",
            ..item(a)
        },
    ];
    assert_ne!(
        transcript_hash(&left).unwrap(),
        transcript_hash(&right).unwrap()
    );
}

#[test]
fn malformed_inputs_workspace_limits_rng_failure_and_recovery_fail_closed() {
    let rows = vectors();
    let good = item(&rows[0]);
    let pair = [good, good];
    let mut rng = TestRng::new();
    with_workspace(2, |w| {
        let short = Item {
            signature: &good.signature[..63],
            ..good
        };
        assert_eq!(
            verify_bip340_batch_randomized(&[short], w, pippenger(5), &mut rng),
            Err(Error::Signature(0))
        );
        let field_p = FIELD_P.to_be_bytes();
        let invalid = Item {
            public_key: &field_p,
            ..good
        };
        assert_eq!(
            verify_bip340_batch_randomized(&[invalid], w, pippenger(5), &mut rng),
            Err(Error::PublicKey(0))
        );
        assert_eq!(rng.calls, 0);
        assert_eq!(
            verify_bip340_batch_randomized(&pair, w, pippenger(5), &mut FailedRng),
            Err(Error::Randomness)
        );
        assert_eq!(verify_bip340_batch(&pair, w, pippenger(5)), Ok(true));
        assert_eq!(
            verify_bip340_batch_randomized(&pair, w, pippenger(5), &mut rng),
            Ok(true)
        );
        assert_eq!(rng.calls, 1);
        assert_eq!(
            verify_bip340_batch(&[], w, pippenger(5)),
            Err(Error::BatchSize)
        );
        assert_eq!(
            verify_bip340_batch(&vec![good; 501], w, pippenger(5)),
            Err(Error::BatchSize)
        );
    });
    let big = vec![0; MAX_MESSAGE_BYTES + 1];
    assert_eq!(
        transcript_hash(&[Item {
            message: &big,
            ..good
        }]),
        Err(Error::MessageBounds)
    );
    let one_mib = &big[..MAX_MESSAGE_BYTES];
    assert_eq!(
        transcript_hash(&vec![
            Item {
                message: one_mib,
                ..good
            };
            17
        ]),
        Err(Error::MessageBounds)
    );
    with_workspace(1, |w| {
        assert_eq!(
            verify_bip340_batch(&pair, w, pippenger(5)),
            Err(Error::Workspace)
        )
    });
    let mut bytes = [];
    let mut buckets = [];
    assert_eq!(
        weighted_msm_vartime(
            &[Term::ZERO],
            &mut msm::Workspace {
                encodings: &mut bytes,
                buckets: &mut buckets,
                jacobian_buckets: &mut [],
            },
            pippenger(5)
        ),
        Err(msm::Error::Capacity)
    );
    for width in [0, 1, 9, 255] {
        assert_eq!(Window::new(width), Err(msm::Error::Window));
    }
}

#[test]
fn rejection_sampling_never_reduces_invalid_values_or_falls_back_to_a_fixed_weight() {
    let order =
        U256::from_be_hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141")
            .to_be_bytes();
    let one = Scalar::ONE.to_bytes();
    let inputs = [[0; 32], order, [255; 32], one.into()];
    let mut draws = 0;
    let value = sample_nonzero(|out| {
        *out = inputs[draws];
        draws += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(value, Scalar::ONE);
    assert_eq!(draws, 4);
    draws = 0;
    assert_eq!(
        sample_nonzero(|out| {
            out.fill(0);
            draws += 1;
            Ok(())
        }),
        Err(Error::Sampling)
    );
    assert_eq!(draws, 16);
}

#[test]
fn canonical_zero_s_is_an_equation_failure_and_noncanonical_scalars_are_errors() {
    let rows = vectors();
    let good = item(&rows[0]);
    let mut signature = rows[0].signature.clone();
    signature[32..].fill(0);
    with_workspace(1, |w| {
        assert_eq!(
            verify_bip340_batch(
                &[Item {
                    signature: &signature,
                    ..good
                }],
                w,
                pippenger(5)
            ),
            Ok(false)
        );
        let order =
            U256::from_be_hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141");
        signature[32..].copy_from_slice(&order.to_be_bytes());
        assert_eq!(
            verify_bip340_batch(
                &[Item {
                    signature: &signature,
                    ..good
                }],
                w,
                pippenger(5)
            ),
            Err(Error::Signature(0))
        );
        signature.copy_from_slice(good.signature);
        signature[..32].copy_from_slice(&FIELD_P.to_be_bytes());
        assert_eq!(
            verify_bip340_batch(
                &[Item {
                    signature: &signature,
                    ..good
                }],
                w,
                pippenger(5)
            ),
            Err(Error::Signature(0))
        );
    });
}

#[test]
fn native_workspace_layout_is_explicit_and_direct_msm_bounds_are_independent() {
    let point = core::mem::size_of::<ProjectivePoint>();
    let term = core::mem::size_of::<Term>();
    let caller_bytes = 1001 * (term + msm::ENCODING_BYTES) + 255 * point;
    let glv_bytes = 1001 * (term + 2 * msm::ENCODING_BYTES) + 128 * point;
    let jacobian = core::mem::size_of::<msm::PublicMsmPoint>();
    let jacobian_bytes = 1001 * (term + 2 * msm::ENCODING_BYTES) + 128 * jacobian;
    std::println!(
        "native point_bytes={point} term_bytes={term} max_caller_workspace_bytes={caller_bytes} max_GLV_workspace_bytes={glv_bytes} jacobian_point_bytes={jacobian} max_jacobian_GLV_workspace_bytes={jacobian_bytes}"
    );
    assert!(caller_bytes <= 256 * 1024);
    assert!(glv_bytes <= 256 * 1024);
    assert!(jacobian_bytes <= 256 * 1024);
    let terms = vec![Term::ZERO; 1002];
    let mut encodings = vec![[0; msm::ENCODING_BYTES]; 1002];
    let mut buckets = vec![ProjectivePoint::IDENTITY; 255];
    assert_eq!(
        weighted_msm_vartime(
            &terms,
            &mut msm::Workspace {
                encodings: &mut encodings,
                buckets: &mut buckets,
                jacobian_buckets: &mut [],
            },
            pippenger(5)
        ),
        Err(msm::Error::Capacity)
    );
    let mut no_buckets = [];
    let mut scratch = msm::Workspace {
        encodings: &mut encodings,
        buckets: &mut no_buckets,
        jacobian_buckets: &mut [],
    };
    assert_eq!(
        weighted_msm_vartime(&[Term::ZERO], &mut scratch, pippenger(2)),
        Err(msm::Error::Capacity)
    );
    assert_eq!(
        weighted_msm_vartime(&[Term::ZERO], &mut scratch, Algorithm::BinaryStraus),
        Ok(ProjectivePoint::IDENTITY)
    );
    assert_eq!(
        weighted_msm_vartime(&[Term::ZERO], &mut scratch, jacobian_pippenger(2)),
        Err(msm::Error::Capacity)
    );
    let mut one_encoding = [[0; msm::ENCODING_BYTES]; 1];
    let mut enough_buckets = [ProjectivePoint::IDENTITY; 2];
    assert_eq!(
        weighted_msm_vartime(
            &[Term::ZERO],
            &mut msm::Workspace {
                encodings: &mut one_encoding,
                buckets: &mut enough_buckets,
                jacobian_buckets: &mut [],
            },
            glv_pippenger(2)
        ),
        Err(msm::Error::Capacity)
    );
}
