pub mod memory;
use cdk_rsx_store::{
    Bindings, Native, Result, Retained,
    binding::{Access, Memory, MutAccess},
    retained::ValueSlot,
};
use memory::current as Mem;
#[derive(Bindings)]
pub struct Probe {
    memory: Memory<Mem::Memory>,
}
impl<A: Access> ProbeView<'_, A> {
    pub fn snapshot(&self) -> Result<(u64, u64, bool, u64)> {
        let slot = self.memory.value()?.get()?;
        let value = self.memory.service(&slot).get()?;
        let mut edges = 0;
        slot.visit_references(&mut |_| edges += 1);
        Ok((
            Mem::checksum(value),
            size_of::<Mem::Slot>() as u64,
            size_of::<<Mem::Payload as Native>::Slot>() <= Mem::INLINE_LIMIT,
            edges,
        ))
    }
}
impl<A: MutAccess> ProbeView<'_, A> {
    pub fn set(&self, seed: u64) -> Result<()> {
        let slot = self
            .memory
            .create(|tx| ValueSlot::new(tx, Mem::value(seed)))?;
        self.memory.value()?.set(slot)
    }
}
