use std::cell::Cell;
use cdk_rsx_store::{module::Module, Result};
use crate::catalog::Catalog;
use memory::current as Mem;
thread_local! { static STARTUP: Cell<u64> = const { Cell::new(0) }; }
#[cdk_rsx::root(bindings = Catalog, bind = bind)]
pub mod memory;
fn bind(_: Module<Mem::Memory>, saved: &Mem::Memory) -> Result<Catalog> {
    STARTUP.set(cdk_rsx::api::instruction_counter());
    Ok(Catalog::bind(saved.catalog))
}
pub fn startup() -> u64 { STARTUP.get() }
