//! Complete initial persisted contract owned by counter.
use cdk_rsx_collections::nyxus::NyxusData;
use cdk_rsx_store::{Detached, ModuleRef, Scope};
#[repr(C)]
#[derive(NyxusData)]
pub struct State {
    pub(in crate::counter) value: cdk_rsx_collections::nyxus::SharedSlice<u8>,
}
#[cdk_rsx_store::memory(owner = crate::counter, data = State)]
pub struct Memory;
pub fn new<'s>(scope: &Scope<'s>) -> cdk_rsx_store::Result<Detached<'s, Memory>> {
    scope.create(
        &KEY,
        State {
            value: cdk_rsx_collections::nyxus::SharedSlice::copy_from_slice(&[]),
        },
    )
}
pub fn bind(reference: ModuleRef<Memory>) -> cdk_rsx_store::binding::Memory<Memory> {
    cdk_rsx_store::binding::Memory::bind(reference, &KEY)
}
