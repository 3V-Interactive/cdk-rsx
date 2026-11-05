// Native source query, scalar width oracle and source-known configurations.
use super::*;

struct Bytes<'a>(&'a mut [u8; PAGE_BYTES]);
unsafe impl Backing for Bytes<'_> {
    fn control_ptr(&self) -> *mut u8 { self.0.as_ptr().cast_mut() }
    fn pages(&self) -> usize { 1 }
    fn grow_to(&mut self, pages: usize) -> bool { pages <= 1 }
    unsafe fn zero(&mut self, bytes: Range<usize>) { self.0[bytes].fill(0); }
}

#[kani::proof]
fn actual_native_committed_word() {
    let raw: u64 = kani::any();
    let mut image = [0u8; PAGE_BYTES];
    image[HEADER_OFFSET..HEADER_OFFSET + 8].copy_from_slice(&raw.to_ne_bytes());
    // This query reads only the owned header. No saved-validity or allocation
    // operation is claimed for the other zero-initialized metadata words.
    let pool = Pool { backing: Bytes(&mut image), config: crate::NATIVE_CONFIG };
    assert!(pool.committed_pages() as u64 == raw);
    kani::cover!(raw == 0, "native_header_zero");
    kani::cover!(raw == u64::MAX, "native_header_full_width");
    kani::cover!(raw == 225u64 | (1u64 << 32), "native_header_high_word_witness");
}

#[kani::proof]
fn scalar_u64_width_projection() {
    let raw: u64 = kani::any();
    let narrow = raw as u32 as u64;
    assert!(narrow as u128 == raw as u128 % (1u128 << 32));
    assert!((narrow == raw) == (raw <= u32::MAX as u64));
    assert!((raw as usize) as u64 == raw);
    kani::cover!(raw == u32::MAX as u64, "header_last_lossless_u32");
    kani::cover!(raw == u32::MAX as u64 + 1, "header_first_truncating_u32");
    kani::cover!(raw == 225u64 | (1u64 << 32) && narrow == 225, "header_225_truncation");
}

#[kani::proof]
fn actual_builtin_configs_admitted() {
    let native = crate::native_pool_config();
    assert!(crate::config_well_formed(native));
    assert!(native == crate::NATIVE_CONFIG);
    assert!(crate::config_well_formed(crate::POOL_CONFIG));
    kani::cover!(native.protected.is_none(), "native_config_unprotected");
    kani::cover!(crate::POOL_CONFIG.protected.is_some(), "compiled_profile_config_protected");
}
