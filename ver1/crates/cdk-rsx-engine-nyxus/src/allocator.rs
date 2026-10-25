use core::{
    alloc::Layout,
    any::TypeId,
    ops::Range,
    ptr::{self, NonNull},
};
use std::alloc::{AllocError, Allocator, AllocatorClone, GlobalAlloc, StaticAllocator};

// This is the same pinned allocation algorithm used by the platform. Its
// concrete private types are an explicit root of the separate ABI certificate.
use cdk_rsx_platform::transient::{self as heap, HintedHeap as Heap, PageSource};

pub const PAGE_BYTES: usize = 65_536;
pub const MARK_OFFSET: usize = 64;
pub const HEAP_OFFSET: usize = 256;
pub const HEAP_END: usize = 4096;
pub const ALLOCATOR_FORMAT: u64 = 0x33414e4552415253;
/// Source-qualified class/page-bin algorithms, separately from layout facts.
/// The build-time ABI recipe hashes this source; it is not persisted data.
#[doc(hidden)]
pub const ALLOCATOR_RECIPE_SOURCE: &str = heap::RECIPE_SOURCE;
const _: () = assert!(size_of::<Heap>() <= HEAP_END - HEAP_OFFSET);

/// Compiler-private allocator representation root for the build-time ABI guard.
/// Certification must include its pointees, class algorithms and page provider.
#[doc(hidden)]
pub const fn allocator_layout_types() -> [TypeId; 3] {
    heap::physical_types()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArenaError {
    Uninitialized,
    AlreadyInitialized,
    FormatMismatch,
    Provider,
}
impl core::fmt::Display for ArenaError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ArenaError {}

/// Nyxus is the process-global persistent-heap allocation authority. Moving, dropping and
/// cloning this ZST do not change or invalidate any allocation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Nyxus;

/// Optional allocator adapter for dedicated probes. Ordinary applications keep
/// the platform transient allocator as Global and use `Nyxus` explicitly.
#[derive(Clone, Copy, Debug, Default)]
pub struct NyxusAllocator;

/// Initialize a fresh Nyxus Heap. A repeated call in this opening is inert;
/// a saved allocator requires guarded `reopen` and is never reset here.
/// Native builds use one independent System-backed Heap for the process.
pub fn initialize() -> Result<(), ArenaError> {
    backend::initialize()
}

/// Reopen the same Nyxus allocation authority without changing its Heap.
/// Native support retains the process image and does not simulate Wasm startup.
///
/// # Safety
/// The generated early/raw guard must first accept the complete compiled
/// allocator/provider ABI and quiescent handoff. No other retained provider
/// capability may exist. An identical magic, size or compiler hash alone is not
/// a sufficient certificate for Heap/private-node interpretation.
pub unsafe fn reopen() -> Result<(), ArenaError> {
    // SAFETY: forwards the guarded-format and sole-authority obligations.
    unsafe { backend::reopen() }
}

/// Whether all bytes belong to the retained page domain in this opening.
/// This is not an allocation identity, liveness proof or permission to access
/// bytes. Module generations and scoped typed loans supply those proofs.
pub fn contains(range: Range<usize>) -> bool {
    backend::contains(range)
}

fn fatal() -> ! {
    #[cfg(target_arch = "wasm32")]
    core::arch::wasm32::unreachable();
    #[cfg(target_arch = "wasm64")]
    core::arch::wasm64::unreachable();
    #[cfg(not(target_family = "wasm"))]
    std::process::abort()
}

fn slice(pointer: NonNull<u8>, size: usize) -> NonNull<[u8]> {
    NonNull::slice_from_raw_parts(pointer, size)
}

// SAFETY: the sole Heap returns disjoint aligned live storage. It cannot be
// reset through safe APIs. Every method accepts the actual allocation Layout;
// resizing preserves old bytes and leaves the old allocation live on failure.
unsafe impl Allocator for Nyxus {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        if layout.size() == 0 {
            return Ok(slice(layout.dangling_ptr(), 0));
        }
        backend::allocate(layout).map(|pointer| slice(pointer, layout.size()))
    }
    unsafe fn deallocate(&self, pointer: NonNull<u8>, layout: Layout) {
        if layout.size() != 0 {
            // SAFETY: caller supplies a currently live allocation and its layout.
            unsafe { backend::deallocate(pointer, layout) }
        }
    }
    unsafe fn grow(
        &self,
        pointer: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        // SAFETY: caller supplies live ownership and new.size>=old.size.
        unsafe { self.resize(pointer, old, new, false) }
    }
    unsafe fn grow_zeroed(
        &self,
        pointer: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        // SAFETY: same contract as grow; resize zeroes only the added extent.
        unsafe { self.resize(pointer, old, new, true) }
    }
    unsafe fn shrink(
        &self,
        pointer: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<[u8]>, AllocError> {
        // SAFETY: caller supplies live ownership and new.size<=old.size.
        unsafe { self.resize(pointer, old, new, false) }
    }
}
impl Nyxus {
    unsafe fn resize(
        self,
        pointer: NonNull<u8>,
        old: Layout,
        new: Layout,
        zero_tail: bool,
    ) -> Result<NonNull<[u8]>, AllocError> {
        if old.size() == 0 {
            return if zero_tail {
                self.allocate_zeroed(new)
            } else {
                self.allocate(new)
            };
        }
        if new.size() == 0 {
            // SAFETY: caller transfers this live allocation to its empty result.
            unsafe { self.deallocate(pointer, old) };
            return Ok(slice(new.dangling_ptr(), 0));
        }
        // The original small slab band survives alignment-changing resize too.
        // Direct runs are unbanded; current placement context never governs free.
        let next = unsafe { backend::resize(pointer, old, new)? };
        if zero_tail && new.size() > old.size() {
            // SAFETY: added bytes belong to the new live extent. Never clear
            // the preserved prefix, including on an in-place class resize.
            unsafe {
                next.as_ptr()
                    .add(old.size())
                    .write_bytes(0, new.size() - old.size());
            }
        }
        Ok(slice(next, new.size()))
    }
}
// SAFETY: all copies/clones name the same permanent authority and never unwind.
unsafe impl AllocatorClone for Nyxus {}
// SAFETY: safe APIs never reset/release live allocations; dropping a ZST is inert.
unsafe impl StaticAllocator for Nyxus {}

// SAFETY: exact global Layout requests delegate to the same retained authority.
// No path calls Global: native backing and its bookkeeping use System directly.
unsafe impl GlobalAlloc for NyxusAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        Nyxus
            .allocate(layout)
            .map_or(ptr::null_mut(), |p| p.cast::<u8>().as_ptr())
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        Nyxus
            .allocate_zeroed(layout)
            .map_or(ptr::null_mut(), |p| p.cast::<u8>().as_ptr())
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: GlobalAlloc requires a nonnull live pointer and actual layout.
        unsafe { Nyxus.deallocate(NonNull::new_unchecked(pointer), layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, old: Layout, size: usize) -> *mut u8 {
        let Ok(new) = Layout::from_size_align(size, old.align()) else {
            return ptr::null_mut();
        };
        // SAFETY: GlobalAlloc supplies live ownership and an exact old layout.
        unsafe { Nyxus.resize(NonNull::new_unchecked(pointer), old, new, false) }
            .map_or(ptr::null_mut(), |p| p.cast::<u8>().as_ptr())
    }
}

#[cfg(not(target_family = "wasm"))]
mod backend {
    use super::*;
    use core::{
        cell::UnsafeCell,
        sync::atomic::{AtomicBool, Ordering},
    };
    use std::{alloc::System, collections::BTreeMap};
    struct State {
        heap: Heap,
        runs: BTreeMap<usize, Layout, System>,
    }
    struct Locked {
        busy: AtomicBool,
        value: UnsafeCell<State>,
    }
    // SAFETY: process-global lock serializes every Heap/page-bookkeeping loan.
    // All run pointers name pinned System allocations and may cross threads.
    unsafe impl Sync for Locked {}
    static STATE: Locked = Locked {
        busy: AtomicBool::new(false),
        value: UnsafeCell::new(State {
            heap: Heap::empty(),
            runs: BTreeMap::new_in(System),
        }),
    };
    fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
        while STATE
            .busy
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            core::hint::spin_loop();
        }
        struct Unlock;
        impl Drop for Unlock {
            fn drop(&mut self) {
                STATE.busy.store(false, Ordering::Release);
            }
        }
        let _unlock = Unlock;
        // SAFETY: only this guard can access the process-global allocator state.
        f(unsafe { &mut *STATE.value.get() })
    }
    struct Pages<'a>(&'a mut BTreeMap<usize, Layout, System>);
    // SAFETY: System returns pinned disjoint aligned storage; this list records
    // exact whole-page ownership. Its own nodes use System, never Global.
    unsafe impl PageSource for Pages<'_> {
        unsafe fn allocate_pages(&mut self, count: usize, alignment: usize) -> Option<NonNull<u8>> {
            let layout = Layout::from_size_align(
                count.checked_mul(PAGE_BYTES)?,
                alignment.checked_mul(PAGE_BYTES)?,
            )
            .ok()?;
            let pointer = System.allocate(layout).ok()?.cast::<u8>();
            self.0.insert(pointer.addr().get(), layout);
            Some(pointer)
        }
        unsafe fn release_pages(&mut self, pointer: NonNull<u8>, count: usize) {
            let Some(layout) = self.0.remove(&pointer.addr().get()) else {
                fatal()
            };
            if layout.size() / PAGE_BYTES != count {
                fatal();
            }
            // SAFETY: exact live run/layout recorded on successful allocation.
            unsafe {
                System.deallocate(pointer, layout);
            }
        }
    }
    pub(super) fn initialize() -> Result<(), ArenaError> {
        Ok(())
    }
    pub(super) unsafe fn reopen() -> Result<(), ArenaError> {
        Ok(())
    }
    pub(super) fn allocate(layout: Layout) -> Result<NonNull<u8>, AllocError> {
        with(|s| {
            NonNull::new(unsafe {
                s.heap.allocate(
                    &mut Pages(&mut s.runs),
                    layout,
                    cdk_rsx_platform::allocation::allocation_priority(),
                )
            })
            .ok_or(AllocError)
        })
    }
    pub(super) unsafe fn deallocate(pointer: NonNull<u8>, layout: Layout) {
        with(|s| unsafe {
            s.heap
                .release(&mut Pages(&mut s.runs), pointer.as_ptr(), layout)
        });
    }
    pub(super) unsafe fn resize(
        pointer: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<u8>, AllocError> {
        with(|s| {
            NonNull::new(unsafe {
                s.heap
                    .resize_layout(&mut Pages(&mut s.runs), pointer.as_ptr(), old, new)
            })
            .ok_or(AllocError)
        })
    }
    pub(super) fn contains(range: Range<usize>) -> bool {
        if range.start > range.end {
            return false;
        }
        if range.is_empty() {
            return true;
        }
        with(|s| {
            let mut through = range.start;
            for (&base, layout) in s.runs.range(..range.end) {
                if base > through {
                    return false;
                }
                through = through.max(base + layout.size());
                if through >= range.end {
                    return true;
                }
            }
            false
        })
    }
}

