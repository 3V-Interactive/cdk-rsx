//! Business methods use stable snapshots within an ordinary actor frame.
pub mod memory;
mod qualification;
use crate::{api::Stats, leaf::Leaf};
use cdk_rsx_store::{Access, Error, ModuleRef, Result, Scope, hylix::binding};
use memory::current as Mem;

pub struct Counter {
    memory: binding::Memory<Mem::Memory>,
    leaf: Leaf,
}
impl Counter {
    pub(crate) fn bind(access: &impl Access, reference: ModuleRef<Mem::Memory>) -> Result<Self> {
        let leaf = reference
            .children(access, &Mem::KEY)?
            .leaf
            .reference(access)?
            .ok_or(Error::NotInstalled)?;
        Ok(Self {
            memory: binding::Memory::bind(reference, &Mem::KEY),
            leaf: Leaf::bind(leaf),
        })
    }
    pub(crate) fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            service: self,
            memory: self.memory.view(access),
            access,
        }
    }
}
pub struct View<'a, A: Access> {
    service: &'a Counter,
    memory: binding::MemoryView<'a, A, Mem::Memory>,
    access: &'a A,
}
impl<A: Access> View<'_, A> {
    pub fn stats(&self) -> Result<Stats> {
        let data = self.memory.read()?;
        #[cfg(feature = "v2")]
        let doubled = data.doubled;
        #[cfg(not(feature = "v2"))]
        let doubled = 0;
        Ok(Stats {
            value: data.value,
            doubled,
            leaf: self.service.leaf.view(self.access).value()?,
        })
    }
}
impl View<'_, Scope<'_>> {
    pub fn add(&self, delta: u64) -> Result<()> {
        {
            let mut data = self.memory.write()?;
            data.value += delta;
            #[cfg(feature = "v2")]
            {
                data.doubled += delta * 2;
            }
        }
        self.service.leaf.view(self.access).add(delta)?;
        Ok(())
    }
    pub fn change_and_remove(&self) -> Result<()> {
        self.add(1000)?;
        self.memory.children()?.leaf.clear(self.memory.scope())?;
        Ok(())
    }
}
