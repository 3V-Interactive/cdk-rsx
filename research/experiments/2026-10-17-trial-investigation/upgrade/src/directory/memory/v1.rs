use crate::document::memory::v1 as document;
use cdk_rsx_collections::map::Map;
use cdk_rsx_store::{MemoryContract, Persistent};

#[derive(Persistent, MemoryContract)]
pub struct State {
    pub catalog: Map<u64, document::MemoryHandle>,
    pub folder: Map<u64, document::MemoryHandle>,
}
