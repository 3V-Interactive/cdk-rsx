use cdk_rsx_collections::{HashMap, StableHash};
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{Codec, MemoryContract, Persistent, Result, Storage, StoreWrite};

#[derive(Persistent, MemoryContract)]
pub(in crate::probe) struct Memory {
    pub(in crate::probe) ordinary: HashMap<u64, u64>,
    pub(in crate::probe) directed: HashMap<Directed, u64>,
    pub(in crate::probe) interleaved: [HashMap<u64, u64>; 8],
}

#[derive(Clone, Copy, Persistent)]
#[persistent(transparent)]
pub struct MemoryHandle {
    pub(in crate::probe) inner: ModuleRef<Memory>,
}

// Identity hashing reserves a low-32-bit prefix for the explicit split probe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Directed {
    pub(in crate::probe) id: u64,
}
impl Codec for Directed {
    const SCHEMA: u64 = 0x5253_5847_524b_3031;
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
impl StableHash for Directed {
    const HASH_SCHEMA: u64 = 0x5253_5847_5248_3031;
    fn stable_hash(&self) -> Result<u64> {
        Ok(self.id)
    }
}

fn map<K: StableHash + Eq>(
    tx: &mut impl StoreWrite,
    expected_len: Option<u64>,
) -> Result<HashMap<K, u64>> {
    match expected_len {
        Some(expected_len) => HashMap::with_expected_len(tx, expected_len),
        None => HashMap::new(tx),
    }
}

pub fn new(
    tx: &mut impl StoreWrite,
    storage: Storage,
    expected_len: Option<u64>,
) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            Ok(Memory {
                ordinary: map(tx, expected_len)?,
                directed: map(tx, expected_len)?,
                interleaved: [
                    map(tx, expected_len)?,
                    map(tx, expected_len)?,
                    map(tx, expected_len)?,
                    map(tx, expected_len)?,
                    map(tx, expected_len)?,
                    map(tx, expected_len)?,
                    map(tx, expected_len)?,
                    map(tx, expected_len)?,
                ],
            })
        })?,
    })
}
