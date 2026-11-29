pub mod memory;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, view = View, binding = cdk_rsx_store::hylix::binding)]
pub struct Counter;

impl<A: Access> View<'_, A> {
    pub fn get(&self) -> Result<u64> {
        Ok(self.memory.read()?.value)
    }
}

impl View<'_, Scope<'_>> {
    pub fn set(&self, value: u64) -> Result<()> {
        self.memory.write()?.value = value;
        Ok(())
    }
}
