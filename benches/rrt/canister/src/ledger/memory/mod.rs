pub mod v1;
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Detached, ModuleRef, Scope, binding::Memory as Binding};
use v1::KEY;
pub use v1::Memory;
pub fn new<'s>(scope: &Scope<'s>, owner: cdk_rsx::Principal) -> Result<Detached<'s, Memory>> {
    Ok(scope.create(
        &KEY,
        v1::Data {
            owner,
            counts: [0; 5],
            total: 0,
            has_last_caller: false,
            last_caller: cdk_rsx::Principal::anonymous(),
        },
    )?)
}
pub(super) fn bind(reference: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(reference, &KEY)
}
