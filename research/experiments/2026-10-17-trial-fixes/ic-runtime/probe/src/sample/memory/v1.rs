use cdk_rsx_collections::{blob::Blob, cell::Cell};
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::{MemoryContract, Persistent, Result, Storage, StoreWrite, module::ModuleRef};
#[derive(Persistent)]
pub(in crate::sample) struct Mixed {
    pub(in crate::sample) bytes: BoundedBytes<8192>,
    pub(in crate::sample) child: Option<Blob>,
    pub(in crate::sample) stamp: u64,
}
#[derive(Persistent, MemoryContract)]
pub(in crate::sample) struct State {
    pub(in crate::sample) scalar: u64,
    pub(in crate::sample) plain: Cell<BoundedBytes<8192>>,
    pub(in crate::sample) mixed: Cell<Mixed>,
    pub(in crate::sample) tight: Cell<BoundedBytes<1036>>,
    pub(in crate::sample) wide: Cell<BoundedBytes<4096>>,
    pub(in crate::sample) anchor: Option<Blob>,
    pub(in crate::sample) a: Option<Blob>,
    pub(in crate::sample) b: Option<Blob>,
    pub(in crate::sample) garbage: Option<Cell<Mixed>>,
}
#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::sample) inner: ModuleRef<State>,
}
pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            Ok(State {
                scalar: 0,
                plain: Cell::new(tx, BoundedBytes::default())?,
                mixed: Cell::new(
                    tx,
                    Mixed {
                        bytes: BoundedBytes::default(),
                        child: None,
                        stamp: 0,
                    },
                )?,
                tight: Cell::new(tx, BoundedBytes::default())?,
                wide: Cell::new(tx, BoundedBytes::default())?,
                anchor: None,
                a: None,
                b: None,
                garbage: None,
            })
        })?,
    })
}
