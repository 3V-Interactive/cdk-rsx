//! Reactor's owner-private module construction and binding keys.
pub mod v1;
use cdk_rsx::Principal;
use cdk_rsx_common::Result;
use cdk_rsx_store::{Detached, Scope};
pub use v1::{ReactorMemory, RuntimeMemory};
pub(in crate::transport) use v1::{RUNTIME_KEY, REACTOR_KEY};
pub fn new_runtime<'s>(
    scope: &Scope<'s>,
    canister: Principal,
    reader_version: u32,
) -> Result<Detached<'s, RuntimeMemory>> {
    Ok(cdk_rsx_store::hylix::create(scope, &RUNTIME_KEY, v1::Indexes::new(canister, reader_version))?)
}
pub fn new<'s>(scope: &Scope<'s>, settings: v1::Settings) -> Result<Detached<'s, ReactorMemory>> {
    settings.validate()?;
    Ok(cdk_rsx_store::hylix::create(scope, &REACTOR_KEY, v1::State::new(settings))?)
}
