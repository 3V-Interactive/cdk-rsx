//! Diagnostic-only storage, excluded from the ordinary heap by the linker.
use cdk_rsx_page_profile::{SCRATCH_ALIGN, SCRATCH_LEN};

#[repr(C, align(65536))]
struct Scratch([u8; SCRATCH_LEN]);

// The Wasm tool owns this storage after transformation. Rust never accesses it.
#[used]
static mut SCRATCH: Scratch = Scratch([0; SCRATCH_LEN]);

const _: () = {
    assert!(core::mem::align_of::<Scratch>() == SCRATCH_ALIGN);
    assert!(core::mem::size_of::<Scratch>() == SCRATCH_LEN);
};

#[used]
#[unsafe(link_section = "cdk-rsx:page-reservation")]
static RESERVATION: [u8; 11] = *b"v1\t2162688\n";

#[unsafe(no_mangle)]
pub extern "C" fn __cdk_rsx_page_profile_scratch_base() -> u64 {
    core::ptr::addr_of!(SCRATCH).addr() as u64
}

#[unsafe(no_mangle)]
pub extern "C" fn __cdk_rsx_page_profile_scratch_len() -> u64 {
    SCRATCH_LEN as u64
}
