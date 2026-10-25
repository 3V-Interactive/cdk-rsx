pub mod v1;
use cdk_rsx_common::Result;
use cdk_rsx_store::{Detached, ModuleRef, Scope, hylix::binding::Memory as Binding};
pub use v1::Memory;
use v1::KEY;
pub fn new<'s>(scope: &Scope<'s>) -> Result<Detached<'s, Memory>> {
    Ok(cdk_rsx_store::hylix::create(scope, &KEY, v1::Data::default())?)
}
pub(super) fn bind(reference: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(reference, &KEY)
}
