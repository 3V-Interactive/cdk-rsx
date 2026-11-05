// Exact partial-slab fragment on caller-owned native bytes. The current head
// and its remaining chain belong to the caller; no chain constructor is assumed.
use super::*;
use core::mem::MaybeUninit;

#[repr(C, align(512))]
pub struct Span(pub MaybeUninit<[u8; 512]>);

pub fn transition<const B: usize, const P: usize, const C: usize>(reuse: bool) {
    let class = C;
    let width = (class + 1) * 8;
    let extent = if class < 14 { 256 } else { 512 };
    let capacity = (extent - 32) / width;
    assert!(stride(class) == width && span_bytes(class) == extent);
    assert!(slots(class) == capacity && SLAB_HEADER == 32);

    let priority = WritePriority(kani::any());
    let domain = if B == 2 { 0 } else { priority.band() };
    let bump: u16 = kani::any();
    let live: u16 = kani::any();
    let head: u16 = kani::any();
    let successor: u16 = kani::any();
    if reuse {
        kani::assume(bump as usize <= capacity && live > 0 && live < bump && head < bump);
        if bump - live == 1 {
            kani::assume(successor == NO_SLOT);
        } else {
            kani::assume(successor < bump && successor != head);
        }
    } else {
        kani::assume((bump as usize) < capacity && live == bump);
    }
    let index = if reuse { head } else { bump };
    let reserved: [u8; SLAB_RESERVED] = kani::any();
    let next_reserved: [u8; SLAB_RESERVED] = kani::any();
    let mut storage = Span(MaybeUninit::uninit());
    let base = storage.0.as_mut_ptr().cast::<u8>();
    let slab = base.cast::<Slab>();
    let mut next = Slab { previous: slab, next: ptr::null_mut(), free: kani::any(),
        bump: kani::any(), live: kani::any(), domain: domain as u8, reserved: next_reserved };
    let has_next: bool = kani::any();
    let next_pointer = if has_next { &mut next as *mut Slab } else { ptr::null_mut() };
    let next_free = next.free;
    let next_bump = next.bump;
    let next_live = next.live;
    unsafe {
        slab.write(Slab { previous: ptr::null_mut(), next: next_pointer,
            free: if reuse { head } else { NO_SLOT }, bump, live,
            domain: domain as u8, reserved });
        if reuse {
            base.add(32 + head as usize * width).cast::<u16>().write(successor);
        }
    }
    let probe: u16 = kani::any();
    kani::assume(probe as usize >= 32 && (probe as usize) < extent);
    let probe = probe as usize;
    let link = 32 + head as usize * width;
    if reuse { kani::assume(probe < link || probe >= link + 2); }
    let byte: u8 = kani::any();
    unsafe { base.add(probe).write(byte) };

    let mut heap = AllocatorHeap::<B, P>::empty();
    heap.partial[domain][class] = slab;
    let qd: u8 = kani::any();
    let qc: u8 = kani::any();
    let qb: u8 = kani::any();
    let qo: u8 = kani::any();
    kani::assume((qd as usize) < B && (qc as usize) < CLASSES);
    kani::assume((qb as usize) < P && (qo as usize) < ORDERS);
    let other_slab = kani::any::<usize>() as *mut Slab;
    let other_page = kani::any::<usize>() as *mut PageHeader;
    if qd as usize != domain || qc as usize != class {
        heap.partial[qd as usize][qc as usize] = other_slab;
    }
    heap.pages[qb as usize][qo as usize] = other_page;
    let result = unsafe { heap.proof_partial_allocate(slab, class) };
    let full = live as usize + 1 == capacity;
    assert!(result == unsafe { base.add(32 + index as usize * width) });
    assert!(result.addr().is_multiple_of(8));
    assert!(32 + index as usize * width + width <= extent);
    assert!(heap.partial[domain][class] == if full { next_pointer } else { slab });
    assert!(heap.partial[qd as usize][qc as usize] == if qd as usize == domain && qc as usize == class {
        if full { next_pointer } else { slab }
    } else { other_slab });
    assert!(heap.pages[qb as usize][qo as usize] == other_page);
    unsafe {
        assert!((*slab).free == if reuse { successor } else { NO_SLOT });
        assert!((*slab).bump == if reuse { bump } else { bump + 1 });
        assert!((*slab).live == live + 1 && (*slab).domain as usize == domain);
        assert!((*slab).previous.is_null() && (*slab).next == next_pointer);
        assert!((*slab).reserved == reserved);
        assert!(base.add(probe).read() == byte);
        assert!(!reuse || base.add(link).cast::<u16>().read() == successor);
    }
    assert!(next.previous == if has_next && full { ptr::null_mut() } else { slab });
    assert!(next.next.is_null() && next.free == next_free && next.bump == next_bump);
    assert!(next.live == next_live && next.domain as usize == domain && next.reserved == next_reserved);
    let query: u16 = kani::any();
    kani::assume((query as usize) < capacity && query != index);
    let other = 32 + query as usize * width;
    let selected = 32 + index as usize * width;
    assert!(other + width <= selected || selected + width <= other);
    kani::cover!(true, "admitted fixed class");
    kani::cover!(full && has_next, "full allocation unlinks before another slab");
    kani::cover!(!full, "allocation remains partial");
    kani::cover!(domain == if B == 2 { 0 } else { 2 }, "last allocation domain");
    kani::cover!(!reuse || successor != NO_SLOT, "remaining chain can be nonempty");
    kani::cover!(!reuse || C != 0 || (bump - live >= 3 && head > successor), "nonmonotone longer chain");
    // The same covers must be reachable in bump and reuse harnesses.
    kani::cover!(index == 0, "first cell can be selected");
    kani::cover!(index as usize == capacity - 1, "last cell can be selected");
}

pub fn chain_witness<const B: usize, const P: usize>() {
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
    let mut heap = AllocatorHeap::<B, P>::empty();
    heap.partial[0][0] = slab;
    let a = unsafe { heap.proof_partial_allocate(slab, 0) };
    let b = unsafe { heap.proof_partial_allocate(slab, 0) };
    let c = unsafe { heap.proof_partial_allocate(slab, 0) };
    assert!(a == unsafe { base.add(32 + 19 * 8) });
    assert!(b == unsafe { base.add(32 + 2 * 8) });
    assert!(c == unsafe { base.add(32 + 27 * 8) });
    assert!(a != b && a != c && b != c);
    unsafe { assert!((*slab).live == 28 && (*slab).bump == 28 && (*slab).free == NO_SLOT); }
    assert!(heap.partial[0][0].is_null());
    kani::cover!(true, "three-cell nonmonotone chain consumed");
}
