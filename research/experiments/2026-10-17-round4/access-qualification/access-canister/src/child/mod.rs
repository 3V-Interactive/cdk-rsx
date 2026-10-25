//! Child memory is opaque to its parent; each dynamic bind starts fresh.
use cdk_rsx_store::binding::{Access, Memory};
use cdk_rsx_store::{Bindings, Result};
pub mod memory;
use memory::current as Mem;

#[derive(Bindings)]
pub struct Child {
    memory: Memory<Mem::Memory>,
}

impl<A: Access> ChildView<'_, A> {
    pub fn scalar(&self) -> Result<u64> {
        self.memory.a()
    }

    pub fn handle(&self) -> Result<()> {
        std::hint::black_box(self.memory.value()?);
        Ok(())
    }

    pub fn values(&self) -> Result<Vec<u64>> {
        let mut values = Vec::with_capacity(8);
        for _ in 0..2 {
            values.push(self.memory.a()?);
            values.push(self.memory.b()?);
            values.push(self.memory.c()?);
            values.push(self.memory.value()?.get()?);
        }
        Ok(values)
    }
}
