//! The complete encoded counter record and its owner-private key.
use cdk_rsx_store::{Detached, Result, Scope};

#[derive(cdk_rsx_engine_hylix::Codec, cdk_rsx_engine_hylix::HylixValue)]
pub struct Data {
    pub(in crate::counter) value: u64,
}

#[cdk_rsx_store::memory(owner = crate::counter, hylix)]
pub struct Memory;

pub(crate) fn new<'s>(scope: &Scope<'s>) -> Result<Detached<'s, Memory>> {
    cdk_rsx_store::hylix::create(scope, &KEY, Data { value: 0 })
}
