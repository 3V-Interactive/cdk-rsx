mod spec { include!("slab_slot_support.rs"); }
use super::*;
use core::mem::MaybeUninit;

#[kani::proof]
#[kani::unwind(80)]
fn negative_bump_returns_following_slot() {
    let mut backing = spec::Span(MaybeUninit::uninit());
    let base = backing.0.as_mut_ptr().cast::<u8>();
    let slab = base.cast::<Slab>();
    unsafe {
        slab.write(Slab { previous: ptr::null_mut(), next: ptr::null_mut(),
            free: NO_SLOT, bump: 1, live: 1, domain: 0, reserved: [0; SLAB_RESERVED] });
    }
    let mut heap = Heap::empty();
    heap.partial[0][0] = slab;
    let mut source = spec::NoAcquire { allocations: 0, releases: 0 };
    let result = unsafe { heap.allocate(&mut source, Layout::from_size_align(8, 8).unwrap(), WritePriority::MIXED) };
    assert!(source.allocations == 0 && source.releases == 0);
    assert!(result == unsafe { base.add(SLAB_HEADER + 8) });
    kani::cover!(unsafe { (*slab).bump == 2 && (*slab).live == 2 }, "issued prefix grows");
    assert!(result == unsafe { base.add(SLAB_HEADER + 16) }, "NEGATIVE_CONTROL_SLAB_NEXT_SLOT");
}
