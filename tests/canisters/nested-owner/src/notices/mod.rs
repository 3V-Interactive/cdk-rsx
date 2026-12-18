//! One action advances a serial and two private children in a single dispatch.
mod directory;
pub mod memory;
mod totals;

use crate::history::RoadClosures;
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_rechain::{DispatchError, DispatchResult, reducer::recorded};
use cdk_rsx_store::{
    Access, Detached, ModuleRef, Scope,
    reducer::{Commit, pure},
};
use memory::current as Mem;

pub(crate) const CAPACITY: u64 = 64;

#[cdk_rsx::dto]
pub(crate) struct ClosureNotice {
    pub(crate) number: u64,
    pub(crate) zone: u64,
    pub(crate) road: String,
    pub(crate) reason: String,
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[cdk_rsx::dto]
pub(crate) struct IndexView {
    rows: Vec<(u64, String, u64)>,
    roads: Vec<(String, u64)>,
    zones: Vec<(u64, u64)>,
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[cdk_rsx::dto]
pub(crate) struct Snapshot {
    last: u64,
    count: u64,
    compact: bool,
    index: IndexView,
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[cdk_rsx::dto]
pub(crate) enum Refusal {
    InvalidNotice,
    NumberAlreadyUsed,
    UnknownZone,
    RoadInUse,
    Full,
}

#[cdk_rsx::dto]
pub(crate) struct PairResult {
    // Each listener reads the committed serial and count before the next dispatch.
    listeners: Vec<(u64, u64, u64)>,
    pub(crate) outcome: DispatchResult<Refusal>,
}

#[cdk_rsx::service(memory = Mem, view = View)]
pub(crate) struct Notices {
    directory: directory::Directory,
    totals: totals::Totals,
}

pub(crate) fn create<'s>(scope: &Scope<'s>) -> cdk_rsx_store::Result<Detached<'s, Mem::Memory>> {
    let owner = scope.create(&Mem::KEY, Mem::Data { last_number: 0 })?;
    let children = owner.reference().children(scope, &Mem::KEY)?;
    children.totals.attach(scope, totals::create(scope)?)?;
    children
        .directory
        .attach(scope, directory::create(scope).expect("install directory"))?;
    Ok(owner)
}

impl Notices {
    pub(crate) fn open(access: &impl Access, raw: ModuleRef<Mem::Memory>) -> Result<Self> {
        let children = raw.children(access, &Mem::KEY)?;
        let directory = directory::Directory::open(
            access,
            children
                .directory
                .reference(access)?
                .ok_or(Error::NotFound)?,
        )?;
        let totals =
            totals::Totals::bind(children.totals.reference(access)?.ok_or(Error::NotFound)?);
        Ok(Self::bind(raw, directory, totals))
    }
}

impl<A: Access> View<'_, A> {
    pub(crate) fn snapshot(&self) -> Result<Snapshot> {
        // Follow current attachments independently of the cached writers.
        let access = self.memory.access();
        let children = self.memory.children()?;
        let index = directory::Directory::open(
            access,
            children
                .directory
                .reference(access)?
                .ok_or(Error::NotFound)?,
        )?
        .inspect(access)?;
        let (count, compact) =
            totals::Totals::bind(children.totals.reference(access)?.ok_or(Error::NotFound)?)
                .view(access)
                .read()?;
        Ok(Snapshot {
            last: self.memory.read()?.last_number,
            count,
            compact,
            index,
        })
    }
}

fn decide(data: &Mem::Data, action: &ClosureNotice) -> std::result::Result<u64, Refusal> {
    if action.number == 0
        || action.road.len() > 96
        || action.road.trim().is_empty()
        || action.reason.len() > 512
        || action.reason.trim().is_empty()
    {
        return Err(Refusal::InvalidNotice);
    }
    if action.number <= data.last_number {
        return Err(Refusal::NumberAlreadyUsed);
    }
    Ok(action.number)
}

impl View<'_, Scope<'_>> {
    pub(crate) fn set_compact(&self, value: bool) -> Result<()> {
        Ok(self
            .service
            .totals
            .view(self.memory.access())
            .set_compact(value)?)
    }

    // Keep this unwrapped tree private. Only record can apply it in the canister.
    fn reducer(&self) -> impl Commit<ClosureNotice, Error = Refusal> {
        let serial = pure(self.memory, decide, |data, next| data.last_number = next);
        let access = self.memory.access();
        let totals = self.service.totals.view(access).reducer();
        let directory = self.service.directory.change(access);
        (serial, (totals, directory))
    }

    fn record(
        &self,
        history: cdk_rsx_rechain::View<'_, Scope<'_>>,
        notice: &ClosureNotice,
        listener: impl FnOnce(&ClosureNotice, u64) -> Result<()>,
    ) -> Result<DispatchResult<Refusal>> {
        let changes = recorded::<RoadClosures, _>(self.reducer());
        history.dispatch::<RoadClosures, _>(notice, &changes, 0, listener)
    }

    pub(crate) fn publish(
        &self,
        history: cdk_rsx_rechain::View<'_, Scope<'_>>,
        notice: &ClosureNotice,
        inject_trap: bool,
    ) -> Result<DispatchResult<Refusal>> {
        self.record(history, notice, |_, _| {
            if inject_trap {
                cdk_rsx::trap("injected post-commit fault")
            }
            Ok(())
        })
    }

    fn progress(&self) -> Result<(u64, u64)> {
        let last = self.memory.read()?.last_number;
        let count = self.service.totals.view(self.memory.access()).count()?;
        Ok((last, count))
    }

    // Two separate admission decisions in the same IC message. Select again
    // after dispatch so both the serial and the reason reflect the first action.
    pub(crate) fn publish_pair(
        &self,
        history: cdk_rsx_rechain::View<'_, Scope<'_>>,
        first: String,
        second: String,
        trap_second: bool,
    ) -> Result<PairResult> {
        let mut listeners = Vec::with_capacity(2);
        let mut issue = |road, trap| {
            let (last, count) = self.progress()?;
            let Some(number) = last.checked_add(2) else {
                return Ok(Err(DispatchError::App(Refusal::Full)));
            };
            let notice = ClosureNotice {
                number,
                zone: 1 + count % 2,
                road,
                reason: format!("Detour after {last}, prior count {count}"),
            };
            self.record(history, &notice, |_, block| {
                let (serial, total) = self.progress()?;
                listeners.push((block, serial, total));
                if trap {
                    cdk_rsx::trap("injected second listener fault")
                }
                Ok(())
            })
        };
        let outcome = match issue(first, false)? {
            Ok(_) => issue(second, trap_second)?,
            Err(error) => Err(error),
        };
        Ok(PairResult { listeners, outcome })
    }
}

#[cfg(test)]
#[path = "../../../../../verification/proofs/nested-owner/nested.rs"]
mod nested;
