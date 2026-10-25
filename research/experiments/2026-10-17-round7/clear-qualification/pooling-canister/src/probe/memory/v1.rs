use cdk_rsx_collections::{Cell, HashMap, HashSet, Map, RadixMap, StableHash};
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
    pub(in crate::probe) clear_ordered: Map<u64, ClearValue>,
    pub(in crate::probe) clear_hash: HashMap<ClearKey, ClearValue>,
    pub(in crate::probe) clear_set: HashSet<ClearKey>,
    pub(in crate::probe) clear_cell: Cell<u64>,
    pub(in crate::probe) clear_removed: [u64; 3],
    pub(in crate::probe) packed: Map<u64, u64>,
    pub(in crate::probe) hash_inline: HashMap<DirectedInline, u64>,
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
                clear_ordered: Map::new(tx)?,
                clear_hash: HashMap::new(tx)?,
                clear_set: HashSet::new(tx)?,
                clear_cell: Cell::new(tx, 777)?,
                clear_removed: [48, 114, 114],
                packed: Map::new(tx)?,
                hash_inline: HashMap::new(tx)?,
                a_id: [0; 32],
                phase: 0,
                encoded_size: 0,
                revision: 0,
            })
        })?,
    })
}

// Low byte selects a full hash; upper bytes distinguish true collision keys.
// Canonical and object encodings are both fixed, reference-free eight bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::probe) struct DirectedInline {
    pub(in crate::probe) id: u64,
}
impl Codec for DirectedInline {
    const SCHEMA: u64 = 0x5253_5848_494e_4b31;
    const MAX_SIZE: usize = 8;
    const FIXED_SIZE: Option<usize> = Some(8);
    const OBJECT_SIZE: Option<usize> = Some(8);
    const OBJECT_ALIGN: usize = 8;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.id.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self {
            id: u64::decode(bytes)?,
        })
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.id.encode_fixed(out)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.encode_fixed(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes)
    }
}
impl StableHash for DirectedInline {
    const HASH_SCHEMA: u64 = 0x5253_5848_494e_4831;
    fn stable_hash(&self) -> Result<u64> {
        Ok((self.id & 0xff) << 56)
    }
}

// The key ledger owns one reference; equality and hashing use the logical ID.
#[derive(Clone, Debug)]
pub(in crate::probe) struct ClearKey {
    pub(in crate::probe) id: u64,
    pub(in crate::probe) cell: Cell<u64>,
}
impl PartialEq for ClearKey {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl Eq for ClearKey {}
impl Codec for ClearKey {
    const SCHEMA: u64 = 0x5253_5843_4c52_4b31;
    const MAX_SIZE: usize = 8 + Cell::<u64>::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const REFERENCE_DEPTH: Option<u32> = Cell::<u64>::REFERENCE_DEPTH;
    const CONTRACT: ContractId = ContractHash::codec(
        "clear-probe-key",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .child(Cell::<u64>::CONTRACT)
    .finish();
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.id.encode(out)?;
        self.cell.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::MAX_SIZE {
            return Err(Error::Codec("clear key width"));
        }
        Ok(Self {
            id: u64::decode(&bytes[..8])?,
            cell: Cell::decode(&bytes[8..])?,
        })
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        self.cell.visit_references(visitor);
    }
}
impl StableHash for ClearKey {
    const HASH_SCHEMA: u64 = 0x5253_5843_4c52_4831;
    fn stable_hash(&self) -> Result<u64> {
        Ok(if self.id < 50 {
            0
        } else {
            (self.id - 49) << 56
        })
    }
}

#[derive(Persistent)]
pub(in crate::probe) struct ClearValue {
    pub(in crate::probe) left: Cell<u64>,
    pub(in crate::probe) right: Cell<u64>,
    pub(in crate::probe) bytes: BoundedBytes<3000>,
}
const _: () = assert!(ClearValue::MAX_SIZE <= 3500);
