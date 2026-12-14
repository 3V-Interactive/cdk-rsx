//! Test cdylib only. The host owns the input and output slots for one pair.
//! See the 2026-12-13 paired Keccak experiment for the isolated build.
#[path = "wasm_probe.rs"]
mod verify;
use cdk_rsx_crypto_hash::keccak as k;

// Two disjoint allocations per short-lived Wasm instance. The host fills
// input and reads output outside the measured calls. Both slots live until
// the host releases the entire instance.
#[unsafe(no_mangle)]
pub extern "C" fn slot() -> *mut u8 {
    Box::into_raw(Box::new([0u8; 2 * 840])).cast()
}

macro_rules! shake {
    ($name:ident, $n:literal, $m:literal, $fixed:ident) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn $name(inputs: &[[u8; $n]; 2], out: &mut [[u8; $m]; 2]) {
            k::$fixed(inputs.each_ref(), out);
        }
    };
}

shake!(shake128_34, 34, 840, shake128x2_fixed);
shake!(shake256_64, 64, 16, shake256x2_fixed);
shake!(shake256_80, 80, 16, shake256x2_fixed);

#[unsafe(no_mangle)]
pub extern "C" fn keccak_58(inputs: &[[u8; 58]; 2], out: &mut [[u8; 32]; 2]) {
    *out = k::keccak256x2_fixed(inputs.each_ref());
}

#[unsafe(no_mangle)]
pub extern "C" fn keccak_76(inputs: &[[u8; 76]; 2], out: &mut [[u8; 32]; 2]) {
    *out = k::keccak256x2_fixed(inputs.each_ref());
}

#[unsafe(no_mangle)]
pub extern "C" fn stream_34(inputs: &[[u8; 34]; 2], out: &mut [[u8; 840]; 2]) {
    let mut x = k::Shake128x2::new();
    x.update(inputs.each_ref().map(|s| s.as_slice())).unwrap();
    x.finalize()
        .squeeze(out.each_mut().map(|s| s.as_mut_slice()))
        .unwrap();
}
