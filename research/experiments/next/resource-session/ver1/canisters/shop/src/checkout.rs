//! A transient dependency uses Inventory's public API; it owns no inventory memory.
use crate::inventory::Inventory;
use cdk_rsx_store::binding::MutAccess;
use cdk_rsx_store::{Bindings, Error, Result};
use std::rc::Rc;
#[derive(Bindings)]
pub struct Checkout {
    inventory: Rc<Inventory>,
}
impl Checkout {
    pub fn bind(inventory: Rc<Inventory>) -> Self {
        Self { inventory }
    }
}
impl<A: MutAccess> CheckoutView<'_, A> {
    pub fn purchase(&self, id: u64, quantity: u32) -> Result<u64> {
        let inventory = self.inventory();
        let listing = inventory.listing(id)?.ok_or(Error::NotFound)?;
        let total = listing
            .price
            .checked_mul(u64::from(quantity))
            .ok_or(Error::Overflow)?;
        inventory.reserve(id, quantity)?;
        Ok(total)
    }
}
