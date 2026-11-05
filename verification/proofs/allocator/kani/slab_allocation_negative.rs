use super::*;
use core::mem::MaybeUninit;

#[repr(C, align(256))]
struct Span(MaybeUninit<[u8; 256]>);

#[kani::proof] #[kani::unwind(80)]
fn negative_reuse_drops_chain_tail() {
    let mut storage = Span(MaybeUninit::uninit());
    let base = storage.0.as_mut_ptr().cast::<u8>();
    let slab = base.cast::<Slab>();
    unsafe {
        slab.write(Slab { previous: ptr::null_mut(), next: ptr::null_mut(),
            free: 19, bump: 28, live: 25, domain: 0, reserved: [0; SLAB_RESERVED] });
        base.add(32 + 19 * 8).cast::<u16>().write(2);
        base.add(32 + 2 * 8).cast::<u16>().write(27);
        base.add(32 + 27 * 8).cast::<u16>().write(NO_SLOT);
    }
    let mut heap = HintedHeap::empty();
    heap.partial[0][0] = slab;
    let p = unsafe { heap.proof_partial_allocate(slab, 0) };
    assert!(p == unsafe { base.add(32 + 19 * 8) });
    kani::cover!(unsafe { (*slab).free == 2 }, "remaining free-chain head is preserved");
    assert!(unsafe { (*slab).free == NO_SLOT }, "NEGATIVE_CONTROL_SLAB_CHAIN_TAIL_DROPPED");
}
