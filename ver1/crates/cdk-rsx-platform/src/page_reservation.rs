//! Diagnostic-only storage in an allocator-excluded portion of the runtime span.
use crate::profile::{BOOTSTRAP_BASE, BOOTSTRAP_PAGES, SCRATCH_BASE, WASM_PAGE};
use cdk_rsx_page_profile::{SCRATCH_ALIGN, SCRATCH_LEN};

const BASE: usize = SCRATCH_BASE;
const _: () = {
    assert!(BASE % SCRATCH_ALIGN == 0);
    assert!(BASE + SCRATCH_LEN + WASM_PAGE == BOOTSTRAP_BASE + BOOTSTRAP_PAGES * WASM_PAGE);
};

#[used]
#[unsafe(link_section = "cdk-rsx:page-reservation")]
static RESERVATION: [u8; 11] = *b"v1\t2162688\n";

#[unsafe(no_mangle)]
pub extern "C" fn __cdk_rsx_page_profile_scratch_base() -> u64 {
    BASE as u64
}

#[unsafe(no_mangle)]
pub extern "C" fn __cdk_rsx_page_profile_scratch_len() -> u64 {
    SCRATCH_LEN as u64
}
