use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Result};
pub mod memory;
use memory::current as Mem;
#[derive(Bindings)]
pub struct Note {
    memory: Memory<Mem::Memory>,
}
impl<A: Access> NoteView<'_, A> {
    pub fn value(&self) -> Result<u64> {
        self.memory.value()
    }
}
impl<A: MutAccess> NoteView<'_, A> {
    pub fn set(&self, value: u64) -> Result<()> {
        self.memory.set_value(value)
    }
}
