//! Experimental public-data-only verification, FIPS 204 Algorithms 3 and 8.
//! All paths use the same arithmetic and acceptance rules.
use crate::{MAX_CONTEXT_BYTES, PublicKey, Signature};
use cdk_rsx_crypto_hash::keccak::shake128x2_fixed;
use sha3::{
    Shake128,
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
const SHAKE256_RATE: usize = 136;
const ENTRY_PREFIX: usize = 5 * SHAKE128_RATE;
type Poly = [u32; N];
type EncodedPublicKey = [u8; crate::PUBLIC_KEY_BYTES];

pub(crate) mod workspace;

core::cfg_select! {
    all(
        feature = "simd128-ntt",
        target_family = "wasm",
        target_feature = "simd128"
    ) => {
        mod simd128;
        mod pair;
        use cdk_rsx_crypto_hash::keccak::Shake256;
        fn squeeze(hash: Shake256) -> impl FnMut(&mut [u8]) {
            let mut reader = hash.finalize();
            move |bytes| reader.squeeze(bytes)
        }
        use simd128::{decode_z, encode_high_bits, inverse_product, ntt, sample_prefix, unpack_t1};
        #[cfg(test)]
        mod scalar;
    }
    _ => {
        mod scalar;
        use sha3::Shake256;
        fn squeeze(hash: Shake256) -> impl FnMut(&mut [u8]) {
            let mut reader = hash.finalize_xof();
            move |bytes| reader.read(bytes)
        }
        use scalar::{decode_z, encode_high_bits, inverse_product, ntt, sample_prefix, unpack_t1};
    }
}

/// Caller-owned verification workspace. Public data only. Reusable immediately
/// after either acceptance or rejection. No input references are retained.
#[repr(C)]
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
#[repr(C)]
pub struct PreparedPublicKey {
    matrix: [[Poly; L]; K],
    t1: [Poly; K],
    tr: [u8; 64],
}

fn paired_expansion<'a>(
    public: &'a EncodedPublicKey,
    streams: &'a mut [[u8; ENTRY_PREFIX]; 2],
) -> impl FnMut(usize, &mut [Poly; L]) + 'a {
    const { assert!(L.is_multiple_of(2)) };
    let mut inputs = [[0; 34]; 2];
    for input in &mut inputs {
        input[..32].copy_from_slice(&public[..32]);
    }
    move |i, row| {
        for (j, pair) in row.as_chunks_mut::<2>().0.iter_mut().enumerate() {
            let col = 2 * j;
            for (lane, input) in inputs.iter_mut().enumerate() {
                input[32] = (col + lane) as u8;
                input[33] = i as u8;
            }
            shake128x2_fixed(inputs.each_ref(), streams);
            for (lane, poly) in pair.iter_mut().enumerate() {
                sample_entry(public, i, col + lane, &streams[lane], poly);
            }
        }
    }
}

impl PublicKey {
    /// Expand all 16 matrix entries and transform the four public polynomials.
    #[must_use]
    pub fn prepare(&self) -> PreparedPublicKey {
        self.prepare_with(|i, row| {
            for (j, poly) in row.iter_mut().enumerate() {
                expand_entry(self.as_bytes(), i, j, poly);
            }
        })
    }

    /// Prepare the same public key using paired SHAKE128 for adjacent columns.
    /// Each lane uses five rate blocks, with scalar expansion for a short lane.
    #[must_use]
    pub fn prepare_paired(&self) -> PreparedPublicKey {
        let mut streams = [[0; ENTRY_PREFIX]; 2];
        self.prepare_with(paired_expansion(self.as_bytes(), &mut streams))
    }

    fn prepare_with(&self, expand_row: impl FnMut(usize, &mut [Poly; L])) -> PreparedPublicKey {
        let mut prepared = PreparedPublicKey {
            matrix: [[[0; N]; L]; K],
            t1: [[0; N]; K],
            tr: hash_key(self.as_bytes()),
        };
        prepared.expand_rows(self.as_bytes(), expand_row);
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
    fn expand_rows(
        &mut self,
        public: &EncodedPublicKey,
        mut expand_row: impl FnMut(usize, &mut [Poly; L]),
    ) {
        for (i, row) in self.matrix.iter_mut().enumerate() {
            public_poly(public, i, &mut self.t1[i], ntt);
            expand_row(i, row);
        }
    }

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
    Workspace(&'a PreparedPublicKey),
}

fn hash_key(key: &EncodedPublicKey) -> [u8; 64] {
    let mut tr = [0; 64];
    sha3::Shake256::default()
        .chain(key)
        .finalize_xof_into(&mut tr);
    tr
}

// Only the SIMD workspace path defers reducing the response and
// challenge polynomials. Matrix entries and public polynomials stay canonical.
fn verification_transform(out: &mut Poly, _key: &Material) {
    #[cfg(all(
        feature = "simd128-ntt",
        target_family = "wasm",
        target_feature = "simd128"
    ))]
    if matches!(_key, Material::Workspace(_)) {
        return simd128::forward::<true>(out);
    }
    ntt(out);
}

