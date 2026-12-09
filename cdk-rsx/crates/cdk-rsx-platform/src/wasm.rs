use crate::memory::page_pool::{Backing, Config, Owner, Pool, PoolError, Run};
use crate::memory::{Memory, MemoryError as Error, MemoryResult as Result};
use crate::memory::{RetainedBounds, RetainedRegion, RetainedRegionMut};
use crate::profile::{self, ANCHOR_WORDS, BOOTSTRAP_BASE, CONTROL_BASE};
use crate::runtime_heap::runtime_heap;
use crate::stable_capacity::{CapacityError, StableCapacity};
use crate::{ARENA_LIMIT, WASM_PAGE};
use crate::{
    allocation::{WritePriority, selected},
    transient::PageSource,
};
use core::alloc::{GlobalAlloc, Layout};
#[cfg(target_arch = "wasm32")]
use core::arch::wasm32 as wasm;
#[cfg(target_arch = "wasm64")]
use core::arch::wasm64 as wasm;
use core::{ops::Range, ptr::NonNull};

const MAX_LEN: u64 = ARENA_LIMIT - CONTROL_BASE as u64;
const POOL_CONFIG: Config = Config {
    reserved_pages: profile::POOL_RESERVED_PAGES,
    max_pages: profile::POOL_MAX_PAGES,
    alignment_origin: CONTROL_BASE / WASM_PAGE,
    protected: Some(Run {
        start: profile::BOOTSTRAP_PAGE,
        count: profile::BOOTSTRAP_PAGES,
    }),
};
const _: () = {
    assert!(profile::PROVIDER_METADATA_END == crate::memory::page_pool::METADATA_END);
    assert!(profile::PROVIDER_HEADER - CONTROL_BASE == crate::memory::page_pool::HEADER_OFFSET);
};

struct WasmBacking;
// SAFETY: only this provider grows or claims user pages. Wasm offsets remain
// pinned across growth; operations form no reference over unrelated payload.
unsafe impl Backing for WasmBacking {
    fn control_ptr(&self) -> *mut u8 {
        CONTROL_BASE as *mut u8
    }
    fn pages(&self) -> usize {
        (memory_bytes() as usize - CONTROL_BASE) / WASM_PAGE
    }
    fn grow_to(&mut self, pages: usize) -> bool {
        pages
            .checked_mul(WASM_PAGE)
            .and_then(|n| n.checked_add(CONTROL_BASE))
            .is_some_and(|end| ensure_memory(end as u64).is_ok())
    }
    unsafe fn zero(&mut self, bytes: Range<usize>) {
        unsafe {
            core::ptr::write_bytes((CONTROL_BASE + bytes.start) as *mut u8, 0, bytes.len());
        }
    }
}
fn pool() -> Pool<WasmBacking> {
    // SAFETY: startup establishes the format once, and each operation is
    // single-threaded and non-reentrant. This is a raw view, not a broad loan.
    unsafe { Pool::attach(WasmBacking, POOL_CONFIG) }
}
fn pool_error(error: PoolError) -> Error {
    match error {
        PoolError::Exhausted => Error::Capacity,
        PoolError::Invalid => Error::InvalidInput("page run"),
        PoolError::Corrupt => Error::Corrupt("page provider"),
    }
}
fn anchor_word(offset: usize) -> u64 {
    unsafe {
        (BOOTSTRAP_BASE as *const u8)
            .add(offset)
            .cast::<u64>()
            .read()
    }
}
fn anchor_write(offset: usize, value: u64) {
    unsafe {
        (BOOTSTRAP_BASE as *mut u8)
            .add(offset)
            .cast::<u64>()
            .write(value);
    }
}
fn saved_len() -> Result<u64> {
    if memory_bytes() < profile::INITIAL_MEMORY as u64 {
        return Err(Error::Corrupt("bootstrap absent"));
    }
    if ANCHOR_WORDS
        .iter()
        .any(|&(offset, value)| anchor_word(offset) != value)
    {
        return Err(Error::UnsupportedFormat);
    }
    let len = anchor_word(16);
    if anchor_word(24) != !len || len > MAX_LEN || len > memory_bytes() - CONTROL_BASE as u64 {
        return Err(Error::Corrupt("retained high-water"));
    }
    Ok(len)
}
/// Fresh provider installation is separate from formatting the Store root.
/// On KEEP, the raw Wasm guard has already rejected absent/old bootstrap data.
/// Recovery validates all saved bounds before clearing only Runtime owner bits.
fn ensure_pool() -> Result<()> {
    if runtime_heap().pool_ready.get() {
        return Ok(());
    }
    ensure_memory(profile::INITIAL_MEMORY as u64)?;
    let empty =
        (0..profile::ANCHOR_SIZE).all(|n| unsafe { *((BOOTSTRAP_BASE + n) as *const u8) == 0 });
    if empty {
        // Only fresh installation can reach zero anchor bytes: post-upgrade's
        // pre-reset raw guard rejects them before any Rust allocation occurs.
        unsafe {
            Pool::initialize(WasmBacking, POOL_CONFIG).map_err(pool_error)?;
        }
        for (offset, value) in ANCHOR_WORDS {
            anchor_write(offset, value);
        }
        anchor_write(16, 0);
        anchor_write(24, !0);
    } else {
        saved_len()?; // Must precede any runtime recovery mutation.
        let mut p = pool();
        if !p.installed().map_err(pool_error)? {
            return Err(Error::Corrupt("Store root not installed"));
        }
        p.recover_runtime().map_err(pool_error)?;
    }
    runtime_heap().pool_ready.set(true);
    Ok(())
}

