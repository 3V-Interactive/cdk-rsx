use cdk_rsx_crypto_lean_sphincs::*;

const KAT: &[u8; 5718] = include_bytes!("vectors/known.kat");
const BAD_SUMS: &[u8; 3912] = include_bytes!("vectors/wrong-sums.kat");
const FIRST: usize = 18 + 16 * 198;
const STRIDE: usize = 4 + 36 * 18 + 5 * 18;

fn check(bytes: &[u8], expected: bool) {
    let (pk, rest) = bytes.split_at(36);
    let (msg, sig) = rest.split_at(36);
    assert_eq!(verify_bytes(pk, msg, sig), expected);
    assert_eq!(verify_bytes_fixed(pk, msg, sig), expected);
    assert_eq!(verify_bytes_paired(pk, msg, sig), expected);
    assert_eq!(
        with_workspace(&mut [0xff; WORKSPACE_BYTES], |w| w
            .verify_bytes_paired(pk, msg, sig)),
        Some(expected)
    );
}

#[test]
fn pinned_known_answer_and_single_bit_rejections() {
    check(KAT, true);
    for offset in [0, 18, 36, 72, 72 + 18, 72 + FIRST - 1] {
        let mut bad = *KAT;
        bad[offset] ^= 1;
        check(&bad, false);
    }
    for layer in 0..3 {
        let start = 72 + FIRST + layer * STRIDE;
        let end = if layer == 2 {
            KAT.len()
        } else {
            start + STRIDE
        };
        for offset in [start + 3, start + 651, end - 1] {
            let mut bad = *KAT;
            bad[offset] ^= 1;
            check(&bad, false);
        }
    }
}

#[test]
fn reject_off_sum_even_when_chains_reach_the_right_root() {
    for (i, replacement) in BAD_SUMS.as_chunks::<652>().0.iter().enumerate() {
        let mut bad = *KAT;
        let start = 72 + FIRST + i / 2 * STRIDE;
        bad[start..start + 652].copy_from_slice(replacement);
        check(&bad, false);
    }
}

#[test]
fn reject_non_exact_encodings() {
    for verify in [verify_bytes, verify_bytes_fixed, verify_bytes_paired] {
        for len in [0, 35, 37] {
            assert!(!verify(&KAT[..len], &KAT[36..72], &KAT[72..]));
            assert!(!verify(&KAT[..36], &KAT[36..36 + len], &KAT[72..]));
        }
        let mut trailing = KAT[72..].to_vec();
        trailing.push(0);
        for len in [0, 5645, 5647] {
            assert!(!verify(&KAT[..36], &KAT[36..72], &trailing[..len]));
        }
    }
}

#[test]
fn reuse_scratch_after_early_and_late_failure() {
    let pk = PublicKey::from_bytes(&KAT[..36]).unwrap();
    let msg = KAT[36..72].try_into().unwrap();
    let sig = Signature::from_bytes(&KAT[72..]).unwrap();
    assert_eq!(pk.as_bytes(), &KAT[..36]);
    assert_eq!(sig.as_bytes(), &KAT[72..]);
    assert_eq!(core::mem::size_of::<VerifyScratch>(), 648);
    let mut scratch = VerifyScratch::new();
    for offset in [FIRST + 3, SIGNATURE_SIZE - 1] {
        let mut bad = *sig.as_bytes();
        bad[offset] ^= 1;
        let wrong = Signature::from_bytes(&bad).unwrap();
        assert!(!scratch.verify(&pk, msg, wrong));
        assert!(scratch.verify_fixed(&pk, msg, sig));
        assert!(!scratch.verify_fixed(&pk, msg, wrong));
        assert!(scratch.verify_paired(&pk, msg, sig));
        assert!(!scratch.verify_paired(&pk, msg, wrong));
        assert!(scratch.verify(&pk, msg, sig));
    }
}

#[test]
fn byte_workspace_bounds_and_reuse() {
    assert_eq!(WORKSPACE_BYTES, 648);
    assert_eq!(WORKSPACE_ALIGN, 1);
    let mut bytes = [0xa5; WORKSPACE_BYTES + 2];
    for len in [0, 1, WORKSPACE_BYTES - 1] {
        assert!(with_workspace(&mut bytes[1..1 + len], |_| panic!("short")).is_none());
    }
    assert!(bytes.iter().all(|&b| b == 0xa5));

    let (pk, msg, sig) = (&KAT[..36], &KAT[36..72], &KAT[72..]);
    for len in [WORKSPACE_BYTES, WORKSPACE_BYTES + 1] {
        let result = with_workspace(&mut bytes[1..1 + len], |w| {
            for (p, m, s) in [
                (&pk[..35], msg, sig),
                (&KAT[..37], msg, sig),
                (pk, &msg[..35], sig),
                (pk, &KAT[36..73], sig),
                (pk, msg, &sig[..SIGNATURE_SIZE - 1]),
                (pk, msg, &KAT[71..]),
            ] {
                assert!(!w.verify_bytes_paired(p, m, s));
            }
            for offset in [FIRST + 3, SIGNATURE_SIZE - 1] {
                let mut bad = *sig.first_chunk::<SIGNATURE_SIZE>().unwrap();
                bad[offset] ^= 1;
                assert!(!w.verify_bytes_paired(pk, msg, &bad));
                assert!(w.verify_bytes_paired(pk, msg, sig));
            }
            true
        });
        assert_eq!(result, Some(true));
        assert_eq!(bytes[0], 0xa5);
        assert_eq!(bytes[WORKSPACE_BYTES + 1], 0xa5);
    }
}
