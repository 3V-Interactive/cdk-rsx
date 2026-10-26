use super::*;
use std::vec;

#[test]
fn fixed_width_words_match_independent_bit_serialization() {
    for bits in [3, 4, 10, 13] {
        for seed in 0..16u32 {
            let mut state = seed + 1;
            let poly = core::array::from_fn(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                if seed == 0 { u16::MAX } else { state as u16 }
            });
            let mut expected = vec![0u8; bits * 32];
            // Deliberately independent: serialize each coefficient one bit at
            // a time, including the high-bit masking required after rounding.
            for (index, &coefficient) in poly.iter().enumerate() {
                for bit in 0..bits {
                    let offset = index * bits + bit;
                    expected[offset / 8] |= (((coefficient >> bit) & 1) as u8) << (offset % 8);
                }
            }
            let mut actual = vec![0u8; bits * 32];
            pack(&poly, bits, &mut actual);
            assert_eq!(actual, expected, "width {bits}, seed {seed}");
            // A nonzero destination proves the decoder overwrites every lane;
            // it must not rely on a freshly initialized return value.
            let mut decoded = [u16::MAX; 256];
            unpack(&expected, bits, &mut decoded);
            for (a, b) in decoded.iter().zip(poly) {
                assert_eq!(*a, b & ((1 << bits) - 1));
            }
        }
    }
}

#[test]
fn cbd10_covers_every_coefficient_input() {
    for word in 0..1024u32 {
        let mut expected = 0u16;
        for bit in 0..5 {
            expected = expected.wrapping_add(((word >> bit) & 1) as u16);
            expected = expected.wrapping_sub(((word >> (bit + 5)) & 1) as u16);
        }
        assert_eq!(cbd10(word), expected & 8191);
    }
}
