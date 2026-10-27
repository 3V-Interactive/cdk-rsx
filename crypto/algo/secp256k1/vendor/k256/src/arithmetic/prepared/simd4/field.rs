// SPDX-License-Identifier: Apache-2.0 OR MIT
//! Public four-lane radix-26 field arithmetic. The interleaved multiplication
//! carry schedule is mechanically widened from pinned RustCrypto k256 0.13.4
//! field_10x26.rs. Adjacent-pair Karatsuba reconstructs the exact convolution;
//! no unrestricted coefficient is folded early.
use super::lanes::{Wide, Word};

/// Four independent public secp256k1 field elements in ten limb vectors.
///
/// This is variable-time verification scratch, never secret-key arithmetic.
/// Addition sums magnitudes, negate(m) requires actual magnitude <=m, and
/// multiplication/squaring require each input magnitude <=8. Their output
/// magnitude is one. Normalization follows the same bounds as k256 10x26.
#[derive(Clone, Copy)]
pub struct PublicField4(pub(super) [Word; 10]);

impl PublicField4 {
    /// Whether this artifact uses existing Wasm SIMD128 intrinsics.
    pub const fn uses_wasm_simd128() -> bool {
        cfg!(all(target_family = "wasm", target_feature = "simd128"))
    }
    /// Four zero lanes.
    pub fn zero() -> Self {
        Self([Word::splat(0); 10])
    }
    /// Four multiplicative identity lanes.
    pub fn one() -> Self {
        let mut v = Self::zero();
        v.0[0] = Word::splat(1);
        v
    }
    /// Decode four canonical field encodings. Reject every value >=p.
    pub fn from_canonical_bytes(values: &[[u8; 32]; 4]) -> Option<Self> {
        const P: [u8; 32] = [
            255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
            255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 254, 255, 255, 252, 47,
        ];
        if values.iter().any(|v| v >= &P) {
            return None;
        }
        Some(Self::from_bytes_unchecked(values))
    }
    pub(super) fn from_bytes_unchecked(values: &[[u8; 32]; 4]) -> Self {
        let limbs = values.map(|v| PublicField1::from_bytes(&v));
        Self(core::array::from_fn(|i| {
            Word::from(core::array::from_fn(|lane| limbs[lane].0[i]))
        }))
    }
    /// Pack four opaque public field lanes, preserving their magnitudes.
    pub fn from_lanes(values: &[PublicField1; 4]) -> Self {
        Self(core::array::from_fn(|i| {
            Word::from(core::array::from_fn(|lane| values[lane].0[i]))
        }))
    }
    // Borrow coordinates directly from disjoint point slots. The four
    // references are cheap descriptors; no [PublicSimdPoint;4] is copied.
    #[inline(always)]
    pub(super) fn from_lane_refs(values: [&PublicField1; 4]) -> Self {
        Self(core::array::from_fn(|i| {
            Word::from(values.map(|value| value.0[i]))
        }))
    }
    /// Unpack every lane without canonical encoding or reduction.
    pub fn to_lanes(&self) -> [PublicField1; 4] {
        let limbs = self.0.map(Word::array);
        core::array::from_fn(|lane| PublicField1(core::array::from_fn(|i| limbs[i][lane])))
    }
    /// Canonical big-endian encodings of every lane.
    pub fn to_canonical_bytes(&self) -> [[u8; 32]; 4] {
        let v = self.normalize();
        let limbs = v.0.map(Word::array);
        core::array::from_fn(|lane| {
            PublicField1(core::array::from_fn(|i| limbs[i][lane])).to_bytes()
        })
    }
    /// Limb-wise addition; caller maintains the documented magnitude bound.
    #[inline(always)]
    pub fn add(&self, b: &Self) -> Self {
        Self(core::array::from_fn(|i| self.0[i] + b.0[i]))
    }
    /// Add a multiple of p and subtract self; magnitude must bound self.
    #[inline(always)]
    pub fn negate(&self, magnitude: u32) -> Self {
        debug_assert!(magnitude <= 31);
        let constants = [
            0x3fffc2f, 0x3ffffbf, 0x3ffffff, 0x3ffffff, 0x3ffffff, 0x3ffffff, 0x3ffffff, 0x3ffffff,
            0x3ffffff, 0x3fffff,
        ];
        Self(core::array::from_fn(|i| {
            Word::splat(constants[i] * 2 * (magnitude + 1)) - self.0[i]
        }))
    }
    /// Multiply every limb by a small integer, scaling the magnitude.
    #[inline(always)]
    pub fn mul_small(&self, n: u32) -> Self {
        Self(self.0.map(|v| v.mul_small(n)))
    }
    #[inline(always)]
    fn correction(&self, x: Word) -> Self {
        let mut t = self.0;
        t[0] = t[0] + x.mul_small(977);
        t[1] = t[1] + x.shl(6);
        for i in 0..9 {
            t[i + 1] = t[i + 1] + (t[i] >> 26);
            t[i] = t[i] & Word::splat(0x3ffffff);
        }
        Self(t)
    }
    /// Reduce the magnitude to one, permitting a representative >=p.
    #[inline(always)]
    pub fn normalize_weak(&self) -> Self {
        let mut t = *self;
        let x = t.0[9] >> 22;
        t.0[9] = t.0[9] & Word::splat(0x3fffff);
        t.correction(x)
    }
    /// Canonically reduce all four lanes modulo p.
    #[inline(always)]
    pub fn normalize(&self) -> Self {
        let t = self.normalize_weak();
        let mut middle = t.0[2];
        for i in 3..9 {
            middle = middle & t.0[i];
        }
        let carry = (t.0[1] + Word::splat(64) + ((t.0[0] + Word::splat(977)) >> 26))
            .gt(Word::splat(0x3ffffff));
        let overflow = (t.0[9] >> 22).gt(Word::splat(0))
            | (t.0[9].eq(Word::splat(0x3fffff)) & middle.eq(Word::splat(0x3ffffff)) & carry);
        let mut corrected = t.correction(Word::splat(1));
        corrected.0[9] = corrected.0[9] & Word::splat(0x3fffff);
        Self::select_word(&t, &corrected, overflow)
    }
    #[inline(always)]
    pub(super) fn zero_word(&self) -> Word {
        let t = self.normalize_weak();
        let mut z0 = Word::splat(0);
        for v in t.0 {
            z0 = z0 | v;
        }
        let mut z1 = (t.0[0] ^ Word::splat(0x3d0)) & (t.0[1] ^ Word::splat(0x40));
        for i in 2..9 {
            z1 = z1 & t.0[i];
        }
        z1 = z1 & (t.0[9] ^ Word::splat(0x3c00000));
        z0.eq(Word::splat(0)) | z1.eq(Word::splat(0x3ffffff))
    }
    /// Bit i is set exactly when lane i represents zero modulo p.
    #[inline(always)]
    pub fn zero_mask(&self) -> u8 {
        self.zero_word().bits()
    }
    /// Choose b for each set mask bit and a otherwise.
    #[inline(always)]
    pub fn select(a: &Self, b: &Self, mask: u8) -> Self {
        Self::select_word(a, b, Word::mask(mask))
    }
    #[inline(always)]
    pub(super) fn select_word(a: &Self, b: &Self, mask: Word) -> Self {
        Self(core::array::from_fn(|i| Word::select(a.0[i], b.0[i], mask)))
    }
    #[inline(always)]
    fn mul_inner<const SQUARE: bool>(&self, rhs: &Self) -> Self {
        // Keep masked coefficients and proven-u32 carry values wide until
        // they become actual output limbs. The scalar schedule narrowed then
        // immediately zero-extended these 17 intermediates. Each masked value
        // is <=2^26-1; frozen interval bounds put all four carry values below
        // 2^32. Retention changes neither value, ordering nor any u64 bound.
        let m = 0x3FFFFFFu64;
        let rr0 = 0x3D10u64;
        let rr1 = 0x400u64;

        let a0 = self.0[0];
        let a1 = self.0[1];
        let a2 = self.0[2];
        let a3 = self.0[3];
        let a4 = self.0[4];
        let a5 = self.0[5];
        let a6 = self.0[6];
        let a7 = self.0[7];
        let a8 = self.0[8];
        let a9 = self.0[9];

        // Square cross terms pre-scale one u32 operand. Magnitude-eight
        // inputs are below 2^30, so these nine doubles are below 2^31.
        let a0x2 = a0.mul_small(2);
        let a1x2 = a1.mul_small(2);
        let a2x2 = a2.mul_small(2);
        let a3x2 = a3.mul_small(2);
        let a4x2 = a4.mul_small(2);
        let a5x2 = a5.mul_small(2);
        let a6x2 = a6.mul_small(2);
        let a7x2 = a7.mul_small(2);
        let a8x2 = a8.mul_small(2);

        let b0 = rhs.0[0];
        let b1 = rhs.0[1];
        let b2 = rhs.0[2];
        let b3 = rhs.0[3];
        let b4 = rhs.0[4];
        let b5 = rhs.0[5];
        let b6 = rhs.0[6];
        let b7 = rhs.0[7];
        let b8 = rhs.0[8];
        let b9 = rhs.0[9];

        // Adjacent-pair Karatsuba keeps the exact same nonnegative C0..C18
        // convolution for multiplication. SQUARE selects ordinary coefficients at
        // compile time; their unused signed diagonals are removed by Wasm DCE.
        // Signed differences need only 31 bits; each signed
        // diagonal has at most five products and fits i64. Cross coefficients
        // are E+O-D, with the same bounds as the original unsigned products.
        let ad0 = a0.signed_difference(a1);
        let ad1 = a2.signed_difference(a3);
        let ad2 = a4.signed_difference(a5);
        let ad3 = a6.signed_difference(a7);
        let ad4 = a8.signed_difference(a9);
        let bd0 = b0.signed_difference(b1);
        let bd1 = b2.signed_difference(b3);
        let bd2 = b4.signed_difference(b5);
        let bd3 = b6.signed_difference(b7);
        let bd4 = b8.signed_difference(b9);
        let mut c: Wide;
        let mut d: Wide;
        let e4 = a0 * b8 + a2 * b6 + a4 * b4 + a6 * b2 + a8 * b0;
        let o4 = a1 * b9 + a3 * b7 + a5 * b5 + a7 * b3 + a9 * b1;
        let v4 = ad0 * bd4 + ad1 * bd3 + ad2 * bd2 + ad3 * bd1 + ad4 * bd0;

        d = if SQUARE {
            a0x2 * b9 + a1x2 * b8 + a2x2 * b7 + a3x2 * b6 + a4x2 * b5
        } else {
            (e4 + o4).sub_signed(v4)
        };
        let t9 = d & m;
        d >>= 26;
        let e0 = a0 * b0;

        c = if SQUARE { a0 * b0 } else { e0 };
        let e5 = a2 * b8 + a4 * b6 + a6 * b4 + a8 * b2;

        d += if SQUARE {
            a1x2 * b9 + a2x2 * b8 + a3x2 * b7 + a4x2 * b6 + a5 * b5
        } else {
            e5 + o4
        };
        let u0 = d & m;
        d >>= 26;
        // Every u_i is a masked 26-bit value. Pre-scaling it in u32 by
        // sixteen stays below 2^30, then the widening product by 977 is
        // exactly u_i * 0x3d10. Keep the carry order and its u64 bounds.
        c += u0.narrow().mul_small(16) * Word::splat(977);
        let t0 = c & m;
        c >>= 26;
        c += u0 * rr1;
        let o0 = a1 * b1;
        let v0 = ad0 * bd0;

        c += if SQUARE {
            a0x2 * b1
        } else {
            (e0 + o0).sub_signed(v0)
        };
        let o5 = a3 * b9 + a5 * b7 + a7 * b5 + a9 * b3;
        let v5 = ad1 * bd4 + ad2 * bd3 + ad3 * bd2 + ad4 * bd1;

        d += if SQUARE {
            a2x2 * b9 + a3x2 * b8 + a4x2 * b7 + a5x2 * b6
        } else {
            (e5 + o5).sub_signed(v5)
        };
        let u1 = d & m;
        d >>= 26;
        c += u1.narrow().mul_small(16) * Word::splat(977);
        let t1 = c & m;
        c >>= 26;
        c += u1 * rr1;
        let e1 = a0 * b2 + a2 * b0;

        c += if SQUARE { a0x2 * b2 + a1 * b1 } else { e1 + o0 };
        let e6 = a4 * b8 + a6 * b6 + a8 * b4;

        d += if SQUARE {
            a3x2 * b9 + a4x2 * b8 + a5x2 * b7 + a6 * b6
        } else {
            e6 + o5
        };
        let u2 = d & m;
        d >>= 26;
        c += u2.narrow().mul_small(16) * Word::splat(977);
        let t2 = c & m;
        c >>= 26;
        c += u2 * rr1;
        let o1 = a1 * b3 + a3 * b1;
        let v1 = ad0 * bd1 + ad1 * bd0;

        c += if SQUARE {
            a0x2 * b3 + a1x2 * b2
        } else {
            (e1 + o1).sub_signed(v1)
        };
        let o6 = a5 * b9 + a7 * b7 + a9 * b5;
        let v6 = ad2 * bd4 + ad3 * bd3 + ad4 * bd2;

        d += if SQUARE {
            a4x2 * b9 + a5x2 * b8 + a6x2 * b7
        } else {
            (e6 + o6).sub_signed(v6)
        };
        let u3 = d & m;
        d >>= 26;
        c += u3.narrow().mul_small(16) * Word::splat(977);
        let t3 = (c & m).narrow();
        c >>= 26;
        c += u3 * rr1;
        let e2 = a0 * b4 + a2 * b2 + a4 * b0;

        c += if SQUARE {
            a0x2 * b4 + a1x2 * b3 + a2 * b2
        } else {
            e2 + o1
        };
        let e7 = a6 * b8 + a8 * b6;

        d += if SQUARE {
            a5x2 * b9 + a6x2 * b8 + a7 * b7
        } else {
            e7 + o6
        };
        let u4 = d & m;
        d >>= 26;
        c += u4.narrow().mul_small(16) * Word::splat(977);
        let t4 = (c & m).narrow();
        c >>= 26;
        c += u4 * rr1;
        let o2 = a1 * b5 + a3 * b3 + a5 * b1;
        let v2 = ad0 * bd2 + ad1 * bd1 + ad2 * bd0;

        c += if SQUARE {
            a0x2 * b5 + a1x2 * b4 + a2x2 * b3
        } else {
            (e2 + o2).sub_signed(v2)
        };
        let o7 = a7 * b9 + a9 * b7;
        let v7 = ad3 * bd4 + ad4 * bd3;

        d += if SQUARE {
            a6x2 * b9 + a7x2 * b8
        } else {
            (e7 + o7).sub_signed(v7)
        };
        let u5 = d & m;
        d >>= 26;
        c += u5.narrow().mul_small(16) * Word::splat(977);
        let t5 = (c & m).narrow();
        c >>= 26;
        c += u5 * rr1;
        let e3 = a0 * b6 + a2 * b4 + a4 * b2 + a6 * b0;

        c += if SQUARE {
            a0x2 * b6 + a1x2 * b5 + a2x2 * b4 + a3 * b3
        } else {
            e3 + o2
        };
        let e8 = a8 * b8;

        d += if SQUARE { a7x2 * b9 + a8 * b8 } else { e8 + o7 };
        let u6 = d & m;
        d >>= 26;
        c += u6.narrow().mul_small(16) * Word::splat(977);
        let t6 = (c & m).narrow();
        c >>= 26;
        c += u6 * rr1;
        let o3 = a1 * b7 + a3 * b5 + a5 * b3 + a7 * b1;
        let v3 = ad0 * bd3 + ad1 * bd2 + ad2 * bd1 + ad3 * bd0;

        c += if SQUARE {
            a0x2 * b7 + a1x2 * b6 + a2x2 * b5 + a3x2 * b4
        } else {
            (e3 + o3).sub_signed(v3)
        };
        let o8 = a9 * b9;
        let v8 = ad4 * bd4;

        d += if SQUARE {
            a8x2 * b9
        } else {
            (e8 + o8).sub_signed(v8)
        };
        let u7 = d & m;
        d >>= 26;
        c += u7.narrow().mul_small(16) * Word::splat(977);
        let d32 = d;
        let t7 = (c & m).narrow();
        c >>= 26;
        c += u7 * rr1;

        c += if SQUARE {
            a0x2 * b8 + a1x2 * b7 + a2x2 * b6 + a3x2 * b5 + a4 * b4
        } else {
            e4 + o3
        };

        d = d32 + if SQUARE { a9 * b9 } else { o8 };
        let u8 = d & m;
        d >>= 26;
        c += u8.narrow().mul_small(16) * Word::splat(977);
        let d32 = d;

        let r3 = t3;
        let r4 = t4;
        let r5 = t5;
        let r6 = t6;
        let r7 = t7;

        let r8 = (c & m).narrow();
        c >>= 26;
        c += u8 * rr1;
        c += d32 * rr0 + t9;
        let r9 = (c & (m >> 4)).narrow();
        c >>= 22;
        c += d * (rr1 << 4);

        d = c * (rr0 >> 4) + t0;
        let r0 = (d & m).narrow();
        d >>= 26;
        let d32 = d;
        d = d32 + c * (rr1 >> 4) + t1;
        let r1 = (d & m).narrow();
        d >>= 26;
        let d32 = d;
        d = d32 + t2;
        let r2 = d.narrow();

        Self([r0, r1, r2, r3, r4, r5, r6, r7, r8, r9])
    }

