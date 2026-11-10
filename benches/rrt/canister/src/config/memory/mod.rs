pub mod v1;
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Detached, ModuleRef, Scope, binding::Memory as Binding};
use v1::KEY;
pub use v1::Memory;
pub fn new<'s>(scope: &Scope<'s>) -> Result<Detached<'s, Memory>> {
    Ok(scope.create(&KEY, v1::Data::default())?)
}
pub(super) fn bind(reference: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(reference, &KEY)
}
