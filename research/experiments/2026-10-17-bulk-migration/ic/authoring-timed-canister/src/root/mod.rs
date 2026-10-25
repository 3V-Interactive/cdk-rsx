//! Research wiring; fixture operations stay with their owner.
use crate::catalog::Catalog;
use cdk_rsx_store::{Result, module::Module};
use memory::current as Mem;

#[cdk_rsx::root(bindings = Catalog, bind = bind)]
pub mod memory;

pub(crate) fn bind(_: Module<Mem::Memory>, saved: &Mem::Memory) -> Result<Catalog> {
    Ok(Catalog::bind(saved.catalog))
}