/// Unique authority over sparse retained runs. Runtime growth may modify only
/// disjoint provider-owned pages, so direct retained payload pointers stay pinned.
/// Safe windows validate Store ownership; the common page admits only0..512.
pub struct RetainedMemory {
    logical_len: u64,
}
impl RetainedMemory {
    /// # Safety
    /// Call only for a fresh root in canister_init, with no other Store capability.
    pub unsafe fn initialize() -> Result<Self> {
        ensure_pool()?;
        pool().install_store().map_err(|e| {
            if e == PoolError::Invalid {
                Error::AlreadyExists
            } else {
                pool_error(e)
            }
        })?;
        Ok(Self { logical_len: 0 })
    }
    /// # Safety
    /// The host has quiesced old async work; own the sole retained Store capability.
    /// The final artifact's raw guard must run before Rust startup.
    pub unsafe fn reopen() -> Result<Self> {
        ensure_pool()?;
        let logical_len = saved_len()?;
        if !pool().installed().map_err(pool_error)? {
            return Err(Error::Corrupt("Store root absent"));
        }
        Ok(Self { logical_len })
    }
    fn expose_to(&mut self, end: u64) {
        if end > self.logical_len {
            anchor_write(16, end);
            anchor_write(24, !end);
            self.logical_len = end;
        }
    }
    fn window(&self, offset: u64, size: usize) -> Result<()> {
        checked(offset, size, self.logical_len)?;
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        if <Self as RetainedBounds>::contains(self, start..start + size) {
            Ok(())
        } else {
            Err(Error::Bounds)
        }
    }
}
// SAFETY: only this capability can release or mutate Store runs. Runtime claims
// are disjoint and cannot change a loaned Store range, even during memory.grow.
unsafe impl RetainedBounds for RetainedMemory {
    fn contains(&self, range: Range<usize>) -> bool {
        if range.start > range.end || range.end as u64 > self.logical_len {
            return false;
        }
        if range.is_empty() || range.end <= profile::STORE_ROOT_BYTES {
            return true;
        }
        if range.start < WASM_PAGE {
            return false;
        }
        pool().contains(
            Owner::Store,
            range.start / WASM_PAGE..range.end.div_ceil(WASM_PAGE),
        )
    }
}
// SAFETY: all safe windows enforce exact Store ownership. Runtime owns only
// disjoint pages. Native loans are narrow and never include control or holes.
unsafe impl Memory for RetainedMemory {
    fn with_retained_region<T>(
        &self,
        f: impl FnOnce(RetainedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        let region = unsafe {
            RetainedRegion::from_raw_parts_with_bounds(
                CONTROL_BASE as *const u8,
                self.logical_len,
                self,
            )?
        };
        f(region)
    }
    fn with_retained_region_mut<T>(
        &mut self,
        f: impl FnOnce(RetainedRegionMut<'_>) -> Result<T>,
    ) -> Result<T> {
        let region = unsafe {
            RetainedRegionMut::from_raw_parts_with_bounds(
                CONTROL_BASE as *mut u8,
                self.logical_len,
                self,
            )?
        };
        f(region)
    }
    fn abort(&self, error: Error) -> ! {
        abort_storage(error)
    }
    fn initialize_retained_storage(&mut self) -> Result<()> {
        Ok(())
    }
    fn validate_retained_storage(&self) -> Result<()> {
        // Unsafe construction already validated the provider before any runtime
        // recovery; sole-authority operations preserve that established fact.
        Ok(())
    }
    fn len(&self) -> u64 {
        self.logical_len
    }
    fn retained_allocated_bytes(&self) -> Result<u64> {
        Ok(self.logical_len.min(profile::STORE_ROOT_BYTES as u64)
            + (pool().allocated_pages(Owner::Store) * WASM_PAGE) as u64)
    }
    fn allocate_retained_extent(&mut self, bytes: u64, alignment: u64) -> Result<u64> {
        if bytes == 0 || !bytes.is_multiple_of(WASM_PAGE as u64) || !alignment.is_power_of_two() {
            return Err(Error::InvalidInput("retained page geometry"));
        }
        let count = usize::try_from(bytes / WASM_PAGE as u64).map_err(|_| Error::Capacity)?;
        let alignment = usize::try_from(alignment.max(WASM_PAGE as u64) / WASM_PAGE as u64)
            .map_err(|_| Error::Capacity)?;
        let run = pool()
            .claim(Owner::Store, count, alignment)
            .map_err(pool_error)?;
        self.expose_to((run.address() + run.bytes()) as u64);
        Ok(run.address() as u64)
    }
    fn release_retained_extent(&mut self, offset: u64, bytes: u64) -> Result<bool> {
        if !offset.is_multiple_of(WASM_PAGE as u64)
            || bytes == 0
            || !bytes.is_multiple_of(WASM_PAGE as u64)
        {
            return Err(Error::InvalidInput("retained page run"));
        }
        let run = Run {
            start: usize::try_from(offset / WASM_PAGE as u64).map_err(|_| Error::Bounds)?,
            count: usize::try_from(bytes / WASM_PAGE as u64).map_err(|_| Error::Bounds)?,
        };
        unsafe {
            pool().release(Owner::Store, run).map_err(pool_error)?;
        }
        Ok(true)
    }
    fn retained_extent_containing(&self, offset: u64) -> Result<Option<(u64, u64)>> {
        if offset >= self.logical_len {
            return Ok(None);
        }
        let run = pool().containing(Owner::Store, offset as usize / WASM_PAGE);
        Ok(run.map(|run| (run.address() as u64, run.bytes() as u64)))
    }
    fn grow_to(&mut self, new_len: u64) -> Result<()> {
        if new_len <= self.logical_len {
            return Ok(());
        }
        if new_len > profile::STORE_ROOT_BYTES as u64 {
            return Err(Error::InvalidInput(
                "retained growth requires a page extent",
            ));
        }
        unsafe {
            core::ptr::write_bytes(
                (CONTROL_BASE as u64 + self.logical_len) as *mut u8,
                0,
                (new_len - self.logical_len) as usize,
            );
        }
        self.expose_to(new_len);
        Ok(())
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.window(offset, out.len())?;
        unsafe {
            core::ptr::copy_nonoverlapping(
                (CONTROL_BASE + offset as usize) as *const u8,
                out.as_mut_ptr(),
                out.len(),
            );
        }
        Ok(())
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        _scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.with_retained_bytes(offset, len, f)
    }
    fn with_retained_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.window(offset, len)?;
        f(unsafe {
            core::slice::from_raw_parts((CONTROL_BASE + offset as usize) as *const u8, len)
        })
    }
    fn with_retained_bytes_mut<T>(
        &mut self,
        offset: u64,
        len: usize,
        f: impl FnOnce(&mut [u8]) -> Result<T>,
    ) -> Result<T> {
        self.window(offset, len)?;
        f(unsafe {
            core::slice::from_raw_parts_mut((CONTROL_BASE + offset as usize) as *mut u8, len)
        })
    }
    fn with_retained_pair<T>(
        &mut self,
        source: (u64, usize),
        target: (u64, usize),
        f: impl FnOnce(&[u8], &mut [u8]) -> Result<T>,
    ) -> Result<T> {
        self.window(source.0, source.1)?;
        self.window(target.0, target.1)?;
        if source.0 + source.1 as u64 > target.0 && target.0 + target.1 as u64 > source.0 {
            return Err(Error::InvalidInput("overlapping retained windows"));
        }
        let (source, target) = unsafe {
            (
                core::slice::from_raw_parts(
                    (CONTROL_BASE + source.0 as usize) as *const u8,
                    source.1,
                ),
                core::slice::from_raw_parts_mut(
                    (CONTROL_BASE + target.0 as usize) as *mut u8,
                    target.1,
                ),
            )
        };
        f(source, target)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        self.window(offset, bytes.len())?;
        unsafe {
            core::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                (CONTROL_BASE + offset as usize) as *mut u8,
                bytes.len(),
            );
        }
        Ok(())
    }
}
fn checked(offset: u64, size: usize, limit: u64) -> Result<()> {
    if size > isize::MAX as usize || offset.checked_add(size as u64).ok_or(Error::Overflow)? > limit
    {
        Err(Error::Bounds)
    } else {
        Ok(())
    }
}
fn memory_bytes() -> u64 {
    wasm::memory_size::<0>() as u64 * WASM_PAGE as u64
}
fn ensure_memory(bytes: u64) -> Result<()> {
    if bytes > ARENA_LIMIT {
        return Err(Error::Capacity);
    }
    let pages = usize::try_from(bytes.div_ceil(WASM_PAGE as u64)).map_err(|_| Error::Capacity)?;
    let old = wasm::memory_size::<0>();
    if pages > old && wasm::memory_grow::<0>(pages - old) == usize::MAX {
        return Err(Error::Capacity);
    }
    Ok(())
}
#[link(wasm_import_module = "ic0")]
unsafe extern "C" {
    fn stable64_size() -> i64;
    fn stable64_grow(pages: i64) -> i64;
    fn stable64_read(dst: i64, offset: i64, size: i64);
    fn stable64_write(offset: i64, src: i64, size: i64);
}

