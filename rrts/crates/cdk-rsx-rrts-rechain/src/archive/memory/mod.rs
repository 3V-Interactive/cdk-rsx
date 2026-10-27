pub mod v1;
pub use v1 as current;
pub use current::Memory;
use cdk_rsx::{Principal};
use cdk_rsx_common::Result;
use cdk_rsx_store::{Detached, ModuleRef, Scope, hylix::binding::Memory as Binding};

pub fn new<'s>(scope: &Scope<'s>, source: Principal, limits: super::Limits)
    -> Result<Detached<'s, Memory>> {
    limits.validate()?;
    cdk_rsx_store::hylix::create(scope, &current::KEY, current::Data { source,
        max_records: limits.max_records, max_bytes: limits.max_bytes,
        max_payload_bytes: limits.max_payload_bytes, total_records: 0, total_bytes: 0,
        chains: cdk_rsx_common::hylix::Map::new(),
    }).map_err(Into::into)
}
pub(in crate::archive) fn bind(module: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(module, &current::KEY)
}
pub(in crate::archive) fn save(block: crate::block::Block) -> current::StoredBlock {
    current::StoredBlock { payload: cdk_rsx_common::hylix::SharedSlice::copy_from_slice(&block.payload),
        has_parent: block.phash.is_some(), parent: block.phash.unwrap_or([0; 32]) }
}
pub(in crate::archive) fn load(block: &current::StoredBlock) -> crate::block::Block {
    crate::block::Block { payload: block.payload.as_slice().to_vec(),
        phash: block.has_parent.then_some(block.parent) }
}
