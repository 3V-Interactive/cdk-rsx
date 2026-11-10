//! The parent attaches this opaque owner, never its cursor fields.
pub mod v1;
use cdk_rsx::Principal;
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{Detached, ModuleRef, Scope, binding::Memory as Binding};
pub use current::Memory;
pub use v1 as current;

pub fn new<'s>(
    scope: &Scope<'s>,
    source: Principal,
    genesis: crate::block::Hash,
    chain: u8,
    contract: crate::RecordContract,
    start: super::Start,
) -> Result<Detached<'s, Memory>> {
    let encoded_contract = crate::block::encode(&contract)
        .map_err(|_| Error::InvalidInput("invalid Reader record contract"))?;
    let (initialized, next) = match start {
        super::Start::At(next) => (true, next),
        super::Start::Last => (false, 0),
    };
    scope
        .create(
            &current::KEY,
            current::Data {
                source,
                genesis,
                contract: cdk_rsx_collections::nyxus::Vec::from_transient(encoded_contract),
                chain,
                initialized,
                next,
                has_hash: false,
                hash: [0; 32],
                generation: 0,
                redirects: cdk_rsx_collections::nyxus::Vec::new(),
            },
        )
        .map_err(Into::into)
}
pub(in crate::reader) fn replace_redirects(
    target: &mut cdk_rsx_collections::nyxus::Vec<current::Redirect>,
    redirects: impl Iterator<Item = current::Redirect>,
) {
    *target = redirects.collect();
}
pub(in crate::reader) fn bind(module: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(module, &current::KEY)
}
