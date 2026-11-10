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
    pub fn get_object(&self, id: &cdk_rsx::wire::Nat) -> Result<Option<crate::api::Object>> {
        let Some(key) = super::key(id.as_le_bytes()) else {
            return Ok(None);
        };
        let saved = self.memory.read()?;
        Ok(saved.objects.get(&key).map(|object| crate::api::Object {
            id: id.clone(),
            block_id: object.block_id.into(),
            name: object.name.as_str().into(),
        }))
    }
}
