//! One shared admission/accounting runtime; Reactor owns fair turns and timers.
use crate::{EventKind, RuntimeSettings, state::CallIdentity};
use hrrt_common::{Error, Result};
use hrrt_reactor::{
    scheduler::{Lease, Permit, Readiness, Scheduler, Step, WorkDriver},
    wire::{Priority, WorkPriority},
};
use std::{any::Any, cell::RefCell, collections::BTreeMap, rc::Rc};

/// Process-local transport binding, registered with the workflow driver. The
/// wake contains only a weak Driver reference; no engine or memory loan is held.
pub(crate) struct Coordinated<E> {
    pub reactor: Rc<hrrt_reactor::Reactor>,
    pub wake: crate::driver::Wake,
    pub send_error: fn(hrrt_reactor::wire::SendError) -> E,
}

pub struct Runtime {
    settings: RuntimeSettings,
    counts: RefCell<Stats>,
    scheduler: Scheduler,
    permits: RefCell<BTreeMap<CallIdentity, Permit>>,
    leases: RefCell<BTreeMap<u64, Lease<WorkPriority>>>,
    metrics: RefCell<WorkflowMetrics>,
    tracing: RefCell<BTreeMap<u64, bool>>,
    coordinated: RefCell<BTreeMap<u64, (Rc<dyn Any>, crate::driver::Wake)>>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, cdk_rsx::WireType, serde::Serialize)]
