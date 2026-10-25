//! Fixture business controls; root composition never edits this memory.
use crate::memory::current as Mem;
use cdk_rsx_store::{Access, ModuleRef, Scope, binding::Memory};
pub struct Probe {
    memory: Memory<Mem::Memory>,
}
impl Probe {
    pub fn bind(reference: ModuleRef<Mem::Memory>) -> Self {
        Self {
            memory: Memory::bind(reference, &Mem::KEY),
        }
    }
    pub(crate) fn read<'a, A: Access>(
        &'a self,
        scope: &'a A,
    ) -> cdk_rsx_store::Result<cdk_rsx_store::Data<'a, Mem::State>> {
        self.memory.view(scope).read()
    }
    pub(crate) fn write<'a, 's>(
        &'a self,
        scope: &'a Scope<'s>,
    ) -> cdk_rsx_store::Result<cdk_rsx_store::DataMut<'a, Mem::State>> {
        self.memory.view(scope).write()
    }
}
