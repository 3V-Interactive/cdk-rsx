//! Synthetic inputs and outputs are transient, never persisted across upgrades.
#[cdk_rsx_store::memory(owner = crate::driver, data = ())]
pub struct Memory;
