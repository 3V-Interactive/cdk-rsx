// Observation-only FINAL dispatch context. All observations below are captured
// BEFORE the omitted physical release_span; no post-release frame is exported.
use core::mem::MaybeUninit;

struct NodeView {
    previous: *mut Slab, next: *mut Slab, free: u16, bump: u16,
    live: u16, domain: u8, reserved: [u8; SLAB_RESERVED],
}
unsafe fn view(node: *const Slab) -> NodeView {
    unsafe { NodeView { previous: (*node).previous, next: (*node).next,
        free: (*node).free, bump: (*node).bump, live: (*node).live,
        domain: (*node).domain, reserved: (*node).reserved } }
}
struct Call {
    block: *mut u8, order: usize, ordinal: usize, header: NodeView,
    selected_head: *mut Slab, page: *mut PageHeader,
    previous: NodeView, next: NodeView,
}
struct BoundaryHeap<const B: usize, const P: usize> {
    partial: [[*mut Slab; CLASSES]; B], pages: [[*mut PageHeader; ORDERS]; P],
    class: usize, qb: usize, qo: usize,
    previous_object: *const Slab, next_object: *const Slab,
    calls: usize, call: Option<Call>,
}
impl<const B: usize, const P: usize> BoundaryHeap<B, P> {
    unsafe fn release_span(&mut self, _: &mut impl PageSource, block: *mut u8, order: usize) {
        // This method only observes the call boundary. It is NOT the actual
        // SDK release_span and supplies no guarantee about its physical effect.
        let header = unsafe { view(block.cast::<Slab>()) };
        self.calls += 1;
        self.call = Some(Call {
            block, order, ordinal: self.calls,
            selected_head: self.partial[header.domain as usize][self.class],
            page: self.pages[self.qb][self.qo], header,
            previous: unsafe { view(self.previous_object) },
            next: unsafe { view(self.next_object) },
        });
    }
}

// One real aligned object contains the actual typed Slab and its full payload.
// Keeping the header typed avoids materializing a 32-KiB byte-array value.
#[repr(C, align(32768))]
struct BoundarySpan { header: Slab, payload: MaybeUninit<[u8; 32736]> }
fn plain(domain: u8) -> Slab {
    Slab { previous: ptr::null_mut(), next: ptr::null_mut(),
        free: NO_SLOT, bump: 1, live: 1, domain, reserved: [0; SLAB_RESERVED] }
}
struct NoPages;
unsafe impl PageSource for NoPages {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> { None }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        panic!("boundary observer never performs physical release");
    }
}

fn boundary<const B: usize, const P: usize, const C: usize>() -> (bool, bool) {
    let expected_order = if C == 0 { 0 } else { 7 };
    let expected_extent = if C == 0 { 256 } else { 32768 };
    let capacity = if C == 0 { 28 } else { 1 };
    let width = if C == 0 { 8 } else { 16384 };
    assert!(slots(C) == capacity && stride(C) == width && span_order(C) == expected_order);
    assert!(span_bytes(C) == expected_extent && 32 + width <= expected_extent);
    assert!(core::mem::size_of::<BoundarySpan>() == 32768);
    assert!(core::mem::offset_of!(BoundarySpan, payload) == 32);
    assert!(small_class(Layout::from_size_align(width, 8).unwrap()) == Some(C));
    let full = C != 0;
    let domain = if B == 2 { 0 } else { WritePriority(kani::any()).band() };
    let old_free = if full { NO_SLOT } else { 2 };
    let old_bump = if full { 1 } else { 3 };
    let reserved: [u8; SLAB_RESERVED] = kani::any();
    let mut storage = BoundarySpan { header: plain(domain as u8), payload: MaybeUninit::uninit() };
    let base = core::ptr::addr_of_mut!(storage).cast::<u8>();
    let slab = core::ptr::addr_of_mut!(storage.header);
    assert!(base == slab.cast::<u8>() && base.addr().is_multiple_of(expected_extent));
    let pointer = unsafe { base.add(32) };
    assert!(span_base(pointer, C) == base);
    // A one-slot slab is full whenever live: its partial list is empty.
    let has_previous = !full && kani::any::<bool>();
    let has_next = !full && kani::any::<bool>();
    let mut previous = plain(domain as u8);
    let mut next = plain(domain as u8);
    let previous_pointer = if has_previous { &mut previous as *mut Slab } else { ptr::null_mut() };
    let next_pointer = if has_next { &mut next as *mut Slab } else { ptr::null_mut() };
    previous.next = slab;
    next.previous = slab;
    unsafe {
        slab.write(Slab { previous: previous_pointer, next: next_pointer,
            free: old_free, bump: old_bump, live: 1, domain: domain as u8, reserved });
        if !full {
            base.add(32 + 2 * 8).cast::<u16>().write(1);
            base.add(32 + 1 * 8).cast::<u16>().write(NO_SLOT);
        }
    }
    let previous_reserved = previous.reserved;
    let next_reserved = next.reserved;
    let qb: u8 = kani::any();
    let qo: u8 = kani::any();
    kani::assume((qb as usize) < P && (qo as usize) < ORDERS);
    let mut heap = BoundaryHeap::<B, P> {
        partial: [[ptr::null_mut(); CLASSES]; B], pages: [[ptr::null_mut(); ORDERS]; P],
        class: C, qb: qb as usize, qo: qo as usize,
        previous_object: &previous, next_object: &next, calls: 0, call: None,
    };
    let original_head = if full { ptr::null_mut() } else if has_previous { previous_pointer } else { slab };
    heap.partial[domain][C] = original_head;
    let old_page = kani::any::<usize>() as *mut PageHeader;
    heap.pages[qb as usize][qo as usize] = old_page;
    let was_full = unsafe { heap.proof_release_prefix(slab, C) };
    assert!(was_full == full);
    assert!(unsafe { (*slab).live == 0 });
    unsafe { heap.proof_release_final_tail(&mut NoPages, slab, C, was_full) };
    let call = heap.call.unwrap();
    // Only captured PRE-CALL data is consumed after the observation boundary.
    assert!(call.ordinal == 1 && call.block == base && call.order == expected_order);
    assert!(call.header.live == 0 && call.header.free == old_free && call.header.bump == old_bump);
    assert!(call.header.domain as usize == domain && call.header.reserved == reserved);
    assert!(call.header.previous == previous_pointer && call.header.next == next_pointer);
    let expected_head = if full || has_previous { original_head } else { next_pointer };
    assert!(call.selected_head == expected_head && (!full || call.selected_head.is_null()));
    assert!(call.page == old_page);
    assert!(call.previous.previous.is_null() && call.previous.next == if has_previous { next_pointer } else { slab });
    assert!(call.next.next.is_null() && call.next.previous == if has_next { previous_pointer } else { slab });
    assert!(call.previous.free == NO_SLOT && call.previous.bump == 1 && call.previous.live == 1);
    assert!(call.previous.domain as usize == domain && call.previous.reserved == previous_reserved);
    assert!(call.next.free == NO_SLOT && call.next.bump == 1 && call.next.live == 1);
    assert!(call.next.domain as usize == domain && call.next.reserved == next_reserved);
    kani::cover!(domain == if B == 2 { 0 } else { 2 }, "last allocation domain reaches final boundary");
    (has_previous, has_next)
}
