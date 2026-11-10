pub mod v1;
use cdk_rsx::Principal;
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{Detached, ModuleRef, Scope, binding::Memory as Binding};
pub use current::Memory;
pub use v1 as current;

pub fn new<'s>(
    scope: &Scope<'s>,
    source: Principal,
    max_archives: u32,
    max_batch_records: u32,
) -> Result<Detached<'s, Memory>> {
    if max_archives == 0
        || max_archives > 10_000
        || max_batch_records == 0
        || max_batch_records > 1000
    {
        return Err(Error::InvalidInput("invalid archive coordinator limits"));
    }
    scope
        .create(
            &current::KEY,
            current::Data {
                source,
                max_archives,
                max_batch_records,
                destinations: cdk_rsx_collections::nyxus::Vec::new(),
                ranges: cdk_rsx_collections::nyxus::Vec::new(),
                targets: cdk_rsx_collections::nyxus::Map::new(),
                pending: current::PendingSlot::Empty,
            },
        )
        .map_err(Into::into)
}
pub(in crate::archive::coordinator) fn bind(module: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(module, &current::KEY)
}
pub(in crate::archive::coordinator) fn request(
    bytes: Vec<u8>,
) -> cdk_rsx_collections::nyxus::SharedSlice<u8> {
    cdk_rsx_collections::nyxus::SharedSlice::from_std_vec(bytes)
}
