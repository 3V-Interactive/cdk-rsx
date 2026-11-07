// Finite native complement: complete public SDK allocate/release, including a
// second live cell and a second live span. This is not an arbitrary-history proof.
use super::*;
use std::cell::Cell;

struct Page<'a> { base: NonNull<u8>, drops: &'a Cell<u8> }
impl Drop for Page<'_> {
    fn drop(&mut self) {
        unsafe { std::alloc::dealloc(self.base.as_ptr(), Layout::from_size_align(PAGE, PAGE).unwrap()); }
        self.drops.set(self.drops.get() + 1);
    }
}
struct Source<'a> { ready: Option<Page<'a>>, active: Option<Page<'a>>, returned: Option<Page<'a>>, issues: u8, releases: u8 }
unsafe impl PageSource for Source<'_> {
    unsafe fn allocate_pages(&mut self, count: usize, align: usize) -> Option<NonNull<u8>> {
        assert_eq!((count, align, self.issues), (1, 1, 0));
        let page = self.ready.take().unwrap(); let result = page.base;
        assert!(self.active.is_none()); self.active = Some(page); self.issues = 1; Some(result)
    }
    unsafe fn release_pages(&mut self, base: NonNull<u8>, count: usize) {
        assert_eq!((count, self.releases), (1, 0)); assert!(self.returned.is_none());
        let page = self.active.take().unwrap(); assert_eq!(base, page.base);
        self.returned = Some(page); self.releases = 1;
    }
}
fn case<const B: usize, const P: usize>(band: usize, pattern: u8, other_span: bool) {
    let drops = Cell::new(0);
    let base = NonNull::new(unsafe { std::alloc::alloc(Layout::from_size_align(PAGE, PAGE).unwrap()) }).unwrap();
    unsafe { base.as_ptr().write_bytes(pattern, PAGE); }
    let mut source = Source { ready: Some(Page { base, drops: &drops }), active: None,
        returned: None, issues: 0, releases: 0 };
    let mut heap = AllocatorHeap::<B,P>::empty();
    let layout = Layout::from_size_align(1,1).unwrap();
    let priority = WritePriority::from_band(band);
    let pointer = unsafe { heap.allocate(&mut source, layout, priority) };
    assert!(!pointer.is_null());
    let second_layout = Layout::from_size_align(if other_span {1024} else {1},1).unwrap();
    let second = unsafe { heap.allocate(&mut source, second_layout, priority) };
    assert!(!second.is_null() && second != pointer);
    unsafe { pointer.write(pattern ^ 0xff); second.write(pattern ^ 0x71); }
    assert_eq!(page_base(pointer).cast::<u8>(), base.as_ptr());
    assert_eq!(page_base(second).cast::<u8>(), base.as_ptr());
    unsafe { heap.release(&mut source, pointer, layout); }
    assert_eq!(source.releases, 0, "another actual live cell/span prevents provider return");
    assert!(source.active.is_some() && source.returned.is_none());
    assert_eq!(unsafe { second.read() }, pattern ^ 0x71, "live neighbor bytes survive release");
    assert_eq!(unsafe { base.as_ptr().add(40000).read() }, pattern, "free exterior byte frame");
    unsafe { heap.release(&mut source, second, second_layout); }
    assert_eq!((source.issues, source.releases), (1, 1));
    assert!(source.active.is_none()); assert_eq!(source.returned.as_ref().unwrap().base, base);
    assert_eq!(unsafe { (*base.as_ptr().cast::<PageHeader>()).live_spans }, 0);
    for bins in heap.pages { for entry in bins { assert!(entry.is_null()); } }
    for heads in heap.partial { for entry in heads { assert!(entry.is_null()); } }
    assert_eq!(drops.get(), 0); drop(source); assert_eq!(drops.get(), 1);
}

// Same-parent native projection witness. The complete byte view begins only
// after the typed Slab reference has ended. A changed cell demonstrates why
// the formal rejoin bridge has a conditional, not unconditional, typed frame.
fn projection_case(pattern: u8) {
    let mut image = SlabPageImage {
        header: PageHeader { previous: ptr::null_mut(), next: ptr::null_mut(), free: [0;8],
            live_spans: 1, available: 0, nonempty_words: 0, band: 0 },
        padding: [core::mem::MaybeUninit::new(pattern);424],
        slab: Slab { previous: ptr::null_mut(), next: ptr::null_mut(), free: u16::MAX,
            bump: 1, live: 1, domain: 0, reserved: [0;9] },
        cells: [core::mem::MaybeUninit::new(pattern);224],
        free_suffix: [core::mem::MaybeUninit::new(pattern);64768],
    };
    let parent = &mut image as *mut SlabPageImage;
    let slab = unsafe { core::ptr::addr_of_mut!((*parent).slab) };
    let cell = unsafe { core::ptr::addr_of_mut!((*parent).cells).cast::<u8>() };
    assert_eq!(slab.cast::<u8>(), unsafe { parent.cast::<u8>().add(512) });
    assert_eq!(cell, unsafe { parent.cast::<u8>().add(544) });
    { let typed = unsafe { &mut *slab }; typed.live -= 1; }
    let payload = unsafe { core::slice::from_raw_parts_mut(slab.cast::<core::mem::MaybeUninit<u8>>(),65024) };
    payload[32] = core::mem::MaybeUninit::new(pattern ^ 0x31);
    let _ = payload;
    assert_eq!(image.slab.live, 0);
    assert_eq!(unsafe { image.cells[0].assume_init() }, pattern ^ 0x31);
    assert!(image.padding.iter().all(|x| unsafe { x.assume_init() } == pattern));
    assert!(image.free_suffix.iter().all(|x| unsafe { x.assume_init() } == pattern));
}
pub fn run() {
    let mut cases=0;
    for pattern in [0xa5u8,0x5a] {
        projection_case(pattern);
        for other in [false,true] {
            case::<2,1>(0,pattern,other); cases+=1;
            for band in 0..3 { case::<3,2>(band,pattern,other); cases+=1; }
        }
    }
    assert_eq!(cases,16);
    println!("FINAL_SLAB_NATIVE_OK cases=16 projections=2");
}
