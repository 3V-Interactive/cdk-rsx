//! Deferred FIFO admission with Hylix receipts. Same limits and clocks
//! as RRT's 8836ac6e admission owner; only storage/access is replaced.
use cdk_rsx_common::hylix::ReadOptionExt as _;
use crate::{api, flows::Workflow, workflows::Seed};
use cdk_rsx::Principal;
use cdk_rsx_common::{Error, Result};
use cdk_rsx_reactor::{
    WorkPriority,
    scheduler::{Lease, Readiness, Scheduler, Step, WorkDriver},
};
pub mod memory;
use memory::v1::{Entry, Status};
use cdk_rsx_store::{
    Access, ModuleRef, ReadScope, Scope,
    hylix::binding::{Memory as Binding, MemoryView},
};
use cdk_rsx_takt::{Outcome, Problem};
use std::{cell::RefCell, rc::Rc};
const MAX_RECEIPTS: usize = 16_384;
const MAX_PENDING: u64 = 4096;
pub struct Admissions {
    memory: Binding<memory::Memory>,
    owner: Principal,
    lease: RefCell<Option<Lease<WorkPriority>>>,
}
pub struct View<'a, A: Access> {
    owner: &'a Admissions,
    memory: MemoryView<'a, A, memory::Memory>,
}
impl Admissions {
    pub fn bind(
        access: &impl Access,
        reference: ModuleRef<memory::Memory>,
        owner: Principal,
    ) -> Result<Rc<Self>> {
        let memory = memory::bind(reference);
        {
            let view = memory.view(access);
            if view.read()?.owner != owner {
                return Err(Error::InvalidInput(
                    "admission owner differs from saved contract",
                ));
            }
        }
        Ok(Rc::new(Self {
            memory,
            owner,
            lease: RefCell::new(None),
        }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> View<'a, A> {
        View {
            owner: self,
            memory: self.memory.view(access),
        }
    }
    pub fn shutdown(&self) {
        drop(self.lease.borrow_mut().take());
    }
    pub fn start(
        self: &Rc<Self>,
        scheduler: Scheduler,
        process: impl Fn(&Scope<'_>, u64) -> Result<()> + 'static,
    ) {
        assert!(
            self.lease.borrow().is_none(),
            "one admission driver per root"
        );
        let driver = Rc::new(AdmissionDriver {
            admissions: self.clone(),
            process: Box::new(process),
        });
        *self.lease.borrow_mut() = Some(scheduler.register_work(driver, false));
    }
}
impl<A: Access> View<'_, A> {
    pub fn queued(&self) -> Result<u64> {
        let state = self.memory.read()?;
        Ok((state.entries.len() - state.next_to_start) as u64)
    }
    pub fn status(&self, caller: Principal, id: u64) -> Result<Option<api::RequestStatus>> {
        if caller != self.owner.owner || id == 0 {
            return Ok(None);
        }
        let state = self.memory.read()?;
        Ok(usize::try_from(id - 1)
            .ok()
            .and_then(|index| state.entries.get(index))
            .map(|entry| match entry.status {
                Status::Pending => api::RequestStatus::Pending,
                Status::Started {
                    workflow,
                    execution,
                    received_at,
                } => api::RequestStatus::Started {
                    workflow: workflow.into(),
                    execution: execution.into(),
                    received_at,
                },
                Status::Rejected(problem) => api::RequestStatus::Rejected(problem.into()),
            }))
    }
    fn readiness(&self) -> Result<Readiness<WorkPriority>> {
        let pending = self.queued()?;
        Ok(Readiness {
            priority: (pending != 0).then_some(WorkPriority::Interactive),
            deadline: None,
            backlog: pending,
        })
    }
}
impl View<'_, Scope<'_>> {
    pub fn enqueue(
        &self,
        caller: Principal,
        workflow: Workflow,
        args: api::Start,
        received_at: u64,
    ) -> Outcome<u64> {
        let (Some(run), Some(job), Some(units), Some(delay_millis)) = (
            args.run.try_to_u64(),
            args.job.try_to_u64(),
            args.units.try_to_u64(),
            args.delay_millis.try_to_u64(),
        ) else {
            return Ok(Err(Problem::Busy));
        };
        if caller != self.owner.owner
            || run > 1_000_000
            || job > 1_000_000
            || delay_millis > 60_000
            || self.queued()? >= MAX_PENDING
        {
            return Ok(Err(Problem::Busy));
        }
        let id = {
            let mut state = self.memory.write()?;
            if state.entries.len() == MAX_RECEIPTS {
                return Ok(Err(Problem::Busy));
            }
            state.entries.push(Entry {
                caller,
                left: args.left,
                right: args.right,
                child: args.child,
                run,
                job,
                units,
                received_at,
                delay_millis,
                workflow: workflow.into(),
                status: Status::Pending,
            });
            state.entries.len() as u64
        };
        if let Some(lease) = self.owner.lease.borrow().as_ref() {
            lease.changed();
        }
        Ok(Ok(id))
    }
    pub fn process_one(
        &self,
        now: u64,
        start: impl FnOnce(Workflow, Seed, u64) -> Outcome<u64>,
    ) -> Result<Option<bool>> {
        let (index, entry) = {
            let state = self.memory.read()?;
            let Some(entry) = state.entries.get(state.next_to_start) else {
                return Ok(None);
            };
            (state.next_to_start, entry.clone())
        };
        if !matches!(entry.status, Status::Pending) {
            return Err(Error::Corrupt(
                "admission cursor points to resolved request",
            ));
        }
        let result = match (
            now.checked_add(entry.delay_millis * 1_000_000),
            now.checked_add(23 * 60 * 60 * 1_000_000_000),
        ) {
            (Some(wake_at), Some(expires_at)) => start(
                entry.workflow.into(),
                Seed {
                    caller: entry.caller,
                    run: entry.run,
                    job: entry.job,
                    left: entry.left,
                    right: entry.right,
                    child: entry.child,
                    units: entry.units,
                    created_at: now,
                    wake_at,
                    expires_at,
                    topic: Vec::new(),
                },
                now,
            )?,
            _ => Err(Problem::Busy),
        };
        let admitted = result.is_ok();
        let status = match result {
            Ok(id) => Status::Started {
                workflow: entry.workflow,
                execution: id,
                received_at: entry.received_at,
            },
            Err(problem) => Status::Rejected(problem.into()),
        };
        let mut state = self.memory.write()?;
        state.entries.get_mut(index).expect("admitted index").status = status;
        state.next_to_start = index + 1;
        Ok(Some(admitted))
    }
}
struct AdmissionDriver {
    admissions: Rc<Admissions>,
    process: Box<dyn Fn(&Scope<'_>, u64) -> Result<()>>,
}
impl WorkDriver for AdmissionDriver {
    fn readiness(&self, scope: &ReadScope<'_>, _: u64) -> Readiness<WorkPriority> {
        self.admissions
            .view(scope)
            .readiness()
            .expect("admission readiness storage")
    }
    fn step(&self, scope: &Scope<'_>, _: WorkPriority, now: u64) -> Result<Step<WorkPriority>> {
        (self.process)(scope, now)?;
        Ok(Step::done(self.admissions.view(scope).readiness()?))
    }
}

#[cfg(test)]
#[path="admissions_tests.rs"]
mod tests;
