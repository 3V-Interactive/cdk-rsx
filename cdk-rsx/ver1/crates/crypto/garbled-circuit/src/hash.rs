//! Fixed public-key AES correlation hash. The AES schedule is constructed once
//! outside individual gate calls and borrowed by every garbler/evaluator.

#[cfg(any(not(feature = "aes-simd"), test))]
use aes::Aes128Enc;
#[cfg(any(not(feature = "aes-simd"), test))]
use aes::cipher::{BlockEncrypt, KeyInit};
#[cfg(feature = "instrumentation")]
use core::cell::Cell;
#[cfg(not(feature = "aes-simd"))]
use zeroize::Zeroize;
use zeroize::Zeroizing;

use crate::{Label, xor_labels};

/// Multiply by x in GF(2^128), with little-endian polynomial coefficients and
/// reduction by x^128 + x^7 + x^2 + x + 1. This is not GCM's bit convention.
#[inline]
pub fn gf_double(label: &Label) -> Label {
    let lo = u64::from_le_bytes(label[..8].try_into().unwrap());
    let hi = u64::from_le_bytes(label[8..].try_into().unwrap());
    let reduction = 0u64.wrapping_sub(hi >> 63) & 0x87;
    let next_lo = (lo << 1) ^ reduction;
    let next_hi = (hi << 1) | (lo >> 63);
    let mut result = [0u8; 16];
    result[..8].copy_from_slice(&next_lo.to_le_bytes());
    result[8..].copy_from_slice(&next_hi.to_le_bytes());
    result
}

/// Logical gate and hash calls, available only in an instrumented build.
/// Byte-level XOR instructions inside a gate are not logical XOR gates.
#[cfg(feature = "instrumentation")]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StructuralCounts {
    pub hashes: u64,
    pub xors: u64,
    pub nots: u64,
    pub ands: u64,
}

/// Cached AES-128 expanded schedule for the fixed public all-zero key.
///
/// The default RustCrypto backend uses constant-time fixslicing on Wasm; native
/// builds may select hardware AES (`--cfg aes_force_soft` selects software).
/// The aes-simd feature selects the eight-lane Boolean SIMD implementation.
/// No key or schedule is derived from wire labels.
pub struct GateHasher {
    #[cfg(not(feature = "aes-simd"))]
    aes: Aes128Enc,
    #[cfg(feature = "aes-simd")]
    aes: aes_kernels::ZeroKeyAes128Simd,
    #[cfg(feature = "instrumentation")]
    counts: Cell<StructuralCounts>,
}

// Four blocks deliberately match the pinned 64-bit software AES backend's
// parallel width. This owner wipes actual and dummy blocks on every exit.
#[cfg(all(feature = "batched-aes", not(feature = "aes-simd")))]
struct HashBlocks([aes::Block; 4]);

#[cfg(all(feature = "batched-aes", not(feature = "aes-simd")))]
impl Drop for HashBlocks {
    fn drop(&mut self) {
        for block in &mut self.0 {
            block[..].zeroize();
        }
    }
}

#[cfg(all(feature = "batched-aes", not(feature = "aes-simd")))]
impl zeroize::ZeroizeOnDrop for HashBlocks {}

impl GateHasher {
    pub fn new() -> Self {
        Self {
            #[cfg(not(feature = "aes-simd"))]
            aes: Aes128Enc::new(&[0u8; 16].into()),
            #[cfg(feature = "aes-simd")]
            aes: aes_kernels::ZeroKeyAes128Simd::new(),
            #[cfg(feature = "instrumentation")]
            counts: Cell::new(StructuralCounts::default()),
        }
    }

    /// One AES_0 block operation using the cached schedule, without feedforward.
    /// Exposed separately for primitive benchmarking and known-answer checks.
    #[inline]
    pub fn aes128_encrypt(&self, input: &Label) -> Label {
        #[cfg(not(feature = "aes-simd"))]
        {
            let mut block = (*input).into();
            self.aes.encrypt_block(&mut block);
            let mut output = [0; 16];
            output.copy_from_slice(&block);
            block[..].zeroize();
            output
        }
        #[cfg(feature = "aes-simd")]
        {
            let mut output = [0; 16];
            self.aes.encrypt_block(input, &mut output);
            output
        }
    }

