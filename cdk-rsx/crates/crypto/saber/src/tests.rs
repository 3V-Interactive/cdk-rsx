use super::*;
use aes::cipher::{BlockEncrypt, KeyInit};
use rand_core::Error as RngError;
use std::{collections::BTreeMap, vec, vec::Vec};
use zeroize::Zeroize;

pub(crate) struct KatRng {
    key: [u8; 32],
    v: [u8; 16],
}
impl KatRng {
    pub(crate) fn new(entropy: &[u8]) -> Self {
        let mut out = Self {
            key: [0; 32],
            v: [0; 16],
        };
        out.update(Some(entropy));
        out
    }
    fn block(&mut self) -> [u8; 16] {
        for byte in self.v.iter_mut().rev() {
            let (next, carry) = byte.overflowing_add(1);
            *byte = next;
            if !carry {
                break;
            }
        }
        let cipher = aes::Aes256::new((&self.key).into());
        let mut out = aes::Block::from(self.v);
        cipher.encrypt_block(&mut out);
        out.into()
    }
    fn update(&mut self, entropy: Option<&[u8]>) {
        let mut tmp = [0; 48];
        for chunk in tmp.chunks_exact_mut(16) {
            chunk.copy_from_slice(&self.block());
        }
        if let Some(e) = entropy {
            for i in 0..48 {
                tmp[i] ^= e[i];
            }
        }
        self.key.copy_from_slice(&tmp[..32]);
        self.v.copy_from_slice(&tmp[32..]);
        tmp.zeroize();
    }
}
impl RngCore for KatRng {
    fn next_u32(&mut self) -> u32 {
        let mut b = [0; 4];
        self.fill_bytes(&mut b);
        u32::from_le_bytes(b)
    }
    fn next_u64(&mut self) -> u64 {
        let mut b = [0; 8];
        self.fill_bytes(&mut b);
        u64::from_le_bytes(b)
    }
    fn fill_bytes(&mut self, out: &mut [u8]) {
        for c in out.chunks_mut(16) {
            c.copy_from_slice(&self.block()[..c.len()]);
        }
        self.update(None);
    }
    fn try_fill_bytes(&mut self, out: &mut [u8]) -> Result<(), RngError> {
        self.fill_bytes(out);
        Ok(())
    }
}
impl CryptoRng for KatRng {}
impl Drop for KatRng {
    fn drop(&mut self) {
        self.key.zeroize();
        self.v.zeroize();
    }
}
fn decode(s: &str) -> Vec<u8> {
    s.as_bytes()
        .chunks_exact(2)
        .map(|b| u8::from_str_radix(core::str::from_utf8(b).unwrap(), 16).unwrap())
        .collect()
}
fn kats(s: &str) -> Vec<BTreeMap<&str, Vec<u8>>> {
    s.split("\n\n")
        .filter(|r| r.contains("count ="))
        .map(|r| {
            r.lines()
                .filter_map(|l| l.split_once(" = "))
                .filter(|(k, _)| *k != "count")
                .map(|(k, v)| (k, decode(v)))
                .collect()
        })
        .collect()
}
#[test]
fn official_round3_drbg_known_answers_all_backends() {
    macro_rules! check {
        ($module:ident,$path:literal) => {
            for r in kats(include_str!($path)) {
                for backend in polynomial::BACKENDS {
                    let mut rng = KatRng::new(&r["seed"]);
                    let pair = $module::keygen(&mut rng, backend).unwrap();
                    assert_eq!(pair.public.as_bytes().as_slice(), r["pk"], "pk {backend:?}");
                    assert_eq!(pair.secret.as_bytes().as_slice(), r["sk"], "sk {backend:?}");
                    let (ct, ss) = pair.public.encapsulate(&mut rng, backend).unwrap();
                    assert_eq!(ct.as_bytes().as_slice(), r["ct"], "ct {backend:?}");
                    assert_eq!(ss.as_bytes().as_slice(), r["ss"], "ss {backend:?}");
                    assert_eq!(
                        pair.secret.decapsulate(&ct, backend).as_bytes(),
                        ss.as_bytes()
                    );
                }
            }
        };
    }
    check!(lightsaber, "../tests/vectors/lightsaber-kat.rsp");
    check!(saber, "../tests/vectors/saber-kat.rsp");
}
#[test]
fn polynomial_candidates_match_independent_negacyclic_schoolbook() {
    for seed in 0..48u64 {
        let mut x = seed + 1;
        let mut a = [0u16; 256];
        let mut b = [0u16; 256];
        for c in a.iter_mut().chain(&mut b) {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *c = x as u16;
        }
        if seed == 0 {
            a.fill(8191);
            b.fill(8191);
        }
        if seed == 1 {
            a.fill(u16::MAX);
            b.fill(u16::MAX);
        }
        let mut expected = [0u16; 256];
        for i in 0..256 {
            for j in 0..256 {
                let term = a[i].wrapping_mul(b[j]);
                if i + j < 256 {
                    expected[i + j] = expected[i + j].wrapping_add(term);
                } else {
                    expected[i + j - 256] = expected[i + j - 256].wrapping_sub(term);
                }
            }
        }
        for c in &mut expected {
            *c &= 8191;
        }
        for backend in polynomial::BACKENDS {
            assert_eq!(
                polynomial::multiply(&a, &b, backend),
                expected,
                "seed{seed} {backend:?}"
            );
        }
    }
    // Exact negacyclic sign and constant-polynomial boundary.
    let mut a = [0; 256];
    let mut b = [0; 256];
    a[255] = 1;
    b[1] = 1;
    for backend in polynomial::BACKENDS {
        let c = polynomial::multiply(&a, &b, backend);
        assert_eq!(c[0], 8191);
        assert!(c[1..].iter().all(|&v| v == 0));
    }
}
#[test]
fn malformed_ciphertexts_implicit_reject_and_lengths_are_checked() {
    use sha3::{Digest, Sha3_256};
    macro_rules! check {
        ($module:ident) => {
            let pair =
                $module::keygen_from_seeds(&[1; 32], &[2; 32], &[3; 32], Backend::SimdToomCook4);
            let (ct, ss) = pair
                .public
                .encapsulate_from_seed(&[4; 32], Backend::SimdToomCook4);
            for pos in [
                0,
                $module::CIPHERTEXT_BYTES / 2,
                $module::CIPHERTEXT_BYTES - 1,
            ] {
                let mut encoded = *ct.as_bytes();
                encoded[pos] ^= 1;
                let ct = $module::Ciphertext::from_bytes(&encoded).unwrap();
                let mut expected = [0; 64];
                expected[..32].fill(3);
                expected[32..].copy_from_slice(&Sha3_256::digest(&encoded));
                let expected: [u8; 32] = Sha3_256::digest(expected).into();
                for backend in polynomial::BACKENDS {
                    let got = pair.secret.decapsulate(&ct, backend);
                    assert_eq!(got.as_bytes(), &expected);
                    assert_ne!(got.as_bytes(), ss.as_bytes());
                }
            }
            assert!(
                $module::EncapsulationKey::from_bytes(&vec![0; $module::PUBLIC_KEY_BYTES - 1])
                    .is_err()
            );
            assert!(
                $module::DecapsulationKey::from_bytes(&vec![0; $module::SECRET_KEY_BYTES + 1])
                    .is_err()
            );
            assert!(
                $module::Ciphertext::from_bytes(&vec![0; $module::CIPHERTEXT_BYTES - 1]).is_err()
            );
        };
    }
    check!(lightsaber);
    check!(saber);
}

