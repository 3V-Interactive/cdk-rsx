use k256::elliptic_curve::{bigint::U256, group::Group, ops::Reduce};
use k256::sha2::{Digest, Sha256};
use k256::{
    ProjectivePoint, PublicSimdAffine as A1, PublicSimdPoint as P1, PublicSimdPoint4 as P4, Scalar,
};

fn affine(points: &[ProjectivePoint; 4]) -> [A1; 4] {
    points.map(|p| A1::from_affine(&p.to_affine()))
}
fn packed(points: &[ProjectivePoint; 4]) -> P4 {
    P4::identity().add_affine(&affine(points), 0)
}
fn check(actual: &P4, expected: &[ProjectivePoint; 4]) {
    for (i, point) in actual.to_points().iter().enumerate() {
        assert_eq!(point.to_projective(), expected[i], "lane{i}");
        assert_eq!(
            point.is_identity(),
            bool::from(expected[i].is_identity()),
            "identity lane{i}"
        );
    }
}
fn point(index: u64) -> ProjectivePoint {
    let hash = Sha256::digest(index.to_le_bytes());
    ProjectivePoint::GENERATOR * <Scalar as Reduce<U256>>::reduce_bytes(&hash)
}

#[test]
fn simd_point4_matches_scalar_jacobian_boundaries_full_width_and_long_chains() {
    let g = ProjectivePoint::GENERATOR;
    let special = [
        ProjectivePoint::IDENTITY,
        g,
        -g,
        g.double(),
        -g.double(),
        point(1),
        point(2),
    ];
    for first in 0..special.len() {
        for second in 0..special.len() {
            let a = core::array::from_fn(|i| special[(first + i) % special.len()]);
            let b = core::array::from_fn(|i| special[(second + i) % special.len()]);
            let va = packed(&a).double();
            let vb = packed(&b).double();
            let aa = a.map(|p| p.double());
            let bb = b.map(|p| p.double());
            check(&va.add(&vb), &core::array::from_fn(|i| aa[i] + bb[i]));
            check(&va.add(&va.negate()), &[ProjectivePoint::IDENTITY; 4]);
            for signs in 0..16 {
                check(
                    &va.add_affine(&affine(&b), signs),
                    &core::array::from_fn(|i| {
                        aa[i] + if signs & (1 << i) == 0 { b[i] } else { -b[i] }
                    }),
                );
            }
        }
    }
    let mut expected = [ProjectivePoint::IDENTITY; 4];
    let mut actual = P4::identity();
    for turn in 0..512 {
        let inputs = core::array::from_fn(|lane| point((turn * 4 + lane + 100) as u64));
        if turn % 3 == 0 {
            actual = actual.double();
            expected = expected.map(|p| p.double());
        } else if turn % 3 == 1 {
            let signs = (turn % 16) as u8;
            actual = actual.add_affine(&affine(&inputs), signs);
            expected = core::array::from_fn(|i| {
                expected[i]
                    + if signs & (1 << i) == 0 {
                        inputs[i]
                    } else {
                        -inputs[i]
                    }
            });
        } else {
            actual = actual.add(&packed(&inputs).double());
            expected = core::array::from_fn(|i| expected[i] + inputs[i].double());
        }
        check(&actual, &expected);
    }
    let a = core::array::from_fn(|i| point(50 + i as u64));
    let images = A1::endomorphism4(&affine(&a));
    check(
        &P4::identity().add_affine(&images, 0),
        &a.map(|p| p.endomorphism()),
    );
}

#[test]
fn simd_interleaved_bucket_reduction_matches_exact_digit_weights() {
    for count in [2usize, 4, 8, 16, 32, 64, 128] {
        let ordinary: std::vec::Vec<_> = (0..count)
            .map(|i| {
                if i % 7 == 0 {
                    ProjectivePoint::IDENTITY
                } else {
                    point(2000 + i as u64)
                }
            })
            .collect();
        let buckets: std::vec::Vec<_> = ordinary
            .iter()
            .map(|p| {
                packed(&[
                    *p,
                    ProjectivePoint::IDENTITY,
                    ProjectivePoint::IDENTITY,
                    ProjectivePoint::IDENTITY,
                ])
                .to_points()[0]
            })
            .collect();
        let mut running = P4::identity();
        let mut sums = P4::identity();
        for group in (0..count.div_ceil(4)).rev() {
            let block = core::array::from_fn(|lane| {
                buckets
                    .get(4 * group + lane)
                    .copied()
                    .unwrap_or(P1::IDENTITY)
            });
            running = running.add(&P4::from_points(&block));
            sums = sums.add(&running);
        }
        let expected = ordinary
            .iter()
            .enumerate()
            .fold(ProjectivePoint::IDENTITY, |sum, (i, p)| {
                sum + *p * Scalar::from((i + 1) as u64)
            });
        assert_eq!(
            P4::weighted_bucket_sum(&sums, &running).to_projective(),
            expected,
            "buckets{count}"
        );
    }
}
