use cdk_rsx_store::{Result, module::Module};
#[cdk_rsx::root(bindings=crate::catalog::Catalog,bind=bind,init=|write,(stable,):(bool,)|memory::current::new(write,stable))]
pub mod memory;
fn bind(
    _: Module<memory::current::Memory>,
    saved: &memory::current::Memory,
) -> Result<crate::catalog::Catalog> {
    Ok(crate::catalog::Catalog::bind(saved.catalog))
}
