from pathlib import Path
import hashlib,json,re
ROOT=Path('/srv/shared/code/newstack')
OUT=Path('/dev/shm/gc-aes-simd-r3-20261031')
P=OUT/'proposal/crypto/algo/aes/src'
up=(ROOT/'crypto/algo/aes/vendor/soft/fixslice32.rs').read_text()
start=up.index('fn sub_bytes(state:')
end=up.index('\n/// NOT operations',start)
sbox=up[start:end]
sbox=sbox.replace('fn sub_bytes(state: &mut [u32]) {','pub(super) fn sub_bytes<T>(state: &mut [T; 8])\nwhere\n    T: Copy + core::ops::BitXor<Output = T> + core::ops::BitAnd<Output = T>,\n{')
sbox=sbox.replace('    debug_assert_eq!(state.len(), 8);\n','')
(P/'simd128/sbox.rs').write_text('''// Adapted from RustCrypto aes 0.8.4, MIT OR Apache-2.0.
// Source commit f2dbee516b4d0cf4cb4f3045d09e35b5fd80087b.
// aes/src/soft/fixslice32.rs, sub_bytes. Original C: Alexandre Adomnicai.
// Only the function signature and obsolete length assertion changed. The
// Boolean straight-line program below is unchanged. Its four output NOTs
// are deliberately absorbed into encryption round keys (rounds 1..10).
// The repository retains both licenses under ../vendor/.

#[inline(always)]
'''+sbox+'\n')
# Index maps have new[j] = old[map[j]]. Column-major AES byte geometry.
def sr(power):return [4*((j//4+power*(j%4))%4)+j%4 for j in range(16)]
def rowrot(power):return [4*(j//4)+(j%4+power)%4 for j in range(16)]
def compose(p,q):return [q[p[j]] for j in range(16)]
def conjugate(round,power):return compose(compose(sr(-round),rowrot(power)),sr(round))
# P_r R^k P_r^-1 with P_r = ShiftRows^-r.
perms={}
for r in range(4):
 for k in (1,2):perms[f'rotate_{k}_{r}']=conjugate(r,k)
perms['final_rows']=sr(2)
base='''//! Fixed byte permutations for the SIMD AES linear layer.
//! Scalar u128 emulation is a correctness backend, not an IC cost control.

use core::ops::{BitAnd, BitXor, Shl, Shr};
use zeroize::DefaultIsZeroes;
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32 as simd;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64 as simd;

#[derive(Clone, Copy)]
pub(super) struct V(
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))] simd::v128,
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))] u128,
);

impl Default for V {
    #[inline(always)]
    fn default() -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::u64x2(0, 0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(0) }
    }
}
// V is Copy and its Default is the all-zero vector. zeroize's blanket
// implementation uses a volatile whole-value write plus compiler fence.
impl DefaultIsZeroes for V {}

impl V {
    #[inline(always)]
    pub(super) fn load(bytes: &[u8; 16]) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::u64x2(
            u64::from_le_bytes(bytes[..8].try_into().unwrap()),
            u64::from_le_bytes(bytes[8..].try_into().unwrap()),
        )) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(u128::from_le_bytes(*bytes)) }
    }

    #[inline(always)]
    pub(super) fn store(self, out: &mut [u8; 16]) {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        {
            out[..8].copy_from_slice(&simd::u64x2_extract_lane::<0>(self.0).to_le_bytes());
            out[8..].copy_from_slice(&simd::u64x2_extract_lane::<1>(self.0).to_le_bytes());
        }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { *out = self.0.to_le_bytes(); }
    }

    #[inline(always)]
    pub(super) fn splat(byte: u8) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::u8x16_splat(byte)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(u128::from_le_bytes([byte; 16])) }
    }
'''
for name,perm in perms.items():
 base+='''
    #[inline(always)]
    pub(super) fn '''+name+'''(self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::i8x16_shuffle::<'''+', '.join(map(str,perm))+'''>(self.0, self.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        {
            let b = self.0.to_le_bytes();
            Self(u128::from_le_bytes(['''+', '.join('b['+str(i)+']' for i in perm)+''']))
        }
    }
'''
base+='''}

impl BitXor for V {
    type Output = Self;
    #[inline(always)]
    fn bitxor(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::v128_xor(self.0, rhs.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(self.0 ^ rhs.0) }
    }
}
impl BitAnd for V {
    type Output = Self;
    #[inline(always)]
    fn bitand(self, rhs: Self) -> Self {
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::v128_and(self.0, rhs.0)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(self.0 & rhs.0) }
    }
}
impl Shr<u32> for V {
    type Output = Self;
    #[inline(always)]
    fn shr(self, count: u32) -> Self {
        // All call sites mask off cross-byte carries immediately afterwards.
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::u16x8_shr(self.0, count)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(self.0 >> count) }
    }
}
impl Shl<u32> for V {
    type Output = Self;
    #[inline(always)]
    fn shl(self, count: u32) -> Self {
        // Swapmove masks ensure no live bit can cross a byte boundary.
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        { Self(simd::u16x8_shl(self.0, count)) }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        { Self(self.0 << count) }
    }
}
'''
(P/'simd128/vector.rs').write_text(base)
(OUT/'research/permutations.json').write_text(json.dumps(perms,indent=2)+'\n')
print('Generated unchanged-gate generic S-box and vector backends.')
print('Original file SHA256',hashlib.sha256(up.encode()).hexdigest())
