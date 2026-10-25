pub mod memory;
use crate::{Authorization, child::Child};
use cdk_rsx_store::binding::{Access, Memory};
use cdk_rsx_store::{Bindings, Error, Result};
use memory::current as Mem;
use std::rc::Rc;

#[derive(Bindings)]
pub struct Directory {
    memory: Memory<Mem::State>,
    #[binding(value)]
    auth: Rc<Authorization>,
}

impl<A: Access> DirectoryView<'_, A> {
    pub fn count(&self, id: u64) -> Result<u64> {
        let handle = self.memory.children()?.get(&id)?.ok_or(Error::NotFound)?;
        // A view borrows this transient service; keep its name until the last use.
        let child = Child::bind(handle, self.auth().clone());
        let view = self.memory.service(&child);
        view.count()
    }

    #[cfg(feature = "bad-temporary")]
    pub fn wrong_temporary(&self, id: u64) -> Result<u64> {
        let handle = self.memory.children()?.get(&id)?.ok_or(Error::NotFound)?;
        let view = self.memory.service(&Child::bind(handle, self.auth().clone()));
        view.count()
    }
}
