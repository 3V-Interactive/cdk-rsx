// Finite native complement. Complete actual acquire_span/release_span execute;
// no formal generalization is inferred from this fresh-constructor witness.
use super::*;
use std::cell::Cell;

struct OwnedPage<'a> { base: NonNull<u8>, drops: &'a Cell<u8> }
impl Drop for OwnedPage<'_> {
    fn drop(&mut self) {
        unsafe { std::alloc::dealloc(self.base.as_ptr(), Layout::from_size_align(PAGE, PAGE).unwrap()); }
        self.drops.set(self.drops.get() + 1);
    }
}
struct Source<'a> { ready: Option<OwnedPage<'a>>, active: Option<OwnedPage<'a>>, returned: Option<OwnedPage<'a>>, issues: u8, releases: u8 }
unsafe impl PageSource for Source<'_> {
    unsafe fn allocate_pages(&mut self, count: usize, alignment_pages: usize) -> Option<NonNull<u8>> {
        assert!(count == 1 && alignment_pages == 1 && self.issues == 0 && self.active.is_none());
        let page = self.ready.take().unwrap();
        let base = page.base;
        self.active = Some(page);
        self.issues = 1;
        Some(base)
    }
    unsafe fn release_pages(&mut self, base: NonNull<u8>, count: usize) {
        assert!(count == 1 && self.releases == 0 && self.returned.is_none());
        let page = self.active.take().unwrap();
        assert!(base == page.base);
        self.returned = Some(page);
        self.releases = 1;
    }
}
fn native_parts(parent: *mut PageImage) -> (*mut PageHeader, *mut MaybeUninit<u8>, *mut MaybeUninit<u8>) {
    let header = parent.cast::<PageHeader>();
    let padding = unsafe { core::ptr::addr_of_mut!((*parent).padding).cast::<MaybeUninit<u8>>() };
    let payload = unsafe { core::ptr::addr_of_mut!((*parent).payload).cast::<MaybeUninit<u8>>() };
    let _header_loan = unsafe { &mut *header } as *mut PageHeader;
    let _padding_loan = unsafe { core::slice::from_raw_parts_mut(padding, 424) } as *mut [MaybeUninit<u8>];
    let _payload_loan = unsafe { &mut (&mut (*parent).payload)[..] } as *mut [MaybeUninit<u8>];
    (header, padding, payload)
}
fn case<const B: usize, const P: usize>(band: usize, pattern: u8, order: usize) {
    assert_eq!(core::mem::size_of::<PageHeader>(), 88);
    assert_eq!(core::mem::offset_of!(PageImage, header), 0);
    assert_eq!(core::mem::offset_of!(PageImage, padding), 88);
    assert_eq!(core::mem::offset_of!(PageImage, payload), 512);
    assert_eq!(core::mem::size_of::<PageImage>(), PAGE);
    assert_eq!(core::mem::align_of::<PageImage>(), PAGE);
    let drops = Cell::new(0);
    let base = NonNull::new(unsafe { std::alloc::alloc(Layout::from_size_align(PAGE, PAGE).unwrap()) }).unwrap();
    unsafe { base.as_ptr().write_bytes(pattern, PAGE); }
    let mut source = Source { ready: Some(OwnedPage { base, drops: &drops }), active: None, returned: None, issues: 0, releases: 0 };
    let mut heap = AllocatorHeap::<B, P>::empty();
    let pointer = unsafe { heap.acquire_span(&mut source, order, band) }.unwrap();
    let offset = if order == 0 { 512 } else { 32768 };
    assert_eq!(pointer, unsafe { base.as_ptr().add(offset) });
    assert_eq!(page_base(pointer).cast::<u8>(), base.as_ptr());
    let (header, padding, payload) = native_parts(base.as_ptr().cast());
    assert_eq!(header.cast::<u8>(), base.as_ptr());
    assert_eq!(padding.cast::<u8>(), unsafe { base.as_ptr().add(88) });
    assert_eq!(payload.cast::<u8>(), unsafe { base.as_ptr().add(512) });
    unsafe {
        assert_eq!((*header).live_spans, 1);
        assert_eq!((*header).free, if order == 0 { [8,0,0,0,0,0,2,0x2202000200000002] } else { [0,0,0,0,2,0,2,0x0202000200000002] });
        assert_eq!(((*header).available, (*header).nonempty_words), if order == 0 { (253, 193) } else { (126, 208) });
        assert_eq!((*header).band as usize, page_band::<P>(band));
        pointer.write(pattern ^ 0xff);
    }
    assert_eq!(heap.pages[page_band::<P>(band)][if order == 0 { 7 } else { 6 }], header);
    unsafe { heap.release_span(&mut source, pointer, order); }
    assert!(source.active.is_none() && source.ready.is_none());
    assert_eq!((source.issues, source.releases), (1, 1));
    let returned = source.returned.as_ref().unwrap();
    assert_eq!(returned.base, base);
    for index in 88..PAGE {
        let expected = if index == offset { pattern ^ 0xff } else { pattern };
        assert_eq!(unsafe { returned.base.as_ptr().add(index).read() }, expected);
    }
    assert_eq!(unsafe { (*returned.base.as_ptr().cast::<PageHeader>()).live_spans }, 0);
    for bins in heap.pages { for entry in bins { assert!(entry.is_null()); } }
    for heads in heap.partial { for entry in heads { assert!(entry.is_null()); } }
    assert_eq!(drops.get(), 0);
    drop(source);
    assert_eq!(drops.get(), 1);
}
pub fn run() {
    for pattern in [0xa5u8, 0xd7, 0x55] {
        for order in [0usize, 7] {
            case::<2, 1>(0, pattern, order);
            case::<3, 2>(0, pattern, order);
            case::<3, 2>(1, pattern, order);
            case::<3, 2>(2, pattern, order);
        }
    }
    println!("ALLOCATOR_RETURN_NATIVE_OK cases=24");
}
