#![cfg(feature = "x25519-simd128")]

use cdk_rsx_crypto_curves::x25519::{self, PublicKey, SecretKey, simd128::*};
use hex_literal::hex;

fn compute(
    private: &[[u8; 32]],
    peers: &[[u8; 32]],
    mode: Inversion,
) -> (Vec<[u8; 32]>, Vec<bool>) {
    let mut out = vec![[0xa5; 32]; peers.len()];
    let mut valid = vec![false; peers.len()];
    let mut scratch: Vec<Scratch> = (0..scratch_len(peers.len(), mode))
        .map(|_| Scratch::default())
        .collect();
    agree_independent(private, peers, &mut out, &mut valid, &mut scratch, mode).unwrap();

    (out, valid)
}

fn check(private: &[[u8; 32]], peers: &[[u8; 32]]) {
    let a = compute(private, peers, Inversion::PerFour);
    let b = compute(private, peers, Inversion::Global);
    assert_eq!(a, b);
    for i in 0..peers.len() {
        match SecretKey::from_bytes(private[i]).agree(&PublicKey::from_bytes(peers[i])) {
            Ok(expected) => {
                assert!(a.1[i], "valid lane {i}");
                assert_eq!(&a.0[i], expected.as_bytes(), "output lane {i}");
            }
            Err(x25519::Error::NonContributory) => {
                assert!(!a.1[i], "zero lane {i}");
                assert_eq!(a.0[i], [0u8; 32], "rejected output lane {i}");
            }
            Err(error) => panic!("unexpected scalar oracle error {error:?}"),
        }
    }
}

struct Rng(u64);
impl Rng {
    fn bytes(&mut self) -> [u8; 32] {
        let mut bytes = [0u8; 32];
        for chunk in bytes.chunks_exact_mut(8) {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            chunk.copy_from_slice(&self.0.to_le_bytes());
        }
        bytes
    }
}

