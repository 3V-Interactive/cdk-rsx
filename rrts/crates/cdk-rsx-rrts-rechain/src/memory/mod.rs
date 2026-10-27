//! Owner-private state construction and projection. Parents attach Memory only.
pub mod v1;
use crate::{ChainConfig, Result};
use cdk_rsx_store::{Detached, ModuleRef, Scope, hylix::binding::Memory as Binding};
pub use v1::Memory;
use v1::KEY;

pub(crate) fn limits(value: crate::Limits) -> v1::SavedLimits {
    v1::SavedLimits {
        record: value.record,
        max_payload_bytes: value.max_payload_bytes,
        max_local_records: value.max_local_records,
        max_local_bytes: value.max_local_bytes,
    }
}
/// Construct a detached library module inside the caller's shared root frame.
/// The parent must attach this ticket before the frame ends.
pub fn new<'s>(scope: &Scope<'s>, configs: &[ChainConfig<'_>]) -> Result<Detached<'s, Memory>> {
    crate::validate_configs(configs)?;
    let entries = configs
        .iter()
        .map(|c| {
            (
                c.id,
                v1::ChainState {
                    name: c.name.into(),
                    description: c.description.into(),
                    limits: limits(c.limits),
                    history: cdk_rsx_common::hylix::Queue::new(),
                    next: 0,
                    phash: v1::ParentHash::default(),
                    local_bytes: 0,
                },
            )
        })
        ;
    let mut chains=cdk_rsx_common::hylix::Map::new();
    for (key,value) in entries { chains.insert(key,value); }
    cdk_rsx_store::hylix::create(scope, &KEY, v1::Data { chains }).map_err(Into::into)
}
pub(crate) fn bind(module: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(module, &KEY)
}