// Each path checks the complete encoding and the strict response bound
// before using the response in an equation.
fn decode_response<'a>(
    signature: &'a [u8],
    context: &[u8],
    z: &mut [Poly; L],
    mut transform: impl FnMut(&mut Poly),
) -> Option<(&'a [u8; 32], &'a [u8])> {
    let sig: &Signature = signature.try_into().ok()?;
    let (commitment, body) = sig.split_first_chunk::<32>().unwrap();
    let (encoded_z, hints) = body.split_at(576 * L);
    if context.len() > MAX_CONTEXT_BYTES || !canonical_hints(hints) {
        return None;
    }
    for (out, bytes) in z.iter_mut().zip(encoded_z.as_chunks::<576>().0) {
        if !decode_z(bytes, out) {
            return None;
        }
        transform(out);
    }
    Some((commitment, hints))
}

// Keep the streaming and single-block hash states out of the caller's
// row-product frame, including when two messages have different lengths.
#[inline(never)]
fn short_representative(tr: &[u8; 64], context: &[u8], message: &[u8], mu: &mut [u8; 64]) {
    let mut hash = Shake256::default();
    hash.update(tr);
    hash.update(&[0, context.len() as u8]);
    hash.update(context);
    hash.update(message);
    squeeze(hash)(mu);
}

#[inline(never)]
fn long_representative(tr: &[u8; 64], context: &[u8], message: &[u8], mu: &mut [u8; 64]) {
    sha3::Shake256::default()
        .chain(tr)
        .chain([0, context.len() as u8])
        .chain(context)
        .chain(message)
        .finalize_xof_into(mu);
}

fn representative(tr: &[u8; 64], context: &[u8], message: &[u8]) -> [u8; 64] {
    let mut mu = [0; 64];
    if context.len() + message.len() < SHAKE256_RATE - tr.len() - 2 {
        short_representative(tr, context, message, &mut mu);
    } else {
        long_representative(tr, context, message, &mut mu);
    }
    mu
}

fn verify(
    key: Material<'_>,
    message: &[u8],
    context: &[u8],
    signature: &[u8],
    scratch: &mut VerificationScratch,
) -> bool {
    let VerificationScratch { z, c, .. } = scratch;
    let Some((commitment, hints)) = decode_response(signature, context, z, |out| {
        verification_transform(out, &key)
    }) else {
        return false;
    };
    let tr = match key {
        Material::Stream(pk) => hash_key(pk.as_bytes()),
        Material::Prepared(pk) | Material::Workspace(pk) => pk.tr,
    };
    let mu = representative(&tr, context, message);
    sample_challenge(commitment, c);
    verification_transform(c, &key);
    check_equation(key, &mu, commitment, hints, scratch)
}

#[inline(never)]
fn check_equation(
    key: Material<'_>,
    mu: &[u8; 64],
    commitment: &[u8],
    hints: &[u8],
    scratch: &mut VerificationScratch,
) -> bool {
    let VerificationScratch {
        z,
        c,
        poly,
        products,
    } = scratch;
    let mut challenge = Shake256::default();
    challenge.update(mu);
    let mut first = 0;
    for i in 0..K {
        row_product(&key, i, z, c, products, poly);
        inverse_product(poly);
        let end = usize::from(hints[OMEGA + i]);
        challenge.update(&encode_high_bits(poly, &hints[first..end]));
        first = end;
    }
    let mut computed = [0; 32];
    squeeze(challenge)(&mut computed);
    computed == commitment
}

