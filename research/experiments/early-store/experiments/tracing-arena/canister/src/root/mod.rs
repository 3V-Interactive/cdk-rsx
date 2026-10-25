//! Actor attachments and once-bound service composition only.
#[cdk_rsx::root(bindings = Root, bind = Root::bind)]
pub mod memory;
use cdk_rsx_store::{Bindings, Result, module::Module};
use memory::current as Mem;
#[derive(Bindings)]
pub struct Root {
    pub lab: crate::lab::Lab,
}
impl Root {
    fn bind(_: Module<Mem::Memory>, saved: &Mem::Memory) -> Result<Self> {
        Ok(Self {
            lab: crate::lab::Lab::bind(saved.lab),
        })
    }
}