/// Direct public stable64 adapter for the store's stable allocation domain.
/// It owns the entire stable-memory address space; do not combine it with another
/// independent stable allocator. Length is the physical 64-KiB page length.
/// Its exclusive byte authority is independent of retained/runtime page claims.
/// Native retained containers do not use this encoded byte backing.
pub struct StableMemory {
    capacity: StableCapacity,
}
impl StableMemory {
    /// # Safety
    /// Caller must have exclusive authority over this stable-memory domain for
    /// the capability's entire lifetime, including between Store scopes.
    pub unsafe fn acquire() -> Self {
        // SAFETY: the capability owns all stable growth until it is dropped.
        let pages = unsafe { stable64_size() } as u64;
        let capacity = StableCapacity::new(pages)
            .unwrap_or_else(|| abort_storage(Error::Corrupt("stable capacity")));
        Self { capacity }
    }
}
// SAFETY: Unsafe construction grants this capability exclusive domain authority for its entire lifetime.
unsafe impl Memory for StableMemory {
    fn abort(&self, error: Error) -> ! {
        abort_storage(error)
    }

    fn len(&self) -> u64 {
        self.capacity.byte_len()
    }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        self.capacity
            .grow_to(bytes, |pages| {
                // SAFETY: this exclusive capability is the only stable grower.
                let previous = unsafe { stable64_grow(pages as i64) };
                (previous >= 0).then_some(previous as u64)
            })
            .map_err(|error| match error {
                CapacityError::Overflow => Error::Overflow,
                CapacityError::Exhausted => Error::Capacity,
                CapacityError::LeaseChanged => Error::Corrupt("stable capacity lease changed"),
            })
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        checked(offset, out.len(), self.len())?;
        unsafe {
            stable64_read(out.as_mut_ptr() as i64, offset as i64, out.len() as i64);
        }
        Ok(())
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        checked(offset, bytes.len(), self.len())?;
        unsafe {
            stable64_write(offset as i64, bytes.as_ptr() as i64, bytes.len() as i64);
        }
        Ok(())
    }
}

