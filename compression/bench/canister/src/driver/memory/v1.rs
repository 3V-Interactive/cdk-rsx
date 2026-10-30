//! Fixture byte buffers belong to the transient service, not persisted memory.
#[cdk_rsx_store::memory(owner = crate::driver, data = ())]
pub struct Memory;
