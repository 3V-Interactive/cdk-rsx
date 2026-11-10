use super::*;
use crate::schnorr_hints::tests::{cohort, official};
use crate::schnorr_hints::{IndependentSimdWorkspace, verify_independent};
use k256::elliptic_curve::{PrimeField, bigint::U256, group::Group, ops::Reduce};
use k256::sha2::{Digest, Sha256};
use k256::{AffinePoint, PublicSchnorrChunkWorkspace, Scalar};
use std::{format, string::String, vec, vec::Vec};

fn check(items: &[HintedItem<'_>], workspace: &mut IndependentChunkWorkspace) {
    let expected: Vec<_> = items.iter().map(|item| verify_single(*item)).collect();
    let sentinel = Err(Error::Input(crate::Error::Workspace));
    let mut actual = vec![sentinel; items.len() + 3];
    verify_independent_chunk16(items, workspace, &mut actual).unwrap();
    assert_eq!(&actual[..items.len()], expected);
    assert_eq!(&actual[items.len()..], &[sentinel; 3]);
    let mut quad = IndependentSimdWorkspace::default();
    let mut control = vec![sentinel; items.len() + 3];
    verify_independent(items, &mut quad, &mut control).unwrap();
    assert_eq!(actual, control);
}

#[test]
fn official_vectors_all_chunk_boundaries_tails_and_every_result_match_quad_and_scalar() {
    let mut workspace = IndependentChunkWorkspace::default();
    std::println!("chunk16_workspace_bytes {}", workspace.storage_bytes());
    let mut rows = official();
    for _ in 0..2 {
        let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
        check(&items, &mut workspace);
        rows.reverse();
    }
    for count in (1..=20).chain([
        31, 32, 33, 63, 64, 65, 99, 100, 101, 127, 128, 129, 499, 500,
    ]) {
        let rows = cohort(count, 32);
        for nonce in [false, true] {
            check(
                &rows.iter().map(|row| row.hinted(nonce)).collect::<Vec<_>>(),
                &mut workspace,
            );
        }
    }
}

#[test]
fn arbitrary_messages_invalid_mixed_malformed_and_compacted_rows_check_every_record() {
    let mut workspace = IndependentChunkWorkspace::default();
    for len in [
        0, 1, 31, 32, 33, 63, 64, 65, 119, 120, 127, 128, 129, 256, 512, 2048,
    ] {
        let rows = cohort(17, len);
        check(
            &rows.iter().map(|row| row.hinted(true)).collect::<Vec<_>>(),
            &mut workspace,
        );
    }
    for count in [100, 500] {
        let mut rows = cohort(count, 256);
        for row in &mut rows {
            row.message[0] ^= 1;
        }
        check(
            &rows.iter().map(|row| row.hinted(true)).collect::<Vec<_>>(),
            &mut workspace,
        );
    }
    let mut rows = cohort(100, 32);
    for (i, row) in rows.iter_mut().enumerate() {
        if i % 3 == 0 || i == 99 {
            row.message[0] ^= 1;
        }
    }
    let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
    check(&items, &mut workspace);
    let mut results = vec![Ok(false); items.len()];
    verify_independent_chunk16(&items, &mut workspace, &mut results).unwrap();
    let encode = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    for (i, row) in rows.iter().enumerate() {
        std::println!(
            "chunk16_noble {i} {} {} {} {}",
            encode(&row.public),
            encode(&row.message),
            encode(&row.signature),
            results[i].unwrap()
        );
    }
    rows[0].public.pop();
    rows[3].signature.pop();
    rows[7].signature[32..].fill(0);
    rows[21].signature[32..].copy_from_slice(&[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xfe, 0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c, 0xd0, 0x36,
        0x41, 0x41,
    ]);
    let field = [
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe, 0xff, 0xff,
        0xfc, 0x2f,
    ];
    rows[44].public.copy_from_slice(&field);
    rows[45].signature[..32].copy_from_slice(&field);
    let zero = [0; 32];
    let mut odd_p = rows[11].py;
    odd_p[31] |= 1;
    let mut odd_r = rows[12].ry;
    odd_r[31] |= 1;
    let mut items: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| row.hinted(i % 7 != 2))
        .collect();
    items[11].public_y = &odd_p;
    items[12].nonce_y = Some(&odd_r);
    items[19].nonce_y = Some(&[]);
    items[37].public_y = &zero;
    items[46].public_y = &field;
    items[98].nonce_y = Some(&zero);
    check(&items, &mut workspace);
}

