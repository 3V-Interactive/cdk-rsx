pub mod v1;
use cdk_rsx_store::{Detached, Result, Scope};
pub use v1 as current;
pub(crate) fn new<'s>(scope: &Scope<'s>) -> Result<Detached<'s, current::Memory>> {
    scope.create(
        &current::KEY,
        current::Data {
            started: 0,
            completed: 0,
            rejected: 0,
            value: 0,
            grantee: cdk_rsx::Principal::anonymous(),
            grant_epoch: 0,
            guarded_value: 0,
        },
    )
}
