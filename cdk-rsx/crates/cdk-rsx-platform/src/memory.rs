//! Byte backings and sparse retained loans, independent of the module engine.
mod error;
pub mod page_pool;
mod region;
pub use error::{MemoryError, MemoryResult};
use error::{MemoryError as Error, MemoryResult as Result};
pub use region::{RetainedBounds, RetainedRegion, RetainedRegionMut};

/// A physical byte address space with pinned, independently owned Store windows.
/// Growing initializes new bytes to zero; releasing a Store run may return it
/// to another owner without shrinking the physical address high-water.
/// Mutation failure aborts execution; the host owns rollback. Native backends
/// used outside tests must supply an equivalent boundary or terminate on failure.
/// This trait does not promise power-loss durability for native files.
///
/// # Safety
///
/// This value owns exclusive authority over its Store windows for its lifetime.
/// A sparse backend may share its physical image with disjoint runtime pages;
/// its byte operations and region loans must reject those holes. Store pages
/// stay pinned across calls until explicit whole-extent release. Their payload
/// bytes, lengths and allocation identity cannot change
/// through another live value, shared alias, raw API or interior-mutable handle.
/// A wrapper must preserve that authority; `Clone` may copy the image into an
/// independent backing, but must not create another writer to the same bytes.
/// Sharing counters or failure controls is allowed when they cannot mutate the
/// backing outside its mutable methods. The owning client must end its loans before returning the backing capability.
///
/// Successful reads and byte loans must faithfully expose initialized bytes at
/// the requested in-bounds addresses. Successful writes change exactly their
/// range; growth preserves old bytes and zeroes the newly admitted range. No
/// other owner changes live Store bytes. Claims may initialize newly acquired
/// runs; releases end Store authority over those bytes. Direct loans obey their documented
/// lifetimes, bounds and aliasing rules. A mutation failure must follow the
/// host's abort and whole-execution restoration boundary before reuse.
///
/// Store may reuse checked metadata between synchronous scopes under this
/// authority. Backend authors must not implement this trait for an unguarded
/// shared address space, even when each individual operation uses a `RefCell`.
///
/// ```compile_fail
/// use cdk_rsx_platform::memory::{Memory, MemoryResult as Result};
/// struct Unchecked;
/// impl Memory for Unchecked {
///     fn len(&self) -> u64 { 0 }
///     fn grow_to(&mut self, _: u64) -> Result<()> { Ok(()) }
///     fn read(&self, _: u64, _: &mut [u8]) -> Result<()> { Ok(()) }
///     fn write(&mut self, _: u64, _: &[u8]) -> Result<()> { Ok(()) }
/// }
/// ```
pub unsafe trait Memory {
    /// Abort this execution. IC backends trap directly; the native default
    /// unwinds to a test-host snapshot boundary. Never continue using a native
    /// store after catching this panic without restoring its complete image.
    fn abort(&self, error: Error) -> ! {
        std::panic::panic_any(error)
    }

    /// Format the shared retained page authority without touching Store roots.
    /// Hosts whose bootstrap already initialized it may use the default.
    fn initialize_retained_storage(&mut self) -> Result<()> {
        Ok(())
    }

    /// Validate the saved retained extent authority before interpreting Store.
    /// A host bootstrap may have already performed this check.
    fn validate_retained_storage(&self) -> Result<()> {
        Ok(())
    }

    /// Claim one pinned physically contiguous retained extent. Bytes and
    /// alignment are whole 64 KiB pages; successful claims are initialized.
    fn allocate_retained_extent(&mut self, _bytes: u64, _alignment: u64) -> Result<u64> {
        Err(Error::InvalidInput(
            "retained extent allocation unavailable",
        ))
    }

    /// Release the exact live extent after all Store links and loans detach.
    /// `false` retains ownership for a backend that cannot return the run.
    fn release_retained_extent(&mut self, _offset: u64, _bytes: u64) -> Result<bool> {
        Err(Error::InvalidInput("retained extent release unavailable"))
    }

    /// Resolve an admitted physical address to its exact Store-owned run.
    /// Queries grant no payload reference and never allocate.
    fn retained_extent_containing(&self, _offset: u64) -> Result<Option<(u64, u64)>> {
        Err(Error::InvalidInput("retained extent authority unavailable"))
    }

    /// Claimed Store bytes, distinct from the address high-water in `len`.
    /// The reserved retained anchor counts; shared provider controls do not.
    fn retained_allocated_bytes(&self) -> Result<u64> {
        Ok(self.len())
    }

