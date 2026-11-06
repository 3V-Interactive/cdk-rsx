// The production initializer/allocation/release/list fragments are appended by
// the runner without changes. The only new release_span is the explicit local
// consuming resource seam below, not the SDK buddy/provider implementation.
use super::*;
use core::mem::MaybeUninit;

#[repr(C, align(256))]
pub struct SpanImage { bytes: [MaybeUninit<u8>; 256] }

// No typed Slab exists when this non-Copy owner is supplied.
struct SpanOwner<'a> { storage: &'a mut MaybeUninit<SpanImage> }
impl<'a> SpanOwner<'a> {
    fn base(&mut self) -> *mut u8 { self.storage.as_mut_ptr().cast() }
}
struct SpanHeap<'a, const B: usize, const P: usize> {
    partial: [[*mut Slab; CLASSES]; B],
    pages: [[*mut PageHeader; ORDERS]; P],
    owned: Option<SpanOwner<'a>>,
    returned: Option<SpanOwner<'a>>,
    origin: *mut u8,
    returns: u8,
}
impl<'a, const B: usize, const P: usize> SpanHeap<'a, B, P> {
    fn new(storage: &'a mut MaybeUninit<SpanImage>) -> Self {
        let mut owner = SpanOwner { storage };
        let origin = owner.base();
        Self { partial: [[ptr::null_mut(); CLASSES]; B], pages: [[ptr::null_mut(); ORDERS]; P],
            owned: Some(owner), returned: None, origin, returns: 0 }
    }
    // Checked resource implementation: validate exact same backing storage and
    // move its unique mutable owner to the return slot. It does not model buddy
    // state, coalescing or PageSource. The source-exact caller is checked here.
    unsafe fn release_span(&mut self, _: &mut impl PageSource, block: *mut u8, order: usize) {
        assert!(block == self.origin && order == 0, "same owned span and exact order");
        assert!(self.owned.is_some() && self.returned.is_none() && self.returns == 0,
            "one unreleased exclusive span resource");
        let mut owner = self.owned.take().unwrap();
        assert!(owner.base() == block, "returned resource has the selected origin");
        self.returned = Some(owner);
        self.returns = 1;
    }
    fn finish(mut self) -> &'a mut MaybeUninit<SpanImage> {
        assert!(self.owned.is_none() && self.returns == 1, "consumed active span owner");
        let mut owner = self.returned.take().unwrap();
        assert!(owner.base() == self.origin, "same storage after resource handoff");
        owner.storage
    }
    fn issue(&mut self, priority: WritePriority) -> Live<'_, 'a, B, P> {
        let domain = if B == 2 { 0 } else { priority.band() };
        assert!(domain < B && self.returns == 0 && self.owned.is_some());
        assert!(self.partial[domain][0].is_null(), "actual new-span branch has no partial slab");
        let pointer = unsafe { self.proof_new_span(self.origin.cast(), 0, domain) };
        Live { heap: self, pointer }
    }
}

// The ordinary Rust move and lifetime checker prevents duplicate consuming
// release or parent-owner access while this ticket's mutable borrow is live.
struct Live<'h, 'a, const B: usize, const P: usize> {
    heap: &'h mut SpanHeap<'a, B, P>, pointer: *mut u8,
}
impl<const B: usize, const P: usize> Live<'_, '_, B, P> {
    fn release(self) {
        let slab = span_base(self.pointer, 0).cast::<Slab>();
        unsafe { self.heap.proof_small_release(&mut NoPages, self.pointer, slab, 0) };
    }
}
struct NoPages;
unsafe impl PageSource for NoPages {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> {
        panic!("local span seam never allocates provider pages")
    }
    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        panic!("local span seam never returns provider pages")
    }
}

