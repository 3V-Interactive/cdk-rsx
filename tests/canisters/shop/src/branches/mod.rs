pub mod memory;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;
const MAX_BRANCHES: usize = 32;
#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Branches;
impl<A: Access> View<'_, A> {
    fn inventory(&self, branch: u64) -> Result<Option<crate::inventory::Inventory>> {
        Ok(self
            .memory
            .children()?
            .items
            .reference(self.access(), &branch)?
            .map(crate::inventory::Inventory::bind))
    }
    pub fn ids(&self) -> Result<Vec<u64>> {
        Ok(self.memory.children()?.items.keys()?)
    }
    pub fn get(&self, branch: u64, item: u64) -> Result<Option<crate::api::Item>> {
        match self.inventory(branch)? {
            Some(inventory) => inventory.view(self.access()).get(item),
            None => Ok(None),
        }
    }
    pub(crate) fn quote(&self, branch: u64, item: u64, units: u32) -> Result<Option<u64>> {
        match self.inventory(branch)? {
            Some(inventory) => inventory.view(self.access()).quote(item, units),
            None => Ok(None),
        }
    }
}
impl View<'_, Scope<'_>> {
    pub fn open(&self, branch: u64) -> Result<bool> {
        let children = self.memory.children()?;
        if children.items.reference(self.access(), &branch)?.is_some()
            || children.items.len() >= MAX_BRANCHES
        {
            return Ok(false);
        }
        children.items.attach(
            self.access(),
            branch,
            crate::inventory::memory::new(self.access())?,
        )?;
        Ok(true)
    }
    pub fn close(&self, branch: u64) -> Result<bool> {
        Ok(self
            .memory
            .children()?
            .items
            .take(self.access(), &branch)?
            .is_some())
    }
    pub fn put(&self, branch: u64, item: u64, price: u64, stock: u32) -> Result<bool> {
        match self.inventory(branch)? {
            Some(inventory) => inventory.view(self.access()).put(item, price, stock),
            None => Ok(false),
        }
    }
    pub(crate) fn sell(&self, branch: u64, item: u64, units: u32) -> Result<bool> {
        match self.inventory(branch)? {
            Some(inventory) => inventory.view(self.access()).sell(item, units),
            None => Ok(false),
        }
    }
}
