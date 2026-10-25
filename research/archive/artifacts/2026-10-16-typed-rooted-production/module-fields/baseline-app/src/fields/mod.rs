pub mod memory;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Result};
use memory::current as Mem;

#[derive(Bindings)]
pub struct Fields {
    memory: Memory<Mem::State>,
}
impl<A: Access> FieldsView<'_, A> {
    pub fn counter(&self) -> Result<u64> {
        self.memory.counter()
    }
    pub fn cell(&self) -> Result<u64> {
        self.memory.cell()?.get()
    }
    pub fn first(&self) -> Result<u64> {
        Ok(self.memory.sequence()?.get(0)?.unwrap())
    }
    pub fn snapshot(&self) -> Result<crate::protocol::State> {
        let saved = self.memory.get()?;
        let sequence = self.memory.sequence()?;
        Ok(crate::protocol::State {
            counter: saved.counter,
            neighbor: saved.neighbor,
            label: saved.label.into_string(),
            cell: self.memory.cell()?.get()?,
            sequence: sequence.read_page(0, sequence.len()? as usize)?,
            placement_stable: cfg!(feature = "stable"),
            allocated_bytes: 0,
            allocated_blocks: 0,
            live_resources: 0,
        })
    }
}
impl<A: MutAccess> FieldsView<'_, A> {
    pub fn set_counter(&self, value: u64) -> Result<()> {
        self.memory.edit(|state| {
            state.counter = value;
            Ok(())
        })
    }
    pub fn push(&self, value: u64) -> Result<()> {
        self.memory.sequence()?.push_back(value)
    }
}
