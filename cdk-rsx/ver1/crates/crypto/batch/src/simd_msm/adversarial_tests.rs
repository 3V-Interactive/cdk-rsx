//! Deterministic public-input differential tests. These are arithmetic and
//! boundary regressions, not a cryptographic soundness argument or a RNG API.
use super::*;
use k256::{ProjectivePoint, elliptic_curve::PrimeField};
use std::{vec, vec::Vec};

/// SplitMix64 is used only to make these public test fixtures reproducible.
struct FixtureRng(u64);

impl FixtureRng {
    fn word(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        value ^ (value >> 31)
    }

    fn scalar(&mut self, bits: usize) -> Scalar {
        assert!(bits <= 256);
        loop {
            let mut bytes = [0; 32];
            for chunk in bytes.chunks_exact_mut(8) {
                chunk.copy_from_slice(&self.word().to_be_bytes());
            }
            for bit in bits..256 {
                bytes[31 - bit / 8] &= !(1 << (bit % 8));
            }
            // Narrow inputs reach their declared top bit as well as carrying
            // unrelated lower bits. Full-width candidates remain canonical.
            if bits != 0 && bits < 256 {
                bytes[31 - (bits - 1) / 8] |= 1 << ((bits - 1) % 8);
            }
            let candidate = Scalar::from_repr(bytes.into());
            if bool::from(candidate.is_some()) {
                return candidate.unwrap();
            }
        }
    }

    fn points(&mut self, count: usize) -> Vec<AffinePoint> {
        (0..count)
            .map(|_| (ProjectivePoint::GENERATOR * self.scalar(256)).to_affine())
            .collect()
    }

    fn terms(&mut self, points: &[AffinePoint], count: usize, bits: usize) -> Vec<Term> {
        (0..count)
            .map(|i| {
                let mut point = points[self.word() as usize % points.len()];
                if self.word() & 1 != 0 {
                    point = -point;
                }
                Term {
                    point: if i % 17 == 16 {
                        AffinePoint::IDENTITY
                    } else {
                        point
                    },
                    scalar: if i % 13 == 12 {
                        Scalar::ZERO
                    } else {
                        self.scalar(bits)
                    },
                }
            })
            .collect()
    }
}

struct Scratch {
    encodings: Vec<EncodedScalar>,
    affine: Vec<PublicSimdAffine>,
    buckets: Vec<PublicSimdPoint>,
}

impl Scratch {
    fn new(terms: usize, buckets: usize, poison: AffinePoint) -> Self {
        let affine = PublicSimdAffine::from_affine(&poison);
        Self {
            encodings: vec![[0xa5; msm::ENCODING_BYTES]; terms],
            affine: vec![affine; terms],
            buckets: vec![PublicSimdPoint::from_affine(&affine, true); buckets],
        }
    }

    fn borrow(&mut self) -> Workspace<'_> {
        Workspace {
            encodings: &mut self.encodings,
            affine: &mut self.affine,
            buckets: &mut self.buckets,
        }
    }

    fn poison(&mut self, point: AffinePoint) {
        let affine = PublicSimdAffine::from_affine(&point);
        self.encodings.fill([0xa5; msm::ENCODING_BYTES]);
        self.affine.fill(affine);
        self.buckets
            .fill(PublicSimdPoint::from_affine(&affine, true));
    }
}

fn naive_sum(terms: &[Term]) -> ProjectivePoint {
    // k256's ordinary projective arithmetic is independent of the public
    // radix26 SIMD/XYZZ formulas, recoding, bucket chains and lane scheduling.
    terms.iter().fold(ProjectivePoint::IDENTITY, |sum, term| {
        sum + term.point * term.scalar
    })
}

fn check_msm(
    terms: &[Term],
    scratch: &mut Scratch,
    width: u8,
    bits: usize,
    expected: ProjectivePoint,
) {
    let actual = weighted_msm_bounded_vartime(
        terms,
        &mut scratch.borrow(),
        Window::new(width).unwrap(),
        bits,
    )
    .unwrap();
    assert_eq!(
        actual.to_projective(),
        expected,
        "terms{}/bits{bits}/w{width}",
        terms.len()
    );
}

#[test]
fn seeded_public_points_cover_every_bound_and_byte_packed_transition() {
    let mut rng = FixtureRng(0x7261_6469_782d_7234);
    let points = rng.points(19);
    let mut scratch = Scratch::new(5, 128, points[0]);
    // Every bound is exercised with a random full-field base. Rotate windows
    // here; the existing maximal-integer test covers the full Cartesian grid.
    for bits in 0..=256 {
        let terms = rng.terms(&points, 1, bits);
        check_msm(
            &terms,
            &mut scratch,
            2 + (bits * 3 % 7) as u8,
            bits,
            naive_sum(&terms),
        );
    }
    for width in 2..=8 {
        // A bounded schedule has ceil((bits+2)/width) digits. Stress both
        // sides of the 33-byte fit boundary with unrelated public equations.
        // W8 fits every legal bound, so it reaches the 255/256-bit edges here.
        let boundary = (msm::ENCODING_BYTES * usize::from(width) - 2).min(256);
        for bits in boundary - 1..=(boundary + 1).min(256) {
            let terms = rng.terms(&points, 5, bits);
            check_msm(&terms, &mut scratch, width, bits, naive_sum(&terms));
        }
    }
}

