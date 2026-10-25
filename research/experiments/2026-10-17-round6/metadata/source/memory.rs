//! Backing-memory interface. All offsets and lengths are bytes, not IC pages.
use crate::{Error, Result, StoreId};

/// Where an allocation lives within a store. The choice is saved with the
/// allocation; reopening a module never changes its placement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u64)]
pub enum Storage {
    #[default]
    Retained = 0,
    Stable = 1 << 63,
}

const STORAGE_TAG: u64 = 1 << 63;

impl Storage {
    pub(crate) fn address(self, offset: u64) -> Result<u64> {
        if offset >= STORAGE_TAG {
            return Err(Error::Bounds);
        }
        Ok(self as u64 | offset)
    }

    pub(crate) fn of_address(address: u64) -> Self {
        if address & STORAGE_TAG == 0 {
            Self::Retained
        } else {
            Self::Stable
        }
    }

    pub(crate) fn local_offset(address: u64) -> u64 {
        address & !STORAGE_TAG
    }
}

/// A grow-only byte address space. Growing initializes new bytes to zero.
/// Mutation failure aborts execution; the host owns rollback. Native backends
/// used outside tests must supply an equivalent boundary or terminate on failure.
/// This trait does not promise power-loss durability for native files.
pub trait Memory {
    /// Abort this execution. IC backends trap directly; the native default
    /// unwinds to a test-host snapshot boundary. Never continue using a native
    /// store after catching this panic without restoring its complete image.
    fn abort(&self, error: Error) -> ! {
        std::panic::panic_any(error)
    }

    /// Mint the identity stored when formatting a new image. Native backends use
    /// OS entropy. Wasm backends must supply a namespace explicitly: no timer,
    /// counter reset, async call or implicit shared namespace is substituted.
    fn fresh_store_id(&self) -> Result<StoreId> {
        #[cfg(not(target_family = "wasm"))]
        {
            let mut bytes = [0; StoreId::ENCODED_SIZE];
            loop {
                getrandom::fill(&mut bytes).map_err(|_| Error::EntropyUnavailable)?;
                let id = StoreId::from_bytes(bytes);
                if !id.is_nil() {
                    return Ok(id);
                }
            }
        }
        #[cfg(target_family = "wasm")]
        {
            Err(Error::UnsupportedFormat)
        }
    }
    /// Backends owning a specific host domain can reject an image from another
    /// domain on reopen. Wrappers must delegate both identity methods.
    fn expected_store_id(&self) -> Option<StoreId> {
        None
    }

    /// Check all host domains participating in this memory image. Composite
    /// backends must validate each constituent domain, not only the root's.
    fn validate_store_id(&self, id: StoreId) -> Result<()> {
        if self
            .expected_store_id()
            .is_some_and(|expected| expected != id)
        {
            return Err(Error::WrongStore);
        }
        Ok(())
    }

    /// Single backends expose their ordinary address space as retained storage.
    /// Use [`HybridMemory`] to provide independently placed stable allocations.
    fn supports_storage(&self, storage: Storage) -> bool {
        storage == Storage::Retained
    }

    fn storage_len(&self, storage: Storage) -> Result<u64> {
        match storage {
            Storage::Retained => Ok(self.len()),
            Storage::Stable => Err(Error::InvalidInput("unsupported storage")),
        }
    }

