//! Complete first-version Rechain history representation. No executable state.
use cdk_rsx_common::hylix::{Map, HylixValue, Queue, String, SharedSlice};

/// The fixed optional-hash carrier avoids relying on a Rust enum layout.
#[repr(C)]
#[derive(Clone, Copy, Default, HylixValue, cdk_rsx_engine_hylix::Codec)]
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
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct StoredBlock {
    pub(crate) payload: SharedSlice<u8>,
    pub(crate) phash: ParentHash,
}
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct SavedLimits {
    pub(crate) record: bool,
    pub(crate) max_payload_bytes: u32,
    pub(crate) max_local_records: u64,
    pub(crate) max_local_bytes: u64,
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct ChainState {
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) limits: SavedLimits,
    pub(crate) history: Queue<StoredBlock>,
    pub(crate) first: u64,
    pub(crate) next: u64,
    pub(crate) phash: ParentHash,
    pub(crate) local_bytes: u64,
}
#[repr(C)]
#[derive(HylixValue, cdk_rsx_engine_hylix::Codec)]
pub struct Data {
    pub(crate) chains: Map<u8, ChainState>,
}

#[cdk_rsx_store::memory(owner = crate::memory, sources = [include_str!("../block.rs")], hylix, dependencies = [cdk_rsx_common::hylix::CARRIER_POLICY])]
pub struct Memory;
