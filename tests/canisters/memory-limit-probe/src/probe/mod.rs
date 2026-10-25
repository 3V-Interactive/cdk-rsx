//! Owns the sparse retained run and the separately registered transient runs.
pub mod memory;
use cdk_rsx::transient::{Reclaimable, ReclaimableKey};
use cdk_rsx_collections::nyxus::Vec as RetainedVec;
use cdk_rsx_store::{Access, Result, Scope};
use core::{alloc::Layout, ptr::NonNull};
use memory::current as Mem;

const GIB: usize = 1 << 30;
const PAGE: usize = 65_536;
const HIGH_BYTES: usize = GIB - PAGE;
const WINDOW: usize = 64;
const _: () = {
    assert!(GIB <= isize::MAX as usize);
    assert!(HIGH_BYTES <= isize::MAX as usize);
};

#[derive(Default)]
pub(crate) struct RuntimeState {
    padding: [Option<RuntimeRun>; 2],
    high: Option<RuntimeRun>,
}
thread_local! {
    pub(crate) static RUNTIME: Reclaimable<RuntimeState> = const { Reclaimable::new() };
}

struct RuntimeRun {
    pointer: NonNull<u8>,
    layout: Layout,
    seed: u8,
}
impl RuntimeRun {
    fn new(bytes: usize, alignment: usize, seed: u8) -> Self {
        let layout = Layout::from_size_align(bytes, alignment).unwrap();
        assert!(layout.size() <= isize::MAX as usize);
        // SAFETY: valid nonzero Layout; ownership stays in this registered RAII
        // value. No reference or slice spans the large uninitialized capacity.
        let pointer =
            NonNull::new(unsafe { std::alloc::alloc(layout) }).expect("sparse runtime allocation");
        // SAFETY: this new allocation exclusively owns both small windows.
        unsafe { write_windows(pointer.as_ptr(), bytes, seed) };
        Self {
            pointer,
            layout,
            seed,
        }
    }
    fn snapshot(&self) -> Allocation {
        let address = self.pointer.as_ptr().addr();
        let owned = runtime_owns(address) && runtime_owns(address + self.layout.size() - 1);
        Allocation {
            address: address as u64,
            bytes: self.layout.size() as u64,
            owned,
            // SAFETY: self owns a live allocation with initialized windows.
            payload_valid: owned
                && unsafe { valid_windows(self.pointer.as_ptr(), self.layout.size(), self.seed) },
        }
    }
}
impl Drop for RuntimeRun {
    fn drop(&mut self) {
        // SAFETY: unique RAII owner; this is the exact original Layout.
        unsafe { std::alloc::dealloc(self.pointer.as_ptr(), self.layout) };
    }
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Allocation {
    pub address: u64,
    pub bytes: u64,
    pub owned: bool,
    pub payload_valid: bool,
}
impl Default for Allocation {
    fn default() -> Self {
        Self {
            address: 0,
            bytes: 0,
            owned: false,
            payload_valid: true,
        }
    }
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Snapshot {
    pub pointer_width: u32,
    pub address_limit: u64,
    pub committed_pages: u64,
    pub runtime_pages: u64,
    pub store_pages: u64,
    pub control_pages: u64,
    pub retained: Allocation,
    pub runtime: [Allocation; 3],
    pub revision: u64,
}

#[derive(cdk_rsx::serde::Serialize, cdk_rsx::serde::Deserialize, cdk_rsx::WireType)]
#[serde(crate = "cdk_rsx::serde")]
pub struct Rejections {
    pub runtime_capacity: bool,
    pub runtime_address: u64,
    pub retained_capacity: bool,
    pub memory_grow: bool,
    pub retained_outside_limit: bool,
    pub runtime_outside_limit: bool,
}

fn memory32_only() {
    assert!(
        cfg!(target_arch = "wasm32"),
        "probe requires the memory32 profile"
    );
    assert_eq!(cdk_rsx_platform::ARENA_LIMIT, 4 * GIB as u64 - PAGE as u64);
}
fn runtime_owns(address: usize) -> bool {
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx_platform::runtime_owns(address)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let _ = address;
        false
    }
}
fn byte(seed: u8, tail: bool, index: usize) -> u8 {
    seed.wrapping_add((index as u8).wrapping_mul(17))
        .wrapping_add(if tail { 0x80 } else { 0 })
}
// Caller owns this allocation and grants exclusive access to its two windows.
unsafe fn write_windows(pointer: *mut u8, len: usize, seed: u8) {
    assert!((2 * WINDOW..=isize::MAX as usize).contains(&len));
    for (offset, tail) in [(0, false), (len - WINDOW, true)] {
        for index in 0..WINDOW {
            // SAFETY: each offset is inside the granted allocation; no large
            // slice/reference is created, and all touched u8 values are valid.
            unsafe { pointer.add(offset + index).write(byte(seed, tail, index)) };
        }
    }
}
// Caller grants a live allocation with both windows already initialized.
unsafe fn valid_windows(pointer: *const u8, len: usize, seed: u8) -> bool {
    assert!((2 * WINDOW..=isize::MAX as usize).contains(&len));
    [(0, false), (len - WINDOW, true)]
        .into_iter()
        .all(|(offset, tail)| {
            (0..WINDOW).all(|index| {
                // SAFETY: only the two initialized, live windows are read.
                unsafe { pointer.add(offset + index).read() == byte(seed, tail, index) }
            })
        })
}

pub fn allocate_padding() {
    memory32_only();
    RUNTIME.with_borrow_mut(|runtime| {
        assert!(runtime.padding.iter().all(Option::is_none));
        for index in 0..2 {
            let run = RuntimeRun::new(GIB, GIB, 0x51 + index as u8);
            assert_eq!(run.pointer.as_ptr().addr(), (index + 1) * GIB);
            runtime.padding[index] = Some(run);
        }
    });
}
pub fn allocate_runtime(seed: u8) {
    memory32_only();
    RUNTIME.with_borrow_mut(|runtime| {
        assert!(runtime.padding.iter().all(Option::is_some));
        assert!(runtime.high.is_none());
        let run = RuntimeRun::new(HIGH_BYTES, PAGE, seed);
        assert_eq!(run.pointer.as_ptr().addr(), 3 * GIB);
        runtime.high = Some(run);
    });
}
pub fn release_runtime() {
    RUNTIME.with_borrow_mut(|runtime| {
        assert!(runtime.high.take().is_some());
    });
}

pub fn capacity_rejections() -> Rejections {
    memory32_only();
    #[cfg(target_family = "wasm")]
    let (runtime_capacity, runtime_address) = {
        let layout = Layout::from_size_align(GIB, GIB).unwrap();
        // std::alloc::alloc/dealloc may be elided, including its null check.
        // Invoke the actual SDK implementation directly so this negative probe
        // must observe the provider's result rather than allocator-intrinsic
        // assumptions. The positive Runtime runs still use ordinary std::alloc.
        // SAFETY: this valid nonzero Layout is freed through the identical
        // underlying GlobalAlloc implementation if it unexpectedly succeeds.
        let pointer =
            unsafe { core::alloc::GlobalAlloc::alloc(&cdk_rsx_platform::RuntimeAllocator, layout) };
        let rejected = pointer.is_null();
        let address = pointer.addr() as u64;
        if !rejected {
            unsafe {
                core::alloc::GlobalAlloc::dealloc(
                    &cdk_rsx_platform::RuntimeAllocator,
                    pointer,
                    layout,
                )
            };
        }
        (rejected, address)
    };
    #[cfg(not(target_family = "wasm"))]
    let (runtime_capacity, runtime_address) = (false, 0);
    let mut retained = RetainedVec::<u8>::new();
    let retained_capacity = retained.try_reserve_exact(GIB).is_err();
    #[cfg(target_arch = "wasm32")]
    let memory_grow = {
        assert_eq!(core::arch::wasm32::memory_size::<0>(), 65_535);
        // The expected failing grow cannot alter provider authority. A success
        // traps below, so even a broken module maximum cannot commit divergence.
        let rejected = core::arch::wasm32::memory_grow::<0>(1) == usize::MAX;
        assert!(rejected, "memory32 module grew past its declared maximum");
        rejected
    };
    #[cfg(not(target_arch = "wasm32"))]
    let memory_grow = false;
    let limit = cdk_rsx_platform::ARENA_LIMIT as usize;
    Rejections {
        runtime_capacity,
        runtime_address,
        retained_capacity,
        memory_grow,
        retained_outside_limit: !cdk_rsx_engine_nyxus::contains(limit..limit + 1),
        runtime_outside_limit: !runtime_owns(limit),
    }
}

#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Probe;

impl<A: Access> View<'_, A> {
    pub fn snapshot(&self) -> Result<Snapshot> {
        let data = self.memory.read()?;
        let retained = if data.bytes.capacity() == 0 {
            Allocation::default()
        } else {
            let address = data.bytes.as_ptr().addr();
            let len = data.bytes.capacity();
            let owned = cdk_rsx_engine_nyxus::contains(address..address + WINDOW)
                && cdk_rsx_engine_nyxus::contains(address + len - WINDOW..address + len);
            Allocation {
                address: address as u64,
                bytes: len as u64,
                owned,
                // SAFETY: the private retained Vec owns both initialized windows.
                payload_valid: owned
                    && unsafe { valid_windows(data.bytes.as_ptr(), len, data.seed) },
            }
        };
        let runtime = RUNTIME.inspect(|runtime| {
            std::array::from_fn(|index| {
                runtime
                    .and_then(|runtime| {
                        if index < 2 {
                            runtime.padding[index].as_ref()
                        } else {
                            runtime.high.as_ref()
                        }
                    })
                    .map_or_else(Allocation::default, RuntimeRun::snapshot)
            })
        });
        #[cfg(target_family = "wasm")]
        let (committed_pages, runtime_pages, store_pages, control_pages) = {
            let stats = cdk_rsx_platform::shared_page_stats();
            (
                stats.committed_pages,
                stats.runtime_pages,
                stats.store_pages,
                stats.control_pages,
            )
        };
        #[cfg(not(target_family = "wasm"))]
        let (committed_pages, runtime_pages, store_pages, control_pages) = (0, 0, 0, 0);
        Ok(Snapshot {
            pointer_width: usize::BITS,
            address_limit: cdk_rsx_platform::ARENA_LIMIT,
            committed_pages: committed_pages as u64,
            runtime_pages: runtime_pages as u64,
            store_pages: store_pages as u64,
            control_pages: control_pages as u64,
            retained,
            runtime,
            revision: data.revision,
        })
    }

