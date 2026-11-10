//! Complete first-version Rechain history representation. No executable state.
use cdk_rsx_collections::nyxus::{Map, NyxusData, Queue, String, Vec};

/// The fixed optional-hash carrier avoids relying on a Rust enum layout.
#[repr(C)]
#[derive(Clone, Copy, Default, NyxusData)]
pub struct ParentHash {
    pub(crate) present: bool,
    pub(crate) hash: [u8; 32],
}
impl ParentHash {
    pub(crate) fn from_option(hash: Option<[u8; 32]>) -> Self {
        match hash {
            Some(hash) => Self {
                present: true,
                hash,
            },
            None => Self::default(),
        }
    }
    pub(crate) fn get(self) -> Option<[u8; 32]> {
        self.present.then_some(self.hash)
    }
}
#[repr(C)]
#[derive(NyxusData)]
pub struct StoredBlock {
    pub(crate) header: Vec<u8>,
    pub(crate) payload: Vec<u8>,
    pub(crate) opening: [u8; 32],
}
/// Owner-private commitment material; never an action, DTO or debug value.
#[repr(C)]
#[derive(NyxusData)]
pub struct BlindingKey {
    pub(crate) ready: bool,
    pub(crate) epoch: u64,
    pub(crate) seed: [u8; 32],
}
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, NyxusData)]
pub struct SavedLimits {
    pub(crate) record: bool,
    pub(crate) max_payload_bytes: u32,
    pub(crate) max_local_records: u64,
    pub(crate) max_local_bytes: u64,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct ChainState {
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) limits: SavedLimits,
    pub(crate) source: Vec<u8>,
    pub(crate) genesis: [u8; 32],
    pub(crate) contract: Vec<u8>,
    pub(crate) hook_data: Vec<u8>,
    pub(crate) blinding: BlindingKey,
    pub(crate) history: Queue<StoredBlock>,
    pub(crate) first: u64,
    pub(crate) next: u64,
    pub(crate) phash: ParentHash,
    pub(crate) local_bytes: u64,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct Data {
    pub(crate) chains: Map<u8, ChainState>,
}

#[cdk_rsx_store::memory(owner = crate::memory, sources = [include_str!("../block.rs"), include_str!("../settings.rs")], dependencies = [cdk_rsx::wire::WIRE_POLICY])]
pub struct Memory;
