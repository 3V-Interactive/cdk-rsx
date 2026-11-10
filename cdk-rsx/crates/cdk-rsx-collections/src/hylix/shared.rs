use super::{Edit, Read, must, read_value};
use cdk_rsx_engine_hylix::{
    Block, Codec, ContextLoan, Error, HylixValue, Result, Storage, with_storage, with_storage_read,
};
use core::marker::PhantomData;
use std::cell::RefCell;

#[derive(Clone, Copy)]
struct LoanEntry {
    block: Block,
    readers: usize,
    writer: bool,
}
impl LoanEntry {
    const EMPTY: Self = Self {
        block: Block::NULL,
        readers: 0,
        writer: false,
    };
    fn acquire(&mut self, write: bool) -> Result<()> {
        if self.writer || (write && self.readers != 0) {
            return Err(Error::InvalidInput("stable cell already borrowed"));
        }
        if write {
            self.writer = true;
        } else {
            self.readers = self.readers.checked_add(1).ok_or(Error::Overflow)?;
        }
        Ok(())
    }
    fn release(&mut self, write: bool) -> bool {
        if write {
            self.writer = false;
        } else {
            self.readers -= 1;
        }
        self.readers == 0 && !self.writer
    }
}
const INLINE_LOANS: usize = 4;
struct Loans {
    context: u64,
    // Only this prefix represents live distinct Cells. Unused slots carry no
    // authority, require no allocation and are overwritten before reuse.
    inline: [LoanEntry; INLINE_LOANS],
    len: usize,
    overflow: std::vec::Vec<LoanEntry>,
}
impl Loans {
    const fn new() -> Self {
        Self {
            context: 0,
            inline: [LoanEntry::EMPTY; INLINE_LOANS],
            len: 0,
            overflow: std::vec::Vec::new(),
        }
    }
    fn reset(&mut self, context: u64) {
        self.len = 0;
        self.overflow = std::vec::Vec::new();
        self.context = context;
    }
    fn acquire(&mut self, block: Block, write: bool) -> Result<()> {
        let entry = if let Some(index) = self.inline[..self.len]
            .iter()
            .position(|entry| entry.block == block)
        {
            &mut self.inline[index]
        } else if let Some(index) = self.overflow.iter().position(|entry| entry.block == block) {
            &mut self.overflow[index]
        } else if self.len < INLINE_LOANS {
            let index = self.len;
            self.len += 1;
            self.inline[index] = LoanEntry {
                block,
                ..LoanEntry::EMPTY
            };
            &mut self.inline[index]
        } else {
            self.overflow.push(LoanEntry {
                block,
                ..LoanEntry::EMPTY
            });
            self.overflow.last_mut().expect("new overflow loan")
        };
        entry.acquire(write)
    }
    fn release(&mut self, block: Block, write: bool) {
        if let Some(index) = self.inline[..self.len]
            .iter()
            .position(|entry| entry.block == block)
        {
            if self.inline[index].release(write) {
                self.len -= 1;
                self.inline[index] = self.inline[self.len];
            }
        } else {
            let index = self
                .overflow
                .iter()
                .position(|entry| entry.block == block)
                .expect("live stable cell loan");
            if self.overflow[index].release(write) {
                self.overflow.swap_remove(index);
                if self.overflow.is_empty() {
                    // KEEP requires every Global allocation drained, even if
                    // an inline guard remains live. Empty overflow owns none.
                    self.overflow = std::vec::Vec::new();
                }
            }
        }
    }
}

thread_local! {
    // Only live Cell guards are represented. No durable entry index/cache is
    // retained, and the last loan immediately removes its temporary record.
    static CELL_LOANS: RefCell<Loans> = const { RefCell::new(Loans::new()) };
}
pub(super) struct CellLoan {
    block: Block,
    write: bool,
    scope: ContextLoan,
}
impl CellLoan {
    pub(super) fn acquire(block: Block, write: bool) -> Result<Self> {
        let scope = ContextLoan::new()?;
        let context = scope.context_id();
        CELL_LOANS.with(|loans| {
            let mut loans = loans.borrow_mut();
            if loans.context != context {
                // A context with a live guard traps and is invalidated by the
                // foundation before another epoch can start. This drops only
                // quarantined bookkeeping, never a live valid borrow.
                loans.reset(context);
            }
            loans.acquire(block, write)
        })?;
        Ok(Self {
            block,
            write,
            scope,
        })
    }
    pub(super) fn check(&self) -> Result<()> {
        self.scope.check()
    }
}
impl Drop for CellLoan {
    fn drop(&mut self) {
        CELL_LOANS.with(|loans| {
            let mut loans = loans.borrow_mut();
            if loans.context != self.scope.context_id() {
                return;
            }
            loans.release(self.block, self.write);
        });
    }
}

