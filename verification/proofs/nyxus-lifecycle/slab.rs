// Included in the production transient module so the harness can observe the
// actual slab header and attach a private aligned span to a HintedHeap.
use std::alloc::AllocError;
use std::cell::RefCell;
use std::mem::MaybeUninit;

#[repr(C, align(256))]
struct Span([MaybeUninit<u8>; 256]);

struct NoPages;
unsafe impl PageSource for NoPages {
    unsafe fn allocate_pages(&mut self, _: usize, _: usize) -> Option<NonNull<u8>> {
        panic!("this class has a partial head");
    }

    unsafe fn release_pages(&mut self, _: NonNull<u8>, _: usize) {
        panic!("the sentinel is still live");
    }
}

// Only this synchronous proof invocation uses the installed heap. Directory
// metadata and pending lists use Global independently of this owner.
thread_local! {
    static HEAP: RefCell<HintedHeap> = const { RefCell::new(HintedHeap::empty()) };
}

pub(crate) fn allocate(layout: Layout) -> Result<NonNull<u8>, AllocError> {
    HEAP.with(|h| {
        let p = unsafe {
            h.borrow_mut()
                .allocate(&mut NoPages, layout, WritePriority::MIXED)
        };
        NonNull::new(p).ok_or(AllocError)
    })
}

pub(crate) unsafe fn deallocate(pointer: NonNull<u8>, layout: Layout) {
    HEAP.with(|h| unsafe {
        h.borrow_mut()
            .release(&mut NoPages, pointer.as_ptr(), layout)
    });
}

pub(crate) struct Witness(*mut Slab);

impl Witness {
    pub(crate) fn base(&self) -> usize {
        self.0.addr()
    }

    pub(crate) fn state(&self) -> (u16, u16, u16) {
        unsafe { ((*self.0).live, (*self.0).bump, (*self.0).free) }
    }

    pub(crate) fn available(&self) -> bool {
        self.state() == (1, 2, 1)
            && self.untouched()
            && unsafe { self.0.cast::<u8>().add(48).cast::<u16>().read() == NO_SLOT }
    }

    pub(crate) fn untouched(&self) -> bool {
        let head = HEAP.with(|h| h.borrow().partial[1][1]);
        unsafe {
            head == self.0
                && (*head).previous.is_null()
                && (*head).next.is_null()
                && (*head).domain == 1
                && head.cast::<u8>().add(32).cast::<u64>().read() == 0x55aa
                && head.cast::<u8>().add(40).cast::<u64>().read() == 0xaa55
        }
    }
}

pub(crate) fn with_span(reuse: bool, f: impl FnOnce(&Witness)) {
    let layout = Layout::new::<crate::PhysicalModule<crate::M>>();
    assert!(
        layout.size() == 16
            && layout.align() == 8
            && small_class(layout) == Some(1)
            && stride(1) == 16
            && slots(1) == 14
            && span_bytes(1) == 256
            && SLAB_HEADER == 32,
        "the physical Store cell belongs to the supplied class one slab"
    );
    let mut image = Span([MaybeUninit::uninit(); 256]);
    let ptr = image.0.as_mut_ptr().cast::<u8>();
    let slab = ptr.cast::<Slab>();
    // Supply one existing live allocation so this trace never needs to
    // manufacture PageSource or page ownership. No typed borrow outlives f.
    unsafe {
        slab.write(Slab {
            previous: core::ptr::null_mut(),
            next: core::ptr::null_mut(),
            live: 1,
            bump: if reuse { 2 } else { 1 },
            free: if reuse { 1 } else { NO_SLOT },
            domain: 1,
            reserved: [0; SLAB_RESERVED],
        });
        ptr.add(32).cast::<u64>().write(0x55aa);
        ptr.add(40).cast::<u64>().write(0xaa55);
        if reuse {
            // Only the link is initialized. Reissue cannot rely on old payload bytes.
            ptr.add(48).cast::<u16>().write(NO_SLOT);
        }
        HEAP.with(|h| h.borrow_mut().link_slab(slab, 1));
    }
    f(&Witness(slab));
    HEAP.with(|h| *h.borrow_mut() = HintedHeap::empty());
}
