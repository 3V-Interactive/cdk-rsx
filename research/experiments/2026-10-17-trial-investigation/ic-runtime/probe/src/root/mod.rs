#[cdk_rsx::root(bindings = Root, bind = Root::bind)]
pub mod memory;
use cdk_rsx_store::{Bindings, Result, module::Module};
use crate::sample::Sample;
use memory::current as Mem;
#[derive(Bindings)]
pub struct Root { pub retained: Sample, pub stable: Sample }
impl Root {
    fn bind(_: Module<Mem::Memory>, saved: &Mem::Memory) -> Result<Self> {
        Ok(Self { retained: Sample::bind(saved.retained), stable: Sample::bind(saved.stable) })
    }
}
