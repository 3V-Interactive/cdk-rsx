//! Label arithmetic and owners of garbler-only label pairs.

use subtle::{Choice, ConditionallySelectable};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::{Error, Label};

/// Bytewise XOR without secret-dependent indexing or branches.
#[inline]
pub fn xor_labels(a: &Label, b: &Label) -> Label {
    core::array::from_fn(|i| a[i] ^ b[i])
}

/// The point-and-permute bit, in the least significant bit of the first byte.
#[inline]
pub fn permutation_bit(label: &Label) -> u8 {
    label[0] & 1
}

/// Return either zero or the supplied label with a full-byte mask.
#[inline]
pub(crate) fn masked_label(bit: u8, label: &Label) -> Label {
    let mask = 0u8.wrapping_sub(bit & 1);
    core::array::from_fn(|i| label[i] & mask)
}

/// Global Free-XOR offset, retained only by the garbler.
///
/// The low bit must be one. The caller must also supply unpredictable bytes;
/// validation cannot establish their entropy. No accessor reveals the offset.
#[must_use]
pub struct Delta {
    bytes: Label,
}

impl Delta {
    pub fn from_label(mut bytes: Label) -> Result<Self, Error> {
        if permutation_bit(&bytes) != 1 {
            bytes.zeroize();
            return Err(Error::InvalidDelta);
        }
        Ok(Self { bytes })
    }

    #[inline]
    pub(crate) fn apply(&self, label: &Label) -> Label {
        xor_labels(label, &self.bytes)
    }

    #[inline]
    pub(crate) fn selected(&self, bit: u8) -> Label {
        masked_label(bit, &self.bytes)
    }
}

impl Drop for Delta {
    fn drop(&mut self) {
        self.bytes.zeroize();
    }
}

impl ZeroizeOnDrop for Delta {}

/// Both labels for one logical wire, held only by the garbler.
///
/// The pair is intentionally neither `Clone` nor `Debug`. `active` copies one
/// label in constant time for input delivery or for an actual OT sender.
#[must_use]
pub struct WirePair {
    zero: Label,
    one: Label,
}

impl WirePair {
    pub fn from_zero(zero: Label, delta: &Delta) -> Self {
        Self {
            one: delta.apply(&zero),
            zero,
        }
    }

    #[inline]
    pub fn active(&self, value: bool) -> Label {
        let choice = Choice::from(u8::from(value));
        core::array::from_fn(|i| u8::conditional_select(&self.zero[i], &self.one[i], choice))
    }

    #[inline]
    pub(crate) fn zero(&self) -> &Label {
        &self.zero
    }

    #[inline]
    pub(crate) fn one(&self) -> &Label {
        &self.one
    }

    #[inline]
    pub(crate) fn swapped(&self) -> Self {
        Self {
            zero: self.one,
            one: self.zero,
        }
    }
}

impl Drop for WirePair {
    fn drop(&mut self) {
        self.zero.zeroize();
        self.one.zeroize();
    }
}

impl ZeroizeOnDrop for WirePair {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xor_and_permutation_bit() {
        assert_eq!(xor_labels(&[0x5a; 16], &[0xa5; 16]), [0xff; 16]);
        assert_eq!(permutation_bit(&[0x80; 16]), 0);
        assert_eq!(permutation_bit(&[0x81; 16]), 1);
    }

    #[test]
    fn delta_requires_opposite_permutation_bits() {
        assert!(matches!(
            Delta::from_label([0; 16]),
            Err(Error::InvalidDelta)
        ));
        assert!(matches!(
            Delta::from_label([0xfe; 16]),
            Err(Error::InvalidDelta)
        ));
        for zero_byte in 0..=255 {
            let delta = Delta::from_label([0x35; 16]).unwrap();
            let pair = WirePair::from_zero([zero_byte; 16], &delta);
            assert_eq!(pair.active(false), [zero_byte; 16]);
            assert_eq!(pair.active(true), [zero_byte ^ 0x35; 16]);
            assert_eq!(permutation_bit(&pair.zero) ^ permutation_bit(&pair.one), 1);
            assert_eq!(masked_label(0, &pair.zero), [0; 16]);
            assert_eq!(masked_label(1, &pair.zero), pair.zero);
        }
    }

    #[test]
    fn secret_owners_are_wiped_on_drop() {
        fn requires_zeroize_drop<T: ZeroizeOnDrop>() {}
        requires_zeroize_drop::<Delta>();
        requires_zeroize_drop::<WirePair>();
    }
}
