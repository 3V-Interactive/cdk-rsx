use k256::elliptic_curve::group::Group;
use k256::{ProjectivePoint, PublicSimdAffine, PublicXyzzPoint, PublicXyzzPoint4, Scalar};

fn check(actual: &PublicXyzzPoint4, expected: &[ProjectivePoint; 4]) {
    for (a, b) in actual.to_points().iter().zip(expected) {
        assert_eq!(a.to_projective(), *b);
        assert_eq!(a.is_identity(), bool::from(b.is_identity()));
    }
}

#[test]
fn xyzz_experimental_public_msm_preserves_masks_signs_and_lazy_chains() {
    let g = ProjectivePoint::GENERATOR;
    let base = [g, -g, g.double(), g.endomorphism()];
    let affine = base.map(|p| PublicSimdAffine::from_affine(&p.to_affine()));
    for mask in 0u8..16 {
        let expected = core::array::from_fn(|i| {
            if mask & (1 << i) == 0 {
                base[i]
            } else {
                ProjectivePoint::IDENTITY
            }
        });
        let initial = PublicXyzzPoint4::select(
            &PublicXyzzPoint4::identity().add_affine(&affine, 0),
            &PublicXyzzPoint4::identity(),
            mask,
        );
        let (twice, thrice) = initial.double_and_triple();
        check(&twice, &expected.map(|p| p.double()));
        check(&thrice, &expected.map(|p| p * Scalar::from(3u64)));
        check(
            &initial.add(&initial.negate()),
            &[ProjectivePoint::IDENTITY; 4],
        );
        check(
            &initial.add_affine_z1(&affine, 15),
            &core::array::from_fn(|i| expected[i] - base[i]),
        );
        check(
            &twice.add_affine_z1(&affine, 0),
            &core::array::from_fn(|i| expected[i].double() + base[i]),
        );
    }
    let mut expected = base;
    let mut actual = PublicXyzzPoint4::identity().add_affine(&affine, 0);
    for turn in 0..64u64 {
        let inputs = core::array::from_fn(|i| g * Scalar::from(10 + 4 * turn + i as u64));
        let affine = inputs.map(|p| PublicSimdAffine::from_affine(&p.to_affine()));
        actual = actual.add_affine(&affine, 0).double().negate();
        expected = core::array::from_fn(|i| -(expected[i] + inputs[i]).double());
        check(&actual, &expected);
        let (twice, thrice) = actual.double_and_triple();
        check(&twice, &expected.map(|p| p.double()));
        check(&thrice, &expected.map(|p| p * Scalar::from(3u64)));
    }
    let points = actual.to_points();
    assert_eq!(
        PublicXyzzPoint::batch_to_affine(&points),
        expected.map(|p| p.to_affine())
    );
    let expected = expected
        .into_iter()
        .fold(ProjectivePoint::IDENTITY, |a, b| a + b);
    assert_eq!(actual.sum_lanes().to_projective(), expected);
}
