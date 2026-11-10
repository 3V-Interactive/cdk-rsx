#[derive(
    cdk_rsx_engine_hylix::Codec,
    cdk_rsx_engine_hylix::HylixValue,
    cdk_rsx_collections::hylix::OwnedRecord,
)]
pub(in crate::records) struct Row {
    pub(in crate::records) value: u64,
    pub(in crate::records) nested: cdk_rsx_collections::hylix::Blob,
    pub(in crate::records) obsolete: cdk_rsx_collections::hylix::Blob,
}
#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
pub struct Data {
    pub(in crate::records) entries: cdk_rsx_collections::hylix::Map<u64, Row>,
    pub(in crate::records) blob: cdk_rsx_collections::hylix::Blob,
    pub(in crate::records) revision: u64,
}
#[cdk_rsx_store::memory(owner = crate::records, hylix)]
pub struct Memory;