pub struct WorkflowMetrics {
    pub entered: u64,
    pub completed: u64,
    pub failed: u64,
    pub attempts: u64,
    pub admitted: u64,
    pub succeeded: u64,
    pub failed_executions: u64,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub pending: u32,
    pub logical_calls: u32,
    pub physical_calls: u32,
}
impl Runtime {
    pub(crate) fn unbind_coordinated(&self, namespace: u64, wake: &crate::driver::Wake) {
        let mut bindings = self.coordinated.borrow_mut();
        if bindings
            .get(&namespace)
            .is_some_and(|(_, current)| Rc::ptr_eq(current, wake))
        {
            bindings.remove(&namespace);
        }
    }
    pub fn new(settings: RuntimeSettings, scheduler: Scheduler) -> Result<Rc<Self>> {
        if settings.max_pending == 0 || settings.max_concurrent == 0 || settings.max_physical == 0 {
            return Err(Error::InvalidInput("invalid shared Takt runtime limits"));
        }
        Ok(Rc::new(Self {
            settings,
            counts: RefCell::new(Stats::default()),
            scheduler,
            permits: RefCell::new(BTreeMap::new()),
            leases: RefCell::new(BTreeMap::new()),
            metrics: RefCell::new(WorkflowMetrics::default()),
            tracing: RefCell::new(BTreeMap::new()),
            coordinated: RefCell::new(BTreeMap::new()),
        }))
    }
    pub(crate) fn bind_coordinated<E: 'static>(
        &self,
        namespace: u64,
        binding: Coordinated<E>,
    ) -> Result<()> {
        let mut bindings = self.coordinated.borrow_mut();
        if bindings.contains_key(&namespace) {
            return Err(Error::AlreadyExists);
        }
        let wake = binding.wake.clone();
        bindings.insert(namespace, (Rc::new(binding), wake));
        Ok(())
    }
    pub(crate) fn coordinated<E: 'static>(
        &self,
        namespace: u64,
    ) -> Result<Option<Rc<Coordinated<E>>>> {
        self.coordinated
            .borrow()
            .get(&namespace)
            .map(|(binding, _)| binding.clone())
            .map(|binding| {
                binding
                    .downcast::<Coordinated<E>>()
                    .map_err(|_| Error::Corrupt("workflow transport error type"))
            })
            .transpose()
    }
    pub(crate) fn configure_tracing(&self, namespace: u64, enabled: bool) {
        self.tracing.borrow_mut().insert(namespace, enabled);
    }
    pub(crate) fn trace_capacity(&self, namespace: u64, configured: u32) -> u32 {
        match self.tracing.borrow().get(&namespace) {
            Some(false) => 0,
            Some(true) if configured == 0 => 128,
            _ => configured,
        }
    }
    pub(crate) fn changed(&self, namespace: u64) {
        let lease = self.leases.borrow().get(&namespace).cloned();
        if let Some(lease) = lease {
            lease.changed();
        }
    }
    fn changed_all(&self) {
        let leases = self.leases.borrow().values().cloned().collect::<Vec<_>>();
        for lease in leases {
            lease.changed();
        }
    }
    pub fn scheduler(&self) -> &Scheduler {
        &self.scheduler
    }
    pub fn workflow_metrics(&self) -> WorkflowMetrics {
        *self.metrics.borrow()
    }
    pub fn stats(&self) -> Result<Stats> {
        Ok(*self.counts.borrow())
    }
    pub(crate) fn record(&self, event: EventKind) {
        let mut m = self.metrics.borrow_mut();
        match event {
            EventKind::Entered => m.entered += 1,
            EventKind::Completed => m.completed += 1,
            EventKind::Failed => m.failed += 1,
            EventKind::AttemptStarted => m.attempts += 1,
            _ => {}
        }
    }
    pub(crate) fn can_admit(&self) -> bool {
        self.counts.borrow().pending < self.settings.max_pending
    }
    pub(crate) fn can_start(&self, native: bool) -> bool {
        let c = *self.counts.borrow();
        c.logical_calls < self.settings.max_concurrent
            && (!native
                || (c.physical_calls < self.settings.max_physical
                    && self.scheduler.can_acquire(Priority::Interactive, 2)))
    }
    pub(crate) fn admitted(&self) {
        self.metrics.borrow_mut().admitted += 1;
        self.counts.borrow_mut().pending += 1;
    }
    pub(crate) fn finished(&self, success: bool) {
        let mut m = self.metrics.borrow_mut();
        if success {
            m.succeeded += 1;
        } else {
            m.failed_executions += 1;
        }
        drop(m);
        let mut c = self.counts.borrow_mut();
        c.pending = c
            .pending
            .checked_sub(1)
            .expect("balanced workflow admission");
    }
    pub(crate) fn started(&self, native: bool, identity: CallIdentity) {
        if native {
            let permit = self
                .scheduler
                .acquire(Priority::Interactive, 2)
                .expect("shared callback capacity checked");
            self.permits.borrow_mut().insert(identity, permit);
        }
        let mut c = self.counts.borrow_mut();
        c.logical_calls += 1;
        if native {
            c.physical_calls += 1;
        }
    }
    pub(crate) fn replied(&self) {
        let mut c = self.counts.borrow_mut();
        c.logical_calls = c
            .logical_calls
            .checked_sub(1)
            .expect("balanced logical call");
        drop(c);
        self.changed_all();
    }
    pub(crate) fn released(&self, identity: CallIdentity) {
        let permit = self.permits.borrow_mut().remove(&identity);
        drop(permit);
        let mut c = self.counts.borrow_mut();
        c.physical_calls = c
            .physical_calls
            .checked_sub(1)
            .expect("balanced physical call");
        drop(c);
        self.changed_all();
    }
    pub fn register(
        &self,
        namespace: u64,
        ready: impl Fn(u64) -> Readiness<WorkPriority> + 'static,
        step: impl Fn(u64) -> Result<Step<WorkPriority>> + 'static,
    ) -> Result<Lease<WorkPriority>> {
        if self.leases.borrow().contains_key(&namespace) {
            return Err(Error::AlreadyExists);
        }
        let lease = self
            .scheduler
            .register_work(Rc::new(WorkflowDriver { ready, step }), true);
        self.leases.borrow_mut().insert(namespace, lease.clone());
        Ok(lease)
    }
}
struct WorkflowDriver<R, S> {
    ready: R,
    step: S,
}
impl<R: Fn(u64) -> Readiness<WorkPriority>, S: Fn(u64) -> Result<Step<WorkPriority>>> WorkDriver
    for WorkflowDriver<R, S>
{
    fn readiness(&self, now: u64) -> Readiness<WorkPriority> {
        (self.ready)(now)
    }
    fn step(&self, _: WorkPriority, now: u64) -> Result<Step<WorkPriority>> {
        (self.step)(now)
    }
}
#[cfg(target_family = "wasm")]
pub(crate) fn instructions() -> u64 {
    cdk_rsx::api::performance_counter(0)
}
#[cfg(not(target_family = "wasm"))]
pub(crate) fn instructions() -> u64 {
    0
}