    /// H(L,t) = AES_0(double(L) XOR LE128(t)) XOR double(L) XOR LE128(t).
    #[inline]
    pub fn hash(&self, label: &Label, tweak: u128) -> Label {
        #[cfg(feature = "instrumentation")]
        self.increment(|c| c.hashes += 1);
        let doubled = Zeroizing::new(gf_double(label));
        let input = Zeroizing::new(xor_labels(&doubled, &tweak.to_le_bytes()));
        let encrypted = Zeroizing::new(self.aes128_encrypt(&input));
        xor_labels(&encrypted, &input)
    }

    /// Four independent copies of H, with a complete backend batch or pairs.
    #[cfg(feature = "batched-aes")]
    #[inline]
    pub(crate) fn hash_four(&self, labels: [&Label; 4], tweaks: [u128; 4]) -> [Label; 4] {
        self.hash_batch(labels, tweaks)
    }

    /// Two independent copies of H. The u32 backend uses one actual pair;
    /// the u64 backend pads its four-lane batch with two public zero blocks.
    #[cfg(feature = "batched-aes")]
    #[inline]
    pub(crate) fn hash_two(&self, labels: [&Label; 2], tweaks: [u128; 2]) -> [Label; 2] {
        self.hash_batch(labels, tweaks)
    }

    // Only the fixed N=2 and N=4 wrappers above instantiate this private helper.
    // In aes 0.8.4, encrypt_blocks([2]) reaches cipher's default tail loop and
    // invokes two separately padded four-lane encryptions on a 64-bit software
    // backend. Passing all four lanes explicitly avoids that repeated work.
    #[cfg(all(feature = "batched-aes", not(feature = "aes-simd")))]
    #[inline]
    fn hash_batch<const N: usize>(&self, labels: [&Label; N], tweaks: [u128; N]) -> [Label; N] {
        #[cfg(feature = "instrumentation")]
        self.increment(|c| c.hashes += N as u64);
        let mut inputs = Zeroizing::new([[0u8; 16]; N]);
        let mut blocks = HashBlocks(core::array::from_fn(|_| aes::Block::default()));
        for i in 0..N {
            let doubled = Zeroizing::new(gf_double(labels[i]));
            inputs[i] = xor_labels(&doubled, &tweaks[i].to_le_bytes());
            blocks.0[i].copy_from_slice(&inputs[i]);
        }
        self.aes.encrypt_blocks(&mut blocks.0);
        core::array::from_fn(|i| core::array::from_fn(|j| blocks.0[i][j] ^ inputs[i][j]))
    }

    /// Eight real hashes for two independent garbler ANDs.
    #[cfg(feature = "batched-aes")]
    #[inline]
    pub(crate) fn hash_eight(&self, labels: [&Label; 8], tweaks: [u128; 8]) -> [Label; 8] {
        #[cfg(feature = "aes-simd")]
        { self.hash_batch(labels, tweaks) }
        #[cfg(not(feature = "aes-simd"))]
        {
            let left = Zeroizing::new(self.hash_four(
                [labels[0], labels[1], labels[2], labels[3]],
                [tweaks[0], tweaks[1], tweaks[2], tweaks[3]],
            ));
            let right = Zeroizing::new(self.hash_four(
                [labels[4], labels[5], labels[6], labels[7]],
                [tweaks[4], tweaks[5], tweaks[6], tweaks[7]],
            ));
            core::array::from_fn(|i| if i < 4 { left[i] } else { right[i - 4] })
        }
    }

