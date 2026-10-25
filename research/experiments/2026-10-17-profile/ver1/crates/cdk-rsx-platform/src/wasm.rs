use crate::stable_capacity::{CapacityError, StableCapacity};
use crate::transient::Arena;
use crate::{ANCHOR_SIZE, ARENA_BASE, ARENA_LIMIT, STATIC_LIMIT, WASM_PAGE};
use cdk_rsx_store::{Error, Result, StoreId, memory::Memory};
use cdk_rsx_store::{
    profile::{Phase, Span},
    profile_memory as trace,
};
use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;

const MAGIC: &[u8; 8] = b"ICRMRET1";
// Both adapters belong to one canister-local graph. This is not a globally
// unique canister identity: persistent handles never cross canisters, and whole
// graph snapshots must keep the retained and stable images together.
const CANISTER_STORE_ID: StoreId = StoreId::from_bytes(*b"icrm.canister.01");
// The checked startup profile uses 64-bit pointers and system-import signatures.
const PROFILE: u64 = 64;
const MAX_LEN: usize = ARENA_LIMIT - ARENA_BASE - ANCHOR_SIZE;

/// A unique capability over the controlled retained arena.
///
/// Safety: hold at most one live capability and do not alias this domain with
/// raw pointers or another allocator. No native references are persisted.
pub struct RetainedMemory {
    logical_len: u64,
}

impl RetainedMemory {
    /// Initialize only from canister_init. Existing anchors are rejected.
    ///
    /// # Safety
    /// The final Wasm must satisfy the checked retained profile; the caller owns
    /// this arena exclusively. Never call this from post_upgrade.
    pub unsafe fn initialize() -> Result<Self> {
        // SAFETY: The exclusive arena capability and checked profile establish valid addresses.
        unsafe {
            ensure_memory(ARENA_BASE + WASM_PAGE)?;
            let anchor = core::slice::from_raw_parts_mut(ARENA_BASE as *mut u8, ANCHOR_SIZE);
            if anchor.iter().any(|b| *b != 0) {
                return Err(Error::AlreadyExists);
            }
            anchor[..8].copy_from_slice(MAGIC);
            anchor[8..16].copy_from_slice(&PROFILE.to_le_bytes());
            anchor[16..24].copy_from_slice(&0u64.to_le_bytes());
            anchor[24..32].copy_from_slice(&(!0u64).to_le_bytes());
            anchor[32..40].copy_from_slice(&(ARENA_BASE as u64).to_le_bytes());
            anchor[40..48].copy_from_slice(&(ARENA_LIMIT as u64).to_le_bytes());
            Ok(Self { logical_len: 0 })
        }
    }

    /// Reopen committed data. Missing retention or an invalid anchor is an error;
    /// there is deliberately no fallback to initialize.
    ///
    /// # Safety
    /// The final Wasm must satisfy the retained profile and this instance must
    /// have exclusive access to the arena for its lifetime.
    pub unsafe fn reopen() -> Result<Self> {
        // SAFETY: The exclusive arena capability and checked profile establish valid addresses.
        unsafe {
            if memory_bytes() < ARENA_BASE + ANCHOR_SIZE {
                return Err(Error::Corrupt("retained anchor absent"));
            }
            let a = core::slice::from_raw_parts(ARENA_BASE as *const u8, ANCHOR_SIZE);
            if &a[..8] != MAGIC {
                return Err(Error::Corrupt("retained anchor magic"));
            }
            let word = |n| u64::from_le_bytes(a[n..n + 8].try_into().unwrap());
            if word(8) != PROFILE || word(32) != ARENA_BASE as u64 || word(40) != ARENA_LIMIT as u64
            {
                return Err(Error::UnsupportedFormat);
            }
            let len = word(16);
            if word(24) != !len
                || len > MAX_LEN as u64
                || len as usize > memory_bytes() - ARENA_BASE - ANCHOR_SIZE
            {
                return Err(Error::Corrupt("retained arena bounds"));
            }
            if a[48..].iter().any(|b| *b != 0) {
                return Err(Error::UnsupportedFormat);
            }
            Ok(Self { logical_len: len })
        }
    }
}

impl Memory for RetainedMemory {
    fn abort(&self, error: Error) -> ! {
        abort_storage(error)
    }
    fn fresh_store_id(&self) -> Result<StoreId> {
        Ok(CANISTER_STORE_ID)
    }
    fn expected_store_id(&self) -> Option<StoreId> {
        Some(CANISTER_STORE_ID)
    }

