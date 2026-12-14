//! Byte-aligned groups for the ML-DSA-44 public encodings.
use super::super::{BETA, ENTRY_PREFIX, GAMMA1, GAMMA2, sample_coefficients, use_hint};
use super::*;

#[inline(always)]
fn read(bytes: &[u8]) -> v128 {
    u64x2(
        u64::from_le_bytes(bytes[..8].try_into().unwrap()),
        u64::from_le_bytes(bytes[8..16].try_into().unwrap()),
    )
}

// Ten-bit fields start at offsets 0, 2, 4 and 6. Mask off adjacent
// fields before scaling by 1, 1/4, 1/16 and 1/64. For x <= 1023 the
// nearest Q15 multiplier to 1 rounds exactly to x. Sign extension at
// offset 6 affects only the bits above the low ten after scaling.
pub(in super::super) fn unpack_t1(bytes: &[u8; 320], out: &mut Poly) {
    for (src, dst) in bytes
        .as_chunks::<20>()
        .0
        .iter()
        .zip(out.as_chunks_mut::<16>().0)
    {
        let (a, b) = (read(src), read(&src[4..]));
        let first = i8x16_shuffle::<0, 1, 1, 2, 2, 3, 3, 4, 5, 6, 6, 7, 7, 8, 8, 9>(a, a);
        let last = i8x16_shuffle::<6, 7, 7, 8, 8, 9, 9, 10, 11, 12, 12, 13, 13, 14, 14, 15>(b, b);
        for (x, group) in [first, last].into_iter().zip(dst.as_chunks_mut::<8>().0) {
            let x = v128_and(
                x,
                u16x8(
                    0x03ff, 0x0ffc, 0x3ff0, 0xffc0, 0x03ff, 0x0ffc, 0x3ff0, 0xffc0,
                ),
            );
            let scale = i16x8(32767, 8192, 2048, 512, 32767, 8192, 2048, 512);
            let x = v128_and(i16x8_q15mulr_sat(x, scale), u16x8_splat(1023));
            let (lo, hi) = group.split_at_mut(4);
            store(
                lo.try_into().unwrap(),
                u32x4_extmul_low_u16x8(x, u16x8_splat(8192)),
            );
            store(
                hi.try_into().unwrap(),
                u32x4_extmul_high_u16x8(x, u16x8_splat(8192)),
            );
        }
    }
}

// Two overlapping loads stay inside each 18-byte group, including the
// last one. The signed transform accepts each checked response directly.
pub(in super::super) fn decode_z(bytes: &[u8; 576], out: &mut Poly) -> bool {
    let decode = |raw| {
        // Combine a low byte and the next two bytes, shifting lanes left
        // by 6, 4, 2, 0 so every field starts at bit 6. Signed extension
        // of the second word affects only bits above the 18-bit field.
        let aligned = i32x4_dot_i16x8(raw, i16x8(64, 16384, 16, 4096, 4, 1024, 1, 256));
        let packed = v128_and(u32x4_shr(aligned, 6), u32x4_splat(0x3_ffff));
        u32x4_sub(u32x4_splat(GAMMA1), packed)
    };
    for (src, dst) in bytes
        .as_chunks::<18>()
        .0
        .iter()
        .zip(out.as_chunks_mut::<8>().0)
    {
        let (a, b) = (read(src), read(&src[2..]));
        let x =
            i8x16_shuffle::<0, 16, 1, 2, 2, 16, 3, 4, 4, 16, 5, 6, 6, 16, 7, 8>(a, u8x16_splat(0));
        let y = i8x16_shuffle::<7, 16, 8, 9, 9, 16, 10, 11, 11, 16, 12, 13, 13, 16, 14, 15>(
            b,
            u8x16_splat(0),
        );
        let (x, y) = (decode(x), decode(y));
        let norm = u32x4_max(i32x4_abs(x), i32x4_abs(y));
        if v128_any_true(u32x4_ge(norm, u32x4_splat(GAMMA1 - BETA))) {
            return false;
        }
        let (lo, hi) = dst.split_at_mut(4);
        store(lo.try_into().unwrap(), x);
        store(hi.try_into().unwrap(), y);
    }
    true
}

// A block with a rejection is rare. Locate just the rejected positions,
// then slide the accepted runs together without changing their order.
#[inline(never)]
fn compact(block: &mut [u32; 64]) -> usize {
    let mut mask = 0u64;
    for (i, group) in block.as_chunks::<16>().0.iter().enumerate() {
        let v = group.as_chunks::<4>().0;
        let rejected = |k: usize| u32x4_ge(load(&v[k]), u32x4_splat(Q));
        let lo = i16x8_narrow_i32x4(rejected(0), rejected(1));
        let hi = i16x8_narrow_i32x4(rejected(2), rejected(3));
        mask |= u64::from(i8x16_bitmask(i8x16_narrow_i16x8(lo, hi))) << (16 * i);
    }
    let mut first = mask.trailing_zeros() as usize;
    let mut len = first;
    while mask != 0 {
        mask &= mask - 1;
        let next = mask.trailing_zeros() as usize;
        block.copy_within(first + 1..next, len);
        len += next - first - 1;
        first = next;
    }
    len
}

