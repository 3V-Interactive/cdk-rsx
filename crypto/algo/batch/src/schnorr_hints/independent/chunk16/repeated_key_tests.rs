use super::*;
use crate::schnorr_hints::{derive_even_y, tests::Row};
use std::{vec, vec::Vec};

fn repeated_rows(count: usize) -> Vec<Row> {
    (0..count)
        .map(|i| {
            let key = i / 10 + 1;
            let mut secret = [0; 32];
            secret[28..].copy_from_slice(&(key as u32).to_be_bytes());
            let public = cdk_rsx_crypto_secp256k1::schnorr_public_key(&secret)
                .unwrap()
                .to_vec();
            let message: Vec<_> = (0..32)
                .map(|j| (i as u8).wrapping_add((j as u8).wrapping_mul(17)))
                .collect();
            let signature = cdk_rsx_crypto_secp256k1::schnorr_sign(&secret, &message, &[37; 32])
                .unwrap()
                .to_vec();
            Row {
                py: derive_even_y(&public).unwrap(),
                ry: derive_even_y(&signature[..32]).unwrap(),
                public,
                message,
                signature,
                expected: true,
            }
        })
        .collect()
}

fn check(rows: &[Row], workspace: &mut IndependentChunkWorkspace) {
    let items: Vec<_> = rows.iter().map(|row| row.hinted(true)).collect();
    let expected: Vec<_> = items.iter().map(|item| verify_single(*item)).collect();
    let sentinel = Err(Error::Input(crate::Error::Workspace));
    let mut output = vec![sentinel; items.len() + 2];
    verify_independent_chunk16(&items, workspace, &mut output).unwrap();
    assert_eq!(&output[..items.len()], expected);
    assert_eq!(&output[items.len()..], &[sentinel; 2]);
}

#[test]
fn repeated_keys_keep_all_row_verdicts_and_rebuild_across_chunk_and_scalar_tails() {
    let mut workspace = IndependentChunkWorkspace::default();
    let mut rows = repeated_rows(105);
    for count in [4, 5, 10, 15, 16, 17, 20, 31, 32, 33, 100, 105] {
        check(&rows[..count], &mut workspace);
    }
    for (i, row) in rows.iter_mut().enumerate() {
        if i % 10 == 4 || i == 104 {
            row.message[0] ^= 1;
        }
    }
    for count in [105, 10, 17, 33, 4] {
        check(&rows[..count], &mut workspace);
    }
    rows.reverse();
    check(&rows, &mut workspace);
}

#[test]
fn repeated_keys_do_not_bypass_duplicate_hint_or_shape_errors() {
    let mut rows = repeated_rows(35);
    rows[3].py[31] ^= 2;
    rows[8].ry[31] ^= 2;
    rows[14].public.pop();
    rows[17].signature.pop();
    rows[23].signature[32..].fill(255);
    rows[29].message[0] ^= 1;
    rows[34].ry[31] |= 1;
    let mut workspace = IndependentChunkWorkspace::default();
    check(&rows, &mut workspace);
    let mut items: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| row.hinted(i % 7 != 0))
        .collect();
    items[18].public_y = &[];
    items[24].nonce_y = Some(&[]);
    let expected: Vec<_> = items.iter().map(|item| verify_single(*item)).collect();
    let mut output = vec![Ok(false); items.len()];
    verify_independent_chunk16(&items, &mut workspace, &mut output).unwrap();
    assert_eq!(output, expected);
    assert_eq!(output[3], Err(Error::PublicY(0)));
    assert_eq!(output[8], Err(Error::NonceY(0)));
    assert_eq!(output[29], Ok(false));
}
