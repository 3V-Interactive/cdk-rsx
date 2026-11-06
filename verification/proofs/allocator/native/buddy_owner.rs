// Included as a child after the complete unmodified SDK transient module.
use super::*;
include!("../shared/buddy_owner_source.rs");

struct NoPages;
unsafe impl PageSource for NoPages {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> {
        panic!("existing singleton bin must not allocate a page")
    }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        panic!("existing live spans must not release their page")
    }
}

fn run(order: usize) {
    let mut image = PageImage {
        header: PageHeader { previous: ptr::null_mut(), next: ptr::null_mut(),
            free: [0, 0, 0, 0, 0, 0, 0, 0x2000000000000000],
            live_spans: 6, available: 128, nonempty_words: 128, band: 0 },
        padding: [MaybeUninit::uninit(); HEADER_PADDING],
        payload: [MaybeUninit::uninit(); PAYLOAD_BYTES],
    };
    image.payload[0].write(0xa5);
    let (page, payload) = page_parts(&mut image);
    let mut heap = Heap::empty();
    heap.pages[0][7] = page;
    let pointer = unsafe { heap.acquire_span(&mut NoPages, order, 0) }.unwrap();
    assert_eq!(pointer, unsafe { page.cast::<u8>().add(32768) });
    assert_eq!(unsafe { (*page).live_spans }, 7);
    for bin in 0..ORDERS {
        assert_eq!(heap.pages[0][bin], if order == 6 && bin == 6 { page } else { ptr::null_mut() });
    }
    // All pointers originate at the whole PageImage before these disjoint loans.
    let old = unsafe { core::slice::from_raw_parts_mut(payload, 32256) };
    let selected = unsafe { core::slice::from_raw_parts_mut(pointer.cast::<MaybeUninit<u8>>(), 256 << order) };
    let free_length = if order == 6 { 16384 } else { 0 };
    let remaining = unsafe { core::slice::from_raw_parts_mut(pointer.add(256 << order).cast::<MaybeUninit<u8>>(), free_length) };
    selected[0].write(0x5a);
    assert_eq!(unsafe { old[0].assume_init() }, 0xa5);
    assert_eq!(unsafe { selected[0].assume_init() }, 0x5a);
    assert_eq!(remaining.len(), free_length);
}

pub fn native_all() {
    run(6);
    run(7);
    println!("BUDDY_OWNER_NATIVE_OK");
}