#[inline(always)]
fn unpack16(block: &[u8; 48], out: &mut [u32; 16]) -> v128 {
    let (a, b, c) = (read(block), read(&block[16..]), read(&block[32..]));
    let mask = u32x4_splat(0x7f_ffff);
    let x = v128_and(
        i8x16_shuffle::<0, 1, 2, 3, 3, 4, 5, 6, 6, 7, 8, 9, 9, 10, 11, 12>(a, a),
        mask,
    );
    let y = v128_and(
        i8x16_shuffle::<12, 13, 14, 15, 15, 16, 17, 18, 18, 19, 20, 21, 21, 22, 23, 24>(a, b),
        mask,
    );
    let z = v128_and(
        i8x16_shuffle::<8, 9, 10, 11, 11, 12, 13, 14, 14, 15, 16, 17, 17, 18, 19, 20>(b, c),
        mask,
    );
    let w = v128_and(
        i8x16_shuffle::<4, 5, 6, 7, 7, 8, 9, 10, 10, 11, 12, 13, 13, 14, 15, 0>(c, c),
        mask,
    );

    for (dst, v) in out.as_chunks_mut::<4>().0.iter_mut().zip([x, y, z, w]) {
        store(dst, v);
    }
    u32x4_max(u32x4_max(x, y), u32x4_max(z, w))
}

// Decode the first 256 candidates in order. Even with rejections,
// len never exceeds the number of triples already read.
#[inline(never)]
pub(in super::super) fn sample_prefix(bytes: &[u8; ENTRY_PREFIX], out: &mut Poly) -> usize {
    let (main, tail) = bytes.split_at(3 * N);
    let mut len = 0;
    for input in main.as_chunks::<192>().0 {
        let output = out[len..].first_chunk_mut::<64>().unwrap();
        let src = input.as_chunks::<48>().0;
        let dst = output.as_chunks_mut::<16>().0;
        let mut group = |i: usize| unpack16(&src[i], &mut dst[i]);
        let max = u32x4_max(u32x4_max(group(0), group(1)), u32x4_max(group(2), group(3)));
        len += if v128_any_true(u32x4_ge(max, u32x4_splat(Q))) {
            compact(output)
        } else {
            64
        };
    }
    if len == N {
        N
    } else {
        sample_coefficients(tail, out, len)
    }
}

// For y = floor((x + gamma2 - 1)/2048), compute floor(y/93) with
// a rounded Q15 product and six more shifts. K*93 = 2^21 - 2, so the
// rounding bias 2^14 more than covers the shortfall for y <= 4138,
// while adding less than 1/93. Map the only possible wrap (44) to 0.
#[inline(always)]
fn high_bits(a: v128, b: v128) -> v128 {
    const MAX_Y: u32 = (Q - 1 + GAMMA2 - 1) >> 11;
    const K: u32 = (1u32 << 21) / 93;
    const {
        assert!(2 * GAMMA2 == 2048 * 93 && MAX_Y < 1 << 15);
        assert!(MAX_Y * ((1 << 21) - K * 93) <= 93 * (1 << 14));
        assert!(K < 1 << 15);
    }
    let y = |x| u32x4_shr(u32x4_add(x, u32x4_splat(GAMMA2 - 1)), 11);
    let scaled = i16x8_q15mulr_sat(u16x8_narrow_i32x4(y(a), y(b)), i16x8_splat(K as i16));
    let high = u16x8_shr(scaled, 6);
    v128_and(high, u16x8_lt(high, u16x8_splat(44)))
}

pub(in super::super) fn encode_high_bits(row: &mut Poly, indices: &[u8]) -> [u8; 192] {
    // Each canonical hint occurs once. Replace just those coefficients
    // by exact representatives of their corrected high parts, in scratch.
    for &index in indices {
        let x = &mut row[usize::from(index)];
        *x = use_hint(*x, true) * (2 * GAMMA2);
    }
    let mut encoded = [0; 192];
    for (src, dst) in row
        .as_chunks::<16>()
        .0
        .iter()
        .zip(encoded.as_chunks_mut::<12>().0)
    {
        // Two levels of adjacent dot products concatenate 6-bit fields,
        // first into 12-bit pairs, then into four little-endian triples.
        let group = src.as_chunks::<4>().0;
        let pairs = |a, b| {
            let values = high_bits(load(a), load(b));
            i32x4_dot_i16x8(values, i16x8(1, 64, 1, 64, 1, 64, 1, 64))
        };
        let values = i16x8_narrow_i32x4(pairs(&group[0], &group[1]), pairs(&group[2], &group[3]));
        let words = i32x4_dot_i16x8(values, i16x8(1, 4096, 1, 4096, 1, 4096, 1, 4096));
        let bytes =
            i8x16_shuffle::<0, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14, 0, 0, 0, 0>(words, words);
        dst[..8].copy_from_slice(&u64x2_extract_lane::<0>(bytes).to_le_bytes());
        dst[8..].copy_from_slice(&u32x4_extract_lane::<2>(bytes).to_le_bytes());
    }
    encoded
}
