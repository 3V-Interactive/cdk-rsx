//! Experimental four-independent-ladder X25519 using existing Wasm SIMD128.
//!
//! Fixed schedule for the complete clamped 255-bit scalar; secret bits select
//! only per-lane masks. The final three zero bits use pure doublings. Every
//! multiplication uses exact unsigned 32x32 -> 64 products, with the serial32
//! radix25.5 carry schedule. No Edwards point validation is used for u inputs.
//! See the parent crate's X25519-SIMD128-SOURCE.json and research receipt.

mod field;
use field::{a24_into, add_into, mul_into, square_into, sub_into};

use crate::backend::serial::wasm_simd128::{
    field::Fe,
    lanes::{pack, V},
};
use crate::field::FieldElement;
use core::sync::atomic::{compiler_fence, Ordering};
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

// Eight fixed-address words contain all adjacent-bit swap transitions for four
// clamped scalars. This is secret storage, so construction and updates happen
// inside its guard; every complete vector is erased on exit, like SecretFields.
struct ScalarTransitions([V; 8]);

impl ScalarTransitions {
    fn prepare(&mut self, scalar: &[[u8; 32]; 4]) {
        for word in 0..8 {
            self.0[word] = pack(core::array::from_fn(|lane| {
                u32::from_le_bytes([
                    scalar[lane][4 * word],
                    scalar[lane][4 * word + 1],
                    scalar[lane][4 * word + 2],
                    scalar[lane][4 * word + 3],
                ])
            }));
        }
        // Ascending order reads the next original word before changing it.
        for word in 0..7 {
            self.0[word] = adjacent_bits(self.0[word], self.0[word + 1]);
        }
        self.0[7] = adjacent_bits(self.0[7], pack([0; 4]));
    }
}

impl Drop for ScalarTransitions {
    fn drop(&mut self) {
        for word in &mut self.0 {
            // SAFETY: word is an exclusively borrowed, aligned live vector.
            unsafe { core::ptr::write_volatile(word, pack([0; 4])) };
        }
        compiler_fence(Ordering::SeqCst);
    }
}

#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn adjacent_bits(current: V, next: V) -> V {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        v128_xor(current, v128_or(u32x4_shr(current, 1), u32x4_shl(next, 31)))
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| current[i] ^ ((current[i] >> 1) | (next[i] << 31)))
    }
}

#[inline]
#[cfg_attr(
    any(target_arch = "wasm32", target_arch = "wasm64"),
    target_feature(enable = "simd128")
)]
fn bit_mask(word: V, bit: u32) -> V {
    // The public bit position is in 0..32. Move that bit to the sign position,
    // then extend it to a complete lane: exactly zero or u32::MAX.
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    {
        i32x4_shr(u32x4_shl(word, 31 - bit), 31)
    }
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    {
        core::array::from_fn(|i| (((word[i] << (31 - bit)) as i32) >> 31) as u32)
    }
}

// Fixed public exponents, alternating caller-owned output and one guarded
// temporary. Even powers require only one final field copy, never one per
// square. Inputs/output are distinct borrows; all temporary state is erased.
#[inline]
fn square_n_into<const N: usize>(out: &mut Fe, input: &Fe) {
    debug_assert!(N > 0);
    square_into(out, input);
    let mut temporary = SecretFields([Fe::zero()]);
    for _ in 0..(N - 1) / 2 {
        square_into(&mut temporary.0[0], out);
        square_into(out, &temporary.0[0]);
    }
    if N % 2 == 0 {
        square_into(&mut temporary.0[0], out);
        *out = temporary.0[0];
    }
}

fn invert_into(out: &mut Fe, x: &Fe) {
    // The same Dalek p-2 addition chain:254 squares and11 multiplies.
    // Selected X-only kernels retain the closed R bound after every result.
    // All exponents are positive, so inversion of zero remains zero.
    let mut t = SecretFields([Fe::zero(); 11]);
    let [t0, t1, t2, t3, t4, t5, t6, t7, t8, t9, w] = &mut t.0;
    square_into(t0, x);
    square_n_into::<2>(t1, t0);
    mul_into(t2, x, t1);
    mul_into(t3, t0, t2);
    square_into(w, t3);
    mul_into(t4, t2, w);
    square_n_into::<5>(w, t4);
    mul_into(t5, w, t4);
    square_n_into::<10>(w, t5);
    mul_into(t6, w, t5);
    square_n_into::<20>(w, t6);
    mul_into(t7, w, t6);
    square_n_into::<10>(w, t7);
    mul_into(t8, w, t5);
    square_n_into::<50>(w, t8);
    mul_into(t9, w, t8);
    square_n_into::<100>(w, t9);
    mul_into(t7, w, t9);
    square_n_into::<50>(w, t7);
    mul_into(t6, w, t8);
    square_n_into::<5>(w, t6);
    mul_into(out, w, t3);
}

