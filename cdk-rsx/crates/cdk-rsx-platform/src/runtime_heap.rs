//! Transient allocator controls in their private startup-reset gap partition.
//! The retained Heap has a separate protected bootstrap address. Nothing rounds
//! this header to a page or derives a payload address from its own location.
use crate::{allocation::WritePriority, transient::Heap};
use core::{
    cell::{Cell, UnsafeCell},
    mem::MaybeUninit,
};

#[repr(C)]
pub(crate) struct RuntimeHeap {
    pub(crate) heap: UnsafeCell<Heap>,
    pub(crate) priority: Cell<WritePriority>,
    pub(crate) pool_ready: Cell<bool>,
}
impl RuntimeHeap {
    pub(crate) const fn new() -> Self {
        Self {
            heap: UnsafeCell::new(Heap::empty()),
            priority: Cell::new(WritePriority::MIXED),
            pool_ready: Cell::new(false),
        }
    }
}
#[repr(C)]
struct Storage {
    initialized: Cell<u8>,
    value: UnsafeCell<MaybeUninit<RuntimeHeap>>,
}
impl Storage {
    fn get(&self) -> &RuntimeHeap {
        if self.initialized.get() == 0 {
            // SAFETY: only the one non-reentrant Wasm allocator accesses this
            // header. The native test owns its instance. This pure constructor
            // allocates nothing; publish only after every Heap/flag is written.
            unsafe { (*self.value.get()).write(RuntimeHeap::new()) };
            self.initialized.set(1);
        }
        // SAFETY: initialized above and never reset within an actor lifetime.
        unsafe { (&*self.value.get()).assume_init_ref() }
    }
}
#[cfg(target_family = "wasm")]
pub(crate) fn runtime_heap() -> &'static RuntimeHeap {
    // SAFETY: platform const intervals exclude all other owners, stack and
    // linker data. Canonical prepare zeros the entire gap before Rust starts;
    // Storage's u8/MaybeUninit representation is valid in those zero bytes.
    // The allocator's existing single-thread/non-reentry contract still owns
    // all mutable Heap loans. This changes only the header's fixed address;
    // no live allocation, slab/page header or provider state is relocated.
    let storage = unsafe { &*(crate::profile::HOT_RUNTIME_BASE as *const Storage) };
    storage.get()
}

const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    // No allocator operation needs more alignment than Heap itself. The
    // priority byte and pool-ready flag follow it; only natural tail padding remains.
    let alignment = align_of::<Heap>();
    assert!(size_of::<Cell<WritePriority>>() == 1);
    let end = size_of::<Heap>() + size_of::<Cell<WritePriority>>() + size_of::<Cell<bool>>();
    assert!(align_of::<RuntimeHeap>() == alignment);
    assert!(offset_of!(RuntimeHeap, heap) == 0);
    assert!(offset_of!(RuntimeHeap, priority) == size_of::<Heap>());
    assert!(
        offset_of!(RuntimeHeap, pool_ready) == size_of::<Heap>() + size_of::<Cell<WritePriority>>()
    );
    assert!(size_of::<RuntimeHeap>() == (end + alignment - 1) & !(alignment - 1));
    assert!(size_of::<Storage>() <= crate::profile::HOT_RUNTIME_BYTES);
    assert!(align_of::<Storage>() <= crate::profile::HOT_CONTROL_ALIGNMENT);
    assert!(crate::profile::HOT_RUNTIME_BASE.is_multiple_of(align_of::<Storage>()));
};

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn actual_runtime_header_has_only_natural_padding_and_fresh_flags() {
        let header = RuntimeHeap::new();
        assert_eq!(align_of::<RuntimeHeap>(), align_of::<Heap>());
        assert_eq!(size_of::<RuntimeHeap>(), 1304);
        assert_eq!(align_of::<RuntimeHeap>(), 8);
        assert_eq!(header.priority.get(), WritePriority::MIXED);
        assert!(!header.pool_ready.get());
        header.priority.set(WritePriority::WRITE_HOT);
        assert!(!header.pool_ready.get());
        header.pool_ready.set(true);
        assert_eq!(header.priority.get(), WritePriority::WRITE_HOT);
    }
    #[test]
    fn startup_storage_initializes_once_without_resetting_live_header_flags() {
        let storage = Storage {
            initialized: Cell::new(0),
            value: UnsafeCell::new(MaybeUninit::uninit()),
        };
        let first = storage.get();
        first.priority.set(WritePriority::WRITE_HOT);
        first.pool_ready.set(true);
        let second = storage.get();
        assert!(core::ptr::eq(first, second));
        assert_eq!(second.priority.get(), WritePriority::WRITE_HOT);
        assert!(second.pool_ready.get());
    }
}
