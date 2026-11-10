use cdk_rsx_collections::nyxus::{NyxusData, Rc, Vec};
#[repr(C)]
#[derive(NyxusData)]
pub struct State {
    pub(in crate::leaf) value: u64,
    pub(in crate::leaf) bytes: Rc<Vec<u8>>,
    pub(in crate::leaf) added: u64,
}
#[cdk_rsx_store::memory(owner = crate::leaf, data = State)]
pub struct Memory;