    pub fn retained_window(&self, offset: u64, length: u32) -> Result<Option<Vec<u8>>> {
        let data = self.memory.read()?;
        let len = data.bytes.capacity() as u64;
        let Some(end) = offset.checked_add(u64::from(length)) else {
            return Ok(None);
        };
        // Never expose the uninitialized capacity between the sentinel windows.
        if len == 0
            || length as usize > WINDOW
            || end > len
            || !(end <= WINDOW as u64 || offset >= len - WINDOW as u64)
        {
            return Ok(None);
        }
        // SAFETY: checked arithmetic admits only a <=64-byte initialized window
        // of this live private Vec. No whole-capacity slice is ever formed.
        let bytes = unsafe {
            core::slice::from_raw_parts(data.bytes.as_ptr().add(offset as usize), length as usize)
        };
        Ok(Some(bytes.to_vec()))
    }
}

impl View<'_, Scope<'_>> {
    pub fn allocate_retained(&self, seed: u8) -> Result<()> {
        memory32_only();
        let mut data = self.memory.write()?;
        assert_eq!(data.bytes.capacity(), 0);
        allocate_padding();
        // The two aligned Runtime runs occupy [1GiB,3GiB). The low unclaimed
        // gap is shorter than this request, forcing a fresh run at 3GiB.
        // Nyxus therefore grows new zero pages instead of clearing a recycled GiB.
        data.bytes
            .try_reserve_exact(HIGH_BYTES)
            .expect("sparse Nyxus capacity");
        assert_eq!(data.bytes.capacity(), HIGH_BYTES);
        assert_eq!(data.bytes.as_ptr().addr(), 3 * GIB);
        assert_eq!(data.bytes.len(), 0);
        // SAFETY: capacity owns HIGH_BYTES and this guard is the sole writer.
        unsafe { write_windows(data.bytes.as_mut_ptr(), HIGH_BYTES, seed) };
        data.seed = seed;
        data.revision += 1;
        Ok(())
    }

    pub fn release_to_runtime(&self, seed: u8) -> Result<()> {
        let mut data = self.memory.write()?;
        assert_eq!(data.bytes.capacity(), HIGH_BYTES);
        data.bytes = RetainedVec::new();
        data.revision += 1;
        allocate_runtime(seed);
        Ok(())
    }

    pub fn bump(&self) -> Result<u64> {
        let mut data = self.memory.write()?;
        data.revision += 1;
        Ok(data.revision)
    }
}
