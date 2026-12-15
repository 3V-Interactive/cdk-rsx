//! Ethereum Keccak-256 and byte-oriented FIPS 202 SHAKE128 and SHAKE256.
//!
//! [`Keccak256`] retains the RustCrypto backend. [`Keccak256Scalar`] and
//! the SHAKE types use the local Keccak-f[1600] implementation. Paired
//! streams pack corresponding words from two independent states in Wasm
//! SIMD128 with `wasm-simd` and `+simd128`. All other builds emulate the pair.
//!
//! Each paired update or squeeze takes equal-length slices. A mismatch
//! leaves state and output untouched. Use separate scalar streams for
//! unrelated schedules. All dispatch and buffer positions use public lengths.
//!
//! ```
//! use cdk_rsx_crypto_hash::{Shake256, shake256};
//! let mut stream = Shake256::new();
//! stream.update(b"ab");
//! stream.update(b"c");
//! let mut reader = stream.finalize();
//! let mut actual = [0; 257];
//! reader.squeeze(&mut actual[..7]);
//! reader.squeeze(&mut actual[7..]);
//! let mut expected = [0; 257];
//! shake256(b"abc", &mut expected);
//! assert_eq!(actual, expected);
//! ```
mod permutation;
mod sponge;

use permutation::Pair;
use sha3::Digest;
use sponge::Sponge;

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

// Delimited suffixes include the first bit of pad10*1. Neither is SHA3-256 (0x06).
const ETHEREUM: u8 = 0x01;
const SHAKE: u8 = 0x1f;

/// The paired operation requires equal lengths in this call.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnequalLengths;

type Scalar<const RATE: usize> = Sponge<u64, 1, RATE>;
type Two<const RATE: usize> = Sponge<Pair, 2, RATE>;

/// Candidate scalar Ethereum Keccak-256 stream.
#[derive(Clone, Default)]
pub struct Keccak256Scalar(Scalar<136>);

impl Keccak256Scalar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, input: &[u8]) {
        self.0.absorb([input]);
    }

    pub fn digest(&self) -> [u8; 32] {
        self.clone().finalize()
    }

    pub fn finalize(mut self) -> [u8; 32] {
        self.0.finalize(ETHEREUM);
        let mut out = [0; 32];
        self.0.squeeze([&mut out]);
        out
    }
}

/// Candidate scalar Ethereum Keccak-256 over one message.
pub fn keccak256_scalar(input: &[u8]) -> [u8; 32] {
    let mut hash = Keccak256Scalar::new();
    hash.update(input);
    hash.finalize()
}

/// Scalar Ethereum Keccak-256 with direct padding for short fixed inputs.
#[inline]
pub fn keccak256_fixed<const N: usize>(input: &[u8; N]) -> [u8; 32] {
    let mut out = [0; 32];
    Scalar::<136>::fixed([input], core::array::from_mut(&mut out), ETHEREUM);
    out
}

/// Two independent Ethereum Keccak-256 streams.
#[derive(Clone, Default)]
pub struct Keccak256x2(Two<136>);

impl Keccak256x2 {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(&mut self, inputs: [&[u8]; 2]) -> Result<(), UnequalLengths> {
        if inputs[0].len() != inputs[1].len() {
            return Err(UnequalLengths);
        }
        self.0.absorb(inputs);
        Ok(())
    }

    pub fn digest(&self) -> [[u8; 32]; 2] {
        self.clone().finalize()
    }

    pub fn finalize(mut self) -> [[u8; 32]; 2] {
        self.0.finalize(ETHEREUM);
        let mut out = [[0; 32]; 2];
        self.0.squeeze(out.each_mut().map(|s| s.as_mut_slice()));
        out
    }
}

/// Two independent fixed-size Ethereum Keccak-256 messages.
#[inline]
pub fn keccak256x2_fixed<const N: usize>(inputs: [&[u8; N]; 2]) -> [[u8; 32]; 2] {
    let mut out = [[0; 32]; 2];
    Two::<136>::fixed(inputs, &mut out, ETHEREUM);
    out
}

macro_rules! shake {
    ($rate:literal, $state:ident, $reader:ident, $single:ident, $fixed:ident,
     $pair:ident, $pair_reader:ident, $pair_fixed:ident) => {
        /// Incremental SHAKE absorber. Finalization consumes it and returns a reader.
        #[derive(Default)]
        pub struct $state(Scalar<$rate>);

        impl $state {
            pub fn new() -> Self {
                Self::default()
            }

            /// Append bytes to this message. Empty updates have no effect.
            pub fn update(&mut self, input: &[u8]) {
                self.0.absorb([input]);
            }

            /// Apply SHAKE domain separation and padding exactly once.
            pub fn finalize(mut self) -> $reader {
                self.0.finalize(SHAKE);
                $reader(self.0)
            }
        }

        /// A finalized scalar SHAKE stream.
        pub struct $reader(Scalar<$rate>);

        impl $reader {
            /// Write the next bytes, retaining any unused part of the current block.
            pub fn squeeze(&mut self, out: &mut [u8]) {
                self.0.squeeze([out]);
            }
        }

        /// Write the SHAKE prefix of length `out.len()`.
        pub fn $single(input: &[u8], out: &mut [u8]) {
            let mut state = $state::new();
            state.update(input);
            state.finalize().squeeze(out);
        }

        /// Scalar SHAKE with fixed-length input and output buffers.
        #[inline]
        pub fn $fixed<const N: usize, const M: usize>(input: &[u8; N], out: &mut [u8; M]) {
            Scalar::<$rate>::fixed([input], core::array::from_mut(out), SHAKE);
        }

        /// Two independent incremental SHAKE absorbers sharing a byte position.
        #[derive(Default)]
        pub struct $pair(Two<$rate>);

        impl $pair {
            pub fn new() -> Self {
                Self::default()
            }

            /// Append equal numbers of bytes to each message.
            pub fn update(&mut self, inputs: [&[u8]; 2]) -> Result<(), UnequalLengths> {
                if inputs[0].len() != inputs[1].len() {
                    return Err(UnequalLengths);
                }
                self.0.absorb(inputs);
                Ok(())
            }

            /// Finalize both messages and start their output streams.
            pub fn finalize(mut self) -> $pair_reader {
                self.0.finalize(SHAKE);
                $pair_reader(self.0)
            }
        }

        /// Two independently finalized SHAKE streams sharing a byte position.
        pub struct $pair_reader(Two<$rate>);

        impl $pair_reader {
            /// Write the next equal-length segment of each stream.
            pub fn squeeze(&mut self, outputs: [&mut [u8]; 2]) -> Result<(), UnequalLengths> {
                if outputs[0].len() != outputs[1].len() {
                    return Err(UnequalLengths);
                }
                self.0.squeeze(outputs);
                Ok(())
            }
        }

        /// Compute two independent fixed-length SHAKE outputs in input order.
        #[inline]
        pub fn $pair_fixed<const N: usize, const M: usize>(
            inputs: [&[u8; N]; 2],
            out: &mut [[u8; M]; 2],
        ) {
            Two::<$rate>::fixed(inputs, out, SHAKE);
        }
    };
}

shake!(
    168,
    Shake128,
    Shake128Reader,
    shake128,
    shake128_fixed,
    Shake128x2,
    Shake128x2Reader,
    shake128x2_fixed
);
shake!(
    136,
    Shake256,
    Shake256Reader,
    shake256,
    shake256_fixed,
    Shake256x2,
    Shake256x2Reader,
    shake256x2_fixed
);

#[cfg(test)]
mod tests;
