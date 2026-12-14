//! Explicit, reusable transient storage for synchronous work.
//!
//! Borrow once for a batch. Keep replies, saved requests and any other data
//! that must survive the scope in separate, owned storage.

use crate::WASM_PAGE;
use core::{alloc::Layout, cell::RefCell, slice};

/// Failure to lend the entire requested prefix. The callback has not run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// The requested length exceeds the configured byte cap.
    CapacityExceeded,
    /// A callback already holds this workspace, even for an empty slice.
    Busy,
    /// The page-rounded cap cannot be represented as a Rust allocation.
    SizeOverflow,
    /// The allocator could not supply one contiguous run for the cap.
    AllocationFailed,
}

/// A fixed byte budget backed by its own runtime pages, acquired lazily.
///
/// The first nonempty call reserves the cap rounded up to 64 KiB. Only newly
/// exposed bytes are initialized on entry. Dropping the workspace releases
/// the allocation. Reuse the same instance across calls to keep its baseline.
/// A first use of recycled storage can itself change committed bytes.
///
/// ```
/// use cdk_rsx_platform::scratch::Workspace;
///
/// let workspace = Workspace::new(1024);
/// let result = workspace.with_bytes(7, |bytes| {
///     bytes.copy_from_slice(b"example");
///     bytes[0]
/// }).unwrap();
/// assert_eq!(result, b'e');
/// workspace.with_bytes(8, |bytes| assert_eq!(bytes, &[0; 8])).unwrap();
/// ```
pub struct Workspace {
    cap: usize,
    storage: RefCell<Storage>,
}

// The runtime allocator serves this layout from a direct run. The Vec owns
// the allocation and its matching deallocation layout. Its length stays zero:
// only a byte prefix of the spare capacity is ever known to be initialized.
#[repr(C, align(65536))]
struct Page([u8; WASM_PAGE]);
const _: () = {
    assert!(align_of::<Page>() == WASM_PAGE);
    assert!(size_of::<Page>() == WASM_PAGE);
};

struct Storage {
    pages: Vec<Page>,
    initialized: usize,
}

impl Workspace {
    /// Set the logical cap without allocating. The first nonempty borrow
    /// checks the allocation layout and can fail even for a short request.
    pub const fn new(cap_bytes: usize) -> Self {
        Self {
            cap: cap_bytes,
            storage: RefCell::new(Storage {
                pages: Vec::new(),
                initialized: 0,
            }),
        }
    }

    /// Configured byte cap, excluding page rounding.
    pub const fn capacity(&self) -> usize {
        self.cap
    }

    /// Lend exactly `len` initialized zero bytes at a 64 KiB-aligned address.
    ///
    /// The whole slice is cleared before returning, including when `f` returns
    /// an error, and on native unwind. A Wasm trap relies on IC rollback.
    /// This does not provide secure erasure. Concurrent scopes need distinct
    /// workspaces. Reentry on this instance returns [`Error::Busy`].
    ///
    /// Safe code cannot return the loan or capture it in a returned future.
    ///
    /// ```compile_fail
    /// use cdk_rsx_platform::scratch::Workspace;
    /// let workspace = Workspace::new(32);
    /// let escaped = workspace.with_bytes(32, |bytes| &mut bytes[1..]);
    /// ```
    ///
    /// ```compile_fail
    /// use cdk_rsx_platform::scratch::Workspace;
    /// let workspace = Workspace::new(32);
    /// let deferred = workspace.with_bytes(32, |bytes| async move {
    ///     std::future::ready(()).await;
    ///     bytes.fill(1);
    /// });
    /// ```
    pub fn with_bytes<R>(
        &self,
        len: usize,
        f: impl for<'a> FnOnce(&'a mut [u8]) -> R,
    ) -> Result<R, Error> {
        self.with_range(0..len, f)
    }

    /// Borrow and restore one exact island in the reserved allocation. This
    /// leaves intervening pages untouched. The byte address is page-aligned
    /// plus the supplied offset for nonempty ranges. An inverted range or an
    /// endpoint beyond the cap returns [Error::CapacityExceeded].
    ///
    /// Each disjoint island beyond the known contiguous prefix is initialized
    /// on every entry. This avoids scanning or tracking holes, at the cost of
    /// a second write over that island. Use [Self::with_bytes] for dense work.
    pub fn with_range<R>(
        &self,
        range: core::ops::Range<usize>,
        f: impl for<'a> FnOnce(&'a mut [u8]) -> R,
    ) -> Result<R, Error> {
        let mut storage = self.storage.try_borrow_mut().map_err(|_| Error::Busy)?;
        if range.start > range.end || range.end > self.cap {
            return Err(Error::CapacityExceeded);
        }
        if range.is_empty() {
            // SAFETY: the Vec pointer is aligned and non-null even before
            // reservation. An empty slice requires no initialized storage.
            let base = storage.pages.as_mut_ptr().cast::<u8>();
            return Ok(f(unsafe { slice::from_raw_parts_mut(base, 0) }));
        }
        if storage.pages.capacity() == 0 {
            let count = self.cap.div_ceil(WASM_PAGE);
            Layout::array::<Page>(count).map_err(|_| Error::SizeOverflow)?;
            storage
                .pages
                .try_reserve_exact(count)
                .map_err(|_| Error::AllocationFailed)?;
        }
        let base = storage.pages.as_mut_ptr().cast::<u8>();
        // SAFETY: the Vec is never resized after reservation. Its single
        // allocation covers the cap. The exclusive borrow lasts through
        // restoration. Prior scopes left [0, initialized) zero. Initialize
        // every other lent byte before creating references. A hole must
        // never be included in the known prefix.
        let restore = unsafe {
            let start = range.start.max(storage.initialized);
            if start < range.end {
                base.add(start).write_bytes(0, range.end - start);
                if range.start <= storage.initialized {
                    storage.initialized = range.end;
                }
            }
            Restore(slice::from_raw_parts_mut(
                base.add(range.start),
                range.len(),
            ))
        };
        Ok(f(restore.0))
    }
}

