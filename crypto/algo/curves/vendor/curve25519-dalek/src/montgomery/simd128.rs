//! Experimental four-independent-ladder X25519 using existing Wasm SIMD128.
//!
//! Fixed 255 iterations; the four scalar bits select only per-lane masks. Every
//! multiplication uses exact unsigned 32x32 -> 64 products, with the serial32
//! radix25.5 carry schedule. No Edwards point validation is used for u inputs.
//! See the parent crate's X25519-SIMD128-SOURCE.json and research receipt.

use crate::backend::serial::wasm_simd128::{
    field::{Fe, reduce},
    lanes::{V, pack, product},
};
use crate::field::FieldElement;
use core::sync::atomic::{Ordering, compiler_fence};
use subtle::ConstantTimeEq;
use zeroize::{Zeroize, Zeroizing};

#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;

/// No output or scratch is changed when slice lengths are inconsistent.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bounds;

/// Final inversion strategy. Both compute each ordinary X25519 output.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Inversion {
    /// One fixed vector exponentiation for each group of four ladders.
    PerFour,
    /// One scalar field inverse for all groups, with vector prefix products.
    Global,
}

/// Required caller-owned rows: no heap workspace for per-four inversion.
pub const fn scratch_len(records: usize, inversion: Inversion) -> usize {
    match inversion {
        Inversion::PerFour => 0,
        Inversion::Global => records.div_ceil(4),
    }
}

/// One group of four secret-derived projective coordinates and prefix products.
/// Caller owns storage; initialize once or construct inside a fresh-call body.
/// Does not implement Copy, Clone or Debug. It is cleared on return and drop.
pub struct Scratch {
    x: Fe,
    z: Fe,
    prefix: Fe,
    zero_mask: [u32; 4],
}

impl Default for Scratch {
    fn default() -> Self {
        Self {
            x: Fe::zero(),
            z: Fe::zero(),
            prefix: Fe::zero(),
            zero_mask: [0; 4],
        }
    }
}

impl Scratch {
    fn clear(&mut self) {
        erase(core::slice::from_mut(&mut self.x));
        erase(core::slice::from_mut(&mut self.z));
        erase(core::slice::from_mut(&mut self.prefix));
        self.zero_mask.zeroize();
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        self.clear();
    }
}

// Write each complete vector, rather than synthesizing sixteen byte stores.
// Fields contain only ten integer vectors, so these are valid zero field limbs
// with no casts, padding reads or generic invalid-value assumptions.
fn erase(fields: &mut [Fe]) {
    for field in fields {
        for limb in &mut field.0 {
            // SAFETY: limb is an exclusively borrowed, aligned live vector.
            unsafe { core::ptr::write_volatile(limb, pack([0; 4])) };
        }
    }
    compiler_fence(Ordering::SeqCst);
}

struct SecretFields<const N: usize>([Fe; N]);
impl<const N: usize> Drop for SecretFields<N> {
    fn drop(&mut self) {
        erase(&mut self.0);
    }
}

#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn select(a: V, b: V, mask: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        v128_bitselect(b, a, mask)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| (a[i] & !mask[i]) | (b[i] & mask[i]))
    }
}

#[inline]
fn assign(a: &Fe, b: &Fe, mask: V) -> Fe {
    Fe(core::array::from_fn(|i| select(a.0[i], b.0[i], mask)))
}

#[inline]
fn swap(a: &mut Fe, b: &mut Fe, mask: V) {
    for i in 0..10 {
        let old = a.0[i];
        a.0[i] = select(old, b.0[i], mask);
        b.0[i] = select(b.0[i], old, mask);
    }
}

#[inline]
fn mask(bits: [u8; 4]) -> V {
    pack(bits.map(|b| 0u32.wrapping_sub(b as u32)))
}

#[inline]
fn mul_a24(a: &Fe) -> Fe {
    // A reduced limb (<2^27) times 121665 exceeds u32. In particular, never use
    // lanes::scale here: it intentionally returns only the low32 product.
    let c = pack([121665; 4]);
    reduce(core::array::from_fn(|i| product(a.0[i], c)))
}

#[inline]
fn square_n(mut x: Fe, n: usize) -> Fe {
    for _ in 0..n {
        x = x.square();
    }
    x
}

