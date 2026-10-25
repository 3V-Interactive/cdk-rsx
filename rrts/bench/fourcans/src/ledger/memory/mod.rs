pub mod v1;
use cdk_rsx_common::Result;
use cdk_rsx_store::{Detached, ModuleRef, Scope, hylix::binding::Memory as Binding};
pub use v1::Memory;
use v1::KEY;
pub fn new<'s>(scope: &Scope<'s>, owner: cdk_rsx::Principal) -> Result<Detached<'s, Memory>> {
    Ok(cdk_rsx_store::hylix::create(scope,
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
