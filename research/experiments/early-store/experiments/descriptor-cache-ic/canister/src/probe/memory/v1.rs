use cdk_rsx_store::{
    MemoryContract, Native, Persistent, Result, Storage, StoreWrite,
    codec::BoundedBytes,
    module::ModuleRef,
    retained::{Cell, ValueSlot},
};

#[cfg(not(feature = "incompatible"))]
type Counter = u64;
#[cfg(feature = "incompatible")]
type Counter = i64;
const _: () = assert!(size_of::<Counter>() == 8);

#[derive(Clone, Native)]
pub(in crate::probe) struct Document {
    pub(in crate::probe) bytes: BoundedBytes<4096>,
    pub(in crate::probe) children: [Cell<u64>; 2],
    pub(in crate::probe) counter: Counter,
}
pub(in crate::probe) type DocumentSlot = ValueSlot<Document>;
pub(in crate::probe) type LargeSlot = ValueSlot<[u8; 65536]>;

#[repr(C)]
#[derive(Clone, Copy, Native, Default)]
pub(in crate::probe) struct Head {
    pub(in crate::probe) document_left: Option<DocumentSlot>,
    pub(in crate::probe) document_right: Option<DocumentSlot>,
    pub(in crate::probe) large_left: Option<LargeSlot>,
    pub(in crate::probe) large_right: Option<LargeSlot>,
}

impl Head {
    pub(in crate::probe) fn documents(self) -> [Option<DocumentSlot>; 2] {
        [self.document_left, self.document_right]
    }
    pub(in crate::probe) fn large(self) -> [Option<LargeSlot>; 2] {
        [self.large_left, self.large_right]
    }
}

#[repr(C)]
#[derive(Clone, Copy, Native)]
pub(in crate::probe) struct CacheTable {
    pub(in crate::probe) cells: [Cell<u64>; 128],
}

#[derive(Persistent, MemoryContract)]
pub(in crate::probe) struct Memory {
    pub(in crate::probe) head: Cell<Head>,
    pub(in crate::probe) scalar: Cell<ValueSlot<u64>>,
    pub(in crate::probe) cache_cells: Cell<Option<CacheTable>>,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::probe) inner: ModuleRef<Memory>,
}
pub fn new(tx: &mut impl StoreWrite) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, Storage::Retained, |tx| {
            let scalar = ValueSlot::new(tx, 0u64)?;
            Ok(Memory {
                head: Cell::new(tx, Head::default())?,
                scalar: Cell::new(tx, scalar)?,
                cache_cells: Cell::new(tx, None::<CacheTable>)?,
            })
        })?,
    })
}
