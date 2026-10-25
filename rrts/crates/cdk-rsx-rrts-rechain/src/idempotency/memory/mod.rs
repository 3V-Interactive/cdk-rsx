//! Participant replay owner boundary. The key never leaves this memory folder.
pub mod v1;
use cdk_rsx_common::Result;
use cdk_rsx_store::{Detached, ModuleRef, Scope, hylix::binding::Memory as Binding};
pub use v1::Memory;
use v1::KEY;

pub fn new<'s>(scope: &Scope<'s>, chain: u8, max_records: u64) -> Result<Detached<'s, Memory>> {
    cdk_rsx_store::hylix::create(scope,
            &KEY,
            v1::Data {
                chain,
                max_records,
                records: cdk_rsx_common::hylix::Map::new(),
                expiration: cdk_rsx_common::hylix::Set::new(),
            },
        )
        .map_err(Into::into)
}
pub(in crate::idempotency) fn bind(module: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(module, &KEY)
}
