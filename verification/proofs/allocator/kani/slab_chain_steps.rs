use super::*;
use core::mem::MaybeUninit;

fn node(domain: usize) -> Slab {
    Slab { previous: ptr::null_mut(), next: ptr::null_mut(), free: NO_SLOT,
        bump: 0, live: 0, domain: domain as u8, reserved: [0xa5; SLAB_RESERVED] }
}
fn parameters<const B: usize>() -> (usize, usize) {
    let class = kani::any::<u8>() as usize;
    let domain = kani::any::<u8>() as usize;
    kani::assume(class < CLASSES && domain < B && (B == 3 || domain == 0));
    (class, domain)
}

// Conditional exact source components. The caller must bind separately owned
// cells to actual span/slot addresses; pointer-offset embedding is not proved.
// An arbitrary longer ghost chain may follow the selected successor.
fn allocation<const B: usize, const P: usize>() {
    let (class, domain) = parameters::<B>();
    let capacity = slots(class);
    let pop = kani::any::<bool>();
    let mut header = node(domain);
    let slab = &mut header as *mut Slab;
    let mut heap = AllocatorHeap::<B, P>::empty();
    let probe_class = kani::any::<u8>() as usize;
    let probe_domain = kani::any::<u8>() as usize;
    kani::assume(probe_class < CLASSES && probe_domain < B && (probe_class != class || probe_domain != domain));
    let mut other = node(probe_domain);
    let other_pointer = &mut other as *mut Slab;
    heap.partial[probe_domain][probe_class] = other_pointer;
    let count = kani::any::<u8>() as usize;
    kani::assume(count < capacity);
    let first = kani::any::<u8>() as usize;
    let successor = kani::any::<u16>();
    let mut cell = successor;
    let frame = kani::any::<u16>();
    let frame_pointer = &frame as *const u16;
    header.live = count as u16;
    if pop {
        kani::assume(count > 0 && first < capacity);
        kani::assume(successor == NO_SLOT || ((successor as usize) < capacity && successor as usize != first));
        kani::assume(if successor == NO_SLOT { count + 1 == capacity } else { count + 2 <= capacity });
        header.bump = capacity as u16;
        header.free = first as u16;
    } else { header.bump = count as u16; }
    let old_bump = header.bump;
    heap.partial[domain][class] = slab;
    unsafe {
        let selected;
        if pop {
            assert!((*slab).free != NO_SLOT);
            selected = heap.proof_chain_pop(slab, (&mut cell as *mut u16).cast());
            assert!(selected as usize == first && (*slab).free == successor);
        } else {
            assert!((*slab).free == NO_SLOT);
            selected = heap.proof_chain_bump(slab);
            assert!(selected as usize == count && (*slab).free == NO_SLOT);
        }
        heap.proof_chain_allocated(slab, class);
        assert!((*slab).bump == old_bump + u16::from(!pop));
        assert!((*slab).live as usize == count + 1);
        assert!((*slab).domain as usize == domain && (*slab).reserved == [0xa5; SLAB_RESERVED]);
        assert!((*slab).previous.is_null() && (*slab).next.is_null());
        assert!(heap.partial[domain][class] == if count + 1 == capacity { ptr::null_mut() } else { slab });
        assert!(cell == successor && frame_pointer.read() == frame);
        assert!(heap.partial[probe_domain][probe_class] == other_pointer);
    }
    kani::cover!(!pop && class == 76, "all-class component reaches one-slot final bump unlink");
    kani::cover!(pop && first == capacity - 1 && successor == NO_SLOT, "all-class component reaches arbitrary last freed identity");
    kani::cover!(pop && first > successor as usize && successor != NO_SLOT && count + 2 < capacity,
                 "all-class component reaches nonmonotone head with longer tail premise");
    kani::cover!(domain == if B == 3 { 2 } else { 0 }, "all-class allocation component reaches final policy band");
}

fn release<const B: usize, const P: usize>() {
    let (class, domain) = parameters::<B>();
    let capacity = slots(class);
    let count = kani::any::<u8>() as usize;
    let selected = kani::any::<u8>() as usize;
    let old_head = kani::any::<u16>();
    kani::assume(1 < count && count <= capacity && selected < capacity);
    kani::assume(if count == capacity { old_head == NO_SLOT } else {
        (old_head as usize) < capacity && old_head as usize != selected });
    let mut header = node(domain);
    header.bump = capacity as u16;
    header.live = count as u16;
    header.free = old_head;
    let slab = &mut header as *mut Slab;
    // Release initializes the two-byte word; ownership is not initialization.
    let mut cell = MaybeUninit::<u16>::uninit();
    let pointer = cell.as_mut_ptr().cast::<u8>();
    let frame = kani::any::<u16>();
    let frame_pointer = &frame as *const u16;
    let mut heap = AllocatorHeap::<B, P>::empty();
    let probe_class = kani::any::<u8>() as usize;
    let probe_domain = kani::any::<u8>() as usize;
    kani::assume(probe_class < CLASSES && probe_domain < B && (probe_class != class || probe_domain != domain));
    let mut other = node(probe_domain);
    let other_pointer = &mut other as *mut Slab;
    heap.partial[probe_domain][probe_class] = other_pointer;
    if count < capacity { heap.partial[domain][class] = slab; }
    unsafe {
        let was_full = heap.proof_chain_release_prefix(slab, class);
        assert!(was_full == (count == capacity));
        assert!((*slab).live > 0); // Actual unchanged nonfinal guard, same header.
        heap.proof_chain_released(slab, pointer, selected, class, was_full);
        assert!((*slab).live as usize == count - 1);
        assert!((*slab).bump as usize == capacity);
        assert!((*slab).free as usize == selected);
        assert!(cell.assume_init() == old_head);
        assert!(heap.partial[domain][class] == slab);
        assert!((*slab).previous.is_null() && (*slab).next.is_null());
        assert!((*slab).domain as usize == domain && (*slab).reserved == [0xa5; SLAB_RESERVED]);
        assert!(frame_pointer.read() == frame);
        assert!(heap.partial[probe_domain][probe_class] == other_pointer);
    }
    kani::cover!(count == capacity, "all-class release component reaches full to partial insertion");
    kani::cover!(count + 2 < capacity, "all-class release component admits longer existing chains");
    kani::cover!(class == 58, "all-class release component reaches largest nonfinal-capable class");
    kani::cover!(domain == if B == 3 { 2 } else { 0 }, "all-class release component reaches final policy band");
}

// Native64 Slab has nine reserved bytes: memcmp needs nine steps plus exit.
#[kani::proof] #[kani::unwind(10)]
fn heap_all_class_allocation() { allocation::<2, 1>(); }
#[kani::proof] #[kani::unwind(10)]
fn hinted_all_class_allocation() { allocation::<3, 2>(); }
#[kani::proof] #[kani::unwind(10)]
fn heap_all_class_release() { release::<2, 1>(); }
#[kani::proof] #[kani::unwind(10)]
fn hinted_all_class_release() { release::<3, 2>(); }
