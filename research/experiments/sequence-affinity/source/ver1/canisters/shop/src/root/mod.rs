//! Actor attachments and startup dependency wiring.
#[cdk_rsx::root(
    bindings = Root,
    bind = Root::bind,
    init = |tx, (args,): (crate::api::InitArgs,)| memory::current::new(
        tx, BoundedString::new(args.name)?, BoundedString::new(args.banner)?,
    ),
)]
pub mod memory;
#[cfg(all(test, feature = "revision-two"))]
mod tests;
use crate::{
    branches::Branches, checkout::Checkout, inventory::Inventory, pricing::Pricing,
    settings::Settings,
};
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::module::Module;
use cdk_rsx_store::{Bindings, Result};
use memory::current as Mem;
use std::rc::Rc;

#[derive(Bindings)]
pub struct Root {
    pub inventory: Rc<Inventory>,
    pub branches: Branches,
    pub settings: Settings,
    pub checkout: Checkout,
    pub pricing: Pricing,
}
impl Root {
    fn bind(_: Module<Mem::Memory>, saved: &Mem::Memory) -> Result<Self> {
        let inventory = Rc::new(Inventory::bind(saved.inventory));
        Ok(Self {
            checkout: Checkout::bind(inventory.clone()),
            inventory,
            branches: Branches::bind(saved.branches),
            settings: Settings::bind(saved.settings),
            #[cfg(feature = "revision-two")]
            pricing: Pricing::bind(saved.pricing),
            #[cfg(not(feature = "revision-two"))]
            pricing: Pricing::fixed(),
        })
    }
}
