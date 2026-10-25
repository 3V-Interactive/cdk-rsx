pub mod v1;
use cdk_rsx_store::{Detached, Result, Scope};
pub use v1 as current;
pub(crate) fn new<'s>(scope: &Scope<'s>) -> Result<Detached<'s, current::Memory>> {
    scope.create(
        &current::KEY,
        current::Data {
            hot: Default::default(),
            cold: Default::default(),
            revision: 0,
        },
    )
}