#[test]
fn caller_rng_failures_return_before_producing_a_key_or_ciphertext() {
    struct Failing {
        calls: usize,
    }
    impl RngCore for Failing {
        fn next_u32(&mut self) -> u32 {
            let mut b = [0; 4];
            self.fill_bytes(&mut b);
            u32::from_le_bytes(b)
        }
        fn next_u64(&mut self) -> u64 {
            let mut b = [0; 8];
            self.fill_bytes(&mut b);
            u64::from_le_bytes(b)
        }
        fn fill_bytes(&mut self, out: &mut [u8]) {
            self.try_fill_bytes(out).unwrap();
        }
        fn try_fill_bytes(&mut self, _out: &mut [u8]) -> Result<(), RngError> {
            self.calls += 1;
            Err(RngError::from(core::num::NonZeroU32::new(1 << 31).unwrap()))
        }
    }
    impl CryptoRng for Failing {}
    for backend in polynomial::BACKENDS {
        let mut rng = Failing { calls: 0 };
        assert!(matches!(
            lightsaber::keygen(&mut rng, backend),
            Err(Error::Randomness)
        ));
        assert_eq!(rng.calls, 1);
        let pair = saber::keygen_from_seeds(&[1; 32], &[2; 32], &[3; 32], backend);
        assert!(matches!(
            pair.public.encapsulate(&mut rng, backend),
            Err(Error::Randomness)
        ));
        assert_eq!(rng.calls, 2);
    }
}