fn invert(x: &Fe) -> Fe {
    // Exactly Dalek field.rs pow22501 + invert, with four independent lanes.
    // The exponent is p-2, so zero maps to zero without a conditional branch.
    let mut t = SecretFields([Fe::zero(); 10]);
    t.0[0] = x.square();
    t.0[1] = t.0[0].square().square();
    t.0[2] = x.mul(&t.0[1]);
    t.0[3] = t.0[0].mul(&t.0[2]);
    t.0[4] = t.0[2].mul(&t.0[3].square());
    t.0[5] = square_n(t.0[4], 5).mul(&t.0[4]);
    t.0[6] = square_n(t.0[5], 10).mul(&t.0[5]);
    t.0[7] = square_n(t.0[6], 20).mul(&t.0[6]);
    t.0[8] = square_n(t.0[7], 10).mul(&t.0[5]);
    t.0[9] = square_n(t.0[8], 50).mul(&t.0[8]);
    t.0[7] = square_n(t.0[9], 100).mul(&t.0[9]);
    t.0[8] = square_n(t.0[7], 50).mul(&t.0[8]);
    square_n(t.0[8], 5).mul(&t.0[3])
}

fn ladder(scalar: &mut [[u8; 32]; 4], public: [[u8; 32]; 4]) -> (Fe, Fe) {
    for bytes in scalar.iter_mut() {
        bytes[0] &= 248;
        bytes[31] &= 127;
        bytes[31] |= 64;
    }
    // FieldElement's RFC7748 codec ignores bit255 and accepts p..p+18. No
    // canonical-coordinate, curve-membership, sign or subgroup check belongs
    // here. Raw peer bytes are public, including coordinates on the twist.
    let u = public.map(|p| FieldElement::from_bytes(&p));
    let mut q = SecretFields([
        Fe::from_fields([&u[0], &u[1], &u[2], &u[3]]),
        Fe::one(),
        Fe::zero(),
        Fe::from_fields([&u[0], &u[1], &u[2], &u[3]]),
        Fe::one(),
    ]);
    let mut previous = [0u8; 4];
    let mut t = SecretFields([Fe::zero(); 9]);
    for bit in (0..255).rev() {
        let current = core::array::from_fn(|lane| (scalar[lane][bit / 8] >> (bit & 7)) & 1);
        let m = mask(core::array::from_fn(|lane| current[lane] ^ previous[lane]));
        let [_, x2, z2, x3, z3] = &mut q.0;
        swap(x2, x3, m);
        swap(z2, z3, m);
        previous = current;
        t.0[0] = q.0[1].add(&q.0[2]); // A
        t.0[1] = t.0[0].square(); // AA
        t.0[2] = q.0[1].sub(&q.0[2]); // B
        t.0[3] = t.0[2].square(); // BB
        t.0[4] = t.0[1].sub(&t.0[3]); // E
        t.0[5] = q.0[3].add(&q.0[4]); // C
        t.0[6] = q.0[3].sub(&q.0[4]); // D
        t.0[7] = t.0[6].mul(&t.0[0]); // DA
        t.0[8] = t.0[5].mul(&t.0[2]); // CB
        q.0[3] = t.0[7].add(&t.0[8]).square();
        q.0[4] = q.0[0].mul(&t.0[7].sub(&t.0[8]).square());
        q.0[1] = t.0[1].mul(&t.0[3]);
        q.0[2] = t.0[4].mul(&t.0[1].add(&mul_a24(&t.0[4])));
    }
    let m = mask(previous);
    let [_, x2, z2, x3, z3] = &mut q.0;
    swap(x2, x3, m);
    swap(z2, z3, m);
    previous.zeroize();
    (q.0[1], q.0[2])
}

fn output(group: usize, x: &Fe, z_inverse: &Fe, output: &mut [[u8; 32]], valid: &mut [bool]) {
    let mut affine = x.mul(z_inverse).fields();
    for (lane, coordinate) in affine.iter_mut().enumerate() {
        let i = group * 4 + lane;
        // Only the public cohort length controls the tail branch. All four
        // ladders and the complete inversion were computed, even in a tail.
        if i < output.len() {
            output[i] = coordinate.as_bytes();
            valid[i] = !bool::from(output[i].ct_eq(&[0u8; 32]));
        }
        coordinate.zeroize();
    }
}

