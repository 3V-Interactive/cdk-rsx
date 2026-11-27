//! Deferred FIFO admission with Nyxus receipts. Same limits and clocks
//! as RRT's 8836ac6e admission owner; only storage/access is replaced.
use crate::{api, flows::Workflow, workflows::Seed};
use cdk_rsx::Principal;
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_reactor::{
    WorkPriority,
    scheduler::{Lease, Readiness, Scheduler, Step, WorkDriver},
};
pub mod memory;
use cdk_rsx_store::{
    Access, ModuleRef, ReadScope, Scope,
    binding::{Memory as Binding, MemoryView},
};
use cdk_rsx_takt::{Outcome, Problem};
use memory::v1::{Entry, Status};
use std::{cell::RefCell, rc::Rc};
const MAX_RECEIPTS: usize = 16_384;
const MAX_PENDING: u64 = 4096;

/// Transient admission input after protocol validation. A canonical natural
/// outside u64 remains `None` until this owner returns its ordinary Busy result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input {
    pub run: Option<u64>,
    pub job: Option<u64>,
    pub left: Principal,
    pub right: Principal,
    pub child: Principal,
    pub units: Option<u64>,
    pub delay_millis: Option<u64>,
}
impl From<api::Start> for Input {
    fn from(args: api::Start) -> Self {
        Self {
            run: args.run.try_to_u64(),
            job: args.job.try_to_u64(),
            left: args.left.0,
            right: args.right.0,
            child: args.child.0,
            units: args.units.try_to_u64(),
            delay_millis: args.delay_millis.try_to_u64(),
        }
    }
}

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
        args: Input,
        received_at: u64,
    ) -> Outcome<u64> {
        let (Some(run), Some(job), Some(units), Some(delay_millis)) =
            (args.run, args.job, args.units, args.delay_millis)
        else {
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
        state.entries[index].status = status;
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
mod tests {
    use super::*;
    const KEY: cdk_rsx_store::MemoryKey<memory::Memory> =
        unsafe { cdk_rsx_store::MemoryKey::new() };
    struct Harness {
        actor: cdk_rsx_store::Actor<memory::Memory>,
        service: Rc<Admissions>,
    }
    impl Harness {
        fn install(store: &cdk_rsx_store::Store, owner: Principal) -> Self {
            let actor = store
                .install(&KEY, |cx| Ok(memory::new(cx, owner).unwrap()))
                .unwrap();
            Self::bind(actor, owner)
        }
        fn reopen(store: &cdk_rsx_store::Store, owner: Principal) -> Self {
            Self::bind(store.open(&KEY).unwrap(), owner)
        }
        fn bind(actor: cdk_rsx_store::Actor<memory::Memory>, owner: Principal) -> Self {
            let service = actor
                .read(|cx, root| Ok(Admissions::bind(cx, root, owner).unwrap()))
                .unwrap();
            Self { actor, service }
        }
        fn queued(&self) -> u64 {
            self.actor
                .read(|cx, _| Ok(self.service.view(cx).queued().unwrap()))
                .unwrap()
        }
        fn enqueue(
            &self,
            caller: Principal,
            workflow: Workflow,
            args: Input,
            at: u64,
        ) -> Outcome<u64> {
            self.actor
                .with(|cx, _| Ok(self.service.view(cx).enqueue(caller, workflow, args, at)))?
        }
        fn process_one(
            &self,
            now: u64,
            start: impl FnOnce(Workflow, Seed, u64) -> Outcome<u64>,
        ) -> Result<Option<bool>> {
            self.actor
                .with(|cx, _| Ok(self.service.view(cx).process_one(now, start)))?
        }
        fn status(&self, caller: Principal, id: u64) -> Result<Option<api::RequestStatus>> {
            self.actor
                .read(|cx, _| Ok(self.service.view(cx).status(caller, id)))?
        }
    }
    fn args(job: u64) -> Input {
        Input {
            run: Some(1),
            job: Some(job),
            left: Principal::anonymous(),
            right: Principal::anonymous(),
            child: Principal::anonymous(),
            units: Some(1),
            delay_millis: Some(17),
        }
    }
    #[test]
    fn delayed_admission_reopen_preserves_fifo_receipt_and_starts_clocks_at_admission() {
        let store = cdk_rsx_store::Store::default();
        let owner = Principal::anonymous();
        let admissions = Harness::install(&store, owner);
        assert_eq!(
            admissions
                .enqueue(owner, Workflow::Local, args(2), 7)
                .unwrap(),
            Ok(1)
        );
        assert_eq!(
            admissions
                .enqueue(owner, Workflow::Relay, args(3), 8)
                .unwrap(),
            Ok(2)
        );
        drop(admissions);
        let admissions = Harness::reopen(&store, owner);
        assert_eq!(admissions.queued(), 2);
        let now = 25 * 60 * 60 * 1_000_000_000;
        assert_eq!(
            admissions
                .process_one(now, |kind, seed, at| {
                    assert_eq!(kind, Workflow::Local);
                    assert_eq!(seed.job, 2);
                    assert_eq!(seed.created_at, now);
                    assert_eq!(seed.wake_at, now + 17_000_000);
                    assert_eq!(seed.expires_at, now + 23 * 60 * 60 * 1_000_000_000);
                    assert_eq!(at, now);
                    Ok(Ok(71))
                })
                .unwrap(),
            Some(true)
        );
        assert!(matches!(
            admissions.status(owner, 1).unwrap(),
            Some(api::RequestStatus::Started { received_at: 7, .. })
        ));
        admissions
            .process_one(now, |kind, seed, _| {
                assert_eq!(kind, Workflow::Relay);
                assert_eq!(seed.job, 3);
                Ok(Err(Problem::Busy))
            })
            .unwrap();
        assert_eq!(admissions.queued(), 0);
        assert!(matches!(
            admissions.status(owner, 2).unwrap(),
            Some(api::RequestStatus::Rejected(Problem::Busy))
        ));
    }
    #[test]
    fn bounds_overflow_and_pending_capacity_reject_before_effects() {
        let owner = Principal::anonymous();
        let store = cdk_rsx_store::Store::default();
        let admissions = Harness::install(&store, owner);
        let mut bad = args(0);
        bad.delay_millis = Some(60_001);
        assert_eq!(
            admissions.enqueue(owner, Workflow::Local, bad, 0).unwrap(),
            Err(Problem::Busy)
        );
        for _ in 0..MAX_PENDING {
            assert!(
                admissions
                    .enqueue(owner, Workflow::Local, args(1), 0)
                    .unwrap()
                    .is_ok()
            );
        }
        assert_eq!(
            admissions
                .enqueue(owner, Workflow::Local, args(1), 0)
                .unwrap(),
            Err(Problem::Busy)
        );
        assert_eq!(
            admissions
                .process_one(u64::MAX, |_, _, _| panic!(
                    "overflow must reject before effect"
                ))
                .unwrap(),
            Some(false)
        );
        assert!(
            admissions
                .enqueue(owner, Workflow::Local, args(1), 0)
                .unwrap()
                .is_ok()
        );
    }

    #[test]
    fn wire_normalization_keeps_overflow_and_owner_rejection_inside_admission() {
        use cdk_rsx::wire::{Nat, evolve::Fixed};
        let owner = Principal::anonymous();
        let store = cdk_rsx_store::Store::default();
        let admissions = Harness::install(&store, owner);
        for field in 0..4 {
            let mut input = api::Start {
                run: 1u64.into(),
                job: 2u64.into(),
                left: Fixed(owner),
                right: Fixed(owner),
                child: Fixed(owner),
                units: 3u64.into(),
                delay_millis: 4u64.into(),
            };
            let overflow = Nat::from_le_bytes(vec![255; 9]).unwrap();
            match field {
                0 => input.run = overflow,
                1 => input.job = overflow,
                2 => input.units = overflow,
                3 => input.delay_millis = overflow,
                _ => unreachable!(),
            }
            assert_eq!(
                admissions
                    .enqueue(owner, Workflow::Local, input.into(), 0)
                    .unwrap(),
                Err(Problem::Busy)
            );
            assert_eq!(admissions.queued(), 0);
            assert_eq!(admissions.status(owner, 1).unwrap(), None);
        }
        let foreign = Principal::from_slice(&[1]);
        assert_eq!(
            admissions
                .enqueue(foreign, Workflow::Local, args(1), 0)
                .unwrap(),
            Err(Problem::Busy)
        );
        assert_eq!(admissions.queued(), 0);
        let mut largest = args(1);
        largest.units = Some(u64::MAX);
        assert_eq!(
            admissions
                .enqueue(owner, Workflow::Local, largest, 0)
                .unwrap(),
            Ok(1)
        );
        admissions
            .process_one(1, |_, seed, _| {
                assert_eq!(seed.units, u64::MAX);
                Ok(Ok(1))
            })
            .unwrap();
    }

    #[cfg(feature = "tripwire-workload")]
    #[test]
    fn tripwire_overflow_is_validated_then_rejected_without_a_receipt() {
        use crate::ingress::{StartPacket, StartPacketArgs, request};
        use cdk_rsx_reactor::tripwire_codec::principal;
        let owner = Principal::anonymous();
        let store = cdk_rsx_store::Store::default();
        let admissions = Harness::install(&store, owner);
        for field in 0..4 {
            let mut magnitudes = [&[1][..], &[2][..], &[3][..], &[4][..]];
            magnitudes[field] = &[255; 9];
            let args = StartPacketArgs {
                workflow: 0,
                run: magnitudes[0],
                job: magnitudes[1],
                left: principal(owner),
                right: principal(owner),
                child: principal(owner),
                units: magnitudes[2],
                delay_millis: magnitudes[3],
            }
            .encode()
            .unwrap();
            let (kind, input) = StartPacket::with_slice(&args, 2097152, request)
                .unwrap()
                .unwrap();
            assert_eq!(
                admissions.enqueue(owner, kind, input, 0).unwrap(),
                Err(Problem::Busy)
            );
            assert_eq!(admissions.queued(), 0);
            assert_eq!(admissions.status(owner, 1).unwrap(), None);
        }
        assert_eq!(
            admissions
                .enqueue(owner, Workflow::Local, args(1), 0)
                .unwrap(),
            Ok(1)
        );
    }
}
