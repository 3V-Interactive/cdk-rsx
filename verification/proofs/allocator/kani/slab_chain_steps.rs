use super::*;
use core::mem::MaybeUninit;

// A typed real Slab at offset zero plus a loanable uninitialized payload. This
// avoids the quarantined byte-Slab/typed-Heap representation. Only explicitly
// written payload bytes are read; owning a stride does not initialize its bytes.
#[repr(C, align(32768))]
struct SpanOwner { header: Slab, payload: MaybeUninit<[u8; 32736]> }
fn owner() -> SpanOwner {
    SpanOwner { header: Slab { previous: ptr::null_mut(), next: ptr::null_mut(),
        free: NO_SLOT, bump: 0, live: 0, domain: 0, reserved: [0xa5; SLAB_RESERVED] },
        payload: MaybeUninit::uninit() }
}
fn parameters<const B: usize>() -> (usize, usize) {
    let class = kani::any::<u8>() as usize;
    let domain = kani::any::<u8>() as usize;
    kani::assume(class < CLASSES && domain < B && (B == 3 || domain == 0));
    (class, domain)
}

// Conditional local source step: one or two arbitrary distinct reusable IDs,
// or a bump slot. Remaining live slots are the complement in the issued prefix.
// General arbitrary chains are covered separately by the deductive model.
fn allocation<const B: usize, const P: usize>() {
    let (class, domain) = parameters::<B>();
    let capacity = slots(class);
    let width = stride(class);
    let mode = kani::any::<u8>();
    kani::assume(mode <= 2);
    let mut span = owner();
    let slab = &mut span.header as *mut Slab;
    let base = slab.cast::<u8>();
    let mut heap = AllocatorHeap::<B, P>::empty();
    let bump = kani::any::<u8>() as usize;
    let first = kani::any::<u8>() as usize;
    let second = kani::any::<u8>() as usize;
    let (selected, old_bump, old_live, old_head, successor) = if mode == 0 {
        kani::assume(bump < capacity);
        (bump, bump, bump, NO_SLOT, NO_SLOT)
    } else {
        kani::assume(first < capacity && capacity > mode as usize);
        if mode == 2 { kani::assume(second < capacity && second != first); }
        (first, capacity, capacity - mode as usize, first as u16,
            if mode == 2 { second as u16 } else { NO_SLOT })
    };
    span.header.bump = old_bump as u16;
    span.header.live = old_live as u16;
    span.header.free = old_head;
    span.header.domain = domain as u8;
    heap.partial[domain][class] = slab;
    let probe = kani::any::<u16>() as usize;
    kani::assume(probe < capacity * width);
    let canary = kani::any::<u8>();
    unsafe {
        base.add(32 + probe).write(canary);
        if mode != 0 {
            base.add(32 + first * width).cast::<u16>().write(successor);
            if mode == 2 { base.add(32 + second * width).cast::<u16>().write(NO_SLOT); }
        }
        let before = base.add(32 + probe).read();
        let pointer = heap.proof_partial_allocate(slab, class);
        assert!(pointer == base.add(32 + selected * width));
        assert!((*slab).bump as usize == old_bump + usize::from(mode == 0));
        assert!((*slab).live as usize == old_live + 1);
        assert!((*slab).free == successor);
        assert!((*slab).domain as usize == domain && (*slab).reserved == [0xa5; SLAB_RESERVED]);
        assert!((*slab).previous.is_null() && (*slab).next.is_null());
        assert!(heap.partial[domain][class] == if old_live + 1 == capacity { ptr::null_mut() } else { slab });
        assert!(base.add(32 + probe).read() == before);
        if mode == 2 { assert!(base.add(32 + second * width).cast::<u16>().read() == NO_SLOT); }
        assert!(pointer.addr() + width <= base.addr() + span_bytes(class));
        assert!(core::mem::offset_of!(SpanOwner, payload) == SLAB_HEADER);
    }
    kani::cover!(mode == 0 && class == 76, "all-class allocation reaches one-slot final bump unlink");
    kani::cover!(mode == 1 && first == capacity - 1, "all-class allocation reaches arbitrary last freed identity");
    kani::cover!(mode == 2 && first > second, "all-class allocation reaches nonmonotone free head and successor");
    kani::cover!(domain == if B == 3 { 2 } else { 0 }, "all-class allocation reaches final policy band");
}