fn row_product(
    key: &Material<'_>,
    i: usize,
    z: &[Poly; L],
    c: &Poly,
    products: &mut [u64; N],
    poly: &mut Poly,
) {
    #[cfg(all(
        feature = "simd128-ntt",
        target_family = "wasm",
        target_feature = "simd128"
    ))]
    if let Material::Prepared(pk) | Material::Workspace(pk) = key {
        simd128::row_product(&pk.matrix[i], &pk.t1[i], z, c, poly);
        return;
    }
    // Compute one row of A z - c t1 · 2^13. Add q² so the accumulator
    // stays unsigned. Each operand is canonical and the sum is < 5q².
    let t1 = match key {
        Material::Stream(pk) => {
            public_poly(pk.as_bytes(), i, poly, ntt);
            &*poly
        }
        Material::Prepared(pk) | Material::Workspace(pk) => &pk.t1[i],
    };
    for n in 0..N {
        products[n] = u64::from(Q).pow(2) - u64::from(c[n]) * u64::from(t1[n]);
    }
    for (j, zj) in z.iter().enumerate() {
        let a = match key {
            Material::Stream(pk) => {
                expand_entry(pk.as_bytes(), i, j, poly);
                &*poly
            }
            Material::Prepared(pk) | Material::Workspace(pk) => &pk.matrix[i][j],
        };
        for n in 0..N {
            products[n] += u64::from(a[n]) * u64::from(zj[n]);
        }
    }
    for n in 0..N {
        poly[n] = montgomery(products[n]);
    }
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

fn public_poly(
    key: &EncodedPublicKey,
    i: usize,
    out: &mut Poly,
    transform: impl FnOnce(&mut Poly),
) {
    unpack_t1(&key[32..].as_chunks::<320>().0[i], out);
    transform(out);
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
fn expand_entry(key: &EncodedPublicKey, row: usize, col: usize, out: &mut Poly) {
    let mut reader = Shake128::default()
        .chain(&key[..32])
        .chain([col as u8, row as u8])
        .finalize_xof();
    let mut block = [0; SHAKE128_RATE];
    let mut len = 0;
    while len < N {
        reader.read(&mut block);
        len = sample_coefficients(&block, out, len);
    }
}

fn sample_entry(
    key: &EncodedPublicKey,
    row: usize,
    col: usize,
    stream: &[u8; ENTRY_PREFIX],
    poly: &mut Poly,
) {
    if sample_prefix(stream, poly) < N {
        // The fixed XOF returned only a prefix. Replay this entry from
        // byte zero, overwriting the partial polynomial in full.
        expand_entry(key, row, col, poly);
    }
}

// Algorithm 29. Draw signs and positions from a single SHAKE256 stream.
#[inline(never)]
fn sample_challenge(commitment: &[u8], out: &mut Poly) {
    let mut hash = Shake256::default();
    hash.update(commitment);
    draw_challenge(squeeze(hash), out);
}

fn draw_challenge(mut read: impl FnMut(&mut [u8]), out: &mut Poly) {
    let mut block = [0; SHAKE256_RATE];
    read(&mut block);
    draw_from_block(&mut block, out, |block| {
        read(block);
        true
    });
}

// A paired prefix has no reader. If it runs out, the caller must replay
// just this lane with a continuing XOF, from the original commitment.
fn draw_from_block(
    block: &mut [u8; SHAKE256_RATE],
    out: &mut Poly,
    mut refill: impl FnMut(&mut [u8]) -> bool,
) -> bool {
    out.fill(0);
    let mut signs = u64::from_le_bytes(block[..8].try_into().unwrap());
    let mut pos = 8;
    for i in N - TAU..N {
        let j = loop {
            if pos == block.len() {
                if !refill(block) {
                    return false;
                }
                pos = 0;
            }
            let candidate = usize::from(block[pos]);
            pos += 1;
            if candidate <= i {
                break candidate;
            }
        };
        out[i] = out[j];
        out[j] = if signs & 1 == 0 { 1 } else { Q - 1 };
        signs >>= 1;
    }
    true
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

// Bit-reversed powers of 1753, with the backend's choice of initial scale.
const fn roots(mut power: u64) -> Poly {
    let mut table = [0; N];
    let mut i = 0;
    while i < N {
        table[(i as u8).reverse_bits() as usize] = power as u32;
        power = power * 1753 % Q as u64;
        i += 1;
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenge_continues_after_full_blocks_of_rejections() {
        let mut reads = 0;
        let mut out = [Q; N];
        draw_challenge(
            |block| {
                block.fill(0xff);
                match reads {
                    0 => block[..8].fill(0xaa),
                    1 => (),
                    2 => {
                        for (i, byte) in block.iter_mut().take(TAU).enumerate() {
                            *byte = (N - TAU + i) as u8;
                        }
                    }
                    _ => panic!("unexpected refill"),
                }
                reads += 1;
            },
            &mut out,
        );
        assert_eq!(reads, 3);
        assert_eq!(out[..N - TAU], [0; N - TAU]);
        for (i, &x) in out[N - TAU..].iter().enumerate() {
            assert_eq!(x, if i % 2 == 0 { 1 } else { Q - 1 });
        }
    }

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
            for (lane, poly) in pair.iter_mut().enumerate() {
                sample_entry(key.as_bytes(), 1, 2 + lane, &streams[lane], poly);
            }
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
