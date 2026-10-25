#[cdk_rsx::root(bindings = Root, bind = Root::bind)]
pub mod memory;

use cdk_rsx_store::{Bindings, Result, module::Module};
use memory::v1 as Mem;

#[derive(Bindings)]
pub struct Root {
    pub probe: crate::probe::Probe,
}
impl Root {
    fn bind(_: Module<Mem::Memory>, saved: &Mem::Memory) -> Result<Self> {
        Ok(Self {
            probe: crate::probe::Probe::bind(saved.probe),
        })
    }
}
