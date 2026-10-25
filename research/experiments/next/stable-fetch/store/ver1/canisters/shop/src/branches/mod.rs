//! Branches owns the directory of independently attached Inventory modules.
pub mod memory;
#[cfg(test)]
pub(crate) mod tests;
use crate::inventory::{self, Inventory, InventoryView};
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Error, Result, Storage};
use memory::current as Mem;
const MAX_BRANCHES: u64 = 64;

#[derive(Bindings)]
pub struct Branches {
    memory: Memory<Mem::Memory>,
}
impl<A: Access> BranchesView<'_, A> {
    pub fn inventory<T>(
        &self,
        id: u64,
        f: impl FnOnce(InventoryView<'_, A>) -> Result<T>,
    ) -> Result<T> {
        let memory = self
            .memory
            .inventories()?
            .get(&id)?
            .ok_or(Error::NotFound)?;
        let inventory = Inventory::bind(memory);
        f(self.memory.service(&inventory))
    }
}
impl<A: MutAccess> BranchesView<'_, A> {
    pub fn create(&self, id: u64) -> Result<()> {
        let mem = self.memory;
        let inventories = mem.inventories()?;
        if inventories.contains_key(&id)? {
            return Err(Error::AlreadyExists);
        }
        if inventories.len()? >= MAX_BRANCHES {
            return Err(Error::Capacity);
        }
        let child = mem.create(|tx| inventory::memory::current::new(tx, Storage::Stable))?;
        inventories.put(id, child)
    }
    pub fn move_to(&self, from: u64, to: u64) -> Result<()> {
        let inventories = self.memory.inventories()?;
        if inventories.contains_key(&to)? {
            return Err(Error::AlreadyExists);
        }
        let child = inventories.take(&from)?.ok_or(Error::NotFound)?;
        inventories.put(to, child)
    }
    pub fn remove(&self, id: u64) -> Result<bool> {
        self.memory.inventories()?.remove(&id)
    }
}
