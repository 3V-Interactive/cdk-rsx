//! Experimental public-data-only verification, FIPS 204 Algorithms 3 and 8.
//! All paths use the same arithmetic and acceptance rules.
use crate::{MAX_CONTEXT_BYTES, PublicKey, Signature};
use cdk_rsx_crypto_hash::keccak::shake128x2_fixed;
use sha3::{
    Shake128, Shake256,
    digest::{ExtendableOutput, Update, XofReader},
};

const Q: u32 = 8_380_417;
const GAMMA1: u32 = 1 << 17;
const GAMMA2: u32 = (Q - 1) / 88;
const BETA: u32 = 78;
const TAU: usize = 39;
const OMEGA: usize = 80;
const N: usize = 256;
const K: usize = 4;
const L: usize = 4;
const SHAKE128_RATE: usize = 168;
const ENTRY_PREFIX: usize = 5 * SHAKE128_RATE;
type Poly = [u32; N];

/// Caller-owned verification workspace. Public data only. Reusable immediately
/// after either acceptance or rejection. No input references are retained.
pub struct VerificationScratch {
    z: [Poly; L],
    c: Poly,
    poly: Poly,
    products: [u64; N],
}

impl Default for VerificationScratch {
    fn default() -> Self {
        Self {
            z: [[0; N]; L],
            c: [0; N],
            poly: [0; N],
            products: [0; N],
        }
    }
}

/// Public matrix, transformed t1 · 2^13 and H(pk). No signature or verdict
/// state. Construct once per key in a call, then drop when the call finishes.
pub struct PreparedPublicKey {
    matrix: [[Poly; L]; K],
    t1: [Poly; K],
    tr: [u8; 64],
}

impl PublicKey {
    /// Expand all 16 matrix entries and transform the four public polynomials.
    #[must_use]
    pub fn prepare(&self) -> PreparedPublicKey {
        self.prepare_with(|i, row| {
            for (j, poly) in row.iter_mut().enumerate() {
                expand_entry(self, i, j, poly);
            }
        })
    }

    /// Prepare the same public key using paired SHAKE128 for adjacent columns.
    /// Each lane uses five rate blocks, with scalar expansion for a short lane.
    #[must_use]
    pub fn prepare_paired(&self) -> PreparedPublicKey {
        const { assert!(L.is_multiple_of(2)) };
        let mut inputs = [[0; 34]; 2];
        for input in &mut inputs {
            input[..32].copy_from_slice(&self.as_bytes()[..32]);
        }
        let mut streams = [[0; ENTRY_PREFIX]; 2];
        self.prepare_with(|i, row| {
            for (j, pair) in row.as_chunks_mut::<2>().0.iter_mut().enumerate() {
                let col = 2 * j;
                for (lane, input) in inputs.iter_mut().enumerate() {
                    input[32] = (col + lane) as u8;
                    input[33] = i as u8;
                }
                shake128x2_fixed(inputs.each_ref(), &mut streams);
                sample_pair(self, i, col, &streams, pair);
            }
        })
    }

    fn prepare_with(&self, mut expand_row: impl FnMut(usize, &mut [Poly; L])) -> PreparedPublicKey {
        let mut prepared = PreparedPublicKey {
            matrix: [[[0; N]; L]; K],
            t1: [[0; N]; K],
            tr: hash_key(self),
        };
        for (i, row) in prepared.matrix.iter_mut().enumerate() {
            public_poly(self, i, &mut prepared.t1[i]);
            expand_row(i, row);
        }
        prepared
    }

    /// Verify with at most one expanded matrix entry live at a time.
    #[must_use]
    pub fn verify_streaming(&self, message: &[u8], context: &[u8], signature: &[u8]) -> bool {
        self.verify_streaming_with_scratch(
            message,
            context,
            signature,
            &mut VerificationScratch::default(),
        )
    }

    /// Streaming verification with reusable public workspace.
    #[must_use]
    pub fn verify_streaming_with_scratch(
        &self,
        message: &[u8],
        context: &[u8],
        signature: &[u8],
        scratch: &mut VerificationScratch,
    ) -> bool {
        verify(Material::Stream(self), message, context, signature, scratch)
    }
}