/// A unique stable record. Unlike a Rust RefCell its payload is decoded on each
/// borrow; its guards contain ordinary transient values and never raw pointers.
pub struct Cell<T: HylixValue> {
    block: Block,
    marker: PhantomData<fn() -> T>,
}
impl<T: HylixValue> Cell<T> {
    pub fn new(value: T) -> Self {
        let block = must(with_storage(|storage| {
            let block = storage.allocate(T::SIZE.max(1) as u64)?;
            let mut bytes = std::vec![0; T::SIZE.max(1)];
            value.encode(&mut bytes[..T::SIZE]);
            storage.write(block, 0, &bytes)?;
            Ok(block)
        }));
        Self {
            block,
            marker: PhantomData,
        }
    }
    pub fn read(&self) -> Read<'_, T> {
        must(self.try_read())
    }
    pub fn try_read(&self) -> Result<Read<'_, T>> {
        let loan = CellLoan::acquire(self.block, false)?;
        let value =
            with_storage_read(|storage| cdk_rsx_engine_hylix::read_value(storage, self.block, 0))?;
        Ok(Read::with_loan(value, loan))
    }
    pub fn edit(&self) -> Edit<'_, T> {
        must(self.try_edit())
    }
    pub fn try_edit(&self) -> Result<Edit<'_, T>> {
        with_storage(|_| Ok(()))?;
        let loan = CellLoan::acquire(self.block, true)?;
        let value =
            with_storage_read(|storage| cdk_rsx_engine_hylix::read_value(storage, self.block, 0))?;
        Ok(Edit::with_loan(value, self.block, 0, loan))
    }
    pub fn into_inner(self) -> T {
        let _loan = must(CellLoan::acquire(self.block, true));
        let value = read_value(self.block, 0);
        must(with_storage(|storage| storage.deallocate(self.block)));
        value
    }
}
impl<T: HylixValue> Codec for Cell<T> {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("mod.rs", "shared.rs");
    const SIZE: usize = Block::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.block.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let block = Block::decode(bytes)?;
        if block.is_null() {
            return Err(Error::Corrupt("stable cell"));
        }
        Ok(Self {
            block,
            marker: PhantomData,
        })
    }
}
// SAFETY: the unique cell has one fixed initialized payload and one allocation.
unsafe impl<T: HylixValue> HylixValue for Cell<T> {
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        let _loan = CellLoan::acquire(self.block, true)?;
        cdk_rsx_engine_hylix::read_value::<T>(storage, self.block, 0)?.retire(storage)?;
        storage.deallocate(self.block)
    }
}

#[cfg(test)]
mod shared_cell_loan_tests {
    use super::*;
    use crate::hylix::SharedCell;
    use cdk_rsx_engine_hylix::{Arena, using};
    use cdk_rsx_platform::memory::VecMemory;

    #[test]
    fn mixed_cell_guards_release_global_loan_backing_before_idle() {
        let mut arena = Arena::format(VecMemory::new(), [0x6c; 32]).unwrap();
        using(&mut arena, || {
            let unique = Cell::new(1u64);
            let shared = SharedCell::new(2u64);
            let unique_read = unique.read();
            let shared_read = shared.read();
            CELL_LOANS.with(|loans| {
                let loans = loans.borrow();
                assert_eq!(loans.len + loans.overflow.len(), 2);
                assert_eq!(loans.overflow.capacity(), 0);
            });
            drop(unique_read);
            drop(shared_read);
            cdk_rsx_engine_hylix::check_no_loans()?;
            CELL_LOANS.with(|loans| {
                let loans = loans.borrow();
                assert_eq!(loans.len, 0);
                assert!(loans.overflow.is_empty());
                assert_eq!(
                    loans.overflow.capacity(),
                    0,
                    "KEEP must not retain Global loan backing"
                );
            });
            crate::hylix::retire(unique);
            crate::hylix::retire(shared);
            Ok(())
        })
        .unwrap();
    }
}

