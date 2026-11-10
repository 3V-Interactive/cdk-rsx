use super::*;
use crate::Scalar;
use elliptic_curve::group::Group;

fn packed(points: &[ProjectivePoint; 4]) -> PublicXyzzPoint4 {
    PublicXyzzPoint4::identity().add_affine(
        &points.map(|p| PublicSimdAffine::from_affine(&p.to_affine())),
        0,
    )
}

fn check(actual: &PublicXyzzPoint4, expected: &[ProjectivePoint; 4]) {
    for (a, e) in actual.to_points().iter().zip(expected) {
        assert_eq!(a.to_projective(), *e);
        assert_eq!(a.is_identity(), bool::from(e.is_identity()));
    }
}

fn masked(points: &[ProjectivePoint; 4], mask: u8) -> [ProjectivePoint; 4] {
    core::array::from_fn(|i| {
        if mask & (1 << i) == 0 {
            points[i]
        } else {
            ProjectivePoint::IDENTITY
        }
    })
}

#[test]
fn xyzz_all_identity_masks_equal_opposite_and_mixed_fallback_match_group() {
    let g = ProjectivePoint::GENERATOR;
    let a = [g, -g, g.double(), g.endomorphism()];
    for b in [
        a,
        a.map(|p| -p),
        a.map(|p| p.double()),
        a.map(|p| p.endomorphism()),
    ] {
        for left_mask in 0..16 {
            let left = masked(&a, left_mask);
            let input = packed(&left);
            check(&input.double(), &left.map(|p| p.double()));
            let (twice, thrice) = input.double_and_triple();
            check(&twice, &left.map(|p| p.double()));
            check(&thrice, &left.map(|p| p * Scalar::from(3u64)));
            for right_mask in 0..16 {
                let right = masked(&b, right_mask);
                let affine = right.map(|p| PublicSimdAffine::from_affine(&p.to_affine()));
                let expected = core::array::from_fn(|i| left[i] + right[i]);
                check(&input.add(&packed(&right)), &expected);
                check(&input.add_affine(&affine, 0), &expected);
                check(&input.add_affine_z1(&affine, 0), &expected);
                let doubled = input.double();
                let expected = core::array::from_fn(|i| left[i].double() - right[i]);
                check(&doubled.add_affine(&affine, 15), &expected);
                check(&doubled.add_affine_z1(&affine, 15), &expected);
            }
        }
    }
}

#[test]
fn xyzz_long_lazy_chains_and_maximal_coordinate_representatives_match_group() {
    let g = ProjectivePoint::GENERATOR;
    let mut expected = [g, -g, g.double(), g.endomorphism()];
    let mut actual = packed(&expected);
    // Raw representatives at the documented X6/Y3/ZZ1/ZZZ1 limits, without
    // changing their residues. p+1 fits the magnitude-one denominator contract.
    let p_plus_one = [
        0x3fffc30, 0x3ffffbf, 0x3ffffff, 0x3ffffff, 0x3ffffff, 0x3ffffff, 0x3ffffff, 0x3ffffff,
        0x3ffffff, 0x3fffff,
    ];
    actual.x = actual.x.add(&F4::zero().negate(4));
    actual.y = actual.y.add(&F4::zero().negate(1));
    actual.zz = F4(p_plus_one.map(Word::splat));
    actual.zzz = F4(p_plus_one.map(Word::splat));
    let updates = [17u64, 19, 23, 29].map(|s| g * Scalar::from(s));
    let affine = updates.map(|p| PublicSimdAffine::from_affine(&p.to_affine()));
    for mask in 0..16 {
        let input = PublicXyzzPoint4::select(&actual, &PublicXyzzPoint4::identity(), mask);
        let expected = masked(&expected, mask);
        let mut assigned = input;
        assigned.add_affine_masked_indexed_assign(&affine, &[0, 1, 2, 3], 15, mask);
        check(
            &assigned,
            &core::array::from_fn(|i| {
                if mask & (1 << i) != 0 {
                    expected[i] - updates[i]
                } else {
                    expected[i] + updates[i]
                }
            }),
        );
        check(&input.double(), &expected.map(|p| p.double()));
        let (twice, thrice) = input.double_and_triple();
        check(&twice, &expected.map(|p| p.double()));
        check(&thrice, &expected.map(|p| p * Scalar::from(3u64)));
        check(&input.add(&input), &expected.map(|p| p.double()));
        check(&input.add(&input.negate()), &[ProjectivePoint::IDENTITY; 4]);
    }
    for turn in 0..128 {
        let inputs = core::array::from_fn(|i| g * Scalar::from(100 + 4 * turn + i as u64));
        let affine = inputs.map(|p| PublicSimdAffine::from_affine(&p.to_affine()));
        let mut assigned = actual;
        assigned.add_affine_masked_indexed_assign(&affine, &[0, 1, 2, 3], 15, 0);
        check(
            &assigned,
            &core::array::from_fn(|i| expected[i] + inputs[i]),
        );
        actual = actual.add(&packed(&inputs)).negate();
        expected = core::array::from_fn(|i| -(expected[i] + inputs[i]));
        let (twice, thrice) = actual.double_and_triple();
        check(&twice, &expected.map(|p| p.double()));
        check(&thrice, &expected.map(|p| p * Scalar::from(3u64)));
        actual = if turn % 2 == 0 { twice } else { thrice };
        expected = expected.map(|p| p * Scalar::from(if turn % 2 == 0 { 2u64 } else { 3 }));
    }
}

