//! Independent actual-target gate, executed only during fixture preparation.
//! Inputs and complete-output SHA256 commitments are frozen from the official
//! NIST vectors. The generator uses no candidate Rust arithmetic and separately
//! checks the published rejection keys with Python's SHAKE256 J(z || c).
use cdk_rsx_crypto_hash::sha256;
use std::hint::black_box;

static DATA: &[u8; 10304] = include_bytes!("kat.bin");
const LENGTH512: usize = 4256;
const ABC_SHA256: [u8; 32] = [
    0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22, 0x23,
    0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00, 0x15, 0xad,
];

struct Cursor(&'static [u8]);
impl Cursor {
    fn take(&mut self, len: usize) -> &'static [u8] {
        // All lengths and input bytes are immutable source-owned constants.
        let (value, tail) = self.0.split_at(len);
        self.0 = tail;
        value
    }
    fn array32(&mut self) -> &'static [u8; 32] {
        self.take(32)
            .try_into()
            .expect("fixed KAT commitment layout")
    }
}

fn verify(label: &str, full_output: &[u8], expected: &[u8; 32]) -> Result<(), String> {
    // Hash the whole exact encoding, then compare all32 commitment bytes.
    if sha256(black_box(full_output)) != *expected {
        return Err(format!("independent ML-KEM target KAT failed: {label}"));
    }
    Ok(())
}

macro_rules! check {
    ($name:ident, $parameter:ident, $bytes:expr) => {
        pub(super) fn $name() -> Result<(), String> {
            use cdk_rsx_crypto_mlkem::$parameter as kem;
            verify("SHA256 gate primitive", b"abc", &ABC_SHA256)?;
            let mut input = Cursor($bytes);
            let d = input.array32();
            let z = input.array32();
            let generated_public = input.array32();
            let generated_secret = input.array32();
            let encapsulation_public = input.take(kem::PUBLIC_KEY_BYTES);
            let m = input.array32();
            let ciphertext_commitment = input.array32();
            let sender_commitment = input.array32();
            let decapsulation_secret = input.take(kem::SECRET_KEY_BYTES);
            let valid_ciphertext = input.take(kem::CIPHERTEXT_BYTES);
            let valid_commitment = input.array32();
            let invalid_ciphertext = input.take(kem::CIPHERTEXT_BYTES);
            let rejection_commitment = input.array32();
            assert!(input.0.is_empty(), "fixed KAT layout has unconsumed bytes");

            // Official keygen case. Every byte of both full encodings matters.
            {
                let pair = kem::keygen_from_seeds(black_box(d), black_box(z));
                verify(
                    concat!(stringify!($parameter), " keygen public"),
                    pair.public.as_bytes(),
                    generated_public,
                )?;
                verify(
                    concat!(stringify!($parameter), " keygen secret"),
                    &pair.secret.to_bytes()[..],
                    generated_secret,
                )?;
            }
            // Official independent encapsulation case, through both APIs.
            {
                let public = kem::EncapsulationKey::from_bytes(black_box(encapsulation_public))
                    .map_err(|e| format!("KAT public import: {e:?}"))?;
                {
                    let (ct, ss) = public.encapsulate_from_seed(black_box(m));
                    verify(
                        concat!(stringify!($parameter), " raw ciphertext"),
                        ct.as_bytes(),
                        ciphertext_commitment,
                    )?;
                    verify(
                        concat!(stringify!($parameter), " raw sender key"),
                        ss.as_bytes(),
                        sender_commitment,
                    )?;
                }
                {
                    let expanded = public.prepare();
                    let (ct, ss) = expanded.encapsulate_from_seed(black_box(m));
                    verify(
                        concat!(stringify!($parameter), " expanded ciphertext"),
                        ct.as_bytes(),
                        ciphertext_commitment,
                    )?;
                    verify(
                        concat!(stringify!($parameter), " expanded sender key"),
                        ss.as_bytes(),
                        sender_commitment,
                    )?;
                }
                let mut noncanonical = [0u8; kem::PUBLIC_KEY_BYTES];
                noncanonical.copy_from_slice(encapsulation_public);
                noncanonical[0] = 255;
                noncanonical[1] |= 15;
                if kem::EncapsulationKey::from_bytes(black_box(&noncanonical)).is_ok() {
                    return Err("KAT accepted noncanonical public-key coefficient".into());
                }
            }
            // Official valid and modified-ciphertext cases share a frozen DK.
            // Both calls must return a key. Each complete KEM invocation still
            // performs the standard re-encryption and masked rejection select.
            {
                let secret = kem::DecapsulationKey::from_bytes(black_box(decapsulation_secret))
                    .map_err(|e| format!("KAT secret import: {e:?}"))?;
                for (bytes, expected, label) in [
                    (
                        valid_ciphertext,
                        valid_commitment,
                        concat!(stringify!($parameter), " raw receiver key"),
                    ),
                    (
                        invalid_ciphertext,
                        rejection_commitment,
                        concat!(stringify!($parameter), " raw implicit-rejection key"),
                    ),
                ] {
                    let ct = kem::Ciphertext::from_bytes(black_box(bytes))
                        .map_err(|e| format!("KAT ciphertext import: {e:?}"))?;
                    let ss = secret
                        .decapsulate(&ct)
                        .map_err(|e| format!("KAT decapsulation: {e:?}"))?;
                    verify(label, ss.as_bytes(), expected)?;
                }
                let mut noncanonical = secret.to_bytes();
                noncanonical[0] = 255;
                noncanonical[1] |= 15;
                if kem::DecapsulationKey::from_bytes(black_box(&noncanonical[..])).is_ok() {
                    return Err("KAT accepted noncanonical secret-key coefficient".into());
                }
            }
            {
                // The encoded temporary erases before the expanded operations.
                let secret = kem::DecapsulationKey::from_bytes(black_box(decapsulation_secret))
                    .map_err(|e| format!("KAT expanded secret import: {e:?}"))?
                    .prepare();
                for (bytes, expected, label) in [
                    (
                        valid_ciphertext,
                        valid_commitment,
                        concat!(stringify!($parameter), " expanded receiver key"),
                    ),
                    (
                        invalid_ciphertext,
                        rejection_commitment,
                        concat!(stringify!($parameter), " expanded implicit-rejection key"),
                    ),
                ] {
                    let ct = kem::Ciphertext::from_bytes(black_box(bytes))
                        .map_err(|e| format!("KAT ciphertext import: {e:?}"))?;
                    let ss = secret
                        .decapsulate(&ct)
                        .map_err(|e| format!("KAT expanded decapsulation: {e:?}"))?;
                    verify(label, ss.as_bytes(), expected)?;
                }
            }
            Ok(())
        }
    };
}
check!(check512, mlkem512, &DATA[..LENGTH512]);
check!(check768, mlkem768, &DATA[LENGTH512..]);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn official_complete_output_commitments_raw_expanded_and_implicit_rejection() {
        check512().unwrap();
        check768().unwrap();
    }
    #[test]
    fn commitment_compares_all32_bytes_and_entire_input() {
        verify("known", b"abc", &ABC_SHA256).unwrap();
        for byte in 0..32 {
            let mut incorrect = ABC_SHA256;
            incorrect[byte] ^= 1;
            assert!(verify("wrong digest", b"abc", &incorrect).is_err());
        }
        for byte in 0..3 {
            let mut changed = *b"abc";
            changed[byte] ^= 1;
            assert!(verify("changed input", &changed, &ABC_SHA256).is_err());
        }
        assert!(verify("truncated input", b"ab", &ABC_SHA256).is_err());
    }
}