#[test]
fn dense_queue_collisions_fullwidth_zero_identity_opposite_and_partial_lanes_match_group() {
    let mut workspace = PublicSchnorrChunkWorkspace::default();
    let mut equations = [PublicSchnorrSimdEquation::EMPTY; 16];
    let mut expected = [false; 16];
    for group in 0..32u32 {
        for lane in 0..16 {
            let index = group * 16 + lane as u32;
            let coefficient = if group % 4 == 0 {
                1
            } else {
                u64::from(index) + 2
            };
            let public = (ProjectivePoint::GENERATOR * Scalar::from(coefficient)).to_affine();
            let mut bytes = [0; 32];
            bytes[(index % 256 / 8) as usize] = 1 << (index % 8);
            let mut s = <Scalar as Reduce<U256>>::reduce_bytes(&bytes.into());
            let mut e =
                <Scalar as Reduce<U256>>::reduce_bytes(&Sha256::digest(index.to_le_bytes()));
            match index % 13 {
                0 => {
                    s = Scalar::ZERO;
                    e = Scalar::ZERO;
                }
                1 => {
                    s = Scalar::ONE;
                    e = Scalar::ZERO;
                }
                2 => {
                    s = -Scalar::ONE;
                    e = Scalar::ZERO;
                }
                3 => {
                    s = Scalar::ZERO;
                    e = Scalar::ONE;
                }
                4 => {
                    s = Scalar::ZERO;
                    e = -Scalar::ONE;
                }
                5 => {
                    s = Scalar::ONE;
                    e = Scalar::ONE;
                }
                _ => {}
            }
            let sum = ProjectivePoint::GENERATOR * s - ProjectivePoint::from(public) * e;
            let nonce = if index % 11 == 0 {
                AffinePoint::IDENTITY
            } else if index % 7 == 0 {
                (-sum).to_affine()
            } else {
                sum.to_affine()
            };
            let public = if index % 31 == 0 {
                AffinePoint::IDENTITY
            } else {
                public
            };
            equations[lane] = PublicSchnorrSimdEquation {
                public,
                s,
                challenge: e,
                nonce,
            };
            expected[lane] = !bool::from(ProjectivePoint::from(public).is_identity())
                && !bool::from(ProjectivePoint::from(nonce).is_identity())
                && ProjectivePoint::GENERATOR * s - ProjectivePoint::from(public) * e
                    == ProjectivePoint::from(nonce);
        }
        let sentinel = true;
        let mut actual = [sentinel; 19];
        assert!(workspace.verify_fresh_g12(&equations, &mut actual));
        assert_eq!(&actual[..16], &expected, "group{group}");
        assert_eq!(&actual[16..], &[sentinel; 3]);
        if group == 0 {
            for count in 1..=16 {
                let mut partial = [sentinel; 19];
                assert!(workspace.verify_fresh_g12(&equations[..count], &mut partial));
                assert_eq!(&partial[..count], &expected[..count]);
                assert!(partial[count..].iter().all(|value| *value == sentinel));
            }
        }
    }
    let mut short = [true; 15];
    assert!(!workspace.verify_fresh_g12(&equations, &mut short));
    assert_eq!(short, [true; 15]);
    assert!(!workspace.verify_fresh_g12(&[equations[0]; 17], &mut [false; 17]));
}

#[test]
fn capacity_is_atomic_and_repeated_chunk_prefixes_rebuild_every_row() {
    let mut workspace = IndependentChunkWorkspace::default();
    let rows = cohort(33, 32);
    let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
    let sentinel = Err(Error::Input(crate::Error::Workspace));
    let mut short = [sentinel; 32];
    assert_eq!(
        verify_independent_chunk16(&items, &mut workspace, &mut short),
        Err(Error::Input(crate::Error::Workspace))
    );
    assert_eq!(short, [sentinel; 32]);
    assert_eq!(
        verify_independent_chunk16(&[], &mut workspace, &mut short),
        Err(Error::Input(crate::Error::BatchSize))
    );
    let mut output = vec![sentinel; 501];
    assert_eq!(
        verify_independent_chunk16(&vec![items[0]; 501], &mut workspace, &mut output),
        Err(Error::Input(crate::Error::BatchSize))
    );
    assert!(output.iter().all(|result| *result == sentinel));
    for count in [33, 1, 32, 17, 16, 15, 4, 3, 31, 5, 2, 33] {
        check(&items[..count], &mut workspace);
    }
}

