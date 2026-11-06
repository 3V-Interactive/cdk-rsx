// Separate finite complement uses complete unchanged production algorithms,
// including real acquire_span/release_span and PageSource return.
use super::*;
use core::mem::MaybeUninit;
#[repr(C, align(65536))]
struct PageImage { bytes: [MaybeUninit<u8>; PAGE] }
struct Resource<'a> {
    storage: &'a mut MaybeUninit<PageImage>,
    base: NonNull<u8>, active: bool, allocations: u8, returns: u8,
}
impl<'a> Resource<'a> {
    fn new(storage: &'a mut MaybeUninit<PageImage>) -> Self {
        let base = NonNull::new(storage.as_mut_ptr().cast()).unwrap();
        Self { storage, base, active: false, allocations: 0, returns: 0 }
    }
    fn finish(self) -> &'a mut MaybeUninit<PageImage> {
        assert!(!self.active && self.allocations == 1 && self.returns == 1);
        assert_eq!(self.storage.as_ptr().cast::<u8>(), self.base.as_ptr());
        self.storage
    }
}
unsafe impl PageSource for Resource<'_> {
    unsafe fn allocate_pages(&mut self, count: usize, alignment: usize) -> Option<NonNull<u8>> {
        assert!(count == 1 && alignment == 1 && !self.active && self.allocations == 0);
        self.active = true;
        self.allocations = 1;
        Some(self.base)
    }
    unsafe fn release_pages(&mut self, base: NonNull<u8>, count: usize) {
        assert!(base == self.base && count == 1 && self.active && self.returns == 0);
        self.active = false;
        self.returns = 1;
    }
}
fn case<const B: usize, const P: usize>(priority: u8, value: u8) {
    let mut storage = MaybeUninit::<PageImage>::uninit();
    let mut source = Resource::new(&mut storage);
    let base = source.base.as_ptr();
    assert!(base.addr().is_multiple_of(PAGE));
    let mut heap = AllocatorHeap::<B, P>::empty();
    let layout = Layout::from_size_align(1, 1).unwrap();
    let domain = if B == 2 { 0 } else { WritePriority(priority).band() };
    // Exhaustively frame every non-header, non-selected-span byte in this
    // finite native case. No page initialization or copying is imported as proof.
    unsafe { for i in 768..PAGE { base.add(i).write(value); } }
    let pointer = unsafe { heap.allocate(&mut source, layout, WritePriority(priority)) };
    let slab = unsafe { base.add(512).cast::<Slab>() };
    assert_eq!(pointer, unsafe { base.add(544) });
    assert!(unsafe { (*slab).free == NO_SLOT && (*slab).bump == 1 && (*slab).live == 1 });
    assert!(unsafe { (*slab).reserved == [0; SLAB_RESERVED] && (*slab).domain as usize == domain });
    unsafe { pointer.write(value); heap.release(&mut source, pointer, layout); }
    assert!(heap.partial.iter().flatten().all(|p| p.is_null()));
    assert!(heap.pages.iter().flatten().all(|p| p.is_null()));
    let returned = source.finish();
    let rejoined = returned.as_mut_ptr().cast::<u8>();
    assert_eq!(rejoined, base);
    unsafe { for i in 768..PAGE { assert_eq!(rejoined.add(i).read(), value); } }
}
pub fn run() {
    for value in [0, 0xa5, 0xff] {
        case::<2, 1>(128, value);
        for priority in [0, 128, 255] { case::<3, 2>(priority, value); }
    }
    println!("SLAB_LIFETIME_ACTUAL_NATIVE_OK");
}
