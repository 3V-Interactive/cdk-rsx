//! Validate public notices and retain the last issued number.
pub mod memory;

use crate::history::ClosureNotice;
use cdk_rsx_reactor::Result;
use cdk_rsx_rechain::{Commit, CommitToken, Prepare};
use cdk_rsx_store::{Access, Detached, Scope};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, view = View)]
pub(crate) struct Notices;

pub(crate) fn create<'s>(scope: &Scope<'s>) -> cdk_rsx_store::Result<Detached<'s, Mem::Memory>> {
    scope.create(&Mem::KEY, Mem::Data { last_number: 0 })
}

#[derive(cdk_rsx::WireType, serde::Serialize, serde::Deserialize)]
pub(crate) enum Refusal {
    InvalidNotice,
    NumberAlreadyUsed,
}

impl<A: Access> View<'_, A> {
    pub(crate) fn last_number(&self) -> Result<u64> {
        Ok(self.memory.read()?.last_number)
    }
}

impl<A: Access> Prepare<ClosureNotice> for View<'_, A> {
    type Error = Refusal;
    type Plan = u64;

    fn prepare(&self, action: &ClosureNotice) -> Result<std::result::Result<u64, Refusal>> {
        if action.number == 0
            || action.road.trim().is_empty()
            || action.road.len() > 96
            || action.reason.trim().is_empty()
            || action.reason.len() > 512
        {
            return Ok(Err(Refusal::InvalidNotice));
        }
        if action.number <= self.last_number()? {
            return Ok(Err(Refusal::NumberAlreadyUsed));
        }
        Ok(Ok(action.number))
    }
}

impl Commit<ClosureNotice> for View<'_, Scope<'_>> {
    fn commit(&self, number: u64, _block: u64, _authority: &CommitToken) -> Result<()> {
        self.memory.write()?.last_number = number;
        Ok(())
    }
}
