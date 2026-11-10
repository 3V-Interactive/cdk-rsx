pub mod v1;
use crate::{
    block::{Block, Hash, RecordHeader},
    settings::ChainReadConfig,
};
use cdk_rsx::Principal;
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{Detached, ModuleRef, Scope, binding::Memory as Binding};
pub use current::Memory;
pub use v1 as current;

pub fn new<'s>(
    scope: &Scope<'s>,
    source: Principal,
    genesis: Hash,
    limits: super::Limits,
    configs: &[ChainReadConfig],
) -> Result<Detached<'s, Memory>> {
    limits.validate()?;
    let checked = super::validate_configs(configs)?;
    let mut contracts = cdk_rsx_collections::nyxus::Map::new();
    for (id, bytes) in checked {
        contracts.insert(id, cdk_rsx_collections::nyxus::Vec::from_transient(bytes));
    }
    scope
        .create(
            &current::KEY,
            current::Data {
                source,
                genesis,
                contracts,
                max_records: limits.max_records,
                max_bytes: limits.max_bytes,
                max_payload_bytes: limits.max_payload_bytes,
                total_records: 0,
                total_bytes: 0,
                chains: cdk_rsx_collections::nyxus::Map::new(),
            },
        )
        .map_err(Into::into)
}
pub(in crate::archive) fn bind(module: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(module, &current::KEY)
}
pub(in crate::archive) fn encode_header(header: &RecordHeader) -> Result<std::vec::Vec<u8>> {
    crate::block::encode_header(header)
        .map_err(|_| Error::InvalidInput("archive header exceeds Wire limits"))
}
pub(in crate::archive) fn header(block: &current::StoredBlock) -> Result<RecordHeader> {
    crate::block::decode_header(block.header.as_slice())
        .map_err(|_| Error::Corrupt("invalid archived record header"))
}
pub(in crate::archive) fn save(block: Block, header: std::vec::Vec<u8>) -> current::StoredBlock {
    current::StoredBlock {
        header: cdk_rsx_collections::nyxus::Vec::from_transient(header),
        payload: cdk_rsx_collections::nyxus::Vec::from_transient(block.payload),
        opening: block.opening,
    }
}
pub(in crate::archive) fn load(block: &current::StoredBlock) -> Result<Block> {
    Ok(Block {
        header: header(block)?,
        payload: block.payload.as_slice().to_vec(),
        opening: block.opening,
    })
}