#[test]
fn lazy_negated_typed_affines_preserve_exact_private_table_equations() {
    let mut workspace = PublicSchnorrChunkWorkspace::default();
    let mut equations = [PublicSchnorrSimdEquation::EMPTY; 16];
    for group in 0..16u32 {
        let mut expected = [false; 16];
        for lane in 0..16 {
            let index = group * 16 + lane as u32;
            let original =
                (ProjectivePoint::GENERATOR * Scalar::from(u64::from(index) + 1)).to_affine();
            let public = if index % 2 == 0 {
                -original
            } else {
                -(-original)
            };
            let s = <Scalar as Reduce<U256>>::reduce_bytes(&Sha256::digest(index.to_le_bytes()));
            let challenge =
                <Scalar as Reduce<U256>>::reduce_bytes(&Sha256::digest((index + 1).to_be_bytes()));
            let sum = ProjectivePoint::GENERATOR * s - ProjectivePoint::from(public) * challenge;
            let nonce = -(-sum.to_affine());
            equations[lane] = PublicSchnorrSimdEquation {
                public,
                s,
                challenge,
                nonce,
            };
            expected[lane] = !bool::from(sum.is_identity());
        }
        let mut actual = [false; 16];
        assert!(workspace.verify_fresh_g12(&equations, &mut actual));
        assert_eq!(actual, expected, "group{group}");
    }
}

#[test]
fn rare_high_x_and_loose_endomorphism_tables_keep_full_xy_and_partial_lane_results() {
    let order = [
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xfe, 0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c, 0xd0, 0x36,
        0x41, 0x41,
    ];
    let minus_lambda = Scalar::from_repr(
        [
            0xac, 0x9c, 0x52, 0xb3, 0x3f, 0xa3, 0xcf, 0x1f, 0x5a, 0xd9, 0xe3, 0xfd, 0x77, 0xed,
            0x9b, 0xa4, 0xa8, 0x80, 0xb9, 0xfc, 0x8e, 0xc7, 0x39, 0xc2, 0xe0, 0xcf, 0xc8, 0x10,
            0xb5, 0x12, 0x83, 0xcf,
        ]
        .into(),
    )
    .unwrap();
    let mut points = Vec::new();
    for offset in 0..128u32 {
        let mut x = order;
        x[28..].copy_from_slice(&(0xd0364141 + offset).to_be_bytes());
        if let Some(point) = crate::lift_x(&x) {
            let image = k256::public_msm_endomorphism(&point);
            points.extend([point, -point, image, -image]);
            if points.len() == 16 {
                break;
            }
        }
    }
    assert_eq!(points.len(), 16);
    let equations: Vec<_> = points
        .iter()
        .map(|public| PublicSchnorrSimdEquation {
            public: *public,
            s: Scalar::ZERO,
            challenge: minus_lambda,
            nonce: k256::public_msm_endomorphism(public),
        })
        .collect();
    let mut workspace = PublicSchnorrChunkWorkspace::default();
    for count in 1..=16 {
        let mut actual = [false; 19];
        assert!(workspace.verify_fresh_g12(&equations[..count], &mut actual));
        assert!(actual[..count].iter().all(|result| *result));
        assert!(actual[count..].iter().all(|result| !*result));
    }
    let mut wrong = equations;
    for (i, equation) in wrong.iter_mut().enumerate() {
        if i % 5 == 0 {
            equation.nonce = -equation.nonce;
        }
    }
    let mut actual = [false; 16];
    assert!(workspace.verify_fresh_g12(&wrong, &mut actual));
    for (i, result) in actual.iter().enumerate() {
        assert_eq!(*result, i % 5 != 0);
    }
}