    #[cfg(all(feature = "batched-aes", feature = "aes-simd"))]
    #[inline]
    fn hash_batch<const N: usize>(&self, labels: [&Label; N], tweaks: [u128; N]) -> [Label; N] {
        #[cfg(feature = "instrumentation")]
        self.increment(|c| c.hashes += N as u64);
        let mut inputs = Zeroizing::new([[0u8; 16]; N]);
        for i in 0..N {
            let doubled = Zeroizing::new(gf_double(labels[i]));
            inputs[i] = xor_labels(&doubled, &tweaks[i].to_le_bytes());
        }
        let mut blocks = Zeroizing::new(*inputs);
        match N {
            2 => self.aes.encrypt_two_in_place((&mut blocks[..]).try_into().expect("private two-block hash")),
            4 => self.aes.encrypt_four_in_place((&mut blocks[..]).try_into().expect("private four-block hash")),
            8 => self.aes.encrypt_eight_in_place((&mut blocks[..]).try_into().expect("private eight-block hash")),
            _ => unreachable!("only fixed hash wrappers exist"),
        }
        core::array::from_fn(|i| core::array::from_fn(|j| blocks[i][j] ^ inputs[i][j]))
    }

    #[cfg(feature = "instrumentation")]
    pub fn counts(&self) -> StructuralCounts {
        self.counts.get()
    }

    #[cfg(feature = "instrumentation")]
    pub fn reset_counts(&self) {
        self.counts.set(StructuralCounts::default());
    }

    #[cfg(feature = "instrumentation")]
    fn increment(&self, update: impl FnOnce(&mut StructuralCounts)) {
        let mut counts = self.counts.get();
        update(&mut counts);
        self.counts.set(counts);
    }

    #[inline]
    pub(crate) fn record_xor(&self) {
        #[cfg(feature = "instrumentation")]
        self.increment(|c| c.xors += 1);
    }

    #[inline]
    pub(crate) fn record_not(&self) {
        #[cfg(feature = "instrumentation")]
        self.increment(|c| c.nots += 1);
    }

    #[inline]
    pub(crate) fn record_and(&self) {
        #[cfg(feature = "instrumentation")]
        self.increment(|c| c.ands += 1);
    }
}

impl Default for GateHasher {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The generic key helper is deliberately test-only: the garbling hash has
    // exactly one public fixed key, rather than a runtime-selected hash family.
    fn aes_with_key(key: Label, plaintext: Label) -> Label {
        let aes = Aes128Enc::new(&key.into());
        let mut block = plaintext.into();
        aes.encrypt_block(&mut block);
        block.into()
    }

    fn unhex<const N: usize>(s: &str) -> [u8; N] {
        assert_eq!(s.len(), N * 2);
        core::array::from_fn(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap())
    }

    #[test]
    fn aes_fips_197_known_answer() {
        assert_eq!(
            aes_with_key(
                unhex("000102030405060708090a0b0c0d0e0f"),
                unhex("00112233445566778899aabbccddeeff"),
            ),
            unhex("69c4e0d86a7b0430d8cdb78070b4c55a"),
        );
        assert_eq!(
            GateHasher::new().aes128_encrypt(&[0; 16]),
            unhex("66e94bd4ef8a2c3b884cfa59ca342b2e"),
        );
    }

    #[test]
    fn polynomial_doubling_boundaries() {
        assert_eq!(gf_double(&[0; 16]), [0; 16]);
        let mut input = [0; 16];
        input[0] = 1;
        let mut expected = [0; 16];
        expected[0] = 2;
        assert_eq!(gf_double(&input), expected);
        input[0] = 0x80;
        expected[0] = 0;
        expected[1] = 1;
        assert_eq!(gf_double(&input), expected);
        input = [0; 16];
        input[15] = 0x80;
        expected = [0; 16];
        expected[0] = 0x87;
        assert_eq!(gf_double(&input), expected);
        let mut all_ones = [0xff; 16];
        all_ones[0] = 0x79;
        assert_eq!(gf_double(&[0xff; 16]), all_ones);
    }