#[test]
fn seeded_w6_w7_equations_rebuild_scratch_across_sizes_bounds_and_signs() {
    let mut rng = FixtureRng(0x706f_696e_742d_6d73);
    let points = rng.points(23);
    let mut scratch = Scratch::new(217, 128, points[0]);
    for (bits, count) in [
        (148, 217),
        (149, 3),
        (150, 4),
        (151, 5),
        (152, 100),
        (173, 16),
        (195, 17),
        (256, 1),
    ] {
        let terms = rng.terms(&points, count, bits);
        let expected = naive_sum(&terms);
        for width in [6, 7] {
            check_msm(&terms, &mut scratch, width, bits, expected);
            // A large previous result and its finite buckets cannot leak into
            // a partial group or the empty and all-zero equations.
            check_msm(
                &terms[..1],
                &mut scratch,
                width,
                bits,
                naive_sum(&terms[..1]),
            );
            check_msm(&[], &mut scratch, width, 0, ProjectivePoint::IDENTITY);
            check_msm(
                &[Term::ZERO; 5],
                &mut scratch,
                width,
                bits,
                ProjectivePoint::IDENTITY,
            );
            check_msm(&terms, &mut scratch, width, bits, expected);
        }
    }
}

#[test]
fn centered_half_digits_and_long_carries_survive_density_and_capacity_edges() {
    let mut rng = FixtureRng(0x6361_7272_792d_6564);
    let points = rng.points(3);
    let mut scratch = Scratch::new(msm::MAX_TERMS, 128, points[0]);
    for width in 2..=8 {
        let threshold = 8 * (1usize << (width - 1));
        let counts: Vec<_> = if threshold < msm::MAX_TERMS {
            vec![threshold - 1, threshold, threshold + 1]
        } else {
            vec![msm::MAX_TERMS]
        };
        for count in counts {
            let bases: Vec<_> = (0..count)
                .map(|i| match i % 11 {
                    0 | 1 | 4 | 7 => points[0],
                    2 | 8 => -points[0],
                    3 => AffinePoint::IDENTITY,
                    5 | 9 => points[1],
                    6 => -points[1],
                    _ => points[2],
                })
                .collect();
            let base_sum = bases
                .iter()
                .fold(ProjectivePoint::IDENTITY, |sum, point| sum + point);
            let mut scalars = vec![
                // The first digit is the negative half-window value; W8
                // reaches -128. Every input collides in the same bucket.
                (Scalar::from(1u64 << (width - 1)), usize::from(width)),
                // Consecutive lower all-one windows carry into the top one.
                (
                    Scalar::from((1u64 << (3 * width - 1)) - 1),
                    usize::from(3 * width - 1),
                ),
            ];
            if matches!(width, 6 | 7) && count == threshold + 1 {
                // Cross both the density and packed-encoding boundaries with
                // long finite chains, without hundreds of oracle multiplies.
                let bits = msm::ENCODING_BYTES * usize::from(width) - 1;
                scalars.push((rng.scalar(bits), bits));
            }
            for (scalar, bits) in scalars {
                let terms: Vec<_> = bases
                    .iter()
                    .map(|point| Term {
                        point: *point,
                        scalar,
                    })
                    .collect();
                // One common scalar permits an independent exact oracle with
                // one multiplication, even at the 1001-term capacity bound.
                check_msm(&terms, &mut scratch, width, bits, base_sum * scalar);
            }
        }
    }
}

