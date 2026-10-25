use cdk_rsx_collections::{Cell, RadixMap};
use cdk_rsx_store::codec::{BoundedBytes, ContractHash, ContractId};
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{
    Codec, Error, MemoryContract, Persistent, ResourceId, Result, Storage, StoreWrite,
};

type Bytes = BoundedBytes<4096>;

#[derive(Persistent, MemoryContract)]
pub(in crate::probe) struct Memory {
    pub(in crate::probe) data: RadixMap<Held>,
    pub(in crate::probe) timing: RadixMap<Bytes>,
    pub(in crate::probe) inline_unit: RadixMap<()>,
    pub(in crate::probe) inline_fixed16: RadixMap<[u8; 16]>,
    pub(in crate::probe) inline_fixed17: RadixMap<[u8; 17]>,
    pub(in crate::probe) inline_variable16: RadixMap<BoundedBytes<16>>,
    pub(in crate::probe) spare: Cell<u64>,
    // Diagnostic non-owning identity bytes. A Cell/ResourceId here would pin a.
    pub(in crate::probe) a_id: [u8; 32],
    pub(in crate::probe) phase: u8,
    pub(in crate::probe) encoded_size: u64,
    pub(in crate::probe) revision: u8,
}

pub(in crate::probe) struct Held {
    pub(in crate::probe) left: Cell<u64>,
    pub(in crate::probe) right: Cell<u64>,
    pub(in crate::probe) bytes: Bytes,
}
impl Codec for Held {
    const SCHEMA: u64 = 0x5253_5850_4f4f_4c31;
    const MAX_SIZE: usize = 2 * Cell::<u64>::MAX_SIZE + Bytes::MAX_SIZE;
    const REFERENCE_DEPTH: Option<u32> = Cell::<u64>::REFERENCE_DEPTH;
    const CONTRACT: ContractId = ContractHash::codec(
        "rsx-pooling-probe-held",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .child(Cell::<u64>::CONTRACT)
    .child(Bytes::CONTRACT)
    .finish();
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.left.encode(out)?;
        self.right.encode(out)?;
        self.bytes.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let width = Cell::<u64>::MAX_SIZE;
        if bytes.len() < 2 * width {
            return Err(Error::Codec("short pooled held value"));
        }
        Ok(Self {
            left: Cell::decode(&bytes[..width])?,
            right: Cell::decode(&bytes[width..2 * width])?,
            bytes: Bytes::decode(&bytes[2 * width..])?,
        })
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        self.left.visit_references(visitor);
        self.right.visit_references(visitor);
    }
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::probe) inner: ModuleRef<Memory>,
}

pub fn new(tx: &mut impl StoreWrite, storage: Storage) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            Ok(Memory {
                data: RadixMap::new(tx)?,
                timing: RadixMap::new(tx)?,
                inline_unit: RadixMap::new(tx)?,
                inline_fixed16: RadixMap::new(tx)?,
                inline_fixed17: RadixMap::new(tx)?,
                inline_variable16: RadixMap::new(tx)?,
                spare: Cell::new(tx, 22)?,
                a_id: [0; 32],
                phase: 0,
                encoded_size: 0,
                revision: 0,
            })
        })?,
    })
}