    fn len(&self) -> u64;
    fn grow_to(&mut self, new_len: u64) -> Result<()>;
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()>;
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()>;
    /// Read a bounded range during an immutable borrow. Direct-memory backends
    /// can lend bytes to this callback; other backends reuse the supplied scratch.
    /// Scratch is opaque reusable workspace; its length need not equal `len`.
    /// Only the requested range is read and lent to the callback, which cannot
    /// retain a slice after this borrow or mutate the memory.
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        if scratch.len() < len {
            scratch.resize(len, 0);
        }
        let bytes = &mut scratch[..len];
        self.read(offset, bytes)?;
        f(bytes)
    }

    /// Lend an address-space capability whose individual windows are bounded.
    ///
    /// The default uses a whole-arena slice and rejects lengths above
    /// `isize::MAX`. Backends and wrappers supporting larger retained arenas
    /// must override or forward both region methods without constructing that slice.
    fn with_retained_region<T>(
        &self,
        f: impl FnOnce(RetainedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        let len = usize::try_from(self.len()).map_err(|_| Error::Capacity)?;
        if len > isize::MAX as usize {
            return Err(Error::Capacity);
        }
        self.with_retained_bytes(0, len, |bytes| f(RetainedRegion::from_slice(bytes)))
    }
    /// Exclusive address-space capability; windows borrow this capability.
    ///
    /// Like `with_retained_region`, the default uses a whole-arena slice and is
    /// limited to `isize::MAX`. Large-memory wrappers must forward this method too.
    fn with_retained_region_mut<T>(
        &mut self,
        f: impl FnOnce(RetainedRegionMut<'_>) -> Result<T>,
    ) -> Result<T> {
        let len = usize::try_from(self.len()).map_err(|_| Error::Capacity)?;
        if len > isize::MAX as usize {
            return Err(Error::Capacity);
        }
        self.with_retained_bytes_mut(0, len, |bytes| f(RetainedRegionMut::from_slice(bytes)))
    }

    /// Lend retained bytes directly, without a scratch copy. Copying backends
    /// deliberately do not implement this capability. The callback cannot keep
    /// the slice, and the borrow excludes growth or mutation while it is live.
    /// No host-pointer alignment beyond `u8` is promised.
    ///
    /// ```compile_fail
    /// use cdk_rsx_platform::memory::{Memory, VecMemory};
    /// let memory = VecMemory::from_bytes(vec![0; 8]);
    /// let escaped = memory.with_retained_bytes(0, 8, |bytes| Ok(bytes));
    /// ```
    fn with_retained_bytes<T>(
        &self,
        _offset: u64,
        _len: usize,
        _f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        Err(Error::InvalidInput("direct retained access unavailable"))
    }

    /// Exclusively lend retained bytes in place. There is no write-back copy or
    /// local rollback: changes are immediate and the host rolls back a trap.
    /// The callback cannot reenter, grow or release this backing while borrowed.
    /// No host-pointer alignment beyond `u8` is promised.
    ///
    /// ```compile_fail
    /// use cdk_rsx_platform::memory::{Memory, VecMemory};
    /// let mut memory = VecMemory::from_bytes(vec![0; 8]);
    /// memory.with_retained_bytes_mut(0, 8, |bytes| {
    ///     memory.grow_to(65_536)?;
    ///     bytes[0] = 1;
    ///     Ok(())
    /// }).unwrap();
    /// ```
    fn with_retained_bytes_mut<T>(
        &mut self,
        _offset: u64,
        _len: usize,
        _f: impl FnOnce(&mut [u8]) -> Result<T>,
    ) -> Result<T> {
        Err(Error::InvalidInput("direct retained access unavailable"))
    }

    /// Lend a disjoint retained source and destination for copying or reshaping
    /// a collection after allocation. Both ranges stay fixed for the callback;
    /// overlapping ranges are rejected, including through a copying backend.
    fn with_retained_pair<T>(
        &mut self,
        _source: (u64, usize),
        _target: (u64, usize),
        _f: impl FnOnce(&[u8], &mut [u8]) -> Result<T>,
    ) -> Result<T> {
        Err(Error::InvalidInput("direct retained access unavailable"))
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Native byte-image backing for provider tests and encoded byte stores.
/// Cloning copies bytes into an independent image. Growth may relocate the Vec
/// only outside a borrowed byte window. This is not a typed retained-pointer
/// image: serializing these bytes never rebases native pointers.
#[derive(Clone, Debug, Default)]
pub struct VecMemory {
    bytes: Vec<u8>,
    // Transient mode only; the provider table itself persists in `bytes`.
    // Stable/plain byte images do not install a retained provider.
    sparse: bool,
}
impl VecMemory {
    pub fn new() -> Self {
        Self::default()
    }
    /// Create a plain byte image. Retained initialization requires a whole-page
    /// length, including an empty image.
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self {
            bytes,
            sparse: false,
        }
    }
    /// Admit an existing sparse byte image after validating its page authority.
    /// Unlike plain `from_bytes`, this never guesses an application root format.
    pub fn reopen_retained(bytes: Vec<u8>) -> Result<Self> {
        if bytes.len() < page_pool::PAGE_BYTES
            || !bytes.len().is_multiple_of(page_pool::PAGE_BYTES)
            || bytes.len() / page_pool::PAGE_BYTES > page_pool::MAX_PAGES
        {
            return Err(Error::UnsupportedFormat);
        }
        let memory = Self {
            bytes,
            sparse: true,
        };
        memory.validate_retained_storage()?;
        if !memory.bounds().pool().installed().map_err(pool_error)? {
            return Err(Error::UnsupportedFormat);
        }
        Ok(memory)
    }
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
    fn bounds(&self) -> VecBounds {
        VecBounds {
            pointer: self.bytes.as_ptr().cast_mut(),
            pages: self.bytes.len() / page_pool::PAGE_BYTES,
        }
    }
    fn check_range(&self, offset: u64, len: usize) -> Result<core::ops::Range<usize>> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(len).ok_or(Error::Bounds)?;
        if end > self.bytes.len() || (self.sparse && !self.bounds().contains(start..end)) {
            return Err(Error::Bounds);
        }
        Ok(start..end)
    }
}

fn native_pool_config() -> page_pool::Config {
    page_pool::Config {
        reserved_pages: 1,
        max_pages: page_pool::MAX_PAGES,
        alignment_origin: 0,
        protected: None,
    }
}
fn pool_error(error: page_pool::PoolError) -> Error {
    match error {
        page_pool::PoolError::Exhausted => Error::Capacity,
        page_pool::PoolError::Invalid => Error::Bounds,
        page_pool::PoolError::Corrupt => Error::Corrupt("retained page authority"),
    }
}
struct VecBacking<'a>(&'a mut Vec<u8>);
// SAFETY: the Vec is exclusively borrowed for this short provider operation;
// no payload pointer survives a relocation and control_ptr is reacquired.
// Retained initialization/reopen admit only whole-page images; extent claims
// preserve that length invariant, so newly exposed pages are entirely zero.
unsafe impl page_pool::Backing for VecBacking<'_> {
    fn control_ptr(&self) -> *mut u8 {
        self.0.as_ptr().cast_mut()
    }
    fn pages(&self) -> usize {
        self.0.len() / page_pool::PAGE_BYTES
    }
    fn grow_to(&mut self, pages: usize) -> bool {
        let Some(len) = pages.checked_mul(page_pool::PAGE_BYTES) else {
            return false;
        };
        if len > self.0.len() {
            if self.0.try_reserve_exact(len - self.0.len()).is_err() {
                return false;
            }
            self.0.resize(len, 0);
        }
        true
    }
    unsafe fn zero(&mut self, bytes: core::ops::Range<usize>) {
        self.0[bytes].fill(0);
    }
}
#[derive(Clone, Copy)]
struct VecBounds {
    pointer: *mut u8,
    pages: usize,
}
// SAFETY: used only for read-only provider queries during an owning image loan.
// Mutation/growth methods are unreachable and no table reference is retained.
unsafe impl page_pool::Backing for VecBounds {
    fn control_ptr(&self) -> *mut u8 {
        self.pointer
    }
    fn pages(&self) -> usize {
        self.pages
    }
    fn grow_to(&mut self, _: usize) -> bool {
        false
    }
    unsafe fn zero(&mut self, _: core::ops::Range<usize>) {
        unreachable!()
    }
}
impl VecBounds {
    fn pool(self) -> page_pool::Pool<Self> {
        // SAFETY: initialization/format is checked before this mode is enabled.
        unsafe { page_pool::Pool::attach(self, native_pool_config()) }
    }
}
// SAFETY: each accepted window is wholly inside the Store root or pages
// exclusively owned by Store. The native callback borrow pins the Vec.
unsafe impl RetainedBounds for VecBounds {
    fn contains(&self, bytes: core::ops::Range<usize>) -> bool {
        if bytes.start > bytes.end || bytes.end > self.pages * page_pool::PAGE_BYTES {
            return false;
        }
        if bytes.end <= page_pool::ROOT_BYTES {
            return true;
        }
        if bytes.start < page_pool::PAGE_BYTES {
            return false;
        }
        if self.pages > page_pool::MAX_PAGES || self.pool().committed_pages() != self.pages {
            return false;
        }
        let end_page = bytes.end.div_ceil(page_pool::PAGE_BYTES);
        self.pool().contains(
            page_pool::Owner::Store,
            bytes.start / page_pool::PAGE_BYTES..end_page,
        )
    }
}
// SAFETY: The Vec is owned, clones copy its bytes, and mutation requires this value's exclusive borrow.
unsafe impl Memory for VecMemory {
    fn initialize_retained_storage(&mut self) -> Result<()> {
        if self.sparse {
            return Err(Error::InvalidInput("retained provider already initialized"));
        }
        // A preserved partial tail would become nonzero "new" page contents
        // on later growth. Reject before formatting or changing image mode.
        if !self.bytes.len().is_multiple_of(page_pool::PAGE_BYTES) {
            return Err(Error::InvalidInput("retained image is not page aligned"));
        }
        // SAFETY: formatting owns an uninstalled image and no payload loan.
        let mut pool = unsafe {
            page_pool::Pool::initialize(VecBacking(&mut self.bytes), native_pool_config())
        }
        .map_err(pool_error)?;
        pool.install_store().map_err(pool_error)?;
        self.sparse = true;
        Ok(())
    }
    fn validate_retained_storage(&self) -> Result<()> {
        if !self.sparse || !self.bytes.len().is_multiple_of(page_pool::PAGE_BYTES) {
            return Err(Error::UnsupportedFormat);
        }
        self.bounds().pool().validate().map_err(pool_error)
    }
    fn allocate_retained_extent(&mut self, bytes: u64, alignment: u64) -> Result<u64> {
        let page = page_pool::PAGE_BYTES as u64;
        if !self.sparse
            || bytes == 0
            || !bytes.is_multiple_of(page)
            || !alignment.is_multiple_of(page)
        {
            return Err(Error::Bounds);
        }
        let count = usize::try_from(bytes / page).map_err(|_| Error::Capacity)?;
        let alignment = usize::try_from(alignment / page).map_err(|_| Error::Capacity)?;
        // SAFETY: this backend owns initialized provider controls exclusively.
        let mut pool =
            unsafe { page_pool::Pool::attach(VecBacking(&mut self.bytes), native_pool_config()) };
        let run = pool
            .claim(page_pool::Owner::Store, count, alignment)
            .map_err(pool_error)?;
        Ok(run.address() as u64)
    }
    fn release_retained_extent(&mut self, offset: u64, bytes: u64) -> Result<bool> {
        let page = page_pool::PAGE_BYTES as u64;
        if !self.sparse || !offset.is_multiple_of(page) || !bytes.is_multiple_of(page) {
            return Err(Error::Bounds);
        }
        let run = page_pool::Run {
            start: usize::try_from(offset / page).map_err(|_| Error::Bounds)?,
            count: usize::try_from(bytes / page).map_err(|_| Error::Bounds)?,
        };
        let mut pool =
            unsafe { page_pool::Pool::attach(VecBacking(&mut self.bytes), native_pool_config()) };
        // SAFETY: Store has detached this exact currently owned whole run.
        unsafe { pool.release(page_pool::Owner::Store, run) }.map_err(pool_error)?;
        Ok(true)
    }
    fn retained_extent_containing(&self, offset: u64) -> Result<Option<(u64, u64)>> {
        if !self.sparse {
            return Err(Error::UnsupportedFormat);
        }
        let page =
            usize::try_from(offset / page_pool::PAGE_BYTES as u64).map_err(|_| Error::Bounds)?;
        Ok(self
            .bounds()
            .pool()
            .containing(page_pool::Owner::Store, page)
            .map(|run| (run.address() as u64, run.bytes() as u64)))
    }
    fn retained_allocated_bytes(&self) -> Result<u64> {
        if !self.sparse {
            return Ok(self.len());
        }
        Ok(page_pool::ROOT_BYTES as u64
            + self
                .bounds()
                .pool()
                .allocated_pages(page_pool::Owner::Store) as u64
                * page_pool::PAGE_BYTES as u64)
    }
    fn with_retained_region<T>(
        &self,
        f: impl FnOnce(RetainedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        if !self.sparse {
            return f(RetainedRegion::from_slice(&self.bytes));
        }
        let bounds = self.bounds();
        // SAFETY: the callback borrow prevents native Vec relocation; bounds
        // grants only initialized Store windows, excluding provider/runtime.
        f(unsafe {
            RetainedRegion::from_raw_parts_with_bounds(self.bytes.as_ptr(), self.len(), &bounds)?
        })
    }
    fn with_retained_region_mut<T>(
        &mut self,
        f: impl FnOnce(RetainedRegionMut<'_>) -> Result<T>,
    ) -> Result<T> {
        if !self.sparse {
            return f(RetainedRegionMut::from_slice(&mut self.bytes));
        }
        let bounds = self.bounds();
        let len = self.len();
        f(unsafe {
            RetainedRegionMut::from_raw_parts_with_bounds(self.bytes.as_mut_ptr(), len, &bounds)?
        })
    }
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }
    fn grow_to(&mut self, new_len: u64) -> Result<()> {
        let size = usize::try_from(new_len).map_err(|_| Error::Capacity)?;
        if self.sparse && size > self.bytes.len() {
            return Err(Error::InvalidInput("retained growth requires extent claim"));
        }
        if size > self.bytes.len() {
            self.bytes
                .try_reserve_exact(size - self.bytes.len())
                .map_err(|_| Error::Capacity)?;
            self.bytes.resize(size, 0);
        }
        Ok(())
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        let range = self.check_range(offset, out.len())?;
        out.copy_from_slice(&self.bytes[range]);
        Ok(())
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        _scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        f(&self.bytes[self.check_range(offset, len)?])
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        let range = self.check_range(offset, bytes.len())?;
        self.bytes[range].copy_from_slice(bytes);
        Ok(())
    }

    fn with_retained_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        f(&self.bytes[self.check_range(offset, len)?])
    }