// The caller constructs guarded output storage before entering the ladder.
// Write it before local guards drop, avoiding an aggregate return staging area.
fn ladder(scalar: &mut [[u8; 32]; 4], public: [[u8; 32]; 4], output: &mut [Fe; 2]) {
    for bytes in scalar.iter_mut() {
        bytes[0] &= 248;
        bytes[31] &= 127;
        bytes[31] |= 64;
    }
    let mut transitions = ScalarTransitions([pack([0; 4]); 8]);
    transitions.prepare(scalar);
    let u = public.map(|p| FieldElement::from_bytes(&p));
    let mut q = SecretFields([
        Fe::from_fields(u.each_ref()),
        Fe::from_fields(u.each_ref()),
        Fe::one(),
        Fe::one(),
        Fe::zero(),
    ]);
    let mut t = SecretFields([Fe::zero(); 9]);
    let [u, x2, z2, x3, z3] = &mut q.0;
    let [a, aa, b, bb, e, c, d, da, cb] = &mut t.0;
    // Bit254 is forced to one. The initialization above is exactly the old
    // state after its known swap: (x2,z2)=(u,1), (x3,z3)=(1,0). Thus C=D=1,
    // so DA=A and CB=B as field values. Normalize A with the existing bounded
    // subtraction (A<=2R, zero<=R) instead of multiplying A and B by one.
    // This preserves the companion coordinates themselves, even for u=0;
    // no projective rescaling or exceptional-input assumption is used.
    add_into(a, x2, z2);
    square_into(aa, a);
    sub_into(b, x2, z2);
    square_into(bb, b);
    sub_into(e, aa, bb);
    sub_into(c, a, &Fe::zero());
    add_into(d, c, b);
    square_into(x3, d);
    sub_into(d, c, b);
    square_into(da, d);
    mul_into(z3, u, da);
    mul_into(x2, aa, bb);
    a24_into(d, e);
    add_into(a, aa, d);
    mul_into(z2, e, a);
    for bit in (3usize..254).rev() {
        // Transition bit i equals k[i] XOR k[i+1], exactly the former
        // current XOR previous. The word address and shift are public.
        let m = bit_mask(transitions.0[bit / 32], (bit & 31) as u32);
        swap(x2, x3, m);
        swap(z2, z3, m);
        add_into(a, x2, z2);
        square_into(aa, a);
        sub_into(b, x2, z2);
        square_into(bb, b);
        sub_into(e, aa, bb);
        add_into(c, x3, z3);
        sub_into(d, x3, z3);
        mul_into(da, d, a);
        mul_into(cb, c, b);
        // A/B/C/D are dead after DA/CB; reuse their guarded slots, never create
        // an unguarded named field-result buffer or alias an input/output borrow.
        add_into(a, da, cb);
        square_into(x3, a);
        sub_into(b, da, cb);
        square_into(c, b);
        mul_into(z3, u, c);
        mul_into(x2, aa, bb);
        a24_into(d, e);
        add_into(a, aa, d);
        mul_into(z2, e, a);
    }
    // k[2]=0, so transition bit2 is k[2] XOR k[3] = k[3].
    let m = bit_mask(transitions.0[0], 2);
    swap(x2, x3, m);
    swap(z2, z3, m);
    // Clamping fixes bits2..0 to zero. The swap above is exactly the swap
    // current=0 would perform at bit2. With previous=0 thereafter, no later
    // swap changes x2/z2, whose doubling half never reads x3/z3 or C/D/DA/CB.
    // Omit those companion calculations, including for degenerate u inputs;
    // this uses the same field operations and does not assume a curve subgroup.
    for _ in 0..3 {
        add_into(a, x2, z2);
        square_into(aa, a);
        sub_into(b, x2, z2);
        square_into(bb, b);
        sub_into(e, aa, bb);
        mul_into(x2, aa, bb);
        a24_into(d, e);
        add_into(a, aa, d);
        mul_into(z2, e, a);
    }
    // Copy vectors directly: aggregate Fe Copy can introduce an unguarded
    // compiler staging buffer even though the destination is caller-guarded.
    for i in 0..10 {
        output[0].0[i] = x2.0[i];
        output[1].0[i] = z2.0[i];
    }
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
            if i < len {
                scalar(i)
            } else {
                [0u8; 32]
            }
        }));
        let u = core::array::from_fn(|lane| {
            let i = group * 4 + lane;
            if i < len {
                public[i]
            } else {
                [9u8; 32]
            }
        });
        let mut projective = SecretFields([Fe::zero(); 2]);
        ladder(&mut k, u, &mut projective.0);
        match inversion {
            Inversion::PerFour => {
                let mut zi = SecretFields([Fe::zero()]);
                invert_into(&mut zi.0[0], &projective.0[1]);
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
        let mut inverse = Fe::zero();
        invert_into(&mut inverse, &f);
        let inv = inverse.fields();
        let mut scaled = Fe::zero();
        a24_into(&mut scaled, &f);
        let scaled = scaled.fields();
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