#[test]
fn each_workspace_shortage_and_scalar_error_allows_reuse_of_poisoned_scratch() {
    let mut rng = FixtureRng(0x7363_7261_7463_6821);
    let points = rng.points(7);
    let terms = rng.terms(&points, 5, 148);
    let expected = naive_sum(&terms);
    let mut scratch = Scratch::new(terms.len(), 128, points[0]);
    for width in [2, 6, 7, 8] {
        let window = Window::new(width).unwrap();
        let bucket_count = 1usize << (width - 1);
        for shortage in 0..3 {
            scratch.poison(points[shortage]);
            let result = weighted_msm_bounded_vartime(
                &terms,
                &mut Workspace {
                    encodings: &mut scratch.encodings[..terms.len() - usize::from(shortage == 0)],
                    affine: &mut scratch.affine[..terms.len() - usize::from(shortage == 1)],
                    buckets: &mut scratch.buckets[..bucket_count - usize::from(shortage == 2)],
                },
                window,
                148,
            );
            assert_eq!(result.err(), Some(msm::Error::Capacity));
            // Exact required lengths must work after every distinct shortage.
            let actual = weighted_msm_bounded_vartime(
                &terms,
                &mut Workspace {
                    encodings: &mut scratch.encodings,
                    affine: &mut scratch.affine,
                    buckets: &mut scratch.buckets[..bucket_count],
                },
                window,
                148,
            )
            .unwrap();
            assert_eq!(actual.to_projective(), expected);
        }
    }
    let window = Window::new(7).unwrap();
    for bits in [
        0, 1, 7, 8, 31, 32, 127, 128, 147, 148, 151, 152, 173, 195, 255,
    ] {
        let mut bytes = [0; 32];
        bytes[31 - bits / 8] = 1 << (bits % 8);
        let mut invalid = [Term::ZERO; 5];
        // Even an identity point must not bypass the scalar-bound contract;
        // putting the invalid scalar last also exercises a full validation scan.
        invalid[4].scalar = Scalar::from_repr(bytes.into()).unwrap();
        scratch.poison(points[1]);
        assert_eq!(
            weighted_msm_bounded_vartime(&invalid, &mut scratch.borrow(), window, bits).err(),
            Some(msm::Error::ScalarRange)
        );
        check_msm(&terms, &mut scratch, 7, 148, expected);
    }
    for bits in [257, 258, usize::MAX] {
        assert_eq!(
            weighted_msm_bounded_vartime(&terms, &mut scratch.borrow(), window, bits).err(),
            Some(msm::Error::ScalarBits)
        );
        check_msm(&terms, &mut scratch, 7, 148, expected);
    }
    let negative_residue = [Term {
        point: points[0],
        scalar: -Scalar::ONE,
    }];
    assert_eq!(
        weighted_msm_bounded_vartime(&negative_residue, &mut scratch.borrow(), window, 255).err(),
        Some(msm::Error::ScalarRange)
    );
    check_msm(
        &negative_residue,
        &mut scratch,
        7,
        256,
        -ProjectivePoint::from(points[0]),
    );
    check_msm(&terms, &mut scratch, 7, 148, expected);
    let oversized = vec![Term::ZERO; msm::MAX_TERMS + 1];
    let mut large = Scratch::new(oversized.len(), 128, points[2]);
    assert_eq!(
        weighted_msm_bounded_vartime(&oversized, &mut large.borrow(), window, 0).err(),
        Some(msm::Error::Capacity)
    );
    check_msm(&terms, &mut large, 7, 148, expected);
}

#[test]
fn long_masked_lane_sequences_match_projective_addition_through_exceptions() {
    let mut rng = FixtureRng(0x6c61_6e65_2d72_6566);
    let mut points = rng.points(17);
    points.push(AffinePoint::IDENTITY);
    let fixed = points.len();
    points.extend([AffinePoint::IDENTITY; 4]);
    let mut affine: Vec<_> = points.iter().map(PublicSimdAffine::from_affine).collect();
    let mut expected = core::array::from_fn::<_, 4, _>(|lane| ProjectivePoint::from(points[lane]));
    let initial = core::array::from_fn(|lane| PublicSimdPoint::from_affine(&affine[lane], false));
    let mut actual = PublicSimdPoint4::from_points(&initial);
    for turn in 0..1024 {
        let mask = if turn % 64 < 2 { 15 } else { (turn % 16) as u8 };
        let mut negative = rng.word() as u8;
        let indices = if turn % 64 < 2 {
            // Equal and opposite inputs share a vector with identity padding
            // and an ordinary finite update; then cancelled lanes reactivate.
            for lane in 0..4 {
                points[fixed + lane] = if lane == 2 {
                    AffinePoint::IDENTITY
                } else if lane < 2 {
                    expected[lane].to_affine()
                } else {
                    points[rng.word() as usize % (fixed - 1)]
                };
                affine[fixed + lane] = PublicSimdAffine::from_affine(&points[fixed + lane]);
            }
            negative = if turn % 64 == 0 { 2 } else { 1 };
            core::array::from_fn(|lane| fixed + lane)
        } else {
            core::array::from_fn(|lane| {
                if mask & (1 << lane) == 0 {
                    usize::MAX
                } else {
                    rng.word() as usize % fixed
                }
            })
        };
        for lane in 0..4 {
            if mask & (1 << lane) != 0 {
                let point = ProjectivePoint::from(points[indices[lane]]);
                expected[lane] += if negative & (1 << lane) == 0 {
                    point
                } else {
                    -point
                };
            }
        }
        #[cfg(feature = "wasm-msm-xyzz")]
        actual.add_affine_masked_indexed_assign(&affine, &indices, mask | 0xf0, negative);
        #[cfg(not(feature = "wasm-msm-xyzz"))]
        {
            actual = actual.add_affine_masked_indexed(&affine, &indices, mask | 0xf0, negative);
        }
        if turn % 16 == 15 {
            for (lane, point) in actual.to_points().iter().enumerate() {
                assert_eq!(
                    point.to_projective(),
                    expected[lane],
                    "turn{turn}/lane{lane}"
                );
            }
        }
    }
}
