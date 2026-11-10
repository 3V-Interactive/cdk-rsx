//! Read-only reducer selectors; no owning or writable memory escapes.
use super::memory::current as Mem;
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{
    Access, ModuleRef,
    binding::{Memory as Binding, MemoryView},
};
pub struct Selectors {
    memory: Binding<Mem::Memory>,
}
impl Selectors {
    pub fn bind(reference: ModuleRef<Mem::Memory>) -> Self {
        Self {
            memory: Mem::bind(reference),
        }
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            memory: self.memory.view(access),
        }
    }
}
pub struct View<'a, A: Access> {
    memory: MemoryView<'a, A, Mem::Memory>,
}
impl<A: Access> Copy for View<'_, A> {}
impl<A: Access> Clone for View<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<A: Access> View<'_, A> {
    pub fn value(&self) -> Result<cdk_rsx::wire::Nat> {
        let value = self.memory.read()?.value.to_vec();
        Ok(cdk_rsx::wire::Nat::from_le_bytes(value).expect("minimal stored counter"))
    }
}
