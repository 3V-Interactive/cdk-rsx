//! Bounded matching over initialized immutable slices.
//!
//! The 16-byte comparison approach was informed by the MIT-licensed
//! addmaple/lz4_flex_wasm_simd encoder at
//! 8f0e78a91be7e7e76afd86eaa4aa97da3e389294. This helper preserves the
//! safe encoder boundary and targets Wasm64; the scalar code is from lz4_flex.

#![cfg_attr(
    not(all(target_arch = "wasm64", target_feature = "simd128")),
    forbid(unsafe_code)
)]

#[cfg(all(target_arch = "wasm64", target_feature = "simd128"))]
use core::arch::wasm64::{i8x16_bitmask, i8x16_ne, v128, v128_load};

/// Count the common prefix without reading beyond either initialized slice.
/// The caller owns LZ4's final-literal restriction and passes a truncated input.
#[inline]
pub(super) fn count_same_bytes(a: &[u8], b: &[u8]) -> usize {
    const USIZE_SIZE: usize = core::mem::size_of::<usize>();
    let mut num = 0;

    #[cfg(all(target_arch = "wasm64", target_feature = "simd128"))]
    {
        let common_len = a.len().min(b.len());
        while common_len - num >= 16 {
            // SAFETY: num <= common_len and at least 16 initialized bytes
            // remain in both borrowed slices. v128_load permits alignment 1.
            // These are immutable loads, including when the slices overlap.
            let (left, right) = unsafe {
                (
                    v128_load(a.as_ptr().add(num).cast::<v128>()),
                    v128_load(b.as_ptr().add(num).cast::<v128>()),
                )
            };
            let different = i8x16_bitmask(i8x16_ne(left, right));
            if different != 0 {
                return num + different.trailing_zeros() as usize;
            }
            num += 16;
        }
    }

    // Retain the native word comparison for the scalar fallback and for up to
    // 15 remaining bytes after SIMD. A mismatch returns its exact byte index.
    for (block1, block2) in a[num..]
        .chunks_exact(USIZE_SIZE)
        .zip(b[num..].chunks_exact(USIZE_SIZE))
    {
        let input_block = usize::from_ne_bytes(block1.try_into().unwrap());
        let match_block = usize::from_ne_bytes(block2.try_into().unwrap());
        if input_block == match_block {
            num += USIZE_SIZE;
        } else {
            let diff = input_block ^ match_block;
            return num + (diff.to_le().trailing_zeros() / 8) as usize;
        }
    }

    #[cold]
    fn count_same_bytes_tail(a: &[u8], b: &[u8], offset: usize) -> usize {
        a.iter()
            .zip(b)
            .skip(offset)
            .take_while(|(a, b)| a == b)
            .count()
    }
    num + count_same_bytes_tail(a, b, num)
}

#[cfg(test)]
mod tests {
    use super::count_same_bytes;

    #[test]
    fn each_mismatch_and_tail_at_every_alignment() {
        let mut a = [0; 96];
        for (index, byte) in a.iter_mut().enumerate() {
            *byte = (index * 11 + 3) as u8;
        }
        let mut b = [0; 96];
        for a_start in 0..16 {
            for b_start in 0..16 {
                for len in 0..=65 {
                    b[b_start..b_start + len].copy_from_slice(&a[a_start..a_start + len]);
                    for first_difference in 0..=len {
                        if first_difference < len {
                            b[b_start + first_difference] ^= 1;
                        }
                        assert_eq!(
                            count_same_bytes(
                                &a[a_start..a_start + len],
                                &b[b_start..b_start + len],
                            ),
                            first_difference,
                            "a={a_start}, b={b_start}, len={len}"
                        );
                        if first_difference < len {
                            b[b_start + first_difference] ^= 1;
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn either_slice_can_limit_the_match() {
        let bytes = [0x5a; 96];
        for a_len in 0..=65 {
            for b_len in 0..=65 {
                assert_eq!(
                    count_same_bytes(&bytes[..a_len], &bytes[..b_len]),
                    a_len.min(b_len)
                );
            }
        }
    }

    #[test]
    fn overlapping_immutable_slices_count_to_the_shorter_end() {
        let bytes = [0x5a; 96];
        for offset in 1..=31 {
            assert_eq!(
                count_same_bytes(&bytes[offset..], &bytes),
                bytes.len() - offset
            );
        }
    }
}
