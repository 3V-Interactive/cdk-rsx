//! Participant replay owner boundary. The key never leaves this memory folder.
pub mod v1;
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Detached, ModuleRef, Scope, binding::Memory as Binding};
use v1::KEY;
pub use v1::Memory;

pub fn new<'s>(scope: &Scope<'s>, chain: u8, max_records: u64) -> Result<Detached<'s, Memory>> {
    scope
        .create(
            &KEY,
            v1::Data {
                chain,
                max_records,
                records: cdk_rsx_collections::nyxus::Map::new(),
                expiration: cdk_rsx_collections::nyxus::Set::new(),
            },
        )
        .map_err(Into::into)
}
pub(in crate::idempotency) fn bind(module: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(module, &KEY)
}
