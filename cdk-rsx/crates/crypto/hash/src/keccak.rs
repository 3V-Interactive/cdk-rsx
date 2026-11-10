//! Ethereum Keccak-256, retaining the standard Keccak padding suffix.
//!
//! SHA3-256 uses a different suffix and is not interchangeable with this API.
//! The pinned RustCrypto implementation owns the sponge; this module only
//! adapts its allocation-free streaming API to the other hash-family APIs.
use sha3::Digest;

#[derive(Clone, Default)]
pub struct Keccak256(sha3::Keccak256);

impl Keccak256 {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, input: &[u8]) {
        self.0.update(input);
    }

    /// Read the current digest without consuming the streaming context.
    pub fn digest(&self) -> [u8; 32] {
        self.0.clone().finalize().into()
    }

    pub fn finalize(self) -> [u8; 32] {
        self.0.finalize().into()
    }
}

pub fn keccak256(input: &[u8]) -> [u8; 32] {
    sha3::Keccak256::digest(input).into()
}

/// Hash concatenated borrowed inputs without a concatenation allocation.
pub fn keccak256_parts(parts: &[&[u8]]) -> [u8; 32] {
    let mut hash = Keccak256::new();
    for part in parts {
        hash.update(part);
    }
    hash.finalize()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex_literal::hex;
    use std::vec::Vec;

    #[test]
    fn ethereum_keccak_known_answers_are_not_sha3() {
        assert_eq!(
            keccak256(b""),
            hex!("c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470")
        );
        assert_eq!(
            keccak256(b"abc"),
            hex!("4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45")
        );
        let sha3: [u8; 32] = sha3::Sha3_256::digest(b"abc").into();
        assert_ne!(keccak256(b"abc"), sha3);
    }

    #[test]
    fn streaming_and_parts_preserve_padding_and_continuation() {
        for size in [0, 1, 31, 32, 64, 135, 136, 137, 271, 272, 273, 4096] {
            let input: Vec<u8> = (0..size).map(|i| (i * 83 + 9) as u8).collect();
            let expected = keccak256(&input);
            for chunk in [1, 7, 31, 136, 137, 256, 4096] {
                let mut stream = Keccak256::new();
                for part in input.chunks(chunk) {
                    stream.update(part);
                    stream.update(&[]);
                }
                assert_eq!(stream.digest(), expected, "size={size}, chunk={chunk}");
                assert_eq!(stream.digest(), expected);
                stream.update(b"tail");
                assert_eq!(stream.finalize(), keccak256_parts(&[&input, b"tail"]));
            }
            let split = size / 2;
            assert_eq!(
                keccak256_parts(&[&input[..split], &input[split..]]),
                expected
            );
        }
    }
}