#[cfg(target_family = "wasm")]
mod backend {
    use super::*;
    use cdk_rsx_platform::{CONTROL_BASE, RetainedMemory, profile::BOOTSTRAP_BASE};
    use cdk_rsx_platform::{Memory, RetainedBounds};
    use core::{
        cell::{Cell, UnsafeCell},
        mem::MaybeUninit,
    };
    const MARK: usize = BOOTSTRAP_BASE + MARK_OFFSET;
    const HEAP: usize = BOOTSTRAP_BASE + HEAP_OFFSET;
    const _: () = {
        assert!(HEAP.is_multiple_of(align_of::<Heap>()));
        assert!(MARK.is_multiple_of(align_of::<u64>()));
    };
    struct Provider {
        ready: Cell<bool>,
        busy: Cell<bool>,
        memory: UnsafeCell<MaybeUninit<RetainedMemory>>,
    }
    // SAFETY: the IC execution is single-threaded. The busy guard prevents any
    // allocator reentry while an exclusive Heap/provider loan is held.
    unsafe impl Sync for Provider {}
    static PROVIDER: Provider = Provider {
        ready: Cell::new(false),
        busy: Cell::new(false),
        memory: UnsafeCell::new(MaybeUninit::uninit()),
    };
    pub(super) fn initialize() -> Result<(), ArenaError> {
        if PROVIDER.ready.get() {
            return Ok(());
        }
        // SAFETY: the checked profile pins this protected bootstrap window.
        let mark = unsafe { (MARK as *const u64).read() };
        if mark != 0 {
            return Err(ArenaError::AlreadyInitialized);
        }
        // SAFETY: no capability exists in this opening and the allocator marker
        // is fresh. Provider installation rejects a competing Store authority.
        let memory = unsafe { RetainedMemory::initialize() }.map_err(|_| ArenaError::Provider)?;
        unsafe {
            (HEAP as *mut Heap).write(Heap::empty());
            (MARK as *mut u64).write(ALLOCATOR_FORMAT);
            ((MARK + 8) as *mut u64).write(!ALLOCATOR_FORMAT);
            (*PROVIDER.memory.get()).write(memory);
        }
        PROVIDER.ready.set(true);
        Ok(())
    }
    pub(super) unsafe fn reopen() -> Result<(), ArenaError> {
        if PROVIDER.ready.get() {
            return Ok(());
        }
        let (mark, complement) = unsafe {
            (
                (MARK as *const u64).read(),
                ((MARK + 8) as *const u64).read(),
            )
        };
        if mark == 0 {
            return Err(ArenaError::Uninitialized);
        }
        if mark != ALLOCATOR_FORMAT || complement != !mark {
            return Err(ArenaError::FormatMismatch);
        }
        // SAFETY: the caller has certified allocator/provider ABI and the raw
        // quiescent handoff before any private pointer/Heap interpretation.
        let memory = unsafe { RetainedMemory::reopen() }.map_err(|_| ArenaError::Provider)?;
        unsafe {
            (*PROVIDER.memory.get()).write(memory);
        }
        PROVIDER.ready.set(true);
        Ok(())
    }
    struct Pages;
    // SAFETY: the sole RetainedMemory capability claims disjoint pinned Store
    // runs. They exclude runtime pages and all protected controls/statics.
    unsafe impl PageSource for Pages {
        unsafe fn allocate_pages(&mut self, count: usize, alignment: usize) -> Option<NonNull<u8>> {
            let bytes = count.checked_mul(PAGE_BYTES)? as u64;
            let align = alignment.checked_mul(PAGE_BYTES)? as u64;
            let memory = unsafe { (*PROVIDER.memory.get()).assume_init_mut() };
            let offset = memory.allocate_retained_extent(bytes, align).ok()?;
            NonNull::new((CONTROL_BASE + offset as usize) as *mut u8)
        }
        unsafe fn release_pages(&mut self, pointer: NonNull<u8>, count: usize) {
            let memory = unsafe { (*PROVIDER.memory.get()).assume_init_mut() };
            let Some(offset) = pointer.addr().get().checked_sub(CONTROL_BASE) else {
                fatal()
            };
            let Some(bytes) = count.checked_mul(PAGE_BYTES) else {
                fatal()
            };
            if memory
                .release_retained_extent(offset as u64, bytes as u64)
                .is_err()
            {
                fatal();
            }
        }
    }
    fn with<R>(f: impl FnOnce(&mut Heap, &mut Pages) -> R) -> Option<R> {
        if !PROVIDER.ready.get() {
            return None;
        }
        if PROVIDER.busy.replace(true) {
            fatal();
        }
        struct End;
        impl Drop for End {
            fn drop(&mut self) {
                PROVIDER.busy.set(false);
            }
        }
        let _end = End;
        // SAFETY: protected Heap is live under the admitted opening, and this
        // non-reentrant synchronous loan excludes all other allocator access.
        Some(f(unsafe { &mut *(HEAP as *mut Heap) }, &mut Pages))
    }
    pub(super) fn allocate(layout: Layout) -> Result<NonNull<u8>, AllocError> {
        with(|heap, pages| {
            NonNull::new(unsafe {
                heap.allocate(
                    pages,
                    layout,
                    cdk_rsx_platform::allocation::allocation_priority(),
                )
            })
            .ok_or(AllocError)
        })
        .ok_or(AllocError)?
    }
    pub(super) unsafe fn deallocate(pointer: NonNull<u8>, layout: Layout) {
        if with(|heap, pages| unsafe { heap.release(pages, pointer.as_ptr(), layout) }).is_none() {
            fatal();
        }
    }
    pub(super) unsafe fn resize(
        pointer: NonNull<u8>,
        old: Layout,
        new: Layout,
    ) -> Result<NonNull<u8>, AllocError> {
        with(|heap, pages| {
            NonNull::new(unsafe { heap.resize_layout(pages, pointer.as_ptr(), old, new) })
                .ok_or(AllocError)
        })
        .ok_or(AllocError)?
    }
    pub(super) fn contains(range: Range<usize>) -> bool {
        if !PROVIDER.ready.get() || PROVIDER.busy.get() || range.start > range.end {
            return false;
        }
        let Some(start) = range.start.checked_sub(CONTROL_BASE) else {
            return false;
        };
        let Some(end) = range.end.checked_sub(CONTROL_BASE) else {
            return false;
        };
        // SAFETY: immutable page-domain observation with no live mutable loan.
        unsafe { (*PROVIDER.memory.get()).assume_init_ref() }.contains(start..end)
    }
}
