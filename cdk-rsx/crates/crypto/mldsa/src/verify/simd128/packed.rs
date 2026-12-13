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

// Both encodings start consecutive fields at bit offsets 0, 2, 4 and 6
// in the first byte. Wasm SIMD shifts take one common count. Select the
// lanes in two stages to avoid scalarizing a variable shift per lane.
// For 16-bit lanes the top 6 bits may contain the next field, masked off
// below. For 32-bit lanes all 18 payload bits remain in their lane.
#[inline(always)]
fn align_fields<const WIDE: bool>(x: v128) -> v128 {
    let (odd, upper) = if WIDE {
        (u32x4(0, !0, 0, !0), u32x4(0, 0, !0, !0))
    } else {
        (
            u16x8(0, !0, 0, !0, 0, !0, 0, !0),
            u16x8(0, 0, !0, !0, 0, 0, !0, !0),
        )
    };
    let x = v128_bitselect(u32x4_shr(x, 2), x, odd);
    v128_bitselect(u32x4_shr(x, 4), x, upper)
}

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
            let x = align_fields::<false>(x);
            let x = v128_and(x, u16x8_splat(0x03ff));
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
// last one. Negative responses wrap in u32, so the smaller unsigned value
// of x and x+q is their canonical residue.
pub(in super::super) fn decode_z(bytes: &[u8; 576], out: &mut Poly) -> bool {
    let decode = |raw| {
        let packed = v128_and(align_fields::<true>(raw), u32x4_splat(0x3_ffff));
        u32x4_sub(u32x4_splat(GAMMA1), packed)
    };
    let residue = |x| u32x4_min(x, u32x4_add(x, u32x4_splat(Q)));
    for (src, dst) in bytes
        .as_chunks::<18>()
        .0
        .iter()
        .zip(out.as_chunks_mut::<8>().0)
    {
        let (a, b) = (read(src), read(&src[2..]));
        let x = i8x16_shuffle::<0, 1, 2, 3, 2, 3, 4, 5, 4, 5, 6, 7, 6, 7, 8, 9>(a, a);
        let y = i8x16_shuffle::<7, 8, 9, 10, 9, 10, 11, 12, 11, 12, 13, 14, 13, 14, 15, 0>(b, b);
        let (x, y) = (decode(x), decode(y));
        let norm = u32x4_max(i32x4_abs(x), i32x4_abs(y));
        if v128_any_true(u32x4_ge(norm, u32x4_splat(GAMMA1 - BETA))) {
            return false;
        }
        let (lo, hi) = dst.split_at_mut(4);
        store(lo.try_into().unwrap(), residue(x));
        store(hi.try_into().unwrap(), residue(y));
    }
    true
}

// Read the first 256 triples in groups of 16. A group containing any
// rejection is compacted in order by the scalar sampler. No group can
// overrun the output because len never exceeds the number of triples read.
pub(in super::super) fn sample_prefix(bytes: &[u8; ENTRY_PREFIX], out: &mut Poly) -> usize {
    let (main, tail) = bytes.split_at(3 * N);
    let mut len = 0;
    for block in main.as_chunks::<48>().0 {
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
        let max = u32x4_max(u32x4_max(x, y), u32x4_max(z, w));
        if v128_any_true(u32x4_ge(max, u32x4_splat(Q))) {
            len = sample_coefficients(block, out, len);
        } else {
            for (dst, v) in out[len..len + 16]
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip([x, y, z, w])
            {
                store(dst, v);
            }
            len += 16;
        }
    }
    if len == N {
        N
    } else {
        sample_coefficients(tail, out, len)
    }
}

// floor((x + gamma2 - 1) / (2*gamma2)) with 2*gamma2 = 2048*93.
// For y <= 4138, y*5638/2^19 exceeds y/93 by strictly less than 1/93.
// The floor is therefore exact. The only possible wrap is 44 -> 0.
#[inline(always)]
fn high_bits(x: v128) -> v128 {
    const MAX_Y: u32 = (Q - 1 + GAMMA2 - 1) >> 11;
    const RECIPROCAL: u32 = (1u32 << 19).div_ceil(93);
    const {
        assert!(2 * GAMMA2 == 2048 * 93);
        assert!(MAX_Y * (RECIPROCAL * 93 - (1 << 19)) < 1 << 19);
    }
    let y = u32x4_shr(u32x4_add(x, u32x4_splat(GAMMA2 - 1)), 11);
    let high = u32x4_shr(u32x4_mul(y, u32x4_splat(RECIPROCAL)), 19);
    v128_and(high, u32x4_lt(high, u32x4_splat(44)))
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
            let values = i16x8_narrow_i32x4(high_bits(load(a)), high_bits(load(b)));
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
