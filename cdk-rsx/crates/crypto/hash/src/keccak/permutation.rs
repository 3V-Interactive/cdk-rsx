//! Keccak-f[1600], FIPS 202 §3. Each word contains one lane at (x,y)
//! from either one state or two independent states. No cross-state shuffles.
use core::ops::BitXor;
use zeroize::DefaultIsZeroes;

pub(super) trait Word<const L: usize>: DefaultIsZeroes + BitXor<Output = Self> {
    const SIMD: bool = false;
    fn pack(words: [u64; L]) -> Self;
    fn unpack(self) -> [u64; L];
    fn rol(self, count: u32) -> Self;
    fn and_not(self, other: Self) -> Self;
}

impl Word<1> for u64 {
    #[inline(always)]
    fn pack([x]: [u64; 1]) -> Self {
        x
    }
    #[inline(always)]
    fn unpack(self) -> [u64; 1] {
        [self]
    }
    #[inline(always)]
    fn rol(self, count: u32) -> Self {
        self.rotate_left(count)
    }
    #[inline(always)]
    fn and_not(self, other: Self) -> Self {
        self & !other
    }
}

#[cfg(all(feature = "wasm-simd", target_feature = "simd128"))]
mod lanes {
    use super::*;
    #[cfg(target_arch = "wasm32")]
    use core::arch::wasm32::*;
    #[cfg(target_arch = "wasm64")]
    use core::arch::wasm64::*;

    #[derive(Copy, Clone)]
    pub(crate) struct Pair(v128);

    impl Default for Pair {
        #[inline(always)]
        fn default() -> Self {
            Self(u64x2_splat(0))
        }
    }

    impl BitXor for Pair {
        type Output = Self;
        #[inline(always)]
        fn bitxor(self, rhs: Self) -> Self {
            Self(v128_xor(self.0, rhs.0))
        }
    }

    impl Word<2> for Pair {
        const SIMD: bool = true;
        #[inline(always)]
        fn pack([a, b]: [u64; 2]) -> Self {
            Self(u64x2(a, b))
        }
        #[inline(always)]
        fn unpack(self) -> [u64; 2] {
            [
                u64x2_extract_lane::<0>(self.0),
                u64x2_extract_lane::<1>(self.0),
            ]
        }
        #[inline(always)]
        fn rol(self, count: u32) -> Self {
            // The rotation is constant at every call. Byte rotations use one
            // shuffle, with each index confined to its own 64-bit half.
            Self(match count {
                0 => self.0,
                8 | 16 | 24 | 40 | 48 | 56 => {
                    let byte = |i: u8| (i & 8) | (i.wrapping_sub(count as u8 / 8) & 7);
                    #[rustfmt::skip]
                    let mask = u8x16(
                        byte(0), byte(1), byte(2), byte(3),
                        byte(4), byte(5), byte(6), byte(7),
                        byte(8), byte(9), byte(10), byte(11),
                        byte(12), byte(13), byte(14), byte(15),
                    );
                    i8x16_swizzle(self.0, mask)
                }
                _ => v128_or(u64x2_shl(self.0, count), u64x2_shr(self.0, 64 - count)),
            })
        }
        #[inline(always)]
        fn and_not(self, other: Self) -> Self {
            Self(v128_andnot(self.0, other.0))
        }
    }
}

#[cfg(not(all(feature = "wasm-simd", target_feature = "simd128")))]
mod lanes {
    use super::*;

    #[derive(Copy, Clone, Default)]
    pub(crate) struct Pair([u64; 2]);

    impl BitXor for Pair {
        type Output = Self;
        #[inline(always)]
        fn bitxor(self, rhs: Self) -> Self {
            Self([self.0[0] ^ rhs.0[0], self.0[1] ^ rhs.0[1]])
        }
    }

    impl Word<2> for Pair {
        #[inline(always)]
        fn pack(words: [u64; 2]) -> Self {
            Self(words)
        }
        #[inline(always)]
        fn unpack(self) -> [u64; 2] {
            self.0
        }
        #[inline(always)]
        fn rol(self, count: u32) -> Self {
            Self(self.0.map(|x| x.rotate_left(count)))
        }
        #[inline(always)]
        fn and_not(self, other: Self) -> Self {
            Self([self.0[0] & !other.0[0], self.0[1] & !other.0[1]])
        }
    }
}

pub(super) use lanes::Pair;
impl DefaultIsZeroes for Pair {}

const RC: [u64; 24] = [
    0x0000000000000001,
    0x0000000000008082,
    0x800000000000808a,
    0x8000000080008000,
    0x000000000000808b,
    0x0000000080000001,
    0x8000000080008081,
    0x8000000000008009,
    0x000000000000008a,
    0x0000000000000088,
    0x0000000080008009,
    0x000000008000000a,
    0x000000008000808b,
    0x800000000000008b,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x000000000000800a,
    0x800000008000000a,
    0x8000000080008081,
    0x8000000000008080,
    0x0000000080000001,
    0x8000000080008008,
];

#[inline(never)]
pub(super) fn permute<const L: usize, W: Word<L>>(a: &mut [W; 25]) {
    if W::SIMD {
        permute_paired(a);
    } else {
        for rc in RC {
            round(a, rc, 0);
        }
    }
}

// Use the same change of orientation as round_pair, with the rotated
// first ι constants computed at compile time. Two groups amortize the
// 25 loop-carried words without spilling a fully unrolled permutation.
#[inline(always)]
pub(super) fn permute_paired<const L: usize, W: Word<L>>(a: &mut [W; 25]) {
    const PAIRS: [[u64; 2]; 12] = {
        let mut pairs = [[0; 2]; 12];
        let mut i = 0;
        while i < pairs.len() {
            pairs[i] = [RC[2 * i].rotate_left(44), RC[2 * i + 1]];
            i += 1;
        }
        pairs
    };
    for group in PAIRS.as_chunks::<6>().0 {
        rotated_pair(a, group[0]);
        rotated_pair(a, group[1]);
        rotated_pair(a, group[2]);
        rotated_pair(a, group[3]);
        rotated_pair(a, group[4]);
        rotated_pair(a, group[5]);
    }
}

