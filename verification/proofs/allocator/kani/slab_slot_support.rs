// Actual allocate small-path transitions on an already-owned partial slab.
// No buddy/provider operation is replaced: their nonexecution is checked.
use super::*;
use core::mem::MaybeUninit;

#[repr(C, align(256))]
pub struct Span(pub MaybeUninit<[u8; 256]>);

pub struct NoAcquire { pub allocations: usize, pub releases: usize }
unsafe impl PageSource for NoAcquire {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> {
        self.allocations += 1;
        None
    }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        self.releases += 1;
        panic!("existing-partial allocation must not release pages");
    }
}

pub fn transition<const B: usize, const P: usize>(from_free: bool) {
    // Fixed minimum class: symbolic layout recomputation through allocate is
    // not part of this completed local slot checkpoint.
    let layout = Layout::from_size_align(8, 8).unwrap();
    let class = small_class(layout).unwrap();
    assert!(class == 0);
    // Literal class-zero geometry makes the local contract independent of
    // using the same potentially incorrect geometry helper on both sides.
    assert!(stride(class) == 8 && slots(class) == 28);
    let capacity = 28;
    assert!(span_bytes(class) == 256);
    let priority = WritePriority(kani::any());
    let domain = if B == 2 { 0 } else { priority.band() };
    let old_bump: u16 = kani::any();
    let free_index: u16 = kani::any();
    if from_free {
        // A valid existing partial slab with exactly one freed issued slot.
        // At least one live slot remains, as release removes an empty slab.
        kani::assume(old_bump >= 2 && old_bump as usize <= capacity && free_index < old_bump);
    } else {
        // All previously issued slots are live, with an unallocated suffix.
        kani::assume((old_bump as usize) < capacity);
    }
    let old_live = if from_free { old_bump - 1 } else { old_bump };
    let index = if from_free { free_index } else { old_bump };
    let reserved: [u8; SLAB_RESERVED] = kani::any();
    let mut backing = Span(MaybeUninit::uninit());
    let base = backing.0.as_mut_ptr().cast::<u8>();
    assert!(base.addr().is_multiple_of(256));
    let slab = base.cast::<Slab>();
    unsafe {
        slab.write(Slab { previous: ptr::null_mut(), next: ptr::null_mut(),
            free: if from_free { free_index } else { NO_SLOT }, bump: old_bump,
            live: old_live, domain: domain as u8, reserved });
        if from_free {
            base.add(SLAB_HEADER + free_index as usize * stride(class)).cast::<u16>().write(NO_SLOT);
        }
    }
    // One arbitrary payload byte gives a pointwise frame over the entire span,
    // including the selected payload. Other payload bytes need not initialize.
    let probe: u16 = kani::any();
    kani::assume(probe as usize >= SLAB_HEADER && (probe as usize) < span_bytes(class));
    let probe = probe as usize;
    let link_offset = SLAB_HEADER + free_index as usize * stride(class);
    if from_free { kani::assume(probe < link_offset || probe >= link_offset + 2); }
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
    let mut source = NoAcquire { allocations: 0, releases: 0 };
    let result = unsafe { heap.allocate(&mut source, layout, priority) };
    let full = old_live as usize + 1 == capacity;
    assert!(source.allocations == 0 && source.releases == 0);
    assert!(result == unsafe { base.add(SLAB_HEADER + index as usize * stride(class)) });
    assert!(result.addr().is_multiple_of(layout.align()));
    assert!(result.addr() >= base.addr() + SLAB_HEADER);
    assert!(result.addr() + layout.size().max(1) <= base.addr() + span_bytes(class));
    assert!(heap.partial[domain][class] == if full { ptr::null_mut() } else { slab });
    assert!(heap.partial[qd as usize][qc as usize] == if qd as usize == domain && qc as usize == class && !full {
        slab
    } else { ptr::null_mut() });
    assert!(heap.pages[qb as usize][qo as usize].is_null());
    unsafe {
        assert!((*slab).free == NO_SLOT);
        assert!((*slab).bump == if from_free { old_bump } else { old_bump + 1 });
        assert!((*slab).live == old_live + 1 && (*slab).domain as usize == domain);
        assert!((*slab).previous.is_null() && (*slab).next.is_null());
        assert!((*slab).reserved == reserved);
        assert!(base.add(probe).read() == byte);
        if from_free {
            assert!(base.add(link_offset).cast::<u16>().read() == NO_SLOT);
        }
    }
    // Pointwise partition refinement of the admitted prefix/one-free state.
    // The selected cell becomes live; every other live/unallocated cell keeps
    // its state. The actual header gives the new prefix and free-list state.
    let query: u16 = kani::any();
    kani::assume((query as usize) < capacity);
    let was_live = query < old_bump && (!from_free || query != free_index);
    let was_unallocated = query >= old_bump;
    let now_live = unsafe { query < (*slab).bump };
    let now_unallocated = unsafe { query >= (*slab).bump };
    assert!(now_live == (was_live || query == index));
    assert!(now_unallocated == (was_unallocated && query != index));
    assert!(now_live != now_unallocated);
    if was_live {
        let other = SLAB_HEADER + query as usize * stride(class);
        let selected = SLAB_HEADER + index as usize * stride(class);
        assert!(other + stride(class) <= selected || selected + stride(class) <= other);
    }
    kani::cover!(full, "partial becomes full and leaves list");
    kani::cover!(!full, "slab remains partial");
    kani::cover!(domain == if B == 2 { 0 } else { 2 }, "last allocation policy domain");
    kani::cover!(index == 0, "first slot");
    kani::cover!(index as usize == capacity - 1, "last slot");
    // The backing remains pinned until all local users cease. Its teardown is
    // not a call to release and proves no buddy/provider ownership transition.
}