// The caller receives a reborrow and cannot forget this guard.
struct Restore<'a>(&'a mut [u8]);

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        restore_bytes(self.0);
        // Heap delta observes even the final clear before a workspace is
        // dropped. Discourage dead-store elimination in that case too.
        core::hint::black_box(&*self.0);
    }
}

// The IC meters bulk fill by byte. Keep large clears as vector stores even
// under LTO. This restores public scratch and does not guarantee erasure.
#[inline]
fn restore_bytes(bytes: &mut [u8]) {
    #[cfg(all(target_family = "wasm", target_feature = "simd128"))]
    if bytes.len() >= 128 {
        #[cfg(target_arch = "wasm32")]
        use core::arch::wasm32::{u8x16_splat, v128};
        #[cfg(target_arch = "wasm64")]
        use core::arch::wasm64::{u8x16_splat, v128};
        // SAFETY: v128 accepts all bit patterns and contains no padding.
        // align_to_mut yields disjoint aligned lanes within initialized bytes.
        let (head, lanes, tail) = unsafe { bytes.align_to_mut::<v128>() };
        head.fill(0);
        for lane in lanes {
            // SAFETY: the exclusive reference covers the full aligned store.
            unsafe { core::ptr::write_volatile(lane, u8x16_splat(0)) };
        }
        tail.fill(0);
        return;
    }
    bytes.fill(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn assert_restored(workspace: &Workspace, high_water: usize) {
        let storage = workspace.storage.borrow();
        assert_eq!(storage.initialized, high_water);
        // SAFETY: observe the initialized prefix directly, before any new
        // call could reinitialize it. The shared borrow excludes new grants.
        let bytes =
            unsafe { slice::from_raw_parts(storage.pages.as_ptr().cast::<u8>(), high_water) };
        assert!(bytes.iter().all(|&b| b == 0));
    }

    #[test]
    fn admission_is_lazy_all_or_nothing_and_checked_after_page_rounding() {
        for cap in [0, 7, WASM_PAGE + 3, isize::MAX as usize, usize::MAX] {
            let workspace = Workspace::new(cap);
            assert_eq!(workspace.capacity(), cap);
            workspace
                .with_bytes(0, |bytes| {
                    assert!(bytes.is_empty());
                    assert!(bytes.as_ptr().addr().is_multiple_of(WASM_PAGE));
                    assert_eq!(workspace.with_bytes(0, |_| ()), Err(Error::Busy));
                })
                .unwrap();
            if cap < usize::MAX {
                assert_eq!(
                    workspace.with_bytes(cap + 1, |_| ()),
                    Err(Error::CapacityExceeded)
                );
            }
            if cap >= isize::MAX as usize {
                assert_eq!(workspace.with_bytes(1, |_| ()), Err(Error::SizeOverflow));
            }
            assert_eq!(workspace.storage.borrow().pages.capacity(), 0);
        }
    }

    #[test]
    fn recycled_bytes_start_dirty_and_only_the_lent_prefix_changes() {
        const CAP: usize = WASM_PAGE + 13;
        const RESERVED: usize = WASM_PAGE * 2;
        let mut workspace = Workspace::new(CAP);
        let pages = &mut workspace.storage.get_mut().pages;
        pages.try_reserve_exact(2).unwrap();
        // SAFETY: seed the entire reserved test allocation, including padding.
        unsafe { pages.as_mut_ptr().cast::<u8>().write_bytes(0xa7, RESERVED) };
        let address = pages.as_ptr().addr();
        let mut high_water = 0;
        for len in [5, WASM_PAGE - 1, CAP, 3, 0, CAP, 4097, CAP] {
            workspace
                .with_bytes(len, |bytes| {
                    assert_eq!(bytes.as_ptr().addr(), address);
                    assert!(address.is_multiple_of(WASM_PAGE));
                    assert_eq!(bytes.len(), len);
                    assert!(bytes.iter().all(|&b| b == 0));
                    for byte in bytes.iter_mut().step_by(4093) {
                        *byte = 0x63;
                    }
                    if let Some(last) = bytes.last_mut() {
                        *last = 0x91;
                    }
                })
                .unwrap();
            high_water = high_water.max(len);
            assert_restored(&workspace, high_water);
            assert_eq!(
                workspace.with_bytes(CAP + 1, |_| ()),
                Err(Error::CapacityExceeded)
            );
            let storage = workspace.storage.borrow();
            // SAFETY: the test initialized even the unexposed bytes above.
            let all =
                unsafe { slice::from_raw_parts(storage.pages.as_ptr().cast::<u8>(), RESERVED) };
            assert!(all[high_water..].iter().all(|&b| b == 0xa7));
        }
    }

    #[test]
    fn nesting_preserves_both_active_buffers_and_owned_output() {
        let outer = Workspace::new(32);
        let inner = Workspace::new(32);
        let reply = outer
            .with_bytes(32, |first| {
                first.fill(0x3c);
                for len in [0, 32] {
                    assert_eq!(outer.with_bytes(len, |_| ()), Err(Error::Busy));
                }
                inner
                    .with_bytes(32, |second| {
                        assert_ne!(first.as_ptr(), second.as_ptr());
                        second.fill(0x91);
                        assert_eq!(first, &[0x3c; 32]);
                    })
                    .unwrap();
                assert_restored(&inner, 32);
                first.to_vec()
            })
            .unwrap();
        assert_restored(&outer, 32);
        assert_eq!(reply, [0x3c; 32]);
    }

    #[test]
    fn business_error_and_unwind_restore_before_reentry() {
        let workspace = Workspace::new(4097);
        let result = workspace.with_bytes(31, |bytes| {
            bytes.fill(0xab);
            Err::<(), _>("rejected")
        });
        assert_eq!(result, Ok(Err("rejected")));
        assert_restored(&workspace, 31);
        let panic = catch_unwind(AssertUnwindSafe(|| {
            workspace.with_bytes(4097, |bytes| {
                bytes.fill(0x7f);
                panic!("before return");
            })
        }));
        assert!(panic.is_err());
        assert_restored(&workspace, 4097);
        workspace
            .with_bytes(4097, |bytes| assert!(bytes.iter().all(|&b| b == 0)))
            .unwrap();
    }

    #[test]
    fn disjoint_ranges_skip_dirty_holes_and_cannot_poison_later_prefixes() {
        let cap = WASM_PAGE * 3;
        let mut workspace = Workspace::new(cap);
        let invalid = core::ops::Range { start: 17, end: 9 };
        for range in [invalid, cap..cap + 1, 0..usize::MAX] {
            assert_eq!(
                workspace.with_range(range, |_| panic!()),
                Err(Error::CapacityExceeded)
            );
        }
        workspace
            .with_range(cap..cap, |b| assert!(b.is_empty()))
            .unwrap();
        let storage = workspace.storage.get_mut();
        assert_eq!(storage.pages.capacity(), 0);
        storage.pages.try_reserve_exact(3).unwrap();
        // SAFETY: the test owns all three allocated pages and seeds every byte.
        unsafe {
            storage
                .pages
                .as_mut_ptr()
                .cast::<u8>()
                .write_bytes(0xbc, cap)
        };
        let mut expected = vec![0xbc; cap];
        let start = 2 * WASM_PAGE + 257;
        for range in [
            start..start + 513,
            start..start + 64,
            cap - 129..cap,
            0..127,
            43..128,
            128..255,
            0..cap,
        ] {
            workspace
                .with_range(range.clone(), |bytes| {
                    assert_eq!(bytes.as_ptr().addr() % WASM_PAGE, range.start % WASM_PAGE);
                    assert!(bytes.iter().all(|b| *b == 0));
                    assert_eq!(workspace.with_bytes(1, |_| ()), Err(Error::Busy));
                    bytes.fill(0x71);
                })
                .unwrap();
            expected[range].fill(0);
            let storage = workspace.storage.borrow();
            // SAFETY: the seed above initialized the complete reservation. The
            // shared borrow prevents mutation while we verify all neighbors.
            let bytes = unsafe { slice::from_raw_parts(storage.pages.as_ptr().cast::<u8>(), cap) };
            assert_eq!(bytes, expected);
        }
        assert_restored(&workspace, cap);
    }
}
