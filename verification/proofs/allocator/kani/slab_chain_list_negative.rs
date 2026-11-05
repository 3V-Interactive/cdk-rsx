use super::*;

#[kani::proof] #[kani::unwind(4)]
fn negative_released_full_slab_stays_unlisted() {
    let class = kani::any::<u8>() as usize;
    let domain = kani::any::<u8>() as usize;
    kani::assume(class < 59 && domain < 3);
    let mut header = Slab { previous: ptr::null_mut(), next: ptr::null_mut(), free: NO_SLOT,
        bump: slots(class) as u16, live: slots(class) as u16, domain: domain as u8,
        reserved: [0; SLAB_RESERVED] };
    let slab = &mut header as *mut Slab;
    let mut cell = core::mem::MaybeUninit::<u16>::uninit();
    let mut heap = HintedHeap::empty();
    unsafe {
        let was_full = heap.proof_chain_release_prefix(slab, class);
        assert!(was_full && (*slab).live > 0);
        heap.proof_chain_released(slab, cell.as_mut_ptr().cast(), 0, class, was_full);
        assert!(cell.assume_init() == NO_SLOT);
        kani::cover!(domain == 2, "list control reaches third band after full to partial insertion");
        assert!(heap.partial[domain][class].is_null(), "NEGATIVE_CONTROL_SLAB_CHAIN_STILL_FULL");
    }
}
