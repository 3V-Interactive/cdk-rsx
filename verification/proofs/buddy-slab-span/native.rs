// Native complement: include the complete unchanged SDK transient module first.
use super::*;
include!("../allocator/shared/buddy_owner_source.rs");

struct NoPages;
unsafe impl PageSource for NoPages {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> {
        panic!("supplied existing singleton must not request a fresh page")
    }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        panic!("six preexisting live spans prevent page return")
    }
}

fn image() -> PageImage {
    PageImage {
        header: PageHeader { previous: ptr::null_mut(), next: ptr::null_mut(),
            free: [0, 0, 0, 0, 0, 0, 0, 0x2000000000000000],
            live_spans: 6, available: 128, nonempty_words: 128, band: 0 },
        padding: [MaybeUninit::uninit(); HEADER_PADDING],
        payload: [MaybeUninit::new(0xd7); PAYLOAD_BYTES],
    }
}

fn span(order: usize) {
    let mut image = image();
    let (page, payload) = page_parts(&mut image);
    let mut heap = Heap::empty();
    heap.pages[0][7] = page;
    let pointer = unsafe { heap.acquire_span(&mut NoPages, order, 0) }.unwrap();
    assert_eq!(pointer, unsafe { page.cast::<u8>().add(32768) });
    let expected = if order == 0 {
        [0, 0, 2, 0, 0, 2, 0x0000000200000000, 0x0820020000020000]
    } else {
        [0, 0, 0, 0, 0, 2, 0x0000000200000000, 0x0820020000020000]
    };
    assert_eq!(unsafe { (*page).free }, expected);
    assert_eq!(unsafe { (*page).live_spans }, 7);
    assert_eq!(unsafe { (*page).available }, if order == 0 { 127 } else { 126 });
    assert_eq!(unsafe { (*page).nonempty_words }, if order == 0 { 228 } else { 224 });
    for bin in 0..ORDERS {
        assert_eq!(heap.pages[0][bin], if bin == 6 { page } else { ptr::null_mut() });
    }
    // All derived origins precede the disjoint safe subloans. No PageImage
    // reborrow takes place while a derived loan remains live.
    let size = 256 << order;
    let old = unsafe { core::slice::from_raw_parts_mut(payload, 32256) };
    let selected = unsafe { core::slice::from_raw_parts_mut(pointer.cast::<MaybeUninit<u8>>(), size) };
    let complement = unsafe { core::slice::from_raw_parts_mut(pointer.add(size).cast::<MaybeUninit<u8>>(), 32768 - size) };
    selected[0].write(0x5a);
    assert_eq!(old.len(), 32256);
    assert_eq!(selected.len(), if order == 0 { 256 } else { 512 });
    assert_eq!(complement.len(), if order == 0 { 32512 } else { 32256 });
    assert!(old.iter().all(|byte| unsafe { byte.assume_init() } == 0xd7));
    assert!(complement.iter().all(|byte| unsafe { byte.assume_init() } == 0xd7));
    assert_eq!(unsafe { selected[0].assume_init() }, 0x5a);
}

fn actual_allocate(class: usize, size: usize, order: usize) {
    let mut image = image();
    let (page, payload) = page_parts(&mut image);
    let mut heap = Heap::empty();
    heap.pages[0][7] = page;
    let request = Layout::from_size_align(size, 1).unwrap();
    assert_eq!(small_class(request), Some(class));
    assert_eq!(span_order(class), order);
    let user = unsafe { heap.allocate(&mut NoPages, request, WritePriority(128)) };
    let slab = unsafe { page.cast::<u8>().add(32768).cast::<Slab>() };
    assert_eq!(user, unsafe { slab.cast::<u8>().add(32) });
    assert_eq!(heap.partial[0][class], slab);
    assert_eq!(unsafe { (*slab).free }, NO_SLOT);
    assert_eq!(unsafe { (*slab).bump }, 1);
    assert_eq!(unsafe { (*slab).live }, 1);
    assert_eq!(unsafe { (*slab).domain }, 0);
    assert_eq!(unsafe { (*slab).reserved }, [0; SLAB_RESERVED]);
    unsafe { user.write(0x5a) };
    let length = 256 << order;
    // Class0 owns32+224, not an invented512-byte object. The upper bytes
    // remain the buddy complement; class15 retains its96-byte inner tail.
    let after = unsafe { core::slice::from_raw_parts(payload.add(32256 + length), 32768 - length) };
    assert!(after.iter().all(|byte| unsafe { byte.assume_init() } == 0xd7));
    if class == 15 {
        let tail = unsafe { core::slice::from_raw_parts(slab.cast::<u8>().add(416), 96) };
        assert!(tail.iter().all(|&byte| byte == 0xd7));
    }
}

pub fn native_all() {
    span(0);
    span(1);
    actual_allocate(0, 1, 0);
    actual_allocate(15, 121, 1);
    println!("BUDDY_SLAB_SPAN_NATIVE_OK");
}
