use super::*;
use core::mem::MaybeUninit;

#[repr(C, align(256))]
struct Span(MaybeUninit<[u8; 256]>);
#[repr(C, align(16))]
struct HeapImage(MaybeUninit<[u8; core::mem::size_of::<HintedHeap>()]>);

#[kani::proof] #[kani::unwind(80)]
fn negative_released_payload_is_preserved() {
    let mut storage = Span(MaybeUninit::uninit());
    let base = storage.0.as_mut_ptr().cast::<u8>();
    let slab = base.cast::<Slab>();
    let pointer = unsafe { base.add(32) };
    unsafe {
        slab.write(Slab { previous: ptr::null_mut(), next: ptr::null_mut(),
            free: 2, bump: 3, live: 2, domain: 0, reserved: [0; SLAB_RESERVED] });
        pointer.cast::<u16>().write(0xa55a);
        base.add(32 + 2 * 8).cast::<u16>().write(NO_SLOT);
    }
    let mut heap_image = HeapImage(MaybeUninit::uninit());
    let heap_pointer = heap_image.0.as_mut_ptr().cast::<HintedHeap>();
    unsafe { heap_pointer.write(HintedHeap::empty()) };
    let heap = unsafe { &mut *heap_pointer };
    heap.partial[0][0] = slab;
    let was_full = unsafe { heap.proof_release_prefix(slab, 0) };
    assert!(unsafe { (*slab).live > 0 });
    unsafe { heap.proof_release_nonfinal_tail(pointer, slab, 0, was_full) };
    assert!(unsafe { (*slab).live == 1 && (*slab).free == 0 });
    kani::cover!(unsafe { pointer.cast::<u16>().read() == 2 }, "freed cell points to prior free-chain head");
    assert!(unsafe { pointer.cast::<u16>().read() == 0xa55a }, "NEGATIVE_CONTROL_SLAB_RELEASE_OLD_PAYLOAD");
}
