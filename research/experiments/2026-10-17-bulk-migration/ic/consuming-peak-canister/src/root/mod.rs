//! Research fixture: declarative root plus startup measurement.
use std::cell::Cell;
use cdk_rsx_store::{module::Module, Result};
use crate::catalog::Catalog;
use memory::current as Mem;

thread_local! { static STARTUP_INSTRUCTIONS: Cell<u64> = const { Cell::new(0) }; }
#[cdk_rsx::root(bindings = Catalog, bind = bind)]
pub mod memory;

fn bind(module: Module<Mem::Memory>, _saved: &Mem::Memory) -> Result<Catalog> {
    // All actor conversion, activation and source cleanup have completed here.
    // This is a metered post_upgrade prefix, not the installation's exact total.
    cdk_rsx_store::storage::research::finish();
    STARTUP_INSTRUCTIONS.set(cdk_rsx::api::instruction_counter());
    if cfg!(feature = "fail-after-conversion") {
        cdk_rsx::api::trap("intentional failure after complete migration and cleanup");
    }
    Ok(Catalog::bind(module))
}
pub fn startup_instructions() -> u64 { STARTUP_INSTRUCTIONS.get() }