impl PreparedPublicKey {
    /// Verify an independent signature, including decoding and norm checks.
    #[must_use]
    pub fn verify(&self, message: &[u8], context: &[u8], signature: &[u8]) -> bool {
        self.verify_with_scratch(
            message,
            context,
            signature,
            &mut VerificationScratch::default(),
        )
    }

    /// Prepared verification with reusable public workspace.
    #[must_use]
    pub fn verify_with_scratch(
        &self,
        message: &[u8],
        context: &[u8],
        signature: &[u8],
        scratch: &mut VerificationScratch,
    ) -> bool {
        verify(
            Material::Prepared(self),
            message,
            context,
            signature,
            scratch,
        )
    }
}

enum Material<'a> {
    Stream(&'a PublicKey),
    Prepared(&'a PreparedPublicKey),
}

fn hash_key(key: &PublicKey) -> [u8; 64] {
    let mut tr = [0; 64];
    Shake256::default()
        .chain(key.as_bytes())
        .finalize_xof_into(&mut tr);
    tr
}

fn verify(
    key: Material<'_>,
    message: &[u8],
    context: &[u8],
    signature: &[u8],
    scratch: &mut VerificationScratch,
) -> bool {
    let Ok(sig): Result<&Signature, _> = signature.try_into() else {
        return false;
    };
    let (commitment, body) = sig.split_at(32);
    let (encoded_z, hints) = body.split_at(576 * L);
    if context.len() > MAX_CONTEXT_BYTES || !canonical_hints(hints) {
        return false;
    }
    let VerificationScratch {
        z,
        c,
        poly,
        products,
    } = scratch;
    for (out, bytes) in z.iter_mut().zip(encoded_z.as_chunks::<576>().0) {
        if !decode_z(bytes, out) {
            return false;
        }
        ntt(out);
    }
    let tr = match key {
        Material::Stream(pk) => hash_key(pk),
        Material::Prepared(pk) => pk.tr,
    };
    let mut mu = [0; 64];
    Shake256::default()
        .chain(tr)
        .chain([0, context.len() as u8])
        .chain(context)
        .chain(message)
        .finalize_xof_into(&mut mu);
    let mut challenge = Shake256::default().chain(mu);
    sample_challenge(commitment, c);
    ntt(c);

    let mut first = 0;
    for i in 0..K {
        // Compute one row of A z - c t1 · 2^13. Add q² so the accumulator
        // stays unsigned. Each operand is canonical and the sum is < 5q².
        let t1 = match key {
            Material::Stream(pk) => {
                public_poly(pk, i, poly);
                &*poly
            }
            Material::Prepared(pk) => &pk.t1[i],
        };
        for n in 0..N {
            products[n] = u64::from(Q).pow(2) - u64::from(c[n]) * u64::from(t1[n]);
        }
        for (j, zj) in z.iter().enumerate() {
            let a = match key {
                Material::Stream(pk) => {
                    expand_entry(pk, i, j, poly);
                    &*poly
                }
                Material::Prepared(pk) => &pk.matrix[i][j],
            };
            for n in 0..N {
                products[n] += u64::from(a[n]) * u64::from(zj[n]);
            }
        }
        for n in 0..N {
            poly[n] = montgomery(products[n]);
        }
        inverse_product(poly);
        let end = usize::from(hints[OMEGA + i]);
        challenge.update(&encode_high_bits(poly, &hints[first..end]));
        first = end;
    }
    let mut computed = [0; 32];
    challenge.finalize_xof_into(&mut computed);
    computed == commitment
}

// Algorithm 21. Endpoints are cumulative. Indices may repeat across rows only.
fn canonical_hints(h: &[u8]) -> bool {
    let mut first = 0;
    for &end in &h[OMEGA..] {
        let end = usize::from(end);
        if end > OMEGA || end < first || h[first..end].windows(2).any(|p| p[0] >= p[1]) {
            return false;
        }
        first = end;
    }
    h[first..OMEGA].iter().all(|&b| b == 0)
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

fn public_poly(key: &PublicKey, i: usize, out: &mut Poly) {
    let start = 32 + 320 * i;
    unpack::<10>(&key.as_bytes()[start..start + 320], out);
    for x in out.iter_mut() {
        *x <<= 13; // 1023 · 8192 = q - 1
    }
    ntt(out);
}

fn decode_z(bytes: &[u8], out: &mut Poly) -> bool {
    unpack::<18>(bytes, out);
    for x in out {
        if x.abs_diff(GAMMA1) >= GAMMA1 - BETA {
            return false;
        }
        *x = canonical(Q + GAMMA1 - *x);
    }
    true
}

// Algorithm 30. Consume complete triples in order, discarding values >= q.
#[inline]
fn sample_coefficients(bytes: &[u8], out: &mut Poly, mut len: usize) -> usize {
    for &[a, b, c] in bytes.as_chunks::<3>().0 {
        let value = u32::from_le_bytes([a, b, c & 0x7f, 0]);
        if value < Q {
            out[len] = value;
            len += 1;
            if len == N {
                break;
            }
        }
    }
    len
}

// Algorithm 32. One SHAKE128 rate block holds exactly 56 triples.
fn expand_entry(key: &PublicKey, row: usize, col: usize, out: &mut Poly) {
    let mut reader = Shake128::default()
        .chain(&key.as_bytes()[..32])
        .chain([col as u8, row as u8])
        .finalize_xof();
    let mut block = [0; SHAKE128_RATE];
    let mut len = 0;
    while len < N {
        reader.read(&mut block);
        len = sample_coefficients(&block, out, len);
    }
}

fn sample_pair(
    key: &PublicKey,
    row: usize,
    col: usize,
    streams: &[[u8; ENTRY_PREFIX]; 2],
    pair: &mut [Poly; 2],
) {
    for (lane, poly) in pair.iter_mut().enumerate() {
        if sample_coefficients(&streams[lane], poly, 0) < N {
            // The fixed XOF returned only a prefix. Replay this entry from
            // byte zero, overwriting the partial polynomial in full.
            expand_entry(key, row, col + lane, poly);
        }
    }
}

// Algorithm 29. Draw signs and positions from a single SHAKE256 stream.
fn sample_challenge(commitment: &[u8], out: &mut Poly) {
    out.fill(0);
    let mut reader = Shake256::default().chain(commitment).finalize_xof();
    let mut bytes = [0; 8];
    reader.read(&mut bytes);
    let mut signs = u64::from_le_bytes(bytes);
    for i in N - TAU..N {
        let mut byte = [0];
        let j = loop {
            reader.read(&mut byte);
            if usize::from(byte[0]) <= i {
                break usize::from(byte[0]);
            }
        };
        out[i] = out[j];
        out[j] = if signs & 1 == 0 { 1 } else { Q - 1 };
        signs >>= 1;
    }
}

// Algorithms 36 and 40. Ties round down. At the q - 1 wrap, the high
// part becomes zero and the corrected low part is always negative.
fn use_hint(x: u32, hint: bool) -> u32 {
    let high = (x + GAMMA2 - 1) / (2 * GAMMA2);
    if !hint {
        return high % 44;
    }
    if x > high * (2 * GAMMA2) {
        (high + 1) % 44
    } else {
        (high + 43) % 44
    }
}

fn encode_high_bits(row: &Poly, indices: &[u8]) -> [u8; 192] {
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

// Input in [0, 2q).
#[inline]
fn canonical(x: u32) -> u32 {
    if x >= Q { x - Q } else { x }
}

// R = 2^32. Input < 5q² < Rq. The low word cancels with m q since
// 4_236_238_847 = -q⁻¹ mod R. The sum fits in u64 and is below 2Rq.
#[inline]
fn montgomery(product: u64) -> u32 {
    let m = (product as u32).wrapping_mul(4_236_238_847);
    canonical(((product + u64::from(m) * u64::from(Q)) >> 32) as u32)
}

// Algorithms 41 and 42 use bit-reversed powers of 1753. Store ζᶦ R mod q
// so each butterfly operates on canonical, ordinary residues.
const ROOTS: Poly = {
    let mut table = [0; N];
    let mut power = (1u64 << 32) % (Q as u64);
    let mut i = 0;
    while i < N {
        table[(i as u8).reverse_bits() as usize] = power as u32;
        power = power * 1753 % Q as u64;
        i += 1;
    }
    table
};

fn ntt(poly: &mut Poly) {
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

fn inverse_product(poly: &mut Poly) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_preparation_matches_scalar() {
        for seed in 0..16 {
            let key = crate::keygen_from_seed(&[seed; 32]).public;
            let scalar = key.prepare();
            let paired = key.prepare_paired();
            assert_eq!(paired.matrix, scalar.matrix);
            assert_eq!(paired.t1, scalar.t1);
            assert_eq!(paired.tr, scalar.tr);
        }
    }

    #[test]
    fn paired_short_prefix_replays_only_unfinished_entries() {
        let key = crate::keygen_from_seed(&[7; 32]).public;
        let scalar = key.prepare();
        for short in [[true, false], [false, true], [true, true]] {
            let mut streams = [[0; ENTRY_PREFIX]; 2];
            for lane in 0..2 {
                if short[lane] {
                    // Leave 255 accepted zeros, then reject every remaining
                    // triple. A complete sibling must keep its synthetic zeros.
                    for triple in streams[lane][3 * (N - 1)..].as_chunks_mut::<3>().0 {
                        triple.copy_from_slice(&Q.to_le_bytes()[..3]);
                    }
                }
            }
            let mut pair = [[Q; N]; 2];
            sample_pair(&key, 1, 2, &streams, &mut pair);
            for lane in 0..2 {
                let expected = if short[lane] {
                    scalar.matrix[1][2 + lane]
                } else {
                    [0; N]
                };
                assert_eq!(pair[lane], expected);
            }
        }
    }

    #[test]
    fn transform_matches_negacyclic_schoolbook() {
        let mut seed = 0x53332u32;
        let mut sample = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed % Q
        };
        for i in 0..16 {
            let mut a: Poly = core::array::from_fn(|_| if i == 0 { Q - 1 } else { sample() });
            let mut b: Poly = core::array::from_fn(|_| sample());
            let mut expected = [0i64; N];
            for (j, &x) in a.iter().enumerate() {
                for (k, &y) in b.iter().enumerate() {
                    let product = i64::from(x) * i64::from(y);
                    if j + k < N {
                        expected[j + k] += product;
                    } else {
                        expected[j + k - N] -= product;
                    }
                }
            }
            ntt(&mut a);
            ntt(&mut b);
            for (x, y) in a.iter_mut().zip(b) {
                *x = montgomery(u64::from(*x) * u64::from(y));
            }
            inverse_product(&mut a);
            assert_eq!(a, expected.map(|x| x.rem_euclid(i64::from(Q)) as u32));
        }
    }

    #[test]
    fn hint_rounding_including_ties_and_wrap() {
        let step = i64::from(2 * GAMMA2);
        for x in 0..Q {
            let mut low = i64::from(x) % step;
            if low > i64::from(GAMMA2) {
                low -= step;
            }
            let mut high = (i64::from(x) - low) / step;
            if high == 44 {
                high = 0;
                low -= 1;
            }
            let adjusted = high + if low > 0 { 1 } else { -1 };
            assert_eq!(use_hint(x, false), high as u32);
            assert_eq!(use_hint(x, true), adjusted.rem_euclid(44) as u32);
        }
    }

    #[test]
    fn strict_norm_bound_and_hint_encoding() {
        for packed in [
            0u32,
            78,
            79,
            2 * GAMMA1 - 79,
            2 * GAMMA1 - 78,
            2 * GAMMA1 - 1,
        ] {
            let mut bytes = [0; 576];
            // Set each other field to 2^17, the encoding of zero.
            for bit in (35..576 * 8).step_by(18) {
                bytes[bit / 8] |= 1 << (bit % 8);
            }
            bytes[..3].copy_from_slice(&packed.to_le_bytes()[..3]);
            assert_eq!(
                decode_z(&bytes, &mut [0; N]),
                packed > BETA && packed < 2 * GAMMA1 - BETA
            );
        }
        let mut h = [0u8; 84];
        assert!(canonical_hints(&h));
        h[80..].copy_from_slice(&[1, 2, 2, 2]);
        assert!(canonical_hints(&h)); // index zero, in two different rows
        h[80] = 2;
        assert!(!canonical_hints(&h)); // same two indices, now in one row
        h[..80].copy_from_slice(&core::array::from_fn::<_, 80, _>(|i| i as u8));
        h[80..].fill(80);
        assert!(canonical_hints(&h));
    }
}