#[test]
fn rfc7748_alice_bob_and_two_scalar_vectors() {
    let alice = hex!("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
    let bob = hex!("5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb");
    let alice_pub = hex!("8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a");
    let bob_pub = hex!("de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f");
    let shared = hex!("4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742");
    let mut base = [0u8; 32];
    base[0] = 9;
    let keys = [alice, bob, alice, bob];
    let peers = [base, base, bob_pub, alice_pub];
    let expected = [alice_pub, bob_pub, shared, shared];
    for mode in [Inversion::PerFour, Inversion::Global] {
        let (out, valid) = compute(&keys, &peers, mode);
        assert_eq!(out, expected);
        assert!(valid.into_iter().all(|v| v));
    }
    let scalar = [
        hex!("a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4"),
        hex!("4b66e9d4d1b4673c5ad22691957d6af5c11b6421e0ea01d42ca4169e7918ba0d"),
    ];
    let u = [
        hex!("e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c"),
        hex!("e5210f12786811d3f4b7959d0538ae2c31dbe7106fc03c3efc4cd549c715a493"),
    ];
    let expected = [
        hex!("c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552"),
        hex!("95cbde9476e8907d7aade45cb4b873f88b595a68799fa152e6f8f7647aac7957"),
    ];
    for mode in [Inversion::PerFour, Inversion::Global] {
        assert_eq!(compute(&scalar, &u, mode).0, expected);
    }
}

#[test]
fn random_independent_100_and_500_full_outputs_and_tails() {
    let mut rng = Rng(0x5842_5979_19b7_7748);
    for n in [0, 1, 2, 3, 4, 5, 8, 32, 100, 128, 500] {
        let private: Vec<_> = (0..n).map(|_| rng.bytes()).collect();
        let peers: Vec<_> = (0..n).map(|_| rng.bytes()).collect();
        check(&private, &peers);
    }
}

#[test]
fn rfc7748_iteration_1_and_1000() {
    let first = hex!("422c8e7a6227d7bca1350b3e2bb7279f7897b87bb6854b783c60e80311ae3079");
    let thousand = hex!("684cf59ba83309552800ef566f2f4d3c1c3887c49360e3875f2eb94d99532c51");
    for mode in [Inversion::PerFour, Inversion::Global] {
        let mut k = [0u8; 32];
        k[0] = 9;
        let mut u = k;
        for i in 0..1000 {
            let next = compute(&[k], &[u], mode).0[0];
            u = k;
            k = next;
            if i == 0 {
                assert_eq!(k, first);
            }
        }
        assert_eq!(k, thousand);
    }
}

#[test]
fn rfc_input_mask_noncanonical_aliases_low_order_and_twists() {
    let mut rng = Rng(0x9fce_1234_5678_7748);
    let mut private = Vec::new();
    let mut peers = Vec::new();
    // All 19 noncanonical field encodings p..p+18 are accepted as their small
    // residues, independently in every lane. Bit255 is ignored in both forms.
    for offset in 0..19u8 {
        let key = rng.bytes();
        let mut canonical = [0; 32];
        canonical[0] = offset;
        let mut noncanonical = [255; 32];
        noncanonical[0] = 237 + offset;
        noncanonical[31] = 127;
        for mut u in [canonical, noncanonical] {
            private.push(key);
            peers.push(u);
            u[31] ^= 128;
            private.push(key);
            peers.push(u);
        }
    }
    for mode in [Inversion::PerFour, Inversion::Global] {
        let (out, valid) = compute(&private, &peers, mode);
        for chunk in out.chunks_exact(4) {
            assert!(chunk.iter().all(|v| *v == chunk[0]));
        }
        for chunk in valid.chunks_exact(4) {
            assert!(chunk.iter().all(|v| *v == chunk[0]));
        }
    }
    // p-1 plus several small u values include low-order inputs and twist u.
    let mut p_minus_one = [255; 32];
    p_minus_one[0] = 236;
    p_minus_one[31] = 127;
    peers.push(p_minus_one);
    private.push([0u8; 32]);
    for u in 0..32u8 {
        let mut bytes = [0; 32];
        bytes[0] = u;
        peers.push(bytes);
        private.push(rng.bytes());
    }
    check(&private, &peers);
}

#[test]
fn mixed_zero_in_each_lane_does_not_skip_other_lanes() {
    let mut rng = Rng(0x4d49_5845_4420_4c41);
    for bad_lane in 0..4 {
        let private: Vec<_> = (0..100).map(|_| rng.bytes()).collect();
        let mut peers: Vec<_> = (0..100).map(|_| rng.bytes()).collect();
        for group in peers.chunks_exact_mut(4) {
            group[bad_lane] = [0; 32];
        }
        check(&private, &peers);
    }
}

#[test]
fn independent_raw_clamp_and_one_local_match() {
    let mut rng = Rng(0x434c_414d_5020_7748);
    let mut raw = rng.bytes();
    raw[0] &= 248;
    raw[31] &= 127;
    raw[31] |= 64;
    let mut equivalent = raw;
    equivalent[0] |= 7;
    equivalent[31] ^= 192;
    let peers: Vec<_> = (0..100).map(|_| rng.bytes()).collect();
    for mode in [Inversion::PerFour, Inversion::Global] {
        let expected = compute(&[raw; 100], &peers, mode);
        assert_eq!(compute(&[equivalent; 100], &peers, mode), expected);
        for private in [raw, equivalent, [0u8; 32]] {
            let expected = compute(&[private; 100], &peers, mode);
            let mut out = vec![[0u8; 32]; 100];
            let mut valid = vec![false; 100];
            let mut scratch: Vec<_> = (0..scratch_len(100, mode))
                .map(|_| Scratch::default())
                .collect();
            agree_one_local(&private, &peers, &mut out, &mut valid, &mut scratch, mode).unwrap();
            assert_eq!((out, valid), expected);
        }
    }
}

#[test]
fn clamped_suffix_preserves_prefix_bit3_and_encoding_boundaries() {
    let mut p_minus_one = [255u8; 32];
    p_minus_one[0] = 236;
    p_minus_one[31] = 127;
    let mut p = p_minus_one;
    p[0] = 237;
    let mut p_plus_one = p;
    p_plus_one[0] = 238;
    let mut p_plus_eighteen = p;
    p_plus_eighteen[0] = 255;
    let small = |u| {
        let mut bytes = [0; 32];
        bytes[0] = u;
        bytes
    };
    let encodings = [
        small(9),
        small(0),
        small(1),
        p_minus_one,
        p,
        p_plus_one,
        p_plus_eighteen,
        small(2),
    ];
    for n in [1, 5, 100, 500] {
        let private: Vec<_> = (0..n)
            .map(|i| {
                let mut key = [[0u8; 32], [255; 32], [0x55; 32], [0xaa; 32]][i % 4];
                // Bit3 differs between neighboring lanes. The ignored low
                // three bits vary too; clamping must erase only those bits.
                key[0] = (key[0] & 0xf0) | (((i as u8) & 1) << 3) | ((i as u8) & 7);
                key
            })
            .collect();
        let peers: Vec<_> = (0..n)
            .map(|i| {
                let mut u = encodings[i % encodings.len()];
                if i % 2 == 0 {
                    u[31] ^= 128;
                }
                u
            })
            .collect();
        check(&private, &peers);
    }
}

#[test]
fn forced_top_bit_ignores_all_four_raw_high_bit_combinations() {
    let mut rng = Rng(0x544f_502d_4249_5431);
    for n in [1, 5, 100, 500] {
        let mut private = Vec::with_capacity(n);
        let mut peers = Vec::with_capacity(n);
        for group in 0..n.div_ceil(4) {
            let key = rng.bytes();
            let mut peer = rng.bytes();
            if group % 5 == 0 {
                peer = [0; 32];
            }
            for high in [0u8, 64, 128, 192] {
                if private.len() < n {
                    let mut alias = key;
                    alias[31] = (alias[31] & 63) | high;
                    private.push(alias);
                    peers.push(peer);
                }
            }
        }
        check(&private, &peers);
        for mode in [Inversion::PerFour, Inversion::Global] {
            let (out, valid) = compute(&private, &peers, mode);
            for (outputs, flags) in out.chunks(4).zip(valid.chunks(4)) {
                assert!(outputs.iter().all(|value| *value == outputs[0]));
                assert!(flags.iter().all(|value| *value == flags[0]));
            }
        }
    }
}

#[test]
fn scalar_word_boundaries_preserve_independent_lane_transitions() {
    let mut rng = Rng(0x5452_414e_5349_5449);
    let private: Vec<_> = (0..500)
        .map(|i| {
            let bit = 3 + i % 251;
            let mut key = if i % 4 < 2 { [0u8; 32] } else { [255; 32] };
            key[bit / 8] ^= 1 << (bit & 7);
            key
        })
        .collect();
    let peers: Vec<_> = (0..500)
        .map(|i| if i % 31 == 0 { [0; 32] } else { rng.bytes() })
        .collect();
    // Every unfixed scalar bit appears, including both sides of each packed
    // word boundary. Neighboring lanes have distinct sparse/dense patterns.
    for n in [1, 5, 100, 500] {
        check(&private[..n], &peers[..n]);
    }
}

#[test]
fn bounds_failure_is_atomic() {
    let mut out = [[0xa5; 32]; 1];
    let mut valid = [true];
    let mut scratch = [Scratch::default()];
    assert_eq!(
        agree_independent(
            &[],
            &[[9; 32]],
            &mut out,
            &mut valid,
            &mut scratch,
            Inversion::Global
        ),
        Err(x25519::Error::Bounds)
    );
    assert_eq!(out, [[0xa5; 32]]);
    assert_eq!(valid, [true]);
}

#[test]
fn independent_openssl_c_oracle_covers_full_cohort_and_encoding_boundaries() {
    let data = include_bytes!("x25519-oracles/openssl-x25519.dat");
    assert_eq!(data.len(), 408 * 97);
    let private: Vec<[u8; 32]> = data
        .chunks_exact(97)
        .map(|r| r[..32].try_into().unwrap())
        .collect();
    let peers: Vec<[u8; 32]> = data
        .chunks_exact(97)
        .map(|r| r[32..64].try_into().unwrap())
        .collect();
    let expected: Vec<[u8; 32]> = data
        .chunks_exact(97)
        .map(|r| r[64..96].try_into().unwrap())
        .collect();
    let expected_valid: Vec<bool> = data.chunks_exact(97).map(|r| r[96] == 1).collect();
    let saved_private = private.clone();
    assert_eq!(expected_valid.iter().filter(|v| **v).count(), 392);
    for mode in [Inversion::PerFour, Inversion::Global] {
        // Compare every retained selected-path result directly with the
        // frozen independent C answers.
        assert_eq!(
            compute(&private, &peers, mode),
            (expected.clone(), expected_valid.clone())
        );
        assert_eq!(
            private, saved_private,
            "only the internal guarded group is clamped"
        );
    }
}