fn release<const B: usize, const P: usize>() {
    let (class, domain) = parameters::<B>();
    let capacity = slots(class);
    let width = stride(class);
    let free_count = kani::any::<u8>() as usize;
    kani::assume(free_count <= 2 && capacity > free_count + 1);
    let selected = kani::any::<u8>() as usize;
    let first = kani::any::<u8>() as usize;
    let second = kani::any::<u8>() as usize;
    kani::assume(selected < capacity);
    if free_count > 0 { kani::assume(first < capacity && first != selected); }
    if free_count > 1 { kani::assume(second < capacity && second != first && second != selected); }
    let old_head = if free_count == 0 { NO_SLOT } else { first as u16 };
    let mut span = owner();
    span.header.bump = capacity as u16;
    span.header.live = (capacity - free_count) as u16;
    span.header.free = old_head;
    span.header.domain = domain as u8;
    let slab = &mut span.header as *mut Slab;
    let base = slab.cast::<u8>();
    let pointer = unsafe { base.add(32 + selected * width) };
    let mut heap = AllocatorHeap::<B, P>::empty();
    if free_count > 0 { heap.partial[domain][class] = slab; }
    let probe = kani::any::<u16>() as usize;
    kani::assume(probe < capacity * width && (probe < selected * width || probe >= selected * width + 2));
    let canary = kani::any::<u8>();
    unsafe {
        assert!(span_base(pointer, class) == base);
        base.add(32 + probe).write(canary);
        if free_count > 0 { base.add(32 + first * width).cast::<u16>().write(if free_count > 1 { second as u16 } else { NO_SLOT }); }
        if free_count > 1 { base.add(32 + second * width).cast::<u16>().write(NO_SLOT); }
        let before = base.add(32 + probe).read();
        let was_full = heap.proof_release_prefix(slab, class);
        assert!(was_full == (free_count == 0));
        assert!((*slab).live > 0); // Complement of the actual unchanged final-release guard.
        heap.proof_release_nonfinal_tail(pointer, slab, class, was_full);
        assert!((*slab).live as usize == capacity - free_count - 1);
        assert!((*slab).bump as usize == capacity);
        assert!((*slab).free as usize == selected);
        assert!(pointer.cast::<u16>().read() == old_head);
        assert!(heap.partial[domain][class] == slab);
        assert!((*slab).previous.is_null() && (*slab).next.is_null());
        assert!((*slab).domain as usize == domain && (*slab).reserved == [0xa5; SLAB_RESERVED]);
        assert!(base.add(32 + probe).read() == before);
        if free_count > 0 { assert!(base.add(32 + first * width).cast::<u16>().read() == if free_count > 1 { second as u16 } else { NO_SLOT }); }
        if free_count > 1 { assert!(base.add(32 + second * width).cast::<u16>().read() == NO_SLOT); }
    }
    kani::cover!(free_count == 0, "all-class release reaches full to partial list insertion");
    kani::cover!(free_count == 2 && first > second, "all-class release prepends nonmonotone existing chain");
    kani::cover!(class == 58, "all-class release reaches largest nonfinal-capable class");
    kani::cover!(domain == if B == 3 { 2 } else { 0 }, "all-class release reaches final policy band");
}

#[kani::proof] #[kani::unwind(4)]
fn heap_all_class_allocation() { allocation::<2, 1>(); }
#[kani::proof] #[kani::unwind(4)]
fn hinted_all_class_allocation() { allocation::<3, 2>(); }
#[kani::proof] #[kani::unwind(4)]
fn heap_all_class_release() { release::<2, 1>(); }
#[kani::proof] #[kani::unwind(4)]
fn hinted_all_class_release() { release::<3, 2>(); }
