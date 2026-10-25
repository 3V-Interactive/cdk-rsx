//! Research-only lifecycle measurement before ordinary binding.
use cdk_rsx_store::{Result, module::Module};
use std::cell::Cell;
thread_local! { static STARTUP: Cell<u64> = const { Cell::new(0) }; }
#[cdk_rsx::root(bindings = crate::catalog::Catalog, bind = bind,
 init = |write, (stable, kind): (bool, u8)| memory::current::new(write, stable, kind))]
pub mod memory;
fn bind(
    _: Module<memory::current::Memory>,
    saved: &memory::current::Memory,
) -> Result<crate::catalog::Catalog> {
    #[cfg(not(feature = "native-probe"))]
    STARTUP.set(cdk_rsx::api::instruction_counter());
    if cfg!(feature = "fail-after-conversion") {
        cdk_rsx::api::trap("intentional hash failure after complete conversion and cleanup");
    }
    Ok(crate::catalog::Catalog::bind(saved.catalog))
}
pub fn startup() -> u64 {
    STARTUP.get()
}
