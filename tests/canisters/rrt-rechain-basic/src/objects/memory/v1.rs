//! The object reducer owns its complete initial representation.
use cdk_rsx_collections::nyxus::{Map, NyxusData, SharedString};
use cdk_rsx_store::{Detached, ModuleRef, Scope};
#[repr(C)]
#[derive(NyxusData)]
pub struct Object {
    pub(in crate::objects) block_id: u64,
    pub(in crate::objects) name: SharedString,
}
#[repr(C)]
#[derive(NyxusData)]
pub struct State {
    pub(in crate::objects) objects: Map<[u8; 17], Object>,
}
#[cdk_rsx_store::memory(owner = crate::objects, data = State)]
pub struct Memory;
pub fn new<'s>(scope: &Scope<'s>) -> cdk_rsx_store::Result<Detached<'s, Memory>> {
    scope.create(
        &KEY,
        State {
            objects: Map::new(),
        },
    )
}
pub fn bind(reference: ModuleRef<Memory>) -> cdk_rsx_store::binding::Memory<Memory> {
    cdk_rsx_store::binding::Memory::bind(reference, &KEY)
}