struct Outcome { same_origin: bool, neighbors: bool, returns: u8 }
fn lifecycle<const B: usize, const P: usize>(priority: u8, frame: u8, offset: u8, value: u8) -> Outcome {
    assert!(core::mem::size_of::<Slab>() == 32 && SLAB_RESERVED == 9);
    assert!(core::mem::size_of::<SpanImage>() == 256 && core::mem::align_of::<SpanImage>() == 256);
    assert!(slots(0) == 28 && stride(0) == 8 && span_bytes(0) == 256 && span_order(0) == 0);
    let layout = Layout::from_size_align(1, 1).unwrap();
    assert!(small_class(layout) == Some(0));
    let domain = if B == 2 { 0 } else { WritePriority(priority).band() };
    let mut storage = MaybeUninit::<SpanImage>::uninit();
    let mut before = MaybeUninit::<SpanImage>::uninit();
    let mut after = MaybeUninit::<SpanImage>::uninit();
    let prefix = before.as_mut_ptr().cast::<u8>();
    let suffix = after.as_mut_ptr().cast::<u8>();
    unsafe { prefix.add(offset as usize).write(frame); suffix.add(offset as usize).write(frame) };
    let mut heap = SpanHeap::<B, P>::new(&mut storage);
    let origin = heap.origin;
    assert!(origin.addr().is_multiple_of(256));
    // All offsets in [33,256) frame every payload byte outside the one-byte
    // request, including its seven padding bytes. Last-live release never
    // prepends a free-cell link.
    let tail = 33 + (offset as usize % 223);
    unsafe { origin.add(tail).write(frame) };
    let live = heap.issue(WritePriority(priority));
    assert!(live.pointer == unsafe { origin.add(32) }, "issued allocation has same fresh span origin");
    let slab = origin.cast::<Slab>();
    assert!(span_base(live.pointer, 0) == origin && page_band::<P>(domain) < P);
    unsafe {
        assert!((*slab).previous.is_null() && (*slab).next.is_null());
        assert!((*slab).free == NO_SLOT && (*slab).bump == 1 && (*slab).live == 1);
        assert!((*slab).domain as usize == domain && (*slab).reserved == [0; SLAB_RESERVED],
            "actual typed header initialized including all reserved bytes");
        assert!(live.heap.partial[domain][0] == slab);
        live.pointer.write(value);
        assert!(live.pointer.read() == value, "requested byte belongs to issued allocation");
        assert!(origin.add(tail).read() == frame, "unused cell bytes survive construction");
    }
    live.release();
    assert!(heap.owned.is_none() && heap.returned.is_some() && heap.returns == 1);
    assert!(heap.partial[domain][0].is_null(), "last allocation unlinks the slab");
    // Query every untouched partial head and every page bin without a scan.
    let other_class = offset as usize % CLASSES;
    assert!(heap.partial[domain][other_class].is_null(), "all selected-domain heads are empty");
    let other_band = (offset as usize / CLASSES) % B;
    assert!(heap.partial[other_band][other_class].is_null(), "other partial heads retain null frames");
    assert!(heap.pages[(offset as usize / ORDERS) % P][offset as usize % ORDERS].is_null(), "page-bin frame");
    let returns = heap.returns;
    let returned = heap.finish();
    let returned_base = returned.as_mut_ptr().cast::<u8>();
    assert!(returned_base == origin, "exclusive owner rejoins the same physical span");
    let slab = returned_base.cast::<Slab>();
    unsafe {
        assert!((*slab).live == 0 && (*slab).bump == 1 && (*slab).free == NO_SLOT);
        assert!((*slab).reserved == [0; SLAB_RESERVED]);
        assert!(returned_base.add(32).read() == value, "last release preserves requested bytes at return");
        assert!(returned_base.add(tail).read() == frame, "unused cell complement survives final handoff");
        assert!(prefix.add(offset as usize).read() == frame && suffix.add(offset as usize).read() == frame,
            "unrelated physical neighbor resources survive");
    }
    Outcome { same_origin: returned_base == origin, neighbors: unsafe {
        prefix.add(offset as usize).read() == frame && suffix.add(offset as usize).read() == frame }, returns }
}