// Single padded 136-byte rate block. The caller supplies the input and
// delimited suffix in the first 11 words. The only other set bit is the
// last bit of word 16. Return the first four words in the same buffer.
#[inline(never)]
pub(super) fn permute_prefix<const L: usize, W: Word<L>>(a: &mut [W; 11]) {
    let z = W::default();
    #[rustfmt::skip]
    let mut state = [
        a[0], a[1], a[2], a[3], a[4],
        a[5], a[6], a[7], a[8], a[9],
        a[10], z, z, z, z,
        z, W::pack([1 << 63; L]), z, z, z,
        z, z, z, z, z,
    ];
    // Keep only the first and last rounds outside the grouped loop. In a
    // fully unrolled permutation LLVM spills many intermediate words to
    // the stack before the final wipe. Seven rounds per group keeps the
    // loop-carried state in Wasm locals and leaves the padding visible.
    round(&mut state, RC[0], 0);
    for group in RC[1..22].as_chunks::<7>().0 {
        round_pair(&mut state, group[0], group[1]);
        round_pair(&mut state, group[2], group[3]);
        round_pair(&mut state, group[4], group[5]);
        round(&mut state, group[6], 0);
    }
    round_pair(&mut state, RC[22], RC[23]);
    a[..4].copy_from_slice(&state[..4]);
    zeroize::Zeroize::zeroize(&mut state);
}

// A common rotation commutes with θ, π and χ. Add 44 bits to the first
// ρ and undo it in the second, rotating only the first ι constant. Each
// round then has one identity and three byte shuffles among offsets 20,
// 28, 36 and 44. Scalar Wasm already has a single-instruction rotate.
#[inline(always)]
fn round_pair<const L: usize, W: Word<L>>(a: &mut [W; 25], first: u64, second: u64) {
    if L == 2 {
        rotated_pair(a, [first.rotate_left(44), second]);
    } else {
        round(a, first, 0);
        round(a, second, 0);
    }
}

#[inline(always)]
fn rotated_pair<const L: usize, W: Word<L>>(a: &mut [W; 25], [first, second]: [u64; 2]) {
    round(a, first, 44);
    round(a, second, 20);
}

#[inline(always)]
fn round<const L: usize, W: Word<L>>(a: &mut [W; 25], rc: u64, offset: u32) {
    // θ column parities. The linear index of (x, y) is x + 5*y.
    let parity = |x: usize| a[x] ^ a[x + 5] ^ a[x + 10] ^ a[x + 15] ^ a[x + 20];
    let (c0, c1, c2, c3, c4) = (parity(0), parity(1), parity(2), parity(3), parity(4));
    let d0 = c4 ^ c1.rol(1);
    let d1 = c0 ^ c2.rol(1);
    let d2 = c1 ^ c3.rol(1);
    let d3 = c2 ^ c4.rol(1);
    let d4 = c3 ^ c0.rol(1);

    // Finish θ at each source. Fetch ρ and π in destination row order:
    // source ((x+3*y)%5, x), rotation from FIPS 202 Table 2 modulo 64.
    let rho = |word: W, count: u32| word.rol((count + offset) % 64);
    let b0 = rho(a[0] ^ d0, 0);
    let b1 = rho(a[6] ^ d1, 44);
    let b2 = rho(a[12] ^ d2, 43);
    let b3 = rho(a[18] ^ d3, 21);
    let b4 = rho(a[24] ^ d4, 14);
    let b5 = rho(a[3] ^ d3, 28);
    let b6 = rho(a[9] ^ d4, 20);
    let b7 = rho(a[10] ^ d0, 3);
    let b8 = rho(a[16] ^ d1, 45);
    let b9 = rho(a[22] ^ d2, 61);
    let b10 = rho(a[1] ^ d1, 1);
    let b11 = rho(a[7] ^ d2, 6);
    let b12 = rho(a[13] ^ d3, 25);
    let b13 = rho(a[19] ^ d4, 8);
    let b14 = rho(a[20] ^ d0, 18);
    let b15 = rho(a[4] ^ d4, 27);
    let b16 = rho(a[5] ^ d0, 36);
    let b17 = rho(a[11] ^ d1, 10);
    let b18 = rho(a[17] ^ d2, 15);
    let b19 = rho(a[23] ^ d3, 56);
    let b20 = rho(a[2] ^ d2, 62);
    let b21 = rho(a[8] ^ d3, 55);
    let b22 = rho(a[14] ^ d4, 39);
    let b23 = rho(a[15] ^ d0, 41);
    let b24 = rho(a[21] ^ d1, 2);

    macro_rules! chi {
        ($i:literal, $v:ident, $w:ident, $x:ident, $y:ident, $z:ident) => {
            a[$i] = $v ^ $x.and_not($w);
            a[$i + 1] = $w ^ $y.and_not($x);
            a[$i + 2] = $x ^ $z.and_not($y);
            a[$i + 3] = $y ^ $v.and_not($z);
            a[$i + 4] = $z ^ $w.and_not($v);
        };
    }
    chi!(0, b0, b1, b2, b3, b4);
    chi!(5, b5, b6, b7, b8, b9);
    chi!(10, b10, b11, b12, b13, b14);
    chi!(15, b15, b16, b17, b18, b19);
    chi!(20, b20, b21, b22, b23, b24);
    a[0] = a[0] ^ W::pack([rc; L]); // ι
}
