pub mod v1;
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Detached, ModuleRef, Scope, binding::Memory as Binding};
use v1::KEY;
pub use v1::Memory;

pub fn new<'s>(scope: &Scope<'s>, owner: cdk_rsx::Principal) -> Result<Detached<'s, Memory>> {
    let root = scope.create(
        &KEY,
        v1::Data {
            owner,
            has_last_caller: false,
            last_caller: cdk_rsx::Principal::anonymous(),
        },
    )?;
    let children = root.reference().children(scope, &KEY)?;
    children
        .totals
        .attach(scope, super::totals::create(scope)?)?;
    children
        .counts
        .attach(scope, super::counts::create(scope)?)?;
    Ok(root)
}

pub(in crate::ledger) fn bind(reference: ModuleRef<Memory>) -> Binding<Memory> {
    Binding::bind(reference, &KEY)
}
