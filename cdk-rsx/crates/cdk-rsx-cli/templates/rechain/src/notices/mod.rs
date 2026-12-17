//! Validate public notices and retain the last issued number.
pub mod memory;

use crate::history::{ClosureNotice, RoadClosures};
use cdk_rsx_reactor::Result;
use cdk_rsx_rechain::{DispatchResult, reducer::recorded};
use cdk_rsx_store::{Access, Detached, Scope, reducer::pure};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, view = View)]
pub(crate) struct Notices;

pub(crate) fn create<'s>(scope: &Scope<'s>) -> cdk_rsx_store::Result<Detached<'s, Mem::Memory>> {
    scope.create(&Mem::KEY, initial())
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

fn initial() -> Mem::Data {
    Mem::Data { last_number: 0 }
}

// All business decisions depend only on this private value and the action.
fn decide(state: &Mem::Data, action: &ClosureNotice) -> std::result::Result<u64, Refusal> {
    if action.number == 0
        || action.road.trim().is_empty()
        || action.road.len() > 96
        || action.reason.trim().is_empty()
        || action.reason.len() > 512
    {
        return Err(Refusal::InvalidNotice);
    }
    if action.number <= state.last_number {
        return Err(Refusal::NumberAlreadyUsed);
    }
    Ok(action.number)
}

fn apply(state: &mut Mem::Data, number: u64) {
    state.last_number = number;
}

impl View<'_, Scope<'_>> {
    pub(crate) fn publish(
        &self,
        history: cdk_rsx_rechain::View<'_, Scope<'_>>,
        notice: &ClosureNotice,
    ) -> Result<DispatchResult<Refusal>> {
        let reducer = recorded::<RoadClosures, _>(pure(self.memory, decide, apply));
        history.dispatch::<RoadClosures, _>(notice, &reducer, 0, |_, _| Ok(()))
    }
}

#[cfg(test)]
#[path = "../../proof/notices.rs"]
mod correspondence;