    fn grow_storage(&mut self, storage: Storage, new_len: u64) -> Result<()> {
        match storage {
            Storage::Retained => self.grow_to(new_len),
            Storage::Stable => Err(Error::InvalidInput("unsupported storage")),
        }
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

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Two physical memories behind one store address space. The high address bit
/// selects stable storage; the remaining bits are the offset in that backing.
/// This routes byte access only: the store owns allocation, root attachment,
/// write scopes, and the persistent identity binding the two images together.
#[derive(Clone, Debug)]
pub struct HybridMemory<R: Memory, S: Memory> {
    retained: R,
    stable: S,
}

impl<R: Memory, S: Memory> HybridMemory<R, S> {
    pub fn new(retained: R, stable: S) -> Self {
        Self { retained, stable }
    }

    pub fn into_parts(self) -> (R, S) {
        (self.retained, self.stable)
    }

    pub fn retained(&self) -> &R {
        &self.retained
    }

    pub fn stable(&self) -> &S {
        &self.stable
    }

    fn local_range(address: u64, len: usize) -> Result<u64> {
        let offset = Storage::local_offset(address);
        let len = u64::try_from(len).map_err(|_| Error::Bounds)?;
        let end = offset.checked_add(len).ok_or(Error::Bounds)?;
        if end > STORAGE_TAG {
            return Err(Error::Bounds);
        }
        Ok(offset)
    }
}

impl<R: Memory, S: Memory> Memory for HybridMemory<R, S> {
    fn abort(&self, error: Error) -> ! {
        self.retained.abort(error)
    }
    fn fresh_store_id(&self) -> Result<StoreId> {
        self.retained.fresh_store_id()
    }

    fn expected_store_id(&self) -> Option<StoreId> {
        self.retained.expected_store_id()
    }

    fn validate_store_id(&self, id: StoreId) -> Result<()> {
        self.retained.validate_store_id(id)?;
        self.stable.validate_store_id(id)
    }

    fn supports_storage(&self, _storage: Storage) -> bool {
        true
    }

    fn storage_len(&self, storage: Storage) -> Result<u64> {
        let len = match storage {
            Storage::Retained => self.retained.len(),
            Storage::Stable => self.stable.len(),
        };
        if len > STORAGE_TAG {
            return Err(Error::Bounds);
        }
        Ok(len)
    }

    fn grow_storage(&mut self, storage: Storage, new_len: u64) -> Result<()> {
        if new_len > STORAGE_TAG {
            return Err(Error::Bounds);
        }
        match storage {
            Storage::Retained => self.retained.grow_to(new_len),
            Storage::Stable => self.stable.grow_to(new_len),
        }
    }

    fn len(&self) -> u64 {
        self.retained.len()
    }

    fn grow_to(&mut self, new_len: u64) -> Result<()> {
        self.grow_storage(Storage::Retained, new_len)
    }

    fn read(&self, address: u64, out: &mut [u8]) -> Result<()> {
        let offset = Self::local_range(address, out.len())?;
        match Storage::of_address(address) {
            Storage::Retained => self.retained.read(offset, out),
            Storage::Stable => self.stable.read(offset, out),
        }
    }

    fn with_bytes<T>(
        &self,
        address: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        let offset = Self::local_range(address, len)?;
        match Storage::of_address(address) {
            Storage::Retained => self.retained.with_bytes(offset, len, scratch, f),
            Storage::Stable => self.stable.with_bytes(offset, len, scratch, f),
        }
    }

    fn write(&mut self, address: u64, bytes: &[u8]) -> Result<()> {
        let offset = Self::local_range(address, bytes.len())?;
        match Storage::of_address(address) {
            Storage::Retained => self.retained.write(offset, bytes),
            Storage::Stable => self.stable.write(offset, bytes),
        }
    }

    fn is_empty(&self) -> bool {
        self.retained.is_empty() && self.stable.is_empty()
    }
}

/// Native reference backing, including reopen/rollback tests.
/// Independent formatting uses random 128-bit image IDs. Cloning bytes preserves
/// image identity and represents a snapshot; independent writable forks/rekeying
/// are not supported. IDs protect against accidental mixing, not hostile input.
#[derive(Clone, Debug, Default)]
pub struct VecMemory {
    bytes: Vec<u8>,
}
impl VecMemory {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}
impl Memory for VecMemory {
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }
    fn grow_to(&mut self, new_len: u64) -> Result<()> {
        let size = usize::try_from(new_len).map_err(|_| Error::Capacity)?;
        if size > self.bytes.len() {
            self.bytes
                .try_reserve_exact(size - self.bytes.len())
                .map_err(|_| Error::Capacity)?;
            self.bytes.resize(size, 0);
        }
        Ok(())
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(out.len()).ok_or(Error::Bounds)?;
        out.copy_from_slice(self.bytes.get(start..end).ok_or(Error::Bounds)?);
        Ok(())
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        _scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(len).ok_or(Error::Bounds)?;
        f(self.bytes.get(start..end).ok_or(Error::Bounds)?)
    }
    fn write(&mut self, offset: u64, bytes: &[u8]) -> Result<()> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(bytes.len()).ok_or(Error::Bounds)?;
        self.bytes
            .get_mut(start..end)
            .ok_or(Error::Bounds)?
            .copy_from_slice(bytes);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::Cell;

    #[test]
    fn hybrid_routes_equal_offsets_to_independent_backings() -> Result<()> {
        let mut memory = HybridMemory::new(VecMemory::new(), VecMemory::new());
        assert!(memory.is_empty());
        memory.grow_storage(Storage::Stable, 8)?;
        assert!(!memory.is_empty());
        assert_eq!(memory.len(), 0);
        memory.grow_to(8)?;
        memory.write(Storage::Retained.address(2)?, b"root")?;
        memory.write(Storage::Stable.address(2)?, b"data")?;
        let mut bytes = [0; 4];
        memory.read(Storage::Retained.address(2)?, &mut bytes)?;
        assert_eq!(&bytes, b"root");
        memory.read(Storage::Stable.address(2)?, &mut bytes)?;
        assert_eq!(&bytes, b"data");
        assert_eq!(memory.storage_len(Storage::Retained)?, 8);
        assert_eq!(memory.storage_len(Storage::Stable)?, 8);
        assert_eq!(memory.retained().as_bytes(), b"\0\0root\0\0");
        assert_eq!(memory.stable().as_bytes(), b"\0\0data\0\0");
        let (retained, stable) = memory.into_parts();
        assert_ne!(retained.as_bytes(), stable.as_bytes());
        Ok(())
    }

    // A backing that accepts arbitrary offsets makes it possible to verify that
    // the composite rejects crossing its address tag before invoking a backend.
    #[derive(Default)]
    struct ProbeMemory {
        len: u64,
        reads: Cell<usize>,
        writes: usize,
        expected: Option<StoreId>,
    }

    impl Memory for ProbeMemory {
        fn fresh_store_id(&self) -> Result<StoreId> {
            self.expected.ok_or(Error::EntropyUnavailable)
        }
        fn expected_store_id(&self) -> Option<StoreId> {
            self.expected
        }
        fn len(&self) -> u64 {
            self.len
        }
        fn grow_to(&mut self, new_len: u64) -> Result<()> {
            self.len = self.len.max(new_len);
            Ok(())
        }
        fn read(&self, _offset: u64, out: &mut [u8]) -> Result<()> {
            self.reads.set(self.reads.get() + 1);
            out.fill(0);
            Ok(())
        }
        fn write(&mut self, _offset: u64, _bytes: &[u8]) -> Result<()> {
            self.writes += 1;
            Ok(())
        }
    }

    #[test]
    fn hybrid_rejects_crossing_or_overflowing_the_storage_tag() -> Result<()> {
        let mut memory = HybridMemory::new(ProbeMemory::default(), ProbeMemory::default());
        for storage in [Storage::Retained, Storage::Stable] {
            let address = storage.address(STORAGE_TAG - 1)?;
            assert_eq!(memory.read(address, &mut [0; 2]), Err(Error::Bounds));
            assert_eq!(memory.write(address, &[0; 2]), Err(Error::Bounds));
            assert_eq!(storage.address(STORAGE_TAG), Err(Error::Bounds));
            assert_eq!(
                memory.grow_storage(storage, STORAGE_TAG + 1),
                Err(Error::Bounds)
            );
            // The final byte within either half remains addressable.
            memory.write(address, &[1])?;
            memory.read(address, &mut [0])?;
        }
        assert_eq!(memory.retained().reads.get(), 1);
        assert_eq!(memory.stable().reads.get(), 1);
        assert_eq!(memory.retained().writes, 1);
        assert_eq!(memory.stable().writes, 1);
        assert_eq!(memory.retained().len, 0);
        assert_eq!(memory.stable().len, 0);
        Ok(())
    }

    #[test]
    fn hybrid_identity_must_match_both_domains() -> Result<()> {
        let id = StoreId::from_bytes([1; StoreId::ENCODED_SIZE]);
        let other = StoreId::from_bytes([2; StoreId::ENCODED_SIZE]);
        let domain = |expected| ProbeMemory {
            expected,
            ..ProbeMemory::default()
        };
        let matching = HybridMemory::new(domain(Some(id)), domain(Some(id)));
        assert_eq!(matching.fresh_store_id()?, id);
        assert_eq!(matching.expected_store_id(), Some(id));
        assert_eq!(matching.validate_store_id(id), Ok(()));
        assert_eq!(matching.validate_store_id(other), Err(Error::WrongStore));
        let mismatched = HybridMemory::new(domain(Some(id)), domain(Some(other)));
        assert_eq!(mismatched.validate_store_id(id), Err(Error::WrongStore));
        let stable_only = HybridMemory::new(domain(None), domain(Some(other)));
        assert_eq!(stable_only.validate_store_id(id), Err(Error::WrongStore));
        assert_eq!(stable_only.validate_store_id(other), Ok(()));
        Ok(())
    }

    #[test]
    fn a_single_backing_has_no_stable_allocation_domain() {
        let mut memory = VecMemory::new();
        assert!(memory.supports_storage(Storage::Retained));
        assert!(!memory.supports_storage(Storage::Stable));
        assert_eq!(
            memory.storage_len(Storage::Stable),
            Err(Error::InvalidInput("unsupported storage"))
        );
        assert_eq!(
            memory.grow_storage(Storage::Stable, 1),
            Err(Error::InvalidInput("unsupported storage"))
        );
        assert!(memory.is_empty());
    }
}
