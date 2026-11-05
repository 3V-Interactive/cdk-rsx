use super::*;
use core::mem::MaybeUninit;
#[repr(C, align(256))]
struct SpanOwner { header: Slab, payload: MaybeUninit<[u8; 224]> }

#[kani::proof] #[kani::unwind(4)]
fn negative_release_preserves_user_prefix() {
    let mut span = SpanOwner { header: Slab {
        previous: ptr::null_mut(), next: ptr::null_mut(), free: NO_SLOT,
        bump: 28, live: 28, domain: 0, reserved: [0; SLAB_RESERVED] },
        payload: MaybeUninit::uninit() };
    let slab = &mut span.header as *mut Slab;
    let pointer = unsafe { slab.cast::<u8>().add(32) };
    let mut heap = Heap::empty();
    unsafe {
        // The caller owns all eight reserved bytes even if its requested
        // initialized user prefix was only one byte. Prepare two for the test.
        pointer.cast::<u16>().write(0xcafe);
        let was_full = heap.proof_chain_release_prefix(slab, 0);
        assert!((*slab).live > 0 && was_full);
        heap.proof_chain_released(slab, pointer, 0, 0, was_full);
        assert!(pointer.cast::<u16>().read() == NO_SLOT);
        kani::cover!(true, "release control reaches initialized two-byte free link");
        assert!(pointer.cast::<u16>().read() == 0xcafe, "NEGATIVE_CONTROL_SLAB_CHAIN_USER_PREFIX");
    }
}
