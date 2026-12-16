//! Offset-backed collections for explicitly stable module records.
//!
//! A carrier contains only fixed encoded metadata. Reads decode bounded records
//! into transient Rust values; none of the references returned here point into
//! stable memory. Mutable guards write back their one record when dropped.
//!
//! Decoding does not acquire ownership and ordinary Rust `Drop` does not release
//! persistent allocations. Removing a value transfers its existing persistent
//! ownership. Retire removed values which are not moved elsewhere, and retire
//! displaced owned fields before replacing them. Read guards deliberately have
//! no consuming conversion. Raw `Codec` use is trusted storage infrastructure.

mod map;
pub mod ownership;
mod sequence;
mod shared;
mod shared_cell;
mod string;
pub mod transform;

pub use cdk_rsx_collections_derive::OwnedRecord;
pub use cdk_rsx_engine_hylix::{Codec, HylixValue};
pub use map::{Iter as MapIter, Key, KeyRangeBounds, Map, Range as MapRange, Set};
pub use sequence::{Queue, Vec};
pub use shared::{Blob, Cell, Shared, SharedSnapshot};
pub use shared_cell::{SharedCell, SharedCellIdentity, SharedCellSnapshot};
pub use string::String;

use cdk_rsx_engine_hylix::{Block, ContextLoan, Result, with_storage, with_storage_read};
use core::{
    marker::PhantomData,
    ops::{Deref, DerefMut},
};

fn must<T>(result: Result<T>) -> T {
    result.unwrap_or_else(|error| std::panic::panic_any(error))
}

/// Release an actual removed persistent owner in the active write scope.
/// Passing a borrowed decoded snapshot instead violates its ownership contract.
pub fn retire<T: HylixValue>(value: T) {
    must(with_storage(|storage| value.retire(storage)));
}

/// Replace one owned field of a mutable record and retire its displaced owner.
pub fn replace<T: HylixValue>(slot: &mut T, value: T) {
    retire(core::mem::replace(slot, value));
}

/// A decoded, borrowed snapshot. The value resides in transient memory.
pub struct Read<'a, T> {
    value: T,
    _loan: Option<shared::CellLoan>,
    borrowed: PhantomData<&'a T>,
}
impl<T> Deref for Read<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}
impl<T: core::fmt::Debug> core::fmt::Debug for Read<'_, T> {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.value.fmt(out)
    }
}
impl<'a, T> Read<'a, T> {
    pub(super) fn new(value: T) -> Self {
        Self {
            value,
            _loan: None,
            borrowed: PhantomData,
        }
    }
    fn with_loan(value: T, loan: shared::CellLoan) -> Self {
        Self {
            value,
            _loan: Some(loan),
            borrowed: PhantomData,
        }
    }
}

/// A decoded mutable record, written back to its original slot on drop.
/// Replaced nested owning fields require explicit retirement or transfer.
pub struct Edit<'a, T: Codec> {
    value: T,
    block: Block,
    at: u64,
    _loan: Option<shared::CellLoan>,
    scope: Option<ContextLoan>,
    borrowed: PhantomData<&'a mut T>,
}
impl<T: Codec> Deref for Edit<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}
impl<T: Codec> DerefMut for Edit<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}
impl<'a, T: Codec> Edit<'a, T> {
    pub(super) fn new(value: T, block: Block, at: u64) -> Self {
        must(with_storage(|_| Ok(())));
        Self {
            value,
            block,
            at,
            _loan: None,
            scope: Some(must(ContextLoan::new())),
            borrowed: PhantomData,
        }
    }
    fn with_loan(value: T, block: Block, at: u64, loan: shared::CellLoan) -> Self {
        Self {
            value,
            block,
            at,
            _loan: Some(loan),
            scope: None,
            borrowed: PhantomData,
        }
    }
}
impl<T: Codec> Drop for Edit<'_, T> {
    fn drop(&mut self) {
        if let Some(scope) = &self.scope {
            if let Err(error) = scope.check() {
                if std::thread::panicking() {
                    return;
                }
                must::<()>(Err(error));
            }
        }
        if let Some(loan) = &self._loan {
            if let Err(error) = loan.check() {
                if std::thread::panicking() {
                    return;
                }
                must::<()>(Err(error));
            }
        }
        must(cdk_rsx_engine_hylix::with_encoded(&self.value, |bytes| {
            with_storage(|storage| storage.write(self.block, self.at, bytes))
        }));
    }
}

fn read_value<T: Codec>(block: Block, at: u64) -> T {
    must(with_storage_read(|storage| {
        cdk_rsx_engine_hylix::read_value(storage, block, at)
    }))
}
