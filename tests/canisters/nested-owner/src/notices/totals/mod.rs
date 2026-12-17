//! The unrecorded presentation preference must never affect published actions.
pub mod memory;
use super::{ClosureNotice, Refusal};
use cdk_rsx_store::{
    Access, Detached, Result, Scope,
    reducer::{Commit, pure},
};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, view = View)]
pub(super) struct Totals;

pub(super) fn create<'s>(scope: &Scope<'s>) -> cdk_rsx_store::Result<Detached<'s, Mem::Memory>> {
    scope.create(
        &Mem::KEY,
        Mem::Data {
            count: 0,
            compact: false,
        },
    )
}

impl<A: Access> View<'_, A> {
    pub(super) fn count(&self) -> Result<u64> {
        Ok(self.memory.read()?.count)
    }

    pub(super) fn read(&self) -> Result<(u64, bool)> {
        let data = self.memory.read()?;
        Ok((data.count, data.compact))
    }
}

impl View<'_, Scope<'_>> {
    pub(super) fn set_compact(&self, value: bool) -> Result<()> {
        let Ok(()) = self.memory.transition(
            &value,
            |_, value| Ok::<_, core::convert::Infallible>(*value),
            |data, next| data.compact = next,
        )?;
        Ok(())
    }

    pub(super) fn reducer(self) -> impl Commit<ClosureNotice, Error = Refusal> {
        pure(
            self.memory,
            |data, _: &ClosureNotice| data.count.checked_add(1).ok_or(Refusal::Full),
            |data, count| data.count = count,
        )
    }
}
