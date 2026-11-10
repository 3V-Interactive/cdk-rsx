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
fn fused_double_and_triple_matches_scalar_with_identity_masks_and_long_lazy_chains() {
    let g = ProjectivePoint::GENERATOR;
    let special = [
        g,
        -g,
        g.double(),
        g.endomorphism(),
        point(88001),
        point(88002),
    ];
    for first in 0..special.len() {
        let base = core::array::from_fn(|lane| special[(first + lane) % special.len()]);
        for mask in 0..16 {
            let expected = core::array::from_fn(|lane| {
                if mask & (1 << lane) == 0 {
                    base[lane]
                } else {
                    ProjectivePoint::IDENTITY
                }
            });
            let input = P4::select(&packed(&base), &P4::identity(), mask);
            let (doubled, tripled) = input.double_and_triple();
            check(&doubled, &expected.map(|point| point.double()));
            check(&tripled, &expected.map(|point| point * Scalar::from(3u64)));
        }
    }
    let mut expected = core::array::from_fn(|lane| point(88100 + lane as u64));
    let mut actual = packed(&expected);
    for turn in 0..256 {
        // Repeated general additions and negations carry the existing lazy
        // X<=6,Y<=3,Z<=2 representations into the fused formula.
        let inputs = core::array::from_fn(|lane| point(88200 + 4 * turn + lane as u64));
        actual = actual.add(&packed(&inputs)).negate();
        expected = core::array::from_fn(|lane| -(expected[lane] + inputs[lane]));
        let (doubled, tripled) = actual.double_and_triple();
        check(&doubled, &expected.map(|point| point.double()));
        check(&tripled, &expected.map(|point| point * Scalar::from(3u64)));
        actual = if turn % 2 == 0 { doubled } else { tripled };
        expected = expected.map(|point| point * Scalar::from(if turn % 2 == 0 { 2u64 } else { 3 }));
    }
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

#[test]
fn indexed_simd_gather_scatter_all_masks_partial_counts_and_untouched_slots() {
    let expected: std::vec::Vec<_> = (0..13)
        .map(|i| {
            if i % 5 == 0 {
                ProjectivePoint::IDENTITY
            } else {
                point(10000 + i)
            }
        })
        .collect();
    let original: std::vec::Vec<_> = expected
        .iter()
        .map(|p| P1::from_affine(&A1::from_affine(&p.to_affine()), false))
        .collect();
    let indices = [11, 2, 8, 5];
    for mask in 0..16 {
        let mut ids = indices;
        for lane in 0..4 {
            if mask & (1 << lane) == 0 {
                ids[lane] = usize::MAX;
            }
        }
        let v = P4::gather_masked(&original, &ids, mask);
        check(
            &v,
            &core::array::from_fn(|lane| {
                if mask & (1 << lane) != 0 {
                    expected[indices[lane]]
                } else {
                    ProjectivePoint::IDENTITY
                }
            }),
        );
        let result = v.double().negate();
        let mut actual = original.clone();
        result.scatter_masked(&mut actual, &ids, mask);
        for i in 0..actual.len() {
            let transformed = (0..4).any(|lane| mask & (1 << lane) != 0 && indices[lane] == i);
            assert_eq!(
                actual[i].to_projective(),
                if transformed {
                    -expected[i].double()
                } else {
                    expected[i]
                }
            );
        }
    }
    for count in 0..=4 {
        let mut ids = indices;
        for lane in count..4 {
            ids[lane] = usize::MAX;
        }
        let v = P4::gather_indexed(&original, &ids, count);
        let mut actual = original.clone();
        v.double().scatter_indexed(&mut actual, &ids, count);
        for i in 0..actual.len() {
            assert_eq!(
                actual[i].to_projective(),
                if indices[..count].contains(&i) {
                    expected[i].double()
                } else {
                    expected[i]
                }
            );
        }
    }
    let repeated = P4::gather_masked(&original, &[2; 4], 15);
    check(&repeated, &[expected[2]; 4]);
}

#[test]
fn indexed_simd_scatter_rejects_duplicate_and_bad_indices_before_any_write() {
    use std::panic::{AssertUnwindSafe, catch_unwind};
    let original = packed(&[point(20000), point(20001), point(20002), point(20003)]).to_points();
    let value = packed(&[point(30000), point(30001), point(30002), point(30003)]);
    for (indices, mask) in [
        ([0, 0, 2, 3], 15),
        ([0, 1, 2, 1], 10),
        ([0, 1, 2, 99], 15),
        ([0, 1, 99, 3], 5),
    ] {
        let mut actual = original;
        assert!(
            catch_unwind(AssertUnwindSafe(|| value.scatter_masked(
                &mut actual,
                &indices,
                mask
            )))
            .is_err()
        );
        for i in 0..4 {
            assert_eq!(actual[i].to_projective(), original[i].to_projective());
        }
    }
}

#[test]
fn finite_point_fast_paths_preserve_horizontal_chords_with_zero_r_nonzero_h() {
    // The secp endomorphism changes X and preserves Y. Thus P and beta(P)
    // have r=0,h!=0: they are neither equal nor opposite and must add normally.
    let a = core::array::from_fn(|i| point(40000 + i as u64));
    let b = a.map(|p| p.endomorphism());
    let expected = core::array::from_fn(|i| a[i] + b[i]);
    let va = packed(&a);
    let vb = packed(&b);
    check(&va.add(&vb), &expected);
    check(&va.add_affine(&affine(&b), 0), &expected);
    assert!(expected.iter().all(|p| !bool::from(p.is_identity())));
    for mask in 0..16 {
        let finite = P4::select(&P4::identity(), &va, mask);
        let other = P4::select(&vb, &P4::identity(), mask);
        check(
            &finite.add(&other),
            &core::array::from_fn(|i| if mask & (1 << i) != 0 { a[i] } else { b[i] }),
        );
    }
}

#[test]
fn affine_z1_mixed_addition_matches_oracle_for_signed_exceptional_lanes() {
    let g = ProjectivePoint::GENERATOR;
    let special = [
        ProjectivePoint::IDENTITY,
        g,
        -g,
        g.double(),
        -g.double(),
        point(50000),
        point(50000).endomorphism(),
    ];
    for first in 0..special.len() {
        let a: [ProjectivePoint; 4] =
            core::array::from_fn(|i| special[(first + i) % special.len()]);
        for initial_signs in 0..16 {
            let inputs = affine(&a);
            let storage = core::array::from_fn(|i| {
                let result = P1::from_affine(&inputs[i], initial_signs & (1 << i) != 0);
                assert_eq!(result.is_affine_z1(), !bool::from(a[i].is_identity()));
                result
            });
            let a: [ProjectivePoint; 4] = core::array::from_fn(|i| {
                if initial_signs & (1 << i) == 0 {
                    a[i]
                } else {
                    -a[i]
                }
            });
            let va = P4::from_points(&storage);
            for second in 0..special.len() {
                let b = core::array::from_fn(|i| special[(second + i) % special.len()]);
                for signs in [0, 5, 10, 15] {
                    let expected = core::array::from_fn(|i| {
                        a[i] + if signs & (1 << i) == 0 { b[i] } else { -b[i] }
                    });
                    let result = va.add_affine_z1(&affine(&b), signs);
                    check(&result, &expected);
                    check(&result.double(), &expected.map(|p| p.double()));
                    check(
                        &result.add(&va),
                        &core::array::from_fn(|i| expected[i] + a[i]),
                    );
                }
            }
        }
    }
}

#[test]
fn affine_z1_checked_fallback_masks_and_fresh_bucket_chains() {
    let a = core::array::from_fn(|i| point(60000 + i as u64));
    let b = a.map(|p| p.endomorphism());
    let va = packed(&a);
    let general = va.double();
    assert!(general.to_points().iter().all(|p| !p.is_affine_z1()));

    // Every infinity pattern and sign mask preserves independent lane work.
    // The endomorphism gives horizontal chords with r=0 but h!=0 as well.
    for amask in 0..16 {
        for bmask in 0..16 {
            let signs = (amask ^ bmask) & 15;
            let aq = P4::select(&P4::identity(), &va, amask);
            let bq = core::array::from_fn(|i| {
                if bmask & (1 << i) == 0 {
                    ProjectivePoint::IDENTITY
                } else {
                    b[i]
                }
            });
            let expected = core::array::from_fn(|i| {
                (if amask & (1 << i) == 0 {
                    ProjectivePoint::IDENTITY
                } else {
                    a[i]
                }) + if signs & (1 << i) == 0 { bq[i] } else { -bq[i] }
            });
            check(&aq.add_affine_z1(&affine(&bq), signs), &expected);
            // One or more non-unit finite Z coordinates force a safe fallback.
            let aq = P4::select(&aq, &general, 5);
            let expected = core::array::from_fn(|i| {
                (if 5 & (1 << i) != 0 {
                    a[i].double()
                } else if amask & (1 << i) == 0 {
                    ProjectivePoint::IDENTITY
                } else {
                    a[i]
                }) + if signs & (1 << i) == 0 { bq[i] } else { -bq[i] }
            });
            check(&aq.add_affine_z1(&affine(&bq), signs), &expected);
        }
    }

    // One hundred unrelated buckets, all built in this call, each take the
    // specialized second update before entering arbitrary Jacobian chains.
    let mut buckets = [P1::IDENTITY; 100];
    let mut expected = [ProjectivePoint::IDENTITY; 100];
    for (i, bucket) in buckets.iter_mut().enumerate() {
        let p = point(70000 + i as u64);
        *bucket = P1::from_affine(&A1::from_affine(&p.to_affine()), i % 3 == 0);
        expected[i] = if i % 3 == 0 { -p } else { p };
    }
    for turn in 0..8 {
        for group in 0..25 {
            let ids = core::array::from_fn(|lane| group * 4 + lane);
            let q = core::array::from_fn(|lane| point(80000 + (turn * 100 + ids[lane]) as u64));
            let signs = ((turn + group) & 15) as u8;
            let packed = P4::gather_indexed(&buckets, &ids, 4);
            let result = packed.add_affine_z1(&affine(&q), signs);
            result.scatter_indexed(&mut buckets, &ids, 4);
            for lane in 0..4 {
                expected[ids[lane]] += if signs & (1 << lane) == 0 {
                    q[lane]
                } else {
                    -q[lane]
                };
                assert_eq!(buckets[ids[lane]].to_projective(), expected[ids[lane]]);
            }
        }
    }
}

#[test]
fn scalar_bucket_assignment_matches_complete_group_for_all_affine_constructors() {
    let mut points = std::vec![ProjectivePoint::IDENTITY, ProjectivePoint::GENERATOR];
    points.extend((0..100).map(|i| point(90000 + i)));
    for original in points {
        for p in [
            original,
            -original,
            original.endomorphism(),
            -original.endomorphism(),
        ] {
            // Negating an affine point directly may leave a lazy, noncanonical
            // Y. Both public scratch conversions must normalize it correctly.
            for native in [p.to_affine(), -(-p).to_affine()] {
                let affine = A1::from_affine(&native);
                for negative in [false, true] {
                    let actual = P1::from_affine(&affine, negative);
                    assert_eq!(actual.to_projective(), if negative { -p } else { p });
                    assert_eq!(actual.is_identity(), bool::from(p.is_identity()));
                    assert_eq!(actual.is_affine_z1(), !bool::from(p.is_identity()));
                }
            }
        }
    }
}
