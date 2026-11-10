use super::*;
use crate::schnorr_hints::tests::{cohort, official};
use k256::elliptic_curve::{bigint::U256, group::Group, ops::Reduce};
use k256::sha2::{Digest, Sha256};
use k256::{AffinePoint, ProjectivePoint, PublicSchnorrSimdEquation, PublicSchnorrSimdWorkspace};
use std::{format, string::String, vec, vec::Vec};

fn check(items: &[HintedItem<'_>], workspace: &mut IndependentSimdWorkspace) {
    let expected: Vec<_> = items.iter().map(|item| verify_single(*item)).collect();
    let sentinel = Err(Error::Input(crate::Error::Workspace));
    let mut actual = vec![sentinel; items.len() + 3];
    verify_independent(items, workspace, &mut actual).unwrap();
    assert_eq!(&actual[..items.len()], expected);
    assert_eq!(&actual[items.len()..], &[sentinel; 3]);
}

#[test]
fn official19_and_every_tail_preserve_exact_independent_results() {
    let mut workspace = IndependentSimdWorkspace::default();
    std::println!("independent_workspace_bytes {}", workspace.storage_bytes());
    let mut rows = official();
    for _ in 0..2 {
        let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
        check(&items, &mut workspace);
        rows.reverse();
    }
    for count in [1, 2, 3, 4, 5, 7, 8, 9, 31, 32, 99, 100, 101, 128, 499, 500] {
        let rows = cohort(count, 32);
        for nonce in [false, true] {
            let items: Vec<_> = rows.iter().map(|row| row.hinted(nonce)).collect();
            check(&items, &mut workspace);
        }
    }
}

#[test]
fn arbitrary_messages_invalid_mixed_and_malformed_rows_never_stop_later_checks() {
    let mut workspace = IndependentSimdWorkspace::default();
    for len in [
        0, 1, 31, 32, 33, 55, 56, 63, 64, 65, 119, 120, 127, 128, 129, 256, 512, 2048,
    ] {
        let rows = cohort(7, len);
        let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
        check(&items, &mut workspace);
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
    let mut results = vec![Ok(false); rows.len()];
    verify_independent(&items, &mut workspace, &mut results).unwrap();
    let encode = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    for (i, row) in rows.iter().enumerate() {
        std::println!(
            "independent_noble {i} {} {} {} {}",
            encode(&row.public),
            encode(&row.message),
            encode(&row.signature),
            results[i].unwrap()
        );
    }

    rows[0].public.pop();
    rows[3].signature.pop();
    rows[7].signature[32..].copy_from_slice(&[
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
        0xfe, 0xba, 0xae, 0xdc, 0xe6, 0xaf, 0x48, 0xa0, 0x3b, 0xbf, 0xd2, 0x5e, 0x8c, 0xd0, 0x36,
        0x41, 0x41,
    ]);
    rows[21].signature[32..].fill(0);
    let zero = [0; 32];
    let mut odd_p = rows[11].py;
    odd_p[31] |= 1;
    let mut odd_r = rows[12].ry;
    odd_r[31] |= 1;
    let mut items: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| row.hinted(i % 9 != 5))
        .collect();
    items[11].public_y = &odd_p;
    items[12].nonce_y = Some(&odd_r);
    items[19].nonce_y = Some(&[]);
    items[37].public_y = &zero;
    items[98].nonce_y = Some(&zero);
    check(&items, &mut workspace);
}

#[test]
fn fullwidth_zero_signs_identity_and_opposite_y_match_complete_group_arithmetic() {
    let mut workspace = PublicSchnorrSimdWorkspace::default();
    let mut equations = [PublicSchnorrSimdEquation::EMPTY; 4];
    let mut expected = [false; 4];
    for group in 0..128u32 {
        for lane in 0..4 {
            let index = group * 4 + lane as u32;
            let public =
                (ProjectivePoint::GENERATOR * Scalar::from(u64::from(index) + 2)).to_affine();
            let mut bytes = [0; 32];
            bytes[(index % 256 / 8) as usize] = 1 << (index % 8);
            let mut s = <Scalar as Reduce<U256>>::reduce_bytes(&bytes.into());
            let mut e =
                <Scalar as Reduce<U256>>::reduce_bytes(&Sha256::digest(index.to_le_bytes()));
            match index % 17 {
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
                    s = -Scalar::ONE;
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
            assert_eq!(
                ProjectivePoint::verify_schnorr_equation_fresh_vartime::<8>(
                    &s, &public, &e, &nonce
                ),
                expected[lane]
            );
        }
        assert_eq!(
            workspace.verify_fresh_g12(&equations),
            expected,
            "group{group}"
        );
    }
}

#[test]
fn capacity_is_atomic_and_fresh_reuse_overwrites_every_group() {
    let mut workspace = IndependentSimdWorkspace::default();
    let rows = cohort(8, 32);
    let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
    let sentinel = Err(Error::Input(crate::Error::Workspace));
    let mut short = [sentinel; 7];
    assert_eq!(
        verify_independent(&items, &mut workspace, &mut short),
        Err(Error::Input(crate::Error::Workspace))
    );
    assert_eq!(short, [sentinel; 7]);
    assert_eq!(
        verify_independent(&[], &mut workspace, &mut short),
        Err(Error::Input(crate::Error::BatchSize))
    );
    let oversized = vec![items[0]; 501];
    let mut output = vec![sentinel; 501];
    assert_eq!(
        verify_independent(&oversized, &mut workspace, &mut output),
        Err(Error::Input(crate::Error::BatchSize))
    );
    assert!(output.iter().all(|result| *result == sentinel));
    for count in [8, 1, 7, 4, 3, 5, 2, 8] {
        check(&items[..count], &mut workspace);
    }
}
