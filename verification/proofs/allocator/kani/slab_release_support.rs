// Actual nonfinal small-release path. The checked prefix establishes the actual
// branch condition before the checked else tail; no physical callee is stubbed.
use super::*;
use core::mem::MaybeUninit;

#[repr(C, align(512))]
pub struct Span(pub MaybeUninit<[u8; 512]>);
#[repr(C, align(16))]
pub struct HeapImage(pub MaybeUninit<[u8; core::mem::size_of::<HintedHeap>()]>);

pub fn transition<const B: usize, const P: usize, const C: usize>() {
    let width = (C + 1) * 8;
    let extent = if C == 0 { 256 } else { 512 };
    let capacity = (extent - 32) / width;
    assert!(stride(C) == width && span_bytes(C) == extent && slots(C) == capacity);
    assert!(SLAB_HEADER == 32);
    let priority = WritePriority(kani::any());
    let domain = if B == 2 { 0 } else { priority.band() };
    let bump: u16 = kani::any();
    let live: u16 = kani::any();
    let index: u16 = kani::any();
    let old_free: u16 = kani::any();
    kani::assume(live >= 2 && live <= bump && bump as usize <= capacity && index < bump);
    if live == bump { kani::assume(old_free == NO_SLOT); }
    else { kani::assume(old_free < bump && old_free != index); }
    let was_full = live as usize == capacity;
    let reserved: [u8; SLAB_RESERVED] = kani::any();
    let mut storage = Span(MaybeUninit::uninit());
    let base = storage.0.as_mut_ptr().cast::<u8>();
    let slab = base.cast::<Slab>();
    let mut neighbor = Slab { previous: ptr::null_mut(), next: ptr::null_mut(),
        free: kani::any(), bump: kani::any(), live: kani::any(), domain: kani::any(),
        reserved: kani::any() };
    let has_neighbor: bool = kani::any();
    let neighbor_ptr = if has_neighbor { &mut neighbor as *mut Slab } else { ptr::null_mut() };
    let inactive_previous = kani::any::<usize>() as *mut Slab;
    let inactive_next = kani::any::<usize>() as *mut Slab;
    neighbor.previous = if was_full { ptr::null_mut() } else { slab };
    let neighbor_previous = neighbor.previous;
    let neighbor_free = neighbor.free;
    let neighbor_bump = neighbor.bump;
    let neighbor_live = neighbor.live;
    let neighbor_domain = neighbor.domain;
    let neighbor_reserved = neighbor.reserved;
    unsafe { slab.write(Slab {
        previous: if was_full { inactive_previous } else { ptr::null_mut() },
        next: if was_full { inactive_next } else { neighbor_ptr },
        free: old_free, bump, live, domain: domain as u8, reserved,
    }) };
    let pointer = unsafe { base.add(32 + index as usize * width) };
    let old_word: u16 = kani::any();
    unsafe { pointer.cast::<u16>().write(old_word) };
    let probe: u16 = kani::any();
    kani::assume(probe as usize >= 32 && (probe as usize) < extent);
    let probe = probe as usize;
    let selected = 32 + index as usize * width;
    kani::assume(probe < selected || probe >= selected + 2);
    let byte: u8 = kani::any();
    unsafe { base.add(probe).write(byte) };
    // A real initialized byte owner avoids the pinned CBMC's typed nested-array
    // store discrepancy when the separately owned slab is byte-backed too.
    let mut heap_image = HeapImage(MaybeUninit::uninit());
    let heap_bytes = core::mem::size_of::<AllocatorHeap<B, P>>();
    let heap_alignment = core::mem::align_of::<AllocatorHeap<B, P>>();
    assert!(heap_bytes <= core::mem::size_of::<HintedHeap>());
    assert!(heap_alignment <= 16);
    let heap_pointer = heap_image.0.as_mut_ptr().cast::<AllocatorHeap<B, P>>();
    unsafe { heap_pointer.write(AllocatorHeap::<B, P>::empty()) };
    let heap = unsafe { &mut *heap_pointer };
    heap.partial[domain][C] = if was_full { neighbor_ptr } else { slab };
    let qd: u8 = kani::any();
    let qc: u8 = kani::any();
    let qb: u8 = kani::any();
    let qo: u8 = kani::any();
    kani::assume((qd as usize) < B && (qc as usize) < CLASSES);
    kani::assume((qb as usize) < P && (qo as usize) < ORDERS);
    let other_slab = kani::any::<usize>() as *mut Slab;
    let other_page = kani::any::<usize>() as *mut PageHeader;
    if qd as usize != domain || qc as usize != C {
        heap.partial[qd as usize][qc as usize] = other_slab;
    }
    heap.pages[qb as usize][qo as usize] = other_page;
    let observed_full = unsafe { heap.proof_release_prefix(slab, C) };
    assert!(observed_full == was_full);
    assert!(unsafe { (*slab).live == live - 1 && (*slab).live > 0 });
    // This checked fact selects the actual else branch; the two original
    // blocks retain their order and nothing changes the state between them.
    unsafe { heap.proof_release_nonfinal_tail(pointer, slab, C, observed_full) };
    assert!(heap.partial[domain][C] == slab);
    assert!(heap.partial[qd as usize][qc as usize] == if qd as usize == domain && qc as usize == C { slab } else { other_slab });
    assert!(heap.pages[qb as usize][qo as usize] == other_page);
    unsafe {
        assert!((*slab).live == live - 1 && (*slab).live > 0);
        assert!((*slab).free == index && (*slab).bump == bump);
        assert!((*slab).previous.is_null() && (*slab).next == neighbor_ptr);
        assert!((*slab).domain as usize == domain && (*slab).reserved == reserved);
        assert!(pointer.cast::<u16>().read() == old_free);
        assert!(base.add(probe).read() == byte);
    }
    assert!(neighbor.previous == if was_full && has_neighbor { slab } else { neighbor_previous });
    assert!(neighbor.next.is_null() && neighbor.free == neighbor_free && neighbor.bump == neighbor_bump);
    assert!(neighbor.live == neighbor_live && neighbor.domain == neighbor_domain && neighbor.reserved == neighbor_reserved);
    let query: u16 = kani::any();
    kani::assume((query as usize) < capacity && query != index);
    let other = 32 + query as usize * width;
    assert!(other + width <= selected || selected + width <= other);
    kani::cover!(was_full && has_neighbor, "full slab prepends to occupied partial list");
    kani::cover!(was_full && !has_neighbor, "full slab enters empty partial list");
    kani::cover!(!was_full, "existing partial slab retains its membership");
    kani::cover!(old_free != NO_SLOT, "release preserves a remaining free chain");
    kani::cover!(old_free == NO_SLOT, "release creates the first free slot");
    kani::cover!(index == 0, "first live cell released");
    kani::cover!(index as usize == capacity - 1, "last live cell released");
    kani::cover!(domain == if B == 2 { 0 } else { 2 }, "last allocation policy domain");
}