/// An immutable shared stable value. Only `share` creates another persistable
/// owner; a clonable `snapshot` cannot be inserted into a stable collection.
/// ```compile_fail
/// use cdk_rsx_collections::hylix::{Map, Shared};
/// let owner = Shared::new(1u64);
/// let mut map = Map::<u64, Shared<u64>>::new();
/// map.insert(0, owner.snapshot().clone());
/// ```
pub struct Shared<T: HylixValue> {
    block: Block,
    marker: PhantomData<fn() -> T>,
}
/// A borrowed inert shared view. It deliberately implements neither Codec nor
/// HylixValue and cannot masquerade as a second persistent owning edge.
pub struct SharedSnapshot<'a, T: HylixValue> {
    owner: &'a Shared<T>,
}
impl<T: HylixValue> Clone for SharedSnapshot<'_, T> {
    fn clone(&self) -> Self {
        Self { owner: self.owner }
    }
}
impl<T: HylixValue> SharedSnapshot<'_, T> {
    pub fn read(&self) -> Read<'_, T> {
        self.owner.read()
    }
    pub fn share(&self) -> Shared<T> {
        self.owner.share()
    }
    pub fn strong_count(&self) -> u64 {
        self.owner.strong_count()
    }
}
impl<T: HylixValue> Shared<T> {
    pub fn new(value: T) -> Self {
        let block = must(with_storage(|storage| {
            let block = storage.allocate((8 + T::SIZE) as u64)?;
            let mut bytes = std::vec![0; 8 + T::SIZE];
            1u64.encode(&mut bytes[..8]);
            value.encode(&mut bytes[8..]);
            storage.write(block, 0, &bytes)?;
            Ok(block)
        }));
        Self {
            block,
            marker: PhantomData,
        }
    }
    pub fn read(&self) -> Read<'_, T> {
        Read::new(read_value(self.block, 8))
    }
    pub fn snapshot(&self) -> SharedSnapshot<'_, T> {
        SharedSnapshot { owner: self }
    }
    pub fn share(&self) -> Self {
        must(with_storage(|storage| self.retain(storage)));
        Self {
            block: self.block,
            marker: PhantomData,
        }
    }
    pub fn ptr_eq(left: &Self, right: &Self) -> bool {
        left.block == right.block
    }
    pub fn strong_count(&self) -> u64 {
        read_value(self.block, 0)
    }
    fn change_count(&self, storage: &mut dyn Storage, increment: bool) -> Result<u64> {
        let count: u64 = cdk_rsx_engine_hylix::read_value(storage, self.block, 0)?;
        let updated = if increment {
            count.checked_add(1).ok_or(Error::Overflow)?
        } else {
            count
                .checked_sub(1)
                .ok_or(Error::Corrupt("stable shared count"))?
        };
        cdk_rsx_engine_hylix::write_value(storage, self.block, 0, &updated)?;
        Ok(updated)
    }
}
impl<T: HylixValue> Codec for Shared<T> {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("mod.rs", "shared.rs");
    const SIZE: usize = Block::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.block.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let block = Block::decode(bytes)?;
        if block.is_null() {
            return Err(Error::Corrupt("stable shared"));
        }
        Ok(Self {
            block,
            marker: PhantomData,
        })
    }
}
// SAFETY: explicit share adds a durable reference, and exactly the final retire
// reclaims the initialized payload. Snapshots never call either hook implicitly.
unsafe impl<T: HylixValue> HylixValue for Shared<T> {
    fn retain(&self, storage: &mut dyn Storage) -> Result<()> {
        self.change_count(storage, true).map(|_| ())
    }
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        if self.change_count(storage, false)? == 0 {
            cdk_rsx_engine_hylix::read_value::<T>(storage, self.block, 8)?.retire(storage)?;
            storage.deallocate(self.block)?;
        }
        Ok(())
    }
}

