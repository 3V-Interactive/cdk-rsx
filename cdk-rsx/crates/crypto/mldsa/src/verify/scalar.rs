use super::{N, Poly, Q, canonical, montgomery};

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
