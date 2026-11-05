// Minimal actual-source representation comparison. The byte-slab/typed-heap
// case is an explicitly UNQUALIFIED pinned-Kani discrepancy, not an SDK bug.
use super::*;
use core::mem::MaybeUninit;

fn node() -> Slab {
    Slab { previous: ptr::null_mut(), next: ptr::null_mut(), free: NO_SLOT,
        bump: 1, live: 1, domain: 2, reserved: [0; SLAB_RESERVED] }
}
#[repr(C, align(512))]
struct HeaderImage(MaybeUninit<[u8; 512]>);
#[repr(C, align(16))]
struct HeapImage(MaybeUninit<[u8; core::mem::size_of::<HintedHeap>()]>);

#[cfg_attr(kani, kani::proof)]
fn typed_header_and_heap() {
    let mut heap = HintedHeap::empty();
    let mut slab = node();
    let mut head = node();
    heap.partial[2][0] = &mut head;
    unsafe { heap.link_slab(&mut slab, 0) };
    #[cfg(kani)] kani::cover!(true, "typed native representation reaches postcondition");
    assert!(heap.partial[2][0] == &mut slab);
}

#[cfg_attr(kani, kani::proof)]
fn byte_header_and_typed_heap() {
    let mut header_image = HeaderImage(MaybeUninit::uninit());
    let slab = header_image.0.as_mut_ptr().cast::<Slab>();
    unsafe { slab.write(node()) };
    let mut heap = HintedHeap::empty();
    let mut head = node();
    heap.partial[2][0] = &mut head;
    unsafe { heap.link_slab(slab, 0) };
    #[cfg(kani)] kani::cover!(true, "mixed native representation reaches disputed postcondition");
    assert!(heap.partial[2][0] == slab, "UNQUALIFIED_KANI_BYTE_HEADER_BIN");
}

#[cfg_attr(kani, kani::proof)]
fn byte_header_and_heap() {
    let mut header_image = HeaderImage(MaybeUninit::uninit());
    let slab = header_image.0.as_mut_ptr().cast::<Slab>();
    unsafe { slab.write(node()) };
    let mut heap_image = HeapImage(MaybeUninit::uninit());
    let heap_pointer = heap_image.0.as_mut_ptr().cast::<HintedHeap>();
    unsafe { heap_pointer.write(HintedHeap::empty()) };
    let heap = unsafe { &mut *heap_pointer };
    let mut head = node();
    heap.partial[2][0] = &mut head;
    unsafe { heap.link_slab(slab, 0) };
    #[cfg(kani)] kani::cover!(true, "byte-owned native representation reaches postcondition");
    assert!(heap.partial[2][0] == slab);
}

// The opposite property is false for the unchanged SDK operation. Checking it
// separates a mere false alarm from acceptance of an incorrect postcondition.
#[cfg_attr(kani, kani::proof)]
fn false_property_typed_header_and_heap() {
    let mut heap = HintedHeap::empty();
    let mut slab = node();
    let mut head = node();
    heap.partial[2][0] = &mut head;
    unsafe { heap.link_slab(&mut slab, 0) };
    #[cfg(kani)] kani::cover!(true, "typed representation reaches false retained-head property");
    assert!(heap.partial[2][0] == &mut head, "FALSE_PROPERTY_TYPED_BIN_RETAINED");
}

#[cfg_attr(kani, kani::proof)]
fn false_property_byte_header_and_typed_heap() {
    let mut header_image = HeaderImage(MaybeUninit::uninit());
    let slab = header_image.0.as_mut_ptr().cast::<Slab>();
    unsafe { slab.write(node()) };
    let mut heap = HintedHeap::empty();
    let mut head = node();
    heap.partial[2][0] = &mut head;
    unsafe { heap.link_slab(slab, 0) };
    #[cfg(kani)] kani::cover!(true, "mixed representation reaches false retained-head property");
    assert!(heap.partial[2][0] == &mut head, "FALSE_PROPERTY_MIXED_BIN_RETAINED");
}

#[cfg_attr(kani, kani::proof)]
fn false_property_byte_header_and_heap() {
    let mut header_image = HeaderImage(MaybeUninit::uninit());
    let slab = header_image.0.as_mut_ptr().cast::<Slab>();
    unsafe { slab.write(node()) };
    let mut heap_image = HeapImage(MaybeUninit::uninit());
    let heap_pointer = heap_image.0.as_mut_ptr().cast::<HintedHeap>();
    unsafe { heap_pointer.write(HintedHeap::empty()) };
    let heap = unsafe { &mut *heap_pointer };
    let mut head = node();
    heap.partial[2][0] = &mut head;
    unsafe { heap.link_slab(slab, 0) };
    #[cfg(kani)] kani::cover!(true, "byte-owned representation reaches false retained-head property");
    assert!(heap.partial[2][0] == &mut head, "FALSE_PROPERTY_BYTE_BIN_RETAINED");
}

#[cfg(not(kani))]
pub fn native_all() {
    match std::env::args().nth(1).as_deref() {
        Some("false-typed") => return false_property_typed_header_and_heap(),
        Some("false-mixed") => return false_property_byte_header_and_typed_heap(),
        Some("false-byte") => return false_property_byte_header_and_heap(),
        Some(_) => panic!("unknown representation mode"),
        None => {},
    }
    typed_header_and_heap();
    byte_header_and_typed_heap();
    byte_header_and_heap();
    println!("SLAB_RELEASE_REPRESENTATIONS_NATIVE_PASS");
}