#[test]
fn xyzz_indexed_reads_and_scatter_preserve_masks_tails_and_untouched_buckets() {
    let g = ProjectivePoint::GENERATOR;
    let values = [
        g,
        -g,
        g.double(),
        ProjectivePoint::IDENTITY,
        g.endomorphism(),
    ];
    let points = values.map(|p| {
        PublicXyzzPoint::from_affine(&PublicSimdAffine::from_affine(&p.to_affine()), false)
    });
    let affine = values.map(|p| PublicSimdAffine::from_affine(&p.to_affine()));
    let destinations = [4, 0, 3, 1];
    for mask in 0u8..16 {
        let indices = core::array::from_fn(|i| {
            if mask & (1 << i) == 0 {
                usize::MAX
            } else {
                destinations[i]
            }
        });
        let gathered = PublicXyzzPoint4::gather_masked(&points, &indices, mask);
        check(
            &gathered,
            &core::array::from_fn(|i| {
                if mask & (1 << i) == 0 {
                    ProjectivePoint::IDENTITY
                } else {
                    values[destinations[i]]
                }
            }),
        );
        let mut output = points;
        gathered
            .double()
            .scatter_masked(&mut output, &indices, mask);
        for i in 0..5 {
            let touched = (0..4).any(|lane| mask & (1 << lane) != 0 && destinations[lane] == i);
            assert_eq!(
                output[i].to_projective(),
                if touched {
                    values[i].double()
                } else {
                    values[i]
                }
            );
        }
        for negative in 0u8..16 {
            let sum = gathered.add_affine_masked_indexed(&affine, &indices, mask, negative);
            check(
                &sum,
                &core::array::from_fn(|i| {
                    if mask & (1 << i) == 0 {
                        ProjectivePoint::IDENTITY
                    } else if negative & (1 << i) != 0 {
                        ProjectivePoint::IDENTITY
                    } else {
                        values[destinations[i]].double()
                    }
                }),
            );
        }
    }
    for count in 0..=4 {
        let mut indices = destinations;
        indices[count..].fill(usize::MAX);
        let gathered = PublicXyzzPoint4::gather_indexed(&points, &indices, count);
        let expected = core::array::from_fn(|i| {
            if i < count {
                values[destinations[i]]
            } else {
                ProjectivePoint::IDENTITY
            }
        });
        check(&gathered, &expected);
        check(
            &PublicXyzzPoint4::identity().add_affine_indexed(&affine, &indices, count, 0),
            &expected,
        );
        check(
            &PublicXyzzPoint4::identity().add_affine_z1_indexed(&affine, &indices, count, 0),
            &expected,
        );
    }
}

#[test]
fn xyzz_in_place_mixed_update_preserves_retained_lanes_and_complete_cases() {
    let g = ProjectivePoint::GENERATOR;
    let base = [g, -g, g.double(), g.endomorphism()];
    for double in [false, true] {
        let original = if double {
            packed(&base).double()
        } else {
            packed(&base)
        };
        let base = if double {
            base.map(|p| p.double())
        } else {
            base
        };
        for left_mask in [0, 5, 15] {
            let left = masked(&base, left_mask);
            let input =
                PublicXyzzPoint4::select(&original, &PublicXyzzPoint4::identity(), left_mask);
            for right in [
                base,
                base.map(|p| -p),
                base.map(|p| p.endomorphism().double()),
                [ProjectivePoint::IDENTITY; 4],
            ] {
                let affine = right.map(|p| PublicSimdAffine::from_affine(&p.to_affine()));
                for mask in 0u8..16 {
                    let indices = core::array::from_fn(|lane| {
                        if mask & (1 << lane) == 0 {
                            usize::MAX
                        } else {
                            lane
                        }
                    });
                    for negative in 0u8..16 {
                        let value =
                            input.add_affine_masked_indexed(&affine, &indices, mask, negative);
                        let mut assigned = input;
                        assigned
                            .add_affine_masked_indexed_assign(&affine, &indices, mask, negative);
                        assert_eq!(assigned.infinity, value.infinity);
                        for (actual, expected) in [
                            (&assigned.x, &value.x),
                            (&assigned.y, &value.y),
                            (&assigned.zz, &value.zz),
                            (&assigned.zzz, &value.zzz),
                        ] {
                            for limb in 0..10 {
                                assert_eq!(actual.0[limb].array(), expected.0[limb].array());
                            }
                        }
                        check(
                            &assigned,
                            &core::array::from_fn(|lane| {
                                if mask & (1 << lane) == 0 {
                                    left[lane]
                                } else if negative & (1 << lane) != 0 {
                                    left[lane] - right[lane]
                                } else {
                                    left[lane] + right[lane]
                                }
                            }),
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn xyzz_batch_normalization_and_horizontal_sum_preserve_identity_and_denominators() {
    let g = ProjectivePoint::GENERATOR;
    let values = [g, -g, g.double(), ProjectivePoint::IDENTITY];
    let packed = packed(&values).double().negate();
    let expected = values.map(|p| -p.double());
    let points = packed.to_points();
    assert_eq!(
        PublicXyzzPoint::batch_to_affine(&points),
        expected.map(|p| p.to_affine())
    );
    assert_eq!(
        packed.sum_lanes().to_projective(),
        expected.iter().copied().sum::<ProjectivePoint>()
    );
    assert_eq!(
        PublicXyzzPoint::batch_to_affine(&[PublicXyzzPoint::IDENTITY; 4]),
        [AffinePoint::IDENTITY; 4]
    );
    assert!(PublicXyzzPoint::batch_to_affine::<0>(&[]).is_empty());
}