    fn len(&self) -> u64 {
        self.logical_len
    }
    fn grow_to(&mut self, new_len: u64) -> Result<()> {
        let _trace = trace::event(
            trace::RETAINED_GROW,
            self.logical_len,
            new_len.saturating_sub(self.logical_len),
            (ARENA_BASE + ANCHOR_SIZE) as u64 + self.logical_len,
            0,
        );
        let _profile = Span::enter(Phase::MemoryGrow);
        if new_len <= self.logical_len {
            return Ok(());
        }
        if new_len > MAX_LEN as u64 {
            return Err(Error::Capacity);
        }
        // Capture physical capacity before memory.grow: newly added Wasm pages
        // are already zero. Clearing the whole logical growth would fault and
        // dirty gigabytes of otherwise sparse pages on the IC.
        let old_physical_end = memory_bytes();
        let old_logical_end = ARENA_BASE + ANCHOR_SIZE + self.logical_len as usize;
        let new_logical_end = ARENA_BASE + ANCHOR_SIZE + new_len as usize;
        ensure_memory(new_logical_end)?;
        // Clear only previously allocated, not-yet-exposed capacity. Usually
        // this is less than one page; it also handles a larger existing tail.
        // Successful growth never shrinks the logical address space.
        // A replica trap rolls back both the anchor and memory.grow together.
        let existing_tail = old_physical_end.min(new_logical_end) - old_logical_end;
        unsafe {
            core::ptr::write_bytes(old_logical_end as *mut u8, 0, existing_tail);
            let a = core::slice::from_raw_parts_mut(ARENA_BASE as *mut u8, ANCHOR_SIZE);
            a[16..24].copy_from_slice(&new_len.to_le_bytes());
            a[24..32].copy_from_slice(&(!new_len).to_le_bytes());
        }
        self.logical_len = new_len;
        Ok(())
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        let _trace = trace::event(
            trace::RETAINED_READ,
            offset,
            out.len() as u64,
            (ARENA_BASE + ANCHOR_SIZE) as u64 + offset,
            out.as_mut_ptr() as u64,
        );
        let _profile = Span::enter(Phase::MemoryRead);
        checked(offset, out.len(), self.logical_len)?;
        unsafe {
            core::ptr::copy_nonoverlapping(
                (ARENA_BASE + ANCHOR_SIZE + offset as usize) as *const u8,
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
        let _trace = trace::event(
            trace::RETAINED_LEND,
            offset,
            len as u64,
            (ARENA_BASE + ANCHOR_SIZE) as u64 + offset,
            0,
        );
        let _profile = Span::enter(Phase::MemoryLend);
        checked(offset, len, self.logical_len)?;
        // SAFETY: this capability exclusively owns the checked arena. The shared
        // borrow excludes writes/growth, and the callback cannot retain the slice.
        let bytes = unsafe {
            core::slice::from_raw_parts(
                (ARENA_BASE + ANCHOR_SIZE + offset as usize) as *const u8,
                len,
            )
        };
        f(bytes)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        let _trace = trace::event(
            trace::RETAINED_WRITE,
            offset,
            bytes.len() as u64,
            (ARENA_BASE + ANCHOR_SIZE) as u64 + offset,
            bytes.as_ptr() as u64,
        );
        let _profile = Span::enter(Phase::MemoryWrite);
        checked(offset, bytes.len(), self.logical_len)?;
        unsafe {
            core::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                (ARENA_BASE + ANCHOR_SIZE + offset as usize) as *mut u8,
                bytes.len(),
            );
        }
        Ok(())
    }
}

fn checked(offset: u64, size: usize, limit: u64) -> Result<()> {
    if offset.checked_add(size as u64).ok_or(Error::Overflow)? > limit {
        Err(Error::Bounds)
    } else {
        Ok(())
    }
}
fn memory_bytes() -> usize {
    core::arch::wasm64::memory_size::<0>() * WASM_PAGE
}
fn ensure_memory(bytes: usize) -> Result<()> {
    if bytes > ARENA_LIMIT {
        return Err(Error::Capacity);
    }
    let pages = bytes.checked_add(WASM_PAGE - 1).ok_or(Error::Overflow)? / WASM_PAGE;
    let old = core::arch::wasm64::memory_size::<0>();
    if pages > old && core::arch::wasm64::memory_grow::<0>(pages - old) == usize::MAX {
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
/// Pair it with [`RetainedMemory`] through `cdk_rsx_store::HybridMemory` so both
/// domains share one resource catalog, write scopes and ownership graph.
pub struct StableMemory {
    capacity: StableCapacity,
}
impl StableMemory {
    /// # Safety
    /// Caller must have exclusive authority over this stable-memory domain.
    pub unsafe fn acquire() -> Self {
        // SAFETY: the capability owns all stable growth until it is dropped.
        let pages = unsafe { stable64_size() } as u64;
        let capacity = StableCapacity::new(pages)
            .unwrap_or_else(|| abort_storage(Error::Corrupt("stable capacity")));
        Self { capacity }
    }
}
impl Memory for StableMemory {
    fn abort(&self, error: Error) -> ! {
        abort_storage(error)
    }
    fn fresh_store_id(&self) -> Result<StoreId> {
        Ok(CANISTER_STORE_ID)
    }
    fn expected_store_id(&self) -> Option<StoreId> {
        Some(CANISTER_STORE_ID)
    }

    fn len(&self) -> u64 {
        self.capacity.byte_len()
    }
    fn grow_to(&mut self, bytes: u64) -> Result<()> {
        let _trace = trace::event(
            trace::STABLE_GROW,
            self.capacity.byte_len(),
            bytes.saturating_sub(self.capacity.byte_len()),
            self.capacity.byte_len(),
            0,
        );
        let _profile = Span::enter(Phase::MemoryGrow);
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
        let _trace = trace::event(
            trace::STABLE_READ,
            offset,
            out.len() as u64,
            offset,
            out.as_mut_ptr() as u64,
        );
        let _profile = Span::enter(Phase::MemoryRead);
        checked(offset, out.len(), self.len())?;
        unsafe {
            stable64_read(out.as_mut_ptr() as i64, offset as i64, out.len() as i64);
        }
        Ok(())
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        let _trace = trace::event(
            trace::STABLE_WRITE,
            offset,
            bytes.len() as u64,
            offset,
            bytes.as_ptr() as u64,
        );
        let _profile = Span::enter(Phase::MemoryWrite);
        checked(offset, bytes.len(), self.len())?;
        unsafe {
            stable64_write(offset as i64, bytes.as_ptr() as i64, bytes.len() as i64);
        }
        Ok(())
    }
}

/// Single-threaded IC runtime allocator with segregated size bins and boundary
/// tags. Allocation selects a bin without scanning; release coalesces adjacent
/// blocks directly. Allocations survive messages and asynchronous suspension.
/// This is a bounded 14-MiB profile, not an unbounded production allocator.
pub struct RuntimeAllocator;
struct RuntimeHeap(UnsafeCell<Arena>);
// SAFETY: the IC executes Wasm on one thread, without reentrant allocator calls.
// These methods never invoke user code or allocate while holding this state.
unsafe impl Sync for RuntimeHeap {}
static RUNTIME_HEAP: RuntimeHeap = RuntimeHeap(UnsafeCell::new(Arena::empty()));

unsafe impl GlobalAlloc for RuntimeAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _profile = Span::enter(Phase::RuntimeAllocate);
        // SAFETY: single-threaded, non-reentrant access owns the transient zone.
        unsafe {
            let heap = &mut *RUNTIME_HEAP.0.get();
            if !heap.initialized() {
                if ensure_memory(ARENA_BASE).is_err() {
                    return core::ptr::null_mut();
                }
                heap.initialize(STATIC_LIMIT as *mut u8, ARENA_BASE - STATIC_LIMIT);
            }
            heap.allocate(layout)
        }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, _layout: Layout) {
        let _profile = Span::enter(Phase::RuntimeFree);
        // SAFETY: GlobalAlloc's caller supplies a live allocation from this heap.
        unsafe { (&mut *RUNTIME_HEAP.0.get()).release(ptr) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _profile = Span::enter(Phase::RuntimeResize);
        // SAFETY: GlobalAlloc's caller supplies a live allocation and its layout.
        unsafe { (&mut *RUNTIME_HEAP.0.get()).resize(ptr, layout, new_size) }
    }
}

/// A storage failure is an IC execution failure, never a Rust error reply.
fn abort_storage(error: Error) -> ! {
    #[link(wasm_import_module = "ic0")]
    unsafe extern "C" {
        #[link_name = "trap"]
        fn ic_trap(src: u64, size: u64) -> !;
    }
    let message = format!("storage mutation failed: {error}");
    // SAFETY: The message remains live for the non-returning system call.
    unsafe { ic_trap(message.as_ptr() as u64, message.len() as u64) }
}