fn run(
    len: usize,
    scalar: impl Fn(usize) -> [u8; 32],
    public: &[[u8; 32]],
    output_bytes: &mut [[u8; 32]],
    valid: &mut [bool],
    scratch: &mut [Scratch],
    inversion: Inversion,
) -> Result<(), Bounds> {
    if public.len() != len
        || output_bytes.len() != len
        || valid.len() != len
        || scratch.len() != scratch_len(len, inversion)
    {
        return Err(Bounds);
    }
    let mut accumulator = SecretFields([Fe::one()]);
    for group in 0..len.div_ceil(4) {
        let mut k = Zeroizing::new(core::array::from_fn(|lane| {
            let i = group * 4 + lane;
            if i < len { scalar(i) } else { [0u8; 32] }
        }));
        let u = core::array::from_fn(|lane| {
            let i = group * 4 + lane;
            if i < len { public[i] } else { [9u8; 32] }
        });
        let projective = SecretFields({
            let (x, z) = ladder(&mut k, u);
            [x, z]
        });
        match inversion {
            Inversion::PerFour => {
                let zi = SecretFields([invert(&projective.0[1])]);
                output(group, &projective.0[0], &zi.0[0], output_bytes, valid);
            }
            Inversion::Global => {
                let row = &mut scratch[group];
                row.x = projective.0[0];
                row.z = projective.0[1];
                let mut z_fields = row.z.fields();
                row.zero_mask = z_fields
                    .each_ref()
                    .map(|z| 0u32.wrapping_sub(z.is_zero().unwrap_u8() as u32));
                z_fields.zeroize();
                row.z = assign(&row.z, &Fe::one(), pack(row.zero_mask));
                row.prefix = accumulator.0[0];
                accumulator.0[0] = accumulator.0[0].mul(&row.z);
            }
        }
    }
    if inversion == Inversion::Global && !scratch.is_empty() {
        // Four nonzero lane products -> one scalar inverse. No branch skips
        // zero denominators; each was replaced by one using a constant-time
        // field-zero mask above. This step is fixed-size for every cohort.
        let mut products = accumulator.0[0].fields();
        let mut prefix = [FieldElement::ONE; 4];
        let mut acc = FieldElement::ONE;
        for i in 0..4 {
            prefix[i] = acc;
            acc = &acc * &products[i];
        }
        acc = acc.invert();
        for i in (0..4).rev() {
            let next = &acc * &products[i];
            products[i] = &acc * &prefix[i];
            acc = next;
        }
        accumulator.0[0] = Fe::from_fields(products.each_ref());
        products.zeroize();
        prefix.zeroize();
        acc.zeroize();
        for (group, row) in scratch.iter_mut().enumerate().rev() {
            let zi = SecretFields([assign(
                &accumulator.0[0].mul(&row.prefix),
                &Fe::zero(),
                pack(row.zero_mask),
            )]);
            accumulator.0[0] = accumulator.0[0].mul(&row.z);
            output(group, &row.x, &zi.0[0], output_bytes, valid);
            row.clear();
        }
    }
    Ok(())
}

/// Independent raw private scalars and peer encodings. Output validity is
/// per-record: false means the ordinary X25519 output is exactly zero. All
/// records are computed; no result caching, aggregate equation or early exit.
pub fn agree_independent(
    private: &[[u8; 32]],
    public: &[[u8; 32]],
    output: &mut [[u8; 32]],
    valid: &mut [bool],
    scratch: &mut [Scratch],
    inversion: Inversion,
) -> Result<(), Bounds> {
    run(
        private.len(),
        |i| private[i],
        public,
        output,
        valid,
        scratch,
        inversion,
    )
}

/// One raw local private scalar, many independent incoming peer encodings.
/// Clamping is still performed during this call, never in an earlier context.
pub fn agree_one_local(
    private: &[u8; 32],
    public: &[[u8; 32]],
    output: &mut [[u8; 32]],
    valid: &mut [bool],
    scratch: &mut [Scratch],
    inversion: Inversion,
) -> Result<(), Bounds> {
    run(
        public.len(),
        |_| *private,
        public,
        output,
        valid,
        scratch,
        inversion,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_inverse_and_a24_match_scalar() {
        let x = [0u8, 1, 19, 255].map(|b| FieldElement::from_bytes(&[b; 32]));
        let f = Fe::from_fields(x.each_ref());
        let inv = invert(&f).fields();
        let scaled = mul_a24(&f).fields();
        let c = FieldElement::from_bytes(&{
            let mut b = [0; 32];
            b[..4].copy_from_slice(&121665u32.to_le_bytes());
            b
        });
        for i in 0..4 {
            assert_eq!(inv[i].as_bytes(), x[i].invert().as_bytes());
            assert_eq!(scaled[i].as_bytes(), (&x[i] * &c).as_bytes());
        }
    }
}