    /// Multiply four independent fields using widening SIMD products.
    pub fn mul(&self, b: &Self) -> Self {
        self.mul_inner::<false>(b)
    }
    /// Square four independent fields with schoolbook symmetry and shared carries.
    pub fn square(&self) -> Self {
        self.mul_inner::<true>(self)
    }
}

/// One lane's normalized radix-26 public table coordinate.
#[derive(Clone, Copy)]
pub struct PublicField1(pub(super) [u32; 10]);
impl PublicField1 {
    /// Zero lane.
    pub const ZERO: Self = Self([0; 10]);
    /// Multiplicative identity lane.
    pub const ONE: Self = Self([1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    // The affine scratch constructors retain magnitude one. Negate just this
    // lane for scalar bucket assignment, using the exact same 4*p limb bias as
    // PublicField4::negate(1), without packing/unpacking three duplicate lanes.
    pub(super) fn negate_unit(&self) -> Self {
        const FOUR_P: [u32; 10] = [
            0x3fffc2f * 4,
            0x3ffffbf * 4,
            0x3ffffff * 4,
            0x3ffffff * 4,
            0x3ffffff * 4,
            0x3ffffff * 4,
            0x3ffffff * 4,
            0x3ffffff * 4,
            0x3ffffff * 4,
            0x3fffff * 4,
        ];
        Self(core::array::from_fn(|i| FOUR_P[i] - self.0[i]))
    }
    /// Decode one canonical lane; rejects values >=p.
    pub fn from_canonical_bytes(bytes: &[u8; 32]) -> Option<Self> {
        PublicField4::from_canonical_bytes(&[*bytes; 4]).map(|v| v.to_lanes()[0])
    }
    /// Canonical big-endian encoding of one lane.
    pub fn to_canonical_bytes(&self) -> [u8; 32] {
        PublicField4::from_lanes(&[*self; 4]).normalize().to_lanes()[0].to_bytes()
    }
    pub(super) fn from_bytes(bytes: &[u8; 32]) -> Self {
        let w0 = (bytes[31] as u32)
            | ((bytes[30] as u32) << 8)
            | ((bytes[29] as u32) << 16)
            | (((bytes[28] & 0x3) as u32) << 24);
        let w1 = (((bytes[28] >> 2) as u32) & 0x3f)
            | ((bytes[27] as u32) << 6)
            | ((bytes[26] as u32) << 14)
            | (((bytes[25] & 0xf) as u32) << 22);
        let w2 = (((bytes[25] >> 4) as u32) & 0xf)
            | ((bytes[24] as u32) << 4)
            | ((bytes[23] as u32) << 12)
            | (((bytes[22] & 0x3f) as u32) << 20);
        let w3 = (((bytes[22] >> 6) as u32) & 0x3)
            | ((bytes[21] as u32) << 2)
            | ((bytes[20] as u32) << 10)
            | ((bytes[19] as u32) << 18);
        let w4 = (bytes[18] as u32)
            | ((bytes[17] as u32) << 8)
            | ((bytes[16] as u32) << 16)
            | (((bytes[15] & 0x3) as u32) << 24);
        let w5 = (((bytes[15] >> 2) as u32) & 0x3f)
            | ((bytes[14] as u32) << 6)
            | ((bytes[13] as u32) << 14)
            | (((bytes[12] & 0xf) as u32) << 22);
        let w6 = (((bytes[12] >> 4) as u32) & 0xf)
            | ((bytes[11] as u32) << 4)
            | ((bytes[10] as u32) << 12)
            | (((bytes[9] & 0x3f) as u32) << 20);
        let w7 = (((bytes[9] >> 6) as u32) & 0x3)
            | ((bytes[8] as u32) << 2)
            | ((bytes[7] as u32) << 10)
            | ((bytes[6] as u32) << 18);
        let w8 = (bytes[5] as u32)
            | ((bytes[4] as u32) << 8)
            | ((bytes[3] as u32) << 16)
            | (((bytes[2] & 0x3) as u32) << 24);
        let w9 = (((bytes[2] >> 2) as u32) & 0x3f)
            | ((bytes[1] as u32) << 6)
            | ((bytes[0] as u32) << 14);

        Self([w0, w1, w2, w3, w4, w5, w6, w7, w8, w9])
    }
    pub(super) fn to_bytes(self) -> [u8; 32] {
        let mut r = [0u8; 32];
        r[0] = (self.0[9] >> 14) as u8;
        r[1] = (self.0[9] >> 6) as u8;
        r[2] = ((self.0[9] as u8 & 0x3Fu8) << 2) | ((self.0[8] >> 24) as u8 & 0x3);
        r[3] = (self.0[8] >> 16) as u8;
        r[4] = (self.0[8] >> 8) as u8;
        r[5] = self.0[8] as u8;
        r[6] = (self.0[7] >> 18) as u8;
        r[7] = (self.0[7] >> 10) as u8;
        r[8] = (self.0[7] >> 2) as u8;
        r[9] = ((self.0[7] as u8 & 0x3u8) << 6) | ((self.0[6] >> 20) as u8 & 0x3fu8);
        r[10] = (self.0[6] >> 12) as u8;
        r[11] = (self.0[6] >> 4) as u8;
        r[12] = ((self.0[6] as u8 & 0xfu8) << 4) | ((self.0[5] >> 22) as u8 & 0xfu8);
        r[13] = (self.0[5] >> 14) as u8;
        r[14] = (self.0[5] >> 6) as u8;
        r[15] = ((self.0[5] as u8 & 0x3fu8) << 2) | ((self.0[4] >> 24) as u8 & 0x3u8);
        r[16] = (self.0[4] >> 16) as u8;
        r[17] = (self.0[4] >> 8) as u8;
        r[18] = self.0[4] as u8;
        r[19] = (self.0[3] >> 18) as u8;
        r[20] = (self.0[3] >> 10) as u8;
        r[21] = (self.0[3] >> 2) as u8;
        r[22] = ((self.0[3] as u8 & 0x3u8) << 6) | ((self.0[2] >> 20) as u8 & 0x3fu8);
        r[23] = (self.0[2] >> 12) as u8;
        r[24] = (self.0[2] >> 4) as u8;
        r[25] = ((self.0[2] as u8 & 0xfu8) << 4) | ((self.0[1] >> 22) as u8 & 0xfu8);
        r[26] = (self.0[1] >> 14) as u8;
        r[27] = (self.0[1] >> 6) as u8;
        r[28] = ((self.0[1] as u8 & 0x3fu8) << 2) | ((self.0[0] >> 24) as u8 & 0x3u8);
        r[29] = (self.0[0] >> 16) as u8;
        r[30] = (self.0[0] >> 8) as u8;
        r[31] = self.0[0] as u8;
        r
    }
}
