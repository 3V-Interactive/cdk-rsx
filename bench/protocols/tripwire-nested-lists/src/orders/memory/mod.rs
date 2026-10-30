pub mod v1;
use cdk_rsx_store::{Detached, Result, Scope};
pub use v1 as current;

pub(crate) fn new<'s>(
    scope: &Scope<'s>,
    owner: cdk_rsx::Principal,
) -> Result<Detached<'s, current::Memory>> {
    scope.create(
        &current::KEY,
        current::Data {
            owner,
            revision: 0,
            units: 0,
            total: 0,
            digest: 0,
        },
    )
}
