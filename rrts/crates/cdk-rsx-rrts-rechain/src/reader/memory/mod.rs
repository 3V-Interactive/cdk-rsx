//! The parent attaches this opaque owner, never its cursor fields.
pub mod v1;
pub use v1 as current;
pub use current::Memory;
use cdk_rsx::{Principal};
use cdk_rsx_common::Result;
use cdk_rsx_store::{Detached, ModuleRef, Scope, hylix::binding::Memory as Binding};

pub fn new<'s>(
    scope: &Scope<'s>, source: Principal, chain: u8, start: super::Start,
) -> Result<Detached<'s, Memory>> {
    let (initialized, next) = match start {
        super::Start::At(next) => (true, next),
        super::Start::Last => (false, 0),
    };
    cdk_rsx_store::hylix::create(scope, &current::KEY, current::Data {
        source, chain, initialized, next, has_hash: false, hash: [0; 32], generation: 0,
        redirects: cdk_rsx_common::hylix::Vec::new(),
    }).map_err(Into::into)
}
pub(in crate::reader) fn replace_redirects(target: &mut cdk_rsx_common::hylix::Vec<current::Redirect>,
    redirects: impl Iterator<Item = current::Redirect>) {
    cdk_rsx_common::hylix::replace(target, redirects.collect());
}
pub(in crate::reader) fn bind(module: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(module, &current::KEY)
}