    fn with_retained_bytes_mut<T>(
        &mut self,
        offset: u64,
        len: usize,
        f: impl FnOnce(&mut [u8]) -> Result<T>,
    ) -> Result<T> {
        let range = self.check_range(offset, len)?;
        f(&mut self.bytes[range])
    }

    fn with_retained_pair<T>(
        &mut self,
        source: (u64, usize),
        target: (u64, usize),
        f: impl FnOnce(&[u8], &mut [u8]) -> Result<T>,
    ) -> Result<T> {
        let source_range = self.check_range(source.0, source.1)?;
        let target_range = self.check_range(target.0, target.1)?;
        let (start, end) = (source_range.start, source_range.end);
        let (target_start, target_end) = (target_range.start, target_range.end);
        if end > target_start && target_end > start {
            return Err(Error::InvalidInput("overlapping retained windows"));
        }
        // SAFETY: both exact windows passed Store ownership/bounds checks and
        // are disjoint. No intermediate slice spans runtime or provider holes.
        let pointer = self.bytes.as_mut_ptr();
        unsafe {
            f(
                core::slice::from_raw_parts(pointer.add(start), source.1),
                core::slice::from_raw_parts_mut(pointer.add(target_start), target.1),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retained_initialization_rejects_partial_pages_before_mutation() {
        let page = page_pool::PAGE_BYTES;
        for len in [1, page_pool::ROOT_BYTES, page - 1, page + 1] {
            let bytes = vec![0xa5; len];
            let mut memory = VecMemory::from_bytes(bytes.clone());
            assert_eq!(
                memory.initialize_retained_storage(),
                Err(Error::InvalidInput("retained image is not page aligned"))
            );
            assert_eq!(memory.as_bytes(), bytes);
            assert!(!memory.sparse);
        }
    }

    #[test]
    fn aligned_initialization_preserves_root_and_grows_zero_store_pages() -> Result<()> {
        let page = page_pool::PAGE_BYTES;
        let mut memory = VecMemory::from_bytes(vec![0xa5; page]);
        memory.initialize_retained_storage()?;
        memory.validate_retained_storage()?;
        assert_eq!(
            &memory.as_bytes()[..page_pool::ROOT_BYTES],
            &[0xa5; page_pool::ROOT_BYTES]
        );
        let offset = memory.allocate_retained_extent(page as u64, page as u64)?;
        assert_eq!(offset, page as u64);
        memory.with_retained_bytes(offset, page, |bytes| {
            assert!(bytes.iter().all(|byte| *byte == 0));
            Ok(())
        })?;
        memory.validate_retained_storage()
    }

    #[test]
    fn native_provider_excludes_runtime_holes_and_reopens_exact_ownership() -> Result<()> {
        let mut memory = VecMemory::new();
        memory.initialize_retained_storage()?;
        let runtime = {
            let mut pool = unsafe {
                page_pool::Pool::attach(VecBacking(&mut memory.bytes), native_pool_config())
            };
            pool.claim(page_pool::Owner::Runtime, 3, 1)
                .map_err(pool_error)?
        };
        memory.bytes[runtime.address()..runtime.address() + runtime.bytes()].fill(0xa5);
        let retained = memory.allocate_retained_extent(
            17 * page_pool::PAGE_BYTES as u64,
            page_pool::PAGE_BYTES as u64,
        )?;
        memory.write(retained + 32, b"pinned")?;
        let expected = Some((retained, 17 * page_pool::PAGE_BYTES as u64));
        assert_eq!(memory.retained_extent_containing(retained + 123)?, expected);
        assert_eq!(
            memory.retained_extent_containing(runtime.address() as u64)?,
            None
        );
        assert_eq!(memory.read(512, &mut [0]), Err(Error::Bounds));
        assert_eq!(
            memory.read(runtime.address() as u64, &mut [0]),
            Err(Error::Bounds)
        );
        memory.with_retained_region(|region| {
            assert!(region.get(0..512).is_some());
            assert!(region.get(512..513).is_none());
            assert!(
                region
                    .get(runtime.address()..runtime.address() + 1)
                    .is_none()
            );
            assert_eq!(
                &region[retained as usize + 32..retained as usize + 38],
                b"pinned"
            );
            Ok(())
        })?;
        memory.with_retained_region_mut(|mut region| {
            assert!(
                region
                    .get_mut(runtime.address()..runtime.address() + 1)
                    .is_none()
            );
            assert!(region.as_region().get(512..513).is_none());
            region[retained as usize + 31] = 9;
            Ok(())
        })?;
        // The image alone restores authority; no transient extent catalog exists.
        let mut memory = VecMemory::reopen_retained(memory.into_bytes())?;
        memory.validate_retained_storage()?;
        assert_eq!(memory.retained_extent_containing(retained + 123)?, expected);
        assert_eq!(
            memory.retained_allocated_bytes()?,
            512 + 17 * page_pool::PAGE_BYTES as u64
        );
        let mut data = [0; 6];
        memory.read(retained + 32, &mut data)?;
        assert_eq!(&data, b"pinned");
        assert!(memory.release_retained_extent(retained, 17 * page_pool::PAGE_BYTES as u64)?);
        assert_eq!(memory.read(retained, &mut [0]), Err(Error::Bounds));
        assert_eq!(
            memory.release_retained_extent(retained, 17 * page_pool::PAGE_BYTES as u64),
            Err(Error::Bounds)
        );
        // Recycled runtime contents must become initialized zero Store bytes.
        {
            let mut pool = unsafe {
                page_pool::Pool::attach(VecBacking(&mut memory.bytes), native_pool_config())
            };
            unsafe { pool.release(page_pool::Owner::Runtime, runtime) }.map_err(pool_error)?;
        }
        let reused = memory.allocate_retained_extent(
            3 * page_pool::PAGE_BYTES as u64,
            page_pool::PAGE_BYTES as u64,
        )?;
        assert_eq!(reused, runtime.address() as u64);
        memory.with_retained_bytes(reused, runtime.bytes(), |bytes| {
            assert!(bytes.iter().all(|byte| *byte == 0));
            Ok(())
        })
    }

    #[test]
    fn plain_byte_images_grow_zeroed_without_installing_a_provider() -> Result<()> {
        let mut memory = VecMemory::from_bytes(vec![1, 2, 3]);
        memory.grow_to(9)?;
        assert_eq!(memory.as_bytes(), &[1, 2, 3, 0, 0, 0, 0, 0, 0]);
        memory.write(4, &[7, 8])?;
        let copied = memory.clone();
        memory.write(4, &[9])?;
        assert_eq!(&copied.as_bytes()[4..6], &[7, 8]);
        assert_eq!(memory.read(9, &mut [0]), Err(Error::Bounds));
        assert_eq!(
            memory.validate_retained_storage(),
            Err(Error::UnsupportedFormat)
        );
        assert!(VecMemory::reopen_retained(memory.into_bytes()).is_err());
        Ok(())
    }
}
