pub mod memory;
use crate::child::Child;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Result};
use memory::current as Mem;

#[derive(Bindings)]
pub struct Records {
    memory: Memory<Mem::State>,
}
impl<A: Access> RecordsView<'_, A> {
    pub fn counter(&self) -> Result<u64> {
        self.memory.counter()
    }
    pub fn snapshot(&self) -> Result<crate::protocol::State> {
        let saved = self.memory.get()?;
        let marker = |handle| self.memory.service(&Child::bind(handle)).marker();
        Ok(crate::protocol::State {
            counter: saved.counter,
            neighbor: saved.neighbor,
            payload: saved.payload.as_ref().to_vec(),
            primary_markers: vec![marker(saved.primary.first)?, marker(saved.primary.second)?],
            first_marker: marker(saved.first)?,
            second_marker: marker(saved.second)?,
            placement_stable: cfg!(feature = "stable"),
            allocated_bytes: 0,
            allocated_blocks: 0,
            live_resources: 0,
        })
    }
}
impl<A: MutAccess> RecordsView<'_, A> {
    pub fn set_counter(&self, value: u64) -> Result<()> {
        self.memory.set_counter(value)
    }
    pub fn alternate_primary(&self, count: u64) -> Result<()> {
        let first = self.memory.first()?;
        let second = self.memory.second()?;
        for i in 0..count {
            let child = if i % 2 == 0 { second } else { first };
            self.memory.set_primary(Mem::ChildPair {
                first: child,
                second: child,
            })?;
        }
        Ok(())
    }
    pub fn replace_first_with_second(&self) -> Result<()> {
        self.memory.set_first(self.memory.second()?)
    }
    pub fn replace_primary_with_second(&self) -> Result<()> {
        let second = self.memory.second()?;
        self.memory.set_primary(Mem::ChildPair {
            first: second,
            second,
        })
    }
}
