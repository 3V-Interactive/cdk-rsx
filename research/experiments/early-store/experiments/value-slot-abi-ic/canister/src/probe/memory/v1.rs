use cdk_rsx_store::{
    MemoryContract, Native, Persistent, Result, Storage, StoreWrite,
    module::ModuleRef,
    retained::{Cell, ValueSlot},
};
#[derive(Clone, Native)]
pub(in crate::probe) enum MediumError {
    Failure { code: u64, words: [u64; 12] },
}
#[cfg(feature = "medium-error")]
pub(in crate::probe) type Payload = MediumError;
#[cfg(not(feature = "medium-error"))]
pub(in crate::probe) type Payload = u64;
pub(in crate::probe) const INLINE_LIMIT: usize = 384;
pub(in crate::probe) type Slot = ValueSlot<Payload>;
pub(in crate::probe) fn value(seed: u64) -> Payload {
    #[cfg(feature = "medium-error")]
    {
        MediumError::Failure {
            code: seed,
            words: [seed; 12],
        }
    }
    #[cfg(not(feature = "medium-error"))]
    {
        seed
    }
}
pub(in crate::probe) fn checksum(value: Payload) -> u64 {
    #[cfg(feature = "medium-error")]
    {
        let MediumError::Failure { code, words } = value;
        code + words.iter().sum::<u64>()
    }
    #[cfg(not(feature = "medium-error"))]
    {
        value
    }
}
#[derive(Persistent, MemoryContract)]
pub(in crate::probe) struct Memory {
    pub(in crate::probe) value: Cell<Slot>,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::probe) inner: ModuleRef<Memory>,
}
pub fn new(tx: &mut impl StoreWrite) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, Storage::Retained, |tx| {
            let slot = ValueSlot::new(tx, value(0))?;
            Ok(Memory {
                value: Cell::new(tx, slot)?,
            })
        })?,
    })
}
