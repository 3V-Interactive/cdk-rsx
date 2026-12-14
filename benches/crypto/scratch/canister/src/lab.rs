//! Only this fixture can skip restoration. Its fixed grant lives for one
//! installation. The entire exposed prefix is initialized before first use.
use std::{
    alloc::{Layout, alloc, dealloc},
    cell::RefCell,
    ptr::NonNull,
    slice,
};

struct Lab {
    base: NonNull<u8>,
    layout: Layout,
    len: usize,
}

impl Lab {
    fn new(layout: Layout, len: usize) -> Self {
        assert!(len <= layout.size() && len != 0);
        // SAFETY: nonzero checked layout. Only the initialized prefix will ever
        // be exposed. A short borrow must not touch the rest of the reservation.
        let base = NonNull::new(unsafe { alloc(layout) }).expect("lab allocation");
        unsafe { base.as_ptr().write_bytes(0, len) };
        Self { base, layout, len }
    }

    fn bytes(&mut self) -> &mut [u8] {
        // SAFETY: this live allocation owns the initialized prefix exclusively.
        unsafe { slice::from_raw_parts_mut(self.base.as_ptr(), self.len) }
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        // SAFETY: unique allocation and unchanged original layout.
        unsafe { dealloc(self.base.as_ptr(), self.layout) };
    }
}

thread_local! {
    static LAB: RefCell<Option<Lab>> = const { RefCell::new(None) };
}

pub fn with<R>(cap: usize, len: usize, alignment: usize, f: impl FnOnce(&mut [u8]) -> R) -> R {
    if len == 0 {
        return f(&mut []);
    }
    let layout = Layout::from_size_align(cap, alignment).unwrap();
    LAB.with_borrow_mut(|slot| {
        let lab = slot.get_or_insert_with(|| Lab::new(layout, len));
        assert_eq!((lab.layout, lab.len), (layout, len));
        f(lab.bytes())
    })
}
