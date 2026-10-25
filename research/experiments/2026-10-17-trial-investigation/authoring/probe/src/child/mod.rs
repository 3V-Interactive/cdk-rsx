pub mod memory;
use crate::Authorization;
use cdk_rsx_store::binding::{Access, Memory};
use cdk_rsx_store::{Bindings, Result};
use memory::current as Mem;
use std::rc::Rc;

#[derive(Bindings)]
pub struct Child {
    memory: Memory<Mem::State>,
    #[binding(value)]
    auth: Rc<Authorization>,
}

impl<A: Access> ChildView<'_, A> {
    pub fn count(&self) -> Result<u64> {
        let _ = self.auth().allowed();
        self.memory.count()
    }

    #[cfg(feature = "bad-value-field")]
    pub fn wrong_field(&self) -> bool {
        self.auth.allowed()
    }
}
