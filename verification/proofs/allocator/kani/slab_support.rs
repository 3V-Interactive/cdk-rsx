use super::*;

pub fn slab(domain: u8) -> Slab {
    Slab {
        previous: kani::any::<usize>() as *mut Slab,
        next: kani::any::<usize>() as *mut Slab,
        free: kani::any(), bump: kani::any(), live: kani::any(), domain,
        reserved: kani::any(),
    }
}

pub fn copied(s: &Slab) -> Slab {
    Slab { previous: s.previous, next: s.next, free: s.free, bump: s.bump,
           live: s.live, domain: s.domain, reserved: s.reserved }
}

pub fn payload(before: &Slab, after: &Slab) {
    assert!(before.free == after.free);
    assert!(before.bump == after.bump);
    assert!(before.live == after.live);
    assert!(before.domain == after.domain);
    assert!(before.reserved == after.reserved);
}

pub fn heap<const B: usize, const P: usize>() -> AllocatorHeap<B, P> {
    let mut heap = AllocatorHeap::empty();
    // Untouched bins may contain arbitrary raw values: this states a frame
    // contract, not a premise that these values form a globally valid heap.
    for band in 0..B {
        for class in 0..CLASSES {
            heap.partial[band][class] = kani::any::<usize>() as *mut Slab;
        }
    }
    for band in 0..P {
        for order in 0..ORDERS {
            heap.pages[band][order] = kani::any::<usize>() as *mut PageHeader;
        }
    }
    heap
}

pub fn coordinates<const B: usize, const P: usize>() -> (usize, usize, usize, usize, usize, usize) {
    let domain: u8 = kani::any();
    let class: u8 = kani::any();
    let query_domain: u8 = kani::any();
    let query_class: u8 = kani::any();
    let query_band: u8 = kani::any();
    let query_order: u8 = kani::any();
    kani::assume((domain as usize) < B && (class as usize) < CLASSES);
    kani::assume((query_domain as usize) < B && (query_class as usize) < CLASSES);
    kani::assume((query_band as usize) < P && (query_order as usize) < ORDERS);
    (domain as usize, class as usize, query_domain as usize,
     query_class as usize, query_band as usize, query_order as usize)
}
