pub mod memory;
pub mod selectors;
use crate::api::{Action, Error};
use cdk_rsx_reactor::Result;
use cdk_rsx_rechain::{Commit, CommitToken, Prepare};
use cdk_rsx_store::{
    Access, ModuleRef, Scope,
    binding::{Memory as Binding, MemoryView},
};
use memory::current as Mem;
pub struct Counter {
    memory: Binding<Mem::Memory>,
}
impl Counter {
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
impl<A: Access> Prepare<Action, CommitToken> for View<'_, A> {
    type Plan = Option<Vec<u8>>;
    type Error = Error;
    fn prepare(&self, action: &Action) -> Result<core::result::Result<Self::Plan, Error>> {
        let Action::Add(amount) = action else {
            return Ok(Ok(None));
        };
        if amount.as_le_bytes().is_empty() {
            return Ok(Err(Error::ZeroIncrement));
        }
        let saved = self.memory.read()?;
        let sum = num_bigint::BigUint::from_bytes_le(&saved.value)
            + num_bigint::BigUint::from_bytes_le(amount.as_le_bytes());
        Ok(Ok(Some(sum.to_bytes_le())))
    }
}
impl Commit<Action, CommitToken> for View<'_, Scope<'_>> {
    fn commit(&self, plan: Self::Plan, _: &CommitToken) -> Result<()> {
        if let Some(bytes) = plan {
            self.memory.write()?.value =
                cdk_rsx_collections::nyxus::SharedSlice::copy_from_slice(&bytes)
        }
        Ok(())
    }
}