/// Runtime allocator over the same page authority as retained Store. All live
/// allocations keep their addresses across calls/await. Only wholly empty runs
/// return. Optional Nyxus priority scopes never change Global placement.
pub struct RuntimeAllocator;
struct RuntimePages;
// SAFETY: exact owner/boundary authority excludes Store and control pages;
// absolute alignment includes the origin, and Wasm growth never moves offsets.
unsafe impl PageSource for RuntimePages {
    unsafe fn allocate_pages(&mut self, count: usize, alignment: usize) -> Option<NonNull<u8>> {
        match pool().claim(Owner::Runtime, count, alignment) {
            Ok(run) => NonNull::new((CONTROL_BASE + run.address()) as *mut u8),
            Err(PoolError::Exhausted) => None,
            Err(_) => trap_static("invalid runtime page claim"),
        }
    }
    unsafe fn release_pages(&mut self, base: NonNull<u8>, count: usize) {
        let Some(offset) = base.as_ptr().addr().checked_sub(CONTROL_BASE) else {
            trap_static("runtime page origin");
        };
        if !offset.is_multiple_of(WASM_PAGE) {
            trap_static("runtime page alignment");
        }
        // GlobalAlloc and Heap supply the exact live Layout-derived page run.
        if unsafe {
            pool().release(
                Owner::Runtime,
                Run {
                    start: offset / WASM_PAGE,
                    count,
                },
            )
        }
        .is_err()
        {
            trap_static("invalid runtime page release");
        }
    }
}
#[doc(hidden)]
#[inline]
pub(crate) fn with_allocation_priority<T>(priority: WritePriority, f: impl FnOnce() -> T) -> T {
    selected(&runtime_heap().priority, priority, f)
}
pub(crate) fn allocation_priority() -> WritePriority {
    runtime_heap().priority.get()
}
unsafe impl GlobalAlloc for RuntimeAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        cdk_rsx_page_profile::scope_block!(cdk_rsx_page_profile::labels::HEAP_ALLOCATE, {
            if let Err(error) = ensure_pool() {
                if error == Error::Capacity {
                    return core::ptr::null_mut();
                }
                trap_static("invalid shared page provider");
            }
            unsafe {
                (&mut *runtime_heap().heap.get()).allocate(
                    &mut RuntimePages,
                    layout,
                    WritePriority::MIXED,
                )
            }
        })
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        cdk_rsx_page_profile::scope_block!(cdk_rsx_page_profile::labels::HEAP_RELEASE, {
            unsafe {
                (&mut *runtime_heap().heap.get()).release(&mut RuntimePages, pointer, layout);
            }
        })
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        cdk_rsx_page_profile::scope_block!(cdk_rsx_page_profile::labels::HEAP_ALLOCATE, {
            unsafe {
                (&mut *runtime_heap().heap.get()).resize(&mut RuntimePages, pointer, layout, size)
            }
        })
    }
}
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct PagePoolStats {
    pub committed_pages: usize,
    pub runtime_pages: usize,
    pub store_pages: usize,
    pub control_pages: usize,
}
#[doc(hidden)]
pub fn shared_page_stats() -> PagePoolStats {
    if ensure_pool().is_err() {
        trap_static("invalid shared page provider");
    }
    let p = pool();
    PagePoolStats {
        committed_pages: wasm::memory_size::<0>(),
        runtime_pages: p.allocated_pages(Owner::Runtime),
        store_pages: p.allocated_pages(Owner::Store),
        control_pages: CONTROL_BASE / WASM_PAGE + p.allocated_pages(Owner::Control),
    }
}
#[doc(hidden)]
pub fn runtime_owns(address: usize) -> bool {
    if !runtime_heap().pool_ready.get() || address < CONTROL_BASE {
        return false;
    }
    pool().contains(
        Owner::Runtime,
        (address - CONTROL_BASE) / WASM_PAGE..(address - CONTROL_BASE) / WASM_PAGE + 1,
    )
}
fn trap_static(message: &'static str) -> ! {
    #[link(wasm_import_module = "ic0")]
    unsafe extern "C" {
        #[link_name = "trap"]
        fn ic_trap(src: usize, size: usize) -> !;
    }
    unsafe { ic_trap(message.as_ptr() as usize, message.len()) }
}
fn abort_storage(error: Error) -> ! {
    use core::fmt::Write as _;
    struct StackBuf {
        bytes: [u8; 256],
        len: usize,
    }
    impl core::fmt::Write for StackBuf {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let remaining = self.bytes.len().saturating_sub(self.len);
            if remaining == 0 {
                return Ok(());
            }
            let take = s.floor_char_boundary(s.len().min(remaining));
            self.bytes[self.len..self.len + take].copy_from_slice(&s.as_bytes()[..take]);
            self.len += take;
            Ok(())
        }
    }
    let mut message = StackBuf {
        bytes: [0; 256],
        len: 0,
    };
    let _ = write!(&mut message, "storage mutation failed: {error}");
    #[link(wasm_import_module = "ic0")]
    unsafe extern "C" {
        #[link_name = "trap"]
        fn ic_trap(src: usize, size: usize) -> !;
    }
    unsafe { ic_trap(message.bytes.as_ptr() as usize, message.len) }
}
