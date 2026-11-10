//! The benchmark owns no persisted fixtures or algorithm contexts.
#[cdk_rsx_store::memory(owner = crate::driver, data = ())]
pub struct Memory;
