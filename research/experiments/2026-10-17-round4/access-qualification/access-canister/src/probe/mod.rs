//! The long-lived owner binding and its scoped operations.
use crate::child::Child;
use cdk_rsx_collections::Cell;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Result};
pub mod memory;
use memory::current as Mem;

#[derive(Bindings)]
pub struct Probe {
    memory: Memory<Mem::Memory>,
}

impl<A: Access> ProbeView<'_, A> {
    pub fn scalar(&self) -> Result<u64> {
        self.memory.a()
    }

    pub fn dynamic_scalar(&self) -> Result<u64> {
        let child = Child::bind(self.memory.child()?);
        self.memory.service(&child).scalar()
    }

    pub fn handle(&self) -> Result<()> {
        std::hint::black_box(self.memory.value()?);
        Ok(())
    }

    pub fn dynamic_handle(&self) -> Result<()> {
        let child = Child::bind(self.memory.child()?);
        self.memory.service(&child).handle()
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

    pub fn dynamic_values(&self) -> Result<Vec<u64>> {
        let child = Child::bind(self.memory.child()?);
        self.memory.service(&child).values()
    }
}

impl<A: MutAccess> ProbeView<'_, A> {
    pub fn replace_scalars(&self, seed: u64) -> Result<()> {
        self.memory.set_a(seed + 1)?;
        self.memory.set_b(seed + 2)?;
        self.memory.set_c(seed + 3)
    }

    pub fn replace_handle(&self, seed: u64) -> Result<()> {
        let value = self.memory.create(|tx| Cell::new(tx, seed + 4))?;
        self.memory.set_value(value)
    }

    pub fn replace(&self, seed: u64) -> Result<Vec<u64>> {
        self.replace_scalars(seed)?;
        self.replace_handle(seed)?;
        self.values()
    }

    pub fn set_cell(&self, value: u64) -> Result<()> {
        self.memory.value()?.set(value)
    }
}
