use super::{
    BETA, ENTRY_PREFIX, GAMMA1, N, Poly, Q, canonical, montgomery, sample_coefficients, use_hint,
};

// Algorithms 41 and 42 use bit-reversed powers of 1753. Store ζᶦ R mod q
// so each butterfly operates on canonical, ordinary residues.
const ROOTS: Poly = super::roots((1u64 << 32) % (Q as u64));

pub(super) fn ntt(poly: &mut Poly) {
    let mut root = 1;
    for stage in (0..8).rev() {
        let half = 1 << stage;
        for block in poly.chunks_exact_mut(2 * half) {
            let zeta = u64::from(ROOTS[root]);
            root += 1;
            let (lo, hi) = block.split_at_mut(half);
            for (a, b) in lo.iter_mut().zip(hi) {
                let t = montgomery(zeta * u64::from(*b));
                *b = canonical(*a + Q - t);
                *a = canonical(*a + t);
            }
        }
    }
}

pub(super) fn inverse_product(poly: &mut Poly) {
    let mut root = N;
    for stage in 0..8 {
        let half = 1 << stage;
        for block in poly.chunks_exact_mut(2 * half) {
            root -= 1;
            let zeta = u64::from(Q - ROOTS[root]);
            let (lo, hi) = block.split_at_mut(half);
            for (a, b) in lo.iter_mut().zip(hi) {
                let t = canonical(*a + Q - *b);
                *a = canonical(*a + *b);
                *b = montgomery(zeta * u64::from(t));
            }
        }
    }
    // R² / 256 mod q. Restore the factor R lost in pointwise reduction.
    for x in poly {
        *x = montgomery(41_978 * u64::from(*x));
    }
}

// Exact 10- or 18-bit little-endian fields. The final field ends at the
// byte boundary. At most BITS + 7 bits are live in the accumulator.
fn unpack<const BITS: usize>(bytes: &[u8], out: &mut Poly) {
    debug_assert_eq!(bytes.len(), BITS * 32);
    let (mut value, mut bits, mut pos) = (0u32, 0, 0);
    for coefficient in out {
        while bits < BITS {
            value |= u32::from(bytes[pos]) << bits;
            bits += 8;
            pos += 1;
        }
        *coefficient = value & ((1 << BITS) - 1);
        value >>= BITS;
        bits -= BITS;
    }
}

pub(super) fn unpack_t1(bytes: &[u8; 320], out: &mut Poly) {
    unpack::<10>(bytes, out);
    for x in out.iter_mut() {
        *x <<= 13; // 1023 · 8192 = q - 1
    }
}

pub(super) fn decode_z(bytes: &[u8; 576], out: &mut Poly) -> bool {
    unpack::<18>(bytes, out);
    for x in out {
        if x.abs_diff(GAMMA1) >= GAMMA1 - BETA {
            return false;
        }
        *x = canonical(Q + GAMMA1 - *x);
    }
    true
}

pub(super) fn sample_prefix(bytes: &[u8; ENTRY_PREFIX], out: &mut Poly) -> usize {
    sample_coefficients(bytes, out, 0)
}

pub(super) fn encode_high_bits(row: &Poly, indices: &[u8]) -> [u8; 192] {
    let mut hints = [false; N];
    for &index in indices {
        hints[usize::from(index)] = true;
    }
    let mut encoded = [0; 192];
    for (i, bytes) in encoded.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let mut word = 0u32;
        for j in 0..4 {
            let n = 4 * i + j;
            word |= use_hint(row[n], hints[n]) << (6 * j);
        }
        bytes.copy_from_slice(&word.to_le_bytes()[..3]);
    }
    encoded
}
