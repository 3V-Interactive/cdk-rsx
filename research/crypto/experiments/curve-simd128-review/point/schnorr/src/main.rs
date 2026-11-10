use batch::{
    msm::{ENCODING_BYTES, Term, Window},
    simd_msm::{self, Config, Workspace},
};
use k256::elliptic_curve::{bigint::U256, ops::Reduce};
use k256::{
    AffinePoint, ProjectivePoint as P, PublicSimdAffine as A, PublicSimdPoint as B,
    PublicSimdPoint4 as B4, Scalar,
};
fn packed(points: &[P; 4]) -> B4 {
    B4::from_points(&points.map(|p| B::from_affine(&A::from_affine(&p.to_affine()), false)))
}
fn assert_points(actual: &B4, expected: &[P; 4]) {
    for (i, p) in actual.to_points().iter().enumerate() {
        assert_eq!(p.to_projective(), expected[i]);
    }
}
fn main() {
    let mut actual = B4::identity();
    let mut expected = [P::IDENTITY; 4];
    let mut turns = 0;
    for step in 0..768usize {
        let other = core::array::from_fn(|lane| {
            if (step + lane) % 7 == 0 {
                P::IDENTITY
            } else {
                P::GENERATOR * Scalar::from(((step * 5 + lane * 3) % 37 + 1) as u64)
            }
        });
        let raw = other.map(|p| A::from_affine(&p.to_affine()));
        let mask = (step % 16) as u8;
        match step % 8 {
            0 => {
                actual = actual.double();
                expected = expected.map(|p| p.double());
            }
            1 => {
                actual = actual.negate();
                expected = expected.map(|p| -p);
            }
            2 => {
                actual = actual.add_affine(&raw, mask);
                for i in 0..4 {
                    expected[i] += if mask & (1 << i) != 0 {
                        -other[i]
                    } else {
                        other[i]
                    };
                }
            }
            3 => {
                let point = packed(&other).double();
                actual = actual.add(&point);
                for i in 0..4 {
                    expected[i] += other[i].double();
                }
            }
            4 => {
                actual = B4::select(&actual, &packed(&other), mask);
                for i in 0..4 {
                    if mask & (1 << i) != 0 {
                        expected[i] = other[i];
                    }
                }
            }
            5 => {
                let other = B4::select(&actual, &actual.negate(), mask);
                actual = actual.add(&other);
                for i in 0..4 {
                    expected[i] = if mask & (1 << i) != 0 {
                        P::IDENTITY
                    } else {
                        expected[i].double()
                    };
                }
            }
            6 => {
                actual = actual.add(&actual.negate());
                expected = [P::IDENTITY; 4];
            }
            _ => {
                actual = actual.add_affine(&raw, mask ^ 15);
                for i in 0..4 {
                    expected[i] += if (mask ^ 15) & (1 << i) != 0 {
                        -other[i]
                    } else {
                        other[i]
                    };
                }
            }
        }
        assert_points(&actual, &expected);
        turns += 1;
    }
    let mut reductions = 0;
    for highest in 0..=128usize {
        let mut s = [Scalar::ZERO; 4];
        let mut r = s;
        let mut total = Scalar::ZERO;
        for index in 0..highest {
            let v = if index % 5 == 0 {
                Scalar::ZERO
            } else {
                let v = Scalar::from((index * 7 + 3) as u64);
                if index % 3 == 0 { -v } else { v }
            };
            r[index % 4] += v;
            s[index % 4] += v * Scalar::from((index / 4 + 1) as u64);
            total += v * Scalar::from((index + 1) as u64);
        }
        let sums = packed(&s.map(|v| P::GENERATOR * v));
        let running = packed(&r.map(|v| P::GENERATOR * v));
        assert_eq!(
            B4::weighted_bucket_sum(&sums, &running).to_projective(),
            P::GENERATOR * total
        );
        reductions += 1;
    }
    let mut msm_cases = 0;
    let mut collisions = 0;
    for count in [0usize, 1, 2, 3, 4, 5, 7, 16, 33, 65, 100, 201] {
        let terms: Vec<_> = (0..count)
            .map(|i| {
                let h = k256::sha2::Sha256::digest((i as u64).to_le_bytes());
                let scalar = match i % 8 {
                    0 | 1 => Scalar::ONE,
                    2 | 3 => Scalar::from(2u64),
                    4 => Scalar::from(3u64),
                    5 => -Scalar::ONE,
                    6 => Scalar::ZERO,
                    _ => <Scalar as Reduce<U256>>::reduce_bytes(&h),
                };
                let p = if i % 13 == 0 {
                    P::IDENTITY
                } else {
                    let p = P::GENERATOR * Scalar::from((i % 11 + 1) as u64);
                    if i % 3 == 0 { -p } else { p }
                };
                Term {
                    point: p.to_affine(),
                    scalar,
                }
            })
            .collect();
        let expected = terms
            .iter()
            .fold(P::IDENTITY, |s, t| s + P::from(t.point) * t.scalar);
        for bits in 2..=8 {
            if count > 65 && bits != 7 {
                continue;
            }
            for glv in [false, true] {
                let config = Config {
                    window: Window::new(bits).unwrap(),
                    glv,
                };
                let mut bytes = vec![[0; ENCODING_BYTES]; config.encodings(count)];
                let mut affine = vec![A::IDENTITY; config.encodings(count)];
                let mut buckets = vec![B::IDENTITY; config.buckets()];
                let mut scratch = Workspace {
                    encodings: &mut bytes,
                    affine: &mut affine,
                    buckets: &mut buckets,
                };
                let (result, stats) =
                    simd_msm::weighted_msm_with_stats_vartime(&terms, &mut scratch, config)
                        .unwrap();
                assert_eq!(
                    result.to_projective(),
                    expected,
                    "count{count} bits{bits} glv{glv}"
                );
                if count >= 33 {
                    assert!(stats.collision_flushes > 0);
                }
                collisions += stats.collision_flushes;
                msm_cases += 1;
            }
        }
    }
    println!(
        "Schnorr PASS point_turns={turns} compared_point_lanes={} bucket_reductions={reductions} collision_heavy_msm_cases={msm_cases} collision_flushes_observed={collisions} tails_and_identity=true",
        turns * 4
    );
}
use k256::sha2::Digest;
