//! Existing wasm SIMD128 only; no AVX/NEON/relaxed-SIMD dependency.
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32::*;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64::*;
#[target_feature(enable = "simd128")]
pub(super) unsafe fn schoolbook(a: &[u16], b: &[u16], out: &mut [u16]) {
    // All callers use lengths divisible by eight and reserve 2*n coefficients.
    // Every lane computes a distinct consecutive coefficient modulo2^16.
    for (i, &x) in a.iter().enumerate() {
        let x = i16x8_splat(x as i16);
        for j in (0..b.len()).step_by(8) {
            unsafe {
                let y = v128_load(b.as_ptr().add(j).cast());
                let ptr = out.as_mut_ptr().add(i + j).cast();
                v128_store(ptr, i16x8_add(v128_load(ptr), i16x8_mul(x, y)));
            }
        }
    }
}
