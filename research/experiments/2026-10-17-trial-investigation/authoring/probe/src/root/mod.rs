#[cdk_rsx::root(bindings = Root, bind = Root::bind)]
pub mod memory;
use crate::{Authorization, directory::Directory};
use cdk_rsx_store::{Bindings, Result, module::Module};
use memory::current as Mem;
use std::rc::Rc;

#[derive(Bindings)]
pub struct Root {
    pub directory: Directory,
}

impl Root {
    fn bind(_: Module<Mem::Memory>, saved: &Mem::Memory) -> Result<Self> {
        Ok(Self { directory: Directory::bind(saved.directory, Rc::new(Authorization)) })
    }
}

#[cfg(test)]
mod tests {
    // Compiled by cargo check --tests, deliberately not a behavioral test.
    fn lifecycle_placement<M: cdk_rsx_store::Memory>(
        store: &mut cdk_rsx_store::Store<M>,
    ) -> cdk_rsx_store::Result<()> {
        super::__cdk_rsx_actor::upgrade(store)?;
        let _ = super::open(store)?;
        Ok(())
    }
}
