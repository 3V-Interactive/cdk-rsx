pub mod memory;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;
const MAX_ITEMS: usize = 1024;
#[cdk_rsx::service(memory = Mem, view = View)]
pub struct Inventory;
impl<A: Access> View<'_, A> {
    pub fn get(&self, item: u64) -> Result<Option<crate::api::Item>> {
        Ok(self
            .memory
            .read()?
            .items
            .get(&item)
            .map(|saved| crate::api::Item {
                price: saved.price,
                stock: saved.stock,
            }))
    }
    pub fn quote(&self, item: u64, units: u32) -> Result<Option<u64>> {
        Ok(self
            .memory
            .read()?
            .items
            .get(&item)
            .filter(|saved| units > 0 && units <= saved.stock)
            .and_then(|saved| saved.price.checked_mul(u64::from(units))))
    }
}
impl View<'_, Scope<'_>> {
    pub fn put(&self, item: u64, price: u64, stock: u32) -> Result<bool> {
        let mut data = self.memory.write()?;
        if !data.items.contains_key(&item) && data.items.len() >= MAX_ITEMS {
            return Ok(false);
        }
        data.items.insert(item, Mem::Item { price, stock });
        Ok(true)
    }
    pub(crate) fn sell(&self, item: u64, units: u32) -> Result<bool> {
        let mut data = self.memory.write()?;
        let Some(saved) = data.items.get_mut(&item) else {
            return Ok(false);
        };
        if units == 0 || units > saved.stock {
            return Ok(false);
        }
        saved.stock -= units;
        Ok(true)
    }
}