/// An immutable stable byte allocation. The length is carried with its offset,
/// so loading bytes makes one initialized read with no header/payload reread.
pub struct Blob {
    block: Block,
    len: u64,
}
impl Blob {
    pub const fn new() -> Self {
        Self {
            block: Block::NULL,
            len: 0,
        }
    }
    pub fn from_slice(bytes: &[u8]) -> Self {
        if bytes.is_empty() {
            return Self::new();
        }
        let block = must(with_storage(|storage| {
            let block = storage.allocate(bytes.len() as u64)?;
            storage.write(block, 0, bytes)?;
            Ok(block)
        }));
        Self {
            block,
            len: bytes.len() as u64,
        }
    }
    /// Construct a complete immutable blob using reusable bounded scratch.
    ///
    /// `fill` initializes the requested chunk at its blob-relative byte offset.
    /// It runs without an active provider borrow; each subsequent write takes
    /// its own short borrow. No complete transient payload is assembled here.
    /// The blob is published only after every byte has been written. Its stable
    /// carrier and stored bytes match [`Self::from_slice`].
    ///
    /// Validate normal business rejection before calling this constructor.
    ///
    /// # Panics
    /// Panics if nonempty input has empty scratch, the write frame is unavailable,
    /// allocation/write fails, or `fill` returns an error. Failure after allocation
    /// aborts the execution; native hosts must restore their complete snapshot
    /// before reuse. Returned errors are not a local rollback mechanism.
    pub fn from_reader(
        len: usize,
        scratch: &mut [u8],
        mut fill: impl FnMut(usize, &mut [u8]) -> Result<()>,
    ) -> Self {
        if len == 0 {
            return Self::new();
        }
        assert!(!scratch.is_empty(), "nonempty stable blob requires scratch");
        let block = must(with_storage(|storage| storage.allocate(len as u64)));
        let mut at = 0;
        while at < len {
            let count = (len - at).min(scratch.len());
            must(fill(at, &mut scratch[..count]));
            must(with_storage(|storage| {
                storage.write(block, at as u64, &scratch[..count])
            }));
            at += count;
        }
        Self {
            block,
            len: len as u64,
        }
    }
    pub fn len(&self) -> usize {
        usize::try_from(self.len).expect("stable blob length exceeds usize")
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn to_transient(&self) -> std::vec::Vec<u8> {
        must(with_storage_read(|storage| self.read_in(storage)))
    }
    pub(super) fn read_in(&self, storage: &dyn Storage) -> Result<std::vec::Vec<u8>> {
        let mut bytes = std::vec![0; self.len()];
        if !bytes.is_empty() {
            storage.read(self.block, 0, &mut bytes)?;
        }
        Ok(bytes)
    }
    pub fn copy(&self) -> Self {
        Self::from_slice(&self.to_transient())
    }
    pub fn read_range(&self, start: usize, out: &mut [u8]) {
        assert!(
            start
                .checked_add(out.len())
                .is_some_and(|end| end <= self.len())
        );
        if !out.is_empty() {
            must(with_storage_read(|storage| {
                storage.read(self.block, start as u64, out)
            }));
        }
    }
}
impl Default for Blob {
    fn default() -> Self {
        Self::new()
    }
}
impl Codec for Blob {
    const __CODEC_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("mod.rs", "shared.rs");
    const SIZE: usize = Block::SIZE + u64::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.block.encode(&mut out[..16]);
        self.len.encode(&mut out[16..]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::SIZE {
            return Err(Error::Bounds);
        }
        let block = Block::decode(&bytes[..16])?;
        let len = u64::decode(&bytes[16..])?;
        if block.is_null() != (len == 0) {
            return Err(Error::Corrupt("stable blob"));
        }
        Ok(Self { block, len })
    }
}
// SAFETY: nonempty Blob owns precisely its single allocation and no children.
unsafe impl HylixValue for Blob {
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        if !self.block.is_null() {
            storage.deallocate(self.block)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cdk_rsx_engine_hylix::{Arena, reset_context_after_rollback, using, using_read};
    use cdk_rsx_platform::memory::VecMemory;

    const CONTRACT: [u8; 32] = [0xc7; 32];
    fn fresh() -> Arena<VecMemory> {
        Arena::format(VecMemory::new(), CONTRACT).unwrap()
    }

    #[test]
    fn inline_cell_loans_use_no_global_capacity_and_keep_reader_writer_exclusion() {
        let mut arena = fresh();
        let cell = using(&mut arena, || Ok(Cell::new(12u64))).unwrap();
        for _ in 0..8 {
            using_read(&arena, || {
                let read = cell.try_read()?;
                let other = cell.try_read()?;
                assert_eq!(*other, 12);
                drop(read);
                CELL_LOANS.with(|loans| {
                    let loans = loans.borrow();
                    assert_eq!(loans.len, 1);
                    assert_eq!(loans.overflow.capacity(), 0);
                });
                drop(other);
                CELL_LOANS.with(|loans| {
                    let loans = loans.borrow();
                    assert_eq!((loans.len, loans.overflow.capacity()), (0, 0));
                });
                assert!(
                    cell.try_edit().is_err(),
                    "read-only context cannot grant a writer"
                );
                Ok(())
            })
            .unwrap();
        }
        using(&mut arena, || {
            let read = cell.try_read()?;
            assert!(cell.try_edit().is_err());
            drop(read);
            let mut write = cell.try_edit()?;
            *write += 1;
            assert!(cell.try_read().is_err());
            assert!(cell.try_edit().is_err());
            drop(write);
            CELL_LOANS.with(|loans| assert_eq!(loans.borrow().overflow.capacity(), 0));
            with_storage(|storage| cell.retire(storage))?;
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn expired_cell_edits_cannot_publish_after_a_restored_native_image() {
        let mut arena = fresh();
        let cell = using(&mut arena, || Ok(Cell::new(12u64))).unwrap();
        let image = arena.into_memory();
        let mut arena = Arena::open(image.clone(), CONTRACT).unwrap();
        let mut escaped = None;
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            using(&mut arena, || {
                let mut edit = cell.edit();
                *edit = 999;
                escaped = Some(edit);
                Ok(())
            })
        }));
        assert!(
            failure.is_err(),
            "a live guard must fail frame finalization"
        );
        assert!(
            using(&mut arena, || Ok(())).is_err(),
            "failed native context is quarantined"
        );
        // SAFETY: this restores the complete provider snapshot before granting
        // another native context. No Wasm caller has this test-host API.
        arena = Arena::open(image.clone(), CONTRACT).unwrap();
        unsafe {
            reset_context_after_rollback().unwrap();
        }
        using(&mut arena, || {
            assert!(
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(escaped.take())))
                    .is_err()
            );
            assert_eq!(*cell.read(), 12, "expired edit must not publish 999");
            *cell.edit() = 13;
            assert_eq!(*cell.read(), 13);
            Ok(())
        })
        .unwrap();
        drop(escaped);
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            using(&mut arena, || {
                std::mem::forget(cell.edit());
                Ok(())
            })
        }));
        assert!(failure.is_err());
        arena = Arena::open(image, CONTRACT).unwrap();
        // SAFETY: the provider has just been restored to the complete image.
        unsafe {
            reset_context_after_rollback().unwrap();
        }
        using(&mut arena, || {
            assert_eq!(*cell.read(), 12);
            assert_eq!(
                CELL_LOANS.with(|loans| loans.borrow().overflow.capacity()),
                0
            );
            with_storage(|storage| cell.retire(storage))?;
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn overflow_preserves_owner_exclusion_and_releases_before_inline_guards() {
        let mut arena = fresh();
        let cells = using(&mut arena, || {
            Ok((0u64..12).map(Cell::new).collect::<std::vec::Vec<_>>())
        })
        .unwrap();
        using(&mut arena, || {
            let mut reads = cells
                .iter()
                .map(Cell::try_read)
                .collect::<Result<std::vec::Vec<_>>>()?;
            CELL_LOANS.with(|loans| {
                let loans = loans.borrow();
                assert_eq!(loans.len, INLINE_LOANS);
                assert_eq!(loans.overflow.len(), 12 - INLINE_LOANS);
            });
            for cell in &cells {
                assert!(cell.try_edit().is_err());
            }
            for index in [0, 7] {
                let mut bytes = [0; Cell::<u64>::SIZE];
                cells[index].encode(&mut bytes);
                let alias = Cell::<u64>::decode(&bytes)?;
                assert!(
                    with_storage(|storage| alias.retire(storage)).is_err(),
                    "a context loan alone cannot pin this allocation"
                );
            }
            drop(reads.remove(0));
            *cells[0].try_edit()? = 100;
            assert_eq!(
                *cells[0].try_read()?,
                100,
                "reuse a free inline slot while overflow loans remain"
            );
            for cell in &cells[1..] {
                assert!(cell.try_edit().is_err());
            }
            drop(reads.split_off(INLINE_LOANS - 1));
            CELL_LOANS.with(|loans| {
                let loans = loans.borrow();
                assert_eq!(loans.len, INLINE_LOANS - 1);
                assert_eq!(
                    loans.overflow.capacity(),
                    0,
                    "empty overflow releases its Global allocation immediately"
                );
            });
            drop(reads);
            cdk_rsx_engine_hylix::check_no_loans()?;
            Ok(())
        })
        .unwrap();
        using(&mut arena, || {
            for cell in cells {
                with_storage(|storage| cell.retire(storage))?;
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn deeply_nested_readers_can_overflow_and_unwind_without_a_guard_limit() {
        fn nested(cells: &[Cell<u64>], index: usize) -> Result<()> {
            let read = cells[index].try_read()?;
            let second = cells[index].try_read()?;
            assert_eq!(*read, index as u64);
            assert!(cells[index].try_edit().is_err());
            if index + 1 < cells.len() {
                nested(cells, index + 1)?;
            }
            if index + 1 == INLINE_LOANS {
                CELL_LOANS.with(|loans| assert_eq!(loans.borrow().overflow.capacity(), 0));
            }
            drop(second);
            assert!(
                cells[index].try_edit().is_err(),
                "one remaining reader still excludes a writer"
            );
            drop(read);
            drop(cells[index].try_edit()?);
            Ok(())
        }
        let mut arena = fresh();
        let cells = using(&mut arena, || {
            Ok((0u64..24).map(Cell::new).collect::<std::vec::Vec<_>>())
        })
        .unwrap();
        using(&mut arena, || nested(&cells, 0)).unwrap();
        using(&mut arena, || {
            for cell in cells {
                with_storage(|storage| cell.retire(storage))?;
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn rollback_resets_overflow_and_stale_read_drops_cannot_release_new_loans() {
        let mut arena = fresh();
        let cells = using(&mut arena, || {
            Ok((0u64..12).map(Cell::new).collect::<std::vec::Vec<_>>())
        })
        .unwrap();
        let image = arena.into_memory();
        let mut arena = Arena::open(image.clone(), CONTRACT).unwrap();
        let mut escaped = std::vec::Vec::new();
        let failure = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            using(&mut arena, || {
                for cell in &cells {
                    escaped.push(cell.try_read()?);
                }
                core::mem::forget(cells.last().unwrap().try_read()?);
                Ok(())
            })
        }));
        assert!(failure.is_err());
        assert!(
            using(&mut arena, || Ok(())).is_err(),
            "forgotten and escaped loans quarantine the provider"
        );
        arena = Arena::open(image, CONTRACT).unwrap();
        // SAFETY: restore the complete provider image before clearing native
        // quarantine. Old guards keep their invalidated original epochs.
        unsafe {
            reset_context_after_rollback().unwrap();
        }
        using(&mut arena, || {
            let current = cells[0].try_read()?;
            CELL_LOANS.with(|loans| {
                let loans = loans.borrow();
                assert_eq!((loans.len, loans.overflow.capacity()), (1, 0));
            });
            drop(core::mem::take(&mut escaped));
            assert!(
                cells[0].try_edit().is_err(),
                "stale drops cannot end the new epoch's matching-block loan"
            );
            assert_eq!(*current, 0);
            drop(current);
            *cells[0].try_edit()? = 91;
            Ok(())
        })
        .unwrap();
        drop(escaped);
        using(&mut arena, || {
            assert_eq!(*cells[0].try_read()?, 91);
            for cell in cells {
                with_storage(|storage| cell.retire(storage))?;
            }
            Ok(())
        })
        .unwrap();
    }
}
