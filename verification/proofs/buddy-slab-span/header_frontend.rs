//! Frontend feasibility only: no supplied typed token or origin theorem.
use super::*;
#[erasure(super::header_initializer)]
unsafe fn header_initializer_probe(slab: *mut Slab, domain: usize) {
    unsafe {
        slab.write(Slab {
            previous: ptr::null_mut(),
            next: ptr::null_mut(),
            free: NO_SLOT,
            bump: 0,
            live: 0,
            domain: domain as u8,
            reserved: [0; SLAB_RESERVED],
        });
    }
}
