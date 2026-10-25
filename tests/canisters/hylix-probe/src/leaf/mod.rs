//! A child owner whose fields remain private to this subtree.
pub mod memory;
use cdk_rsx_store::{Access, ModuleRef, Result, Scope, hylix::binding};
use memory::current as Mem;

pub struct Leaf {
    memory: binding::Memory<Mem::Memory>,
}
impl Leaf {
    pub(crate) fn bind(reference: ModuleRef<Mem::Memory>) -> Self {
        Self {
            memory: binding::Memory::bind(reference, &Mem::KEY),
        }
    }
    pub(crate) fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            memory: self.memory.view(access),
        }
    }
}
pub struct View<'a, A: Access> {
    memory: binding::MemoryView<'a, A, Mem::Memory>,
}
impl<A: Access> View<'_, A> {
    pub fn value(&self) -> Result<u64> {
        Ok(self.memory.read()?.value)
    }
}
impl View<'_, Scope<'_>> {
    pub fn add(&self, delta: u64) -> Result<()> {
        self.memory.write()?.value += delta;
        Ok(())
    }
}
