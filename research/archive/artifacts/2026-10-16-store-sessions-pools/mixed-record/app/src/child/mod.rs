pub mod memory;
use cdk_rsx_store::binding::{Access, Memory};
use cdk_rsx_store::{Bindings, Result};
use memory::current as Mem;

#[derive(Bindings)]
pub struct Child {
    memory: Memory<Mem::State>,
}
impl<A: Access> ChildView<'_, A> {
    pub fn marker(&self) -> Result<u64> {
        self.memory.marker()
    }
}
