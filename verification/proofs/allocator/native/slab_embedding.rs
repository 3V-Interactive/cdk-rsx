// Witnesses compile under the COMPLETE unmodified SDK transient module.
use super::*;
use core::mem::MaybeUninit;
include!("../shared/slab_embedding_source.rs");

struct NoPages;
unsafe impl PageSource for NoPages {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> {
        panic!("existing slab path unexpectedly allocates a page")
    }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        panic!("nonfinal slab path unexpectedly releases its page")
    }
}
fn image(free: u16, bump: u16, live: u16) -> SlabImage {
    SlabImage { header: Slab { previous: ptr::null_mut(), next: ptr::null_mut(), free,
        bump, live, domain: 0, reserved: [0xa7; SLAB_RESERVED] },
        payload: [MaybeUninit::new(0x93); 480] }
}
fn header_frame(slab: *mut Slab, bump: u16, live: u16, free: u16) {
    let header = unsafe { &*slab };
    assert_eq!((header.bump, header.live, header.free), (bump, live, free));
    assert_eq!(header.domain, 0);
    assert_eq!(header.reserved, [0xa7; SLAB_RESERVED]);
}
fn owning(class: usize, bump: u16) {
    let width = stride(class);
    let request = if class == 0 { 1 } else { 121 };
    let layout = Layout::from_size_align(request, 1).unwrap();
    assert_eq!(small_class(layout), Some(class));
    let mut first = image(2, bump, bump - 2);
    let mut second = image(NO_SLOT, 1, 1);
    let mut third = image(NO_SLOT, 1, 1);
    first.payload[0].write(255); first.payload[1].write(255);
    first.payload[2 * width].write(0); first.payload[2 * width + 1].write(0);
    first.payload[width].write(0xa5);
    first.payload[2 * width - 1].write(0xe1);
    first.payload[width - 1].write(0xd0);
    first.payload[3 * width - 1].write(0xd2);
    let (a, payload) = slab_image_parts(&mut first);
    let (b, b_payload) = slab_image_parts(&mut second);
    let (c, c_payload) = slab_image_parts(&mut third);
    unsafe { (*a).next = b; (*b).previous = a; (*b).next = c; (*c).previous = b; }
    let mut heap = Heap::empty(); heap.partial[0][class] = a;
    // Shared raw parent origins predate the disjoint requested/padding loans.
    let neighbor = unsafe { core::slice::from_raw_parts_mut(payload.add(width), request) };
    let neighbor_padding = unsafe { core::slice::from_raw_parts_mut(payload.add(width + request), width - request) };
    let outside = unsafe { core::slice::from_raw_parts_mut(payload.add(span_bytes(class) - SLAB_HEADER), 512 - span_bytes(class)) };
    let rest = unsafe { core::slice::from_raw_parts_mut(payload.add(3 * width), span_bytes(class) - SLAB_HEADER - 3 * width) };
    let other_b = unsafe { core::slice::from_raw_parts_mut(b_payload, 480) };
    let other_c = unsafe { core::slice::from_raw_parts_mut(c_payload, 480) };
    let expected_rest: Vec<u8> = rest.iter().map(|x| unsafe { x.assume_init() }).collect();
    let pointer2 = unsafe { heap.allocate(&mut NoPages, layout, WritePriority::MIXED) };
    assert_eq!(pointer2, unsafe { a.cast::<u8>().add(32 + 2 * width) });
    header_frame(a, bump, bump - 1, 0);
    let user2 = unsafe { core::slice::from_raw_parts_mut(pointer2.cast::<MaybeUninit<u8>>(), request) };
    let padding2 = unsafe { core::slice::from_raw_parts_mut(pointer2.add(request).cast::<MaybeUninit<u8>>(), width - request) };
    user2[0].write(0x5a);
    let pointer0 = unsafe { heap.allocate(&mut NoPages, layout, WritePriority::MIXED) };
    assert_eq!(pointer0, unsafe { a.cast::<u8>().add(32) }); assert_ne!(pointer0, pointer2);
    header_frame(a, bump, bump, NO_SLOT);
    let user0 = unsafe { core::slice::from_raw_parts_mut(pointer0.cast::<MaybeUninit<u8>>(), request) };
    let padding0 = unsafe { core::slice::from_raw_parts_mut(pointer0.add(request).cast::<MaybeUninit<u8>>(), width - request) };
    user0[0].write(0xc0);
    assert_eq!(unsafe { user2[0].assume_init() }, 0x5a);
    assert_eq!(unsafe { padding2[width - request - 1].assume_init() }, 0xd2);
    // The checks above are the last uses of user2 and padding2. Their native
    // reference lifetimes end here by non-lexical lifetime analysis; this
    // finite witness does not establish a universal Rust alias-model law.
    unsafe { heap.release(&mut NoPages, pointer2, layout); }
    header_frame(a, bump, bump - 1, 2);
    assert_eq!(unsafe { pointer2.cast::<u16>().read() }, NO_SLOT);
    let reused = unsafe { heap.allocate(&mut NoPages, layout, WritePriority::MIXED) };
    assert_eq!(reused, pointer2); assert_ne!(reused, pointer0);
    header_frame(a, bump, bump, NO_SLOT);
    assert_eq!(unsafe { user0[0].assume_init() }, 0xc0);
    assert_eq!(unsafe { padding0[width - request - 1].assume_init() }, 0xd0);
    assert_eq!(unsafe { neighbor[0].assume_init() }, 0xa5);
    assert_eq!(unsafe { neighbor_padding[width - request - 1].assume_init() }, 0xe1);
    assert!(other_b.iter().chain(other_c.iter()).all(|x| unsafe { x.assume_init() } == 0x93));
    assert!(outside.iter().all(|x| unsafe { x.assume_init() } == 0x93));
    assert_eq!(rest.iter().map(|x| unsafe { x.assume_init() }).collect::<Vec<_>>(), expected_rest);
    for domain in 0..2 { for query in 0..CLASSES {
        assert_eq!(heap.partial[domain][query], if domain == 0 && query == class {
            if bump as usize == slots(class) { b } else { a }
        } else { ptr::null_mut() });
    }}
    for bin in 0..ORDERS { assert!(heap.pages[0][bin].is_null()); }
}
fn populated(class: usize) {
    let mut a_image = image(NO_SLOT, 1, 1);
    let mut b_image = image(NO_SLOT, 1, 1);
    let mut c_image = image(NO_SLOT, 1, 1);
    let (a, _) = slab_image_parts(&mut a_image);
    let (b, _) = slab_image_parts(&mut b_image);
    let (c, _) = slab_image_parts(&mut c_image);
    unsafe { (*a).next = b; (*b).previous = a; (*b).next = c; (*c).previous = b; }
    let mut heap = Heap::empty(); heap.partial[0][class] = a;
    unsafe {
        heap.unlink_slab(b, class);
        assert_eq!((*a).next, c); assert_eq!((*c).previous, a);
        heap.link_slab(b, class);
        assert_eq!(heap.partial[0][class], b);
        assert_eq!((*a).previous, b);
        heap.unlink_slab(c, class);
        assert!((*a).next.is_null());
        heap.unlink_slab(b, class);
        assert_eq!(heap.partial[0][class], a);
        assert!((*a).previous.is_null() && (*a).next.is_null());
        for slab in [a,b,c] { header_frame(slab, 1, 1, NO_SLOT); }
    }
}
pub fn native_all() {
    for bump in [3,7,28] { owning(0,bump); }
    owning(15,3); populated(0); populated(15);
    println!("SLAB_EMBEDDING_NATIVE_OK");
}
