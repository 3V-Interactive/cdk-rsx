use cdk_rsx_collections::hylix::{Blob, Cell, Map, Queue, Shared};
#[derive(
    cdk_rsx_engine_hylix::Codec,
    cdk_rsx_engine_hylix::HylixValue,
    cdk_rsx_collections::hylix::OwnedRecord,
)]
pub(in crate::records) struct Row {
    pub(in crate::records) value: Shared<Blob>,
}
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
pub struct Data {
    pub(in crate::records) entries: Map<u64, Row>,
    pub(in crate::records) pending: Queue<Shared<Blob>>,
    pub(in crate::records) edits: u64,
    pub(in crate::records) watch: Shared<Cell<u64>>,
}
#[cdk_rsx_store::memory(owner = crate::records, hylix)]
pub struct Memory;
