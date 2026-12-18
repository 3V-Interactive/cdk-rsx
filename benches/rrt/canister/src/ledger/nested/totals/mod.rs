pub mod memory;
use super::{BusinessError, Envelope};
use cdk_rsx_store::{
    Access, Detached, Result, Scope,
    reducer::{Commit, pure},
};
use memory::v1 as Mem;

#[cdk_rsx::service(memory = Mem, view = View)]
pub(super) struct Totals;

pub(super) fn create<'s>(scope: &Scope<'s>) -> Result<Detached<'s, Mem::Memory>> {
    scope.create(&Mem::KEY, Mem::Data { value: 0 })
}

impl<A: Access> View<'_, A> {
    pub(super) fn value(&self) -> Result<u64> {
        Ok(self.memory.read()?.value)
    }
}

impl<'view, 'scope> View<'view, Scope<'scope>> {
    pub(super) fn change<'a>(self) -> impl Commit<Envelope<'a>, Error = BusinessError> {
        pure(
            self.memory,
            |data, e| crate::ledger::total(data.value, e),
            |data, value| data.value = value,
        )
    }
}