    #[test]
    fn doubling_matches_independent_u128_expression() {
        for high_bit in 0..128 {
            let value = 1u128 << high_bit;
            let expected = (value << 1) ^ (0x87 * (value >> 127));
            assert_eq!(gf_double(&value.to_le_bytes()), expected.to_le_bytes());
        }
    }

    #[test]
    fn independent_openssl_hash_vectors() {
        // Produced outside Rust by the checked-in Python/OpenSSL oracle. It
        // checks FIPS AES KATs before generating the correlation-hash fixtures.
        let hasher = GateHasher::new();
        let fixture = include_str!("../fixtures/hash-vectors.tsv");
        let mut rows = 0;
        for line in fixture.lines().skip(1) {
            let fields: std::vec::Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 8);
            let label = unhex(fields[1]);
            let tweak = fields[2].parse::<u128>().unwrap();
            let tweak_bytes: Label = unhex(fields[3]);
            let doubled: Label = unhex(fields[4]);
            let aes_input: Label = unhex(fields[5]);
            let aes_output: Label = unhex(fields[6]);
            let expected: Label = unhex(fields[7]);
            assert_eq!(tweak.to_le_bytes(), tweak_bytes, "{}", fields[0]);
            assert_eq!(gf_double(&label), doubled, "{}", fields[0]);
            assert_eq!(
                xor_labels(&doubled, &tweak_bytes),
                aes_input,
                "{}",
                fields[0]
            );
            assert_eq!(
                hasher.aes128_encrypt(&aes_input),
                aes_output,
                "{}",
                fields[0]
            );
            assert_eq!(hasher.hash(&label, tweak), expected, "{}", fields[0]);
            rows += 1;
        }
        assert_eq!(rows, 12);
    }

    #[cfg(feature = "batched-aes")]
    #[test]
    fn batched_hashes_match_independent_single_hashes() {
        let baseline = GateHasher::new();
        let candidate = GateHasher::new();
        let maximum_gate_tweak = u128::from(u64::MAX) * 2;
        for pattern in [0u8, 1, 0x80, 0xff] {
            let labels: [Label; 4] = core::array::from_fn(|lane| {
                core::array::from_fn(|byte| {
                    pattern ^ (lane as u8).wrapping_mul(37) ^ (byte as u8).wrapping_mul(11)
                })
            });
            for tweaks in [
                [0, 0, 1, 1],
                [maximum_gate_tweak, maximum_gate_tweak, maximum_gate_tweak + 1, maximum_gate_tweak + 1],
                [0, u128::MAX, u64::MAX as u128, 1u128 << 127],
            ] {
                let expected: [Label; 4] =
                    core::array::from_fn(|i| baseline.hash(&labels[i], tweaks[i]));
                assert_eq!(
                    candidate.hash_four([&labels[0], &labels[1], &labels[2], &labels[3]], tweaks),
                    expected,
                );
                assert_eq!(
                    candidate.hash_two([&labels[0], &labels[1]], [tweaks[0], tweaks[1]]),
                    [expected[0], expected[1]],
                );
                assert_eq!(
                    candidate.hash_two([&labels[2], &labels[3]], [tweaks[2], tweaks[3]]),
                    [expected[2], expected[3]],
                );
            }
        }
    }

    #[cfg(all(feature = "batched-aes", feature = "instrumentation"))]
    #[test]
    fn batch_counts_only_actual_logical_hashes() {
        let hasher = GateHasher::new();
        hasher.hash_four([&[0; 16], &[1; 16], &[2; 16], &[3; 16]], [0, 0, 1, 1]);
        assert_eq!(hasher.counts().hashes, 4);
        hasher.reset_counts();
        hasher.hash_two([&[0; 16], &[1; 16]], [0, 1]);
        assert_eq!(hasher.counts().hashes, 2);
    }

    #[cfg(all(feature = "batched-aes", not(feature = "aes-simd")))]
    #[test]
    fn aes_batch_scratch_has_drop_wiping() {
        fn requires_zeroize_drop<T: zeroize::ZeroizeOnDrop>() {}
        requires_zeroize_drop::<HashBlocks>();
    }
}
