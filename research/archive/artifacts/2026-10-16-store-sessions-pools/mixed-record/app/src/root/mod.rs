//! The root attaches memory and binds services once.
use crate::records::Records;
use cdk_rsx_store::{Bindings, Result, module::Module};

#[cdk_rsx::root(bindings = Root, bind = Root::bind)]
pub mod memory;
use memory::current as Mem;

#[derive(Bindings)]
pub struct Root {
    pub records: Records,
}
impl Root {
    fn bind(_: Module<Mem::Memory>, saved: &Mem::Memory) -> Result<Self> {
        Ok(Self {
            records: Records::bind(saved.records),
        })
    }
}
