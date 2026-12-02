pub mod v1;
pub use v1 as current;

use cdk_rsx_store::{Detached, Result, Scope};

pub(crate) fn create<'s>(scope: &Scope<'s>, count: u32) -> Result<Detached<'s, current::Memory>> {
    scope.create(&current::KEY, current::Data { count })
}
