//! Shared mutable records have one stable allocation: a little-endian u64
//! owning-edge count followed immediately by T's exact positional encoding.
//! This source-qualified recipe belongs to this carrier's codec policy. The Block
//! descriptor alone does not describe its payload or ownership interpretation.
use super::{Edit, Read, must, shared::CellLoan};
use cdk_rsx_engine_hylix::{
    Block, Codec, Error, HylixValue, Result, Storage, with_storage, with_storage_read,
};
use core::marker::PhantomData;

/// A shared mutable stable record. Only explicit `share` adds a durable owner;
/// ordinary Drop is inert. Guards decode T directly and pin its allocation with
/// the same alias-aware payload loan as Cell. They expose no consuming move.
pub struct SharedCell<T: HylixValue> {
    block: Block,
    marker: PhantomData<fn() -> T>,
}

/// An inert allocation identity. It grants neither access nor an owning edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedCellIdentity(Block);

/// A borrowed, cloneable view with no persistable owning representation.
/// ```compile_fail
/// use cdk_rsx_collections::hylix::{Map, SharedCell};
/// let owner = SharedCell::new(1u64);
/// let mut saved = Map::<u64, SharedCell<u64>>::new();
/// saved.insert(0, owner.snapshot().clone());
/// ```
pub struct SharedCellSnapshot<'a, T: HylixValue> {
    owner: &'a SharedCell<T>,
}
impl<T: HylixValue> Clone for SharedCellSnapshot<'_, T> {
    fn clone(&self) -> Self {
        Self { owner: self.owner }
    }
}
impl<T: HylixValue> SharedCellSnapshot<'_, T> {
    pub fn read(&self) -> Read<'_, T> {
        self.owner.read()
    }
    pub fn edit(&self) -> Edit<'_, T> {
        self.owner.edit()
    }
    pub fn share(&self) -> SharedCell<T> {
        self.owner.share()
    }
    pub fn strong_count(&self) -> u64 {
        self.owner.strong_count()
    }
}
impl<T: HylixValue> SharedCell<T> {
    const PAYLOAD_AT: u64 = u64::SIZE as u64;

    pub fn new(value: T) -> Self {
        // Ordinary T::Drop runs after the provider loan, just as for Cell.
        let record = (1u64, value);
        let block = must(with_storage(|storage| {
            let len = u64::SIZE.checked_add(T::SIZE).ok_or(Error::Overflow)?;
            let block = storage.allocate(u64::try_from(len).map_err(|_| Error::Capacity)?)?;
            cdk_rsx_engine_hylix::with_encoded(&record, |bytes| storage.write(block, 0, bytes))?;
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
        let value = with_storage_read(|storage| {
            cdk_rsx_engine_hylix::read_value(storage, self.block, Self::PAYLOAD_AT)
        })?;
        Ok(Read::with_loan(value, loan))
    }
    pub fn edit(&self) -> Edit<'_, T> {
        must(self.try_edit())
    }
    pub fn try_edit(&self) -> Result<Edit<'_, T>> {
        with_storage(|_| Ok(()))?;
        let loan = CellLoan::acquire(self.block, true)?;
        let value = with_storage_read(|storage| {
            cdk_rsx_engine_hylix::read_value(storage, self.block, Self::PAYLOAD_AT)
        })?;
        Ok(Edit::with_loan(value, self.block, Self::PAYLOAD_AT, loan))
    }
    pub fn snapshot(&self) -> SharedCellSnapshot<'_, T> {
        SharedCellSnapshot { owner: self }
    }
    /// Copy a descriptor without adding an owning edge.
    ///
    /// # Safety
    /// Keep the result transient, or transfer the original owning edge to it.
    /// Never persist or retire it as an additional edge. Prefer `snapshot` for
    /// borrowed views and `share` when another durable owner is required.
    pub unsafe fn snapshot_handle(&self) -> Self {
        Self {
            block: self.block,
            marker: PhantomData,
        }
    }
    pub fn share(&self) -> Self {
        must(with_storage(|storage| self.retain(storage)));
        // SAFETY: retain just created the additional owning edge.
        unsafe { self.snapshot_handle() }
    }
    pub fn ptr_eq(left: &Self, right: &Self) -> bool {
        left.block == right.block
    }
    pub fn identity(&self) -> SharedCellIdentity {
        SharedCellIdentity(self.block)
    }
    pub fn strong_count(&self) -> u64 {
        must(with_storage_read(|storage| self.count(storage)))
    }
    fn count(&self, storage: &dyn Storage) -> Result<u64> {
        match cdk_rsx_engine_hylix::read_value(storage, self.block, 0)? {
            0 => Err(Error::Corrupt("stable shared cell count")),
            count => Ok(count),
        }
    }
}
impl<T: HylixValue> Codec for SharedCell<T> {
    const __CODEC_POLICY: [u8; 32] =
        cdk_rsx_source_policy::source_policy!("mod.rs", "shared.rs", "shared_cell.rs");
    const SIZE: usize = Block::SIZE;
    fn encode(&self, out: &mut [u8]) {
        self.block.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let block = Block::decode(bytes)?;
        if block.is_null() {
            return Err(Error::Corrupt("stable shared cell"));
        }
        Ok(Self {
            block,
            marker: PhantomData,
        })
    }
}
// SAFETY: each explicit share contributes one count. Nonfinal retirement only
// releases that edge. Exactly the final retirement exclusively pins the payload
// before retiring its nested owners and freeing this allocation.
unsafe impl<T: HylixValue> HylixValue for SharedCell<T> {
    fn retain(&self, storage: &mut dyn Storage) -> Result<()> {
        let count = self.count(storage)?.checked_add(1).ok_or(Error::Overflow)?;
        cdk_rsx_engine_hylix::write_value(storage, self.block, 0, &count)
    }
    fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        match self.count(storage)? {
            1 => {
                // Reject a borrowed final edge before changing its count or
                // any nested ownership. ContextLoan alone would not pin it.
                let _loan = CellLoan::acquire(self.block, true)?;
                let value: T =
                    cdk_rsx_engine_hylix::read_value(storage, self.block, Self::PAYLOAD_AT)?;
                // read_value's provider slice pin has ended before callbacks.
                value.retire(storage)?;
                storage.deallocate(self.block)
            }
            count => cdk_rsx_engine_hylix::write_value(storage, self.block, 0, &(count - 1)),
        }
    }
}
