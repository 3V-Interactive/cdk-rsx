//! One shared Hylix admission/accounting runtime; Reactor owns turns/timers.
use crate::{EventKind, RuntimeSettings, memory::current as Mem, state::CallIdentity};
pub use Mem::{RuntimeStats as Stats, WorkflowMetrics};
use cdk_rsx_common::hylix::ReadOptionExt as _;
use cdk_rsx_common::{Error, Result};
use cdk_rsx_reactor::{
    scheduler::{Lease, Permit, Readiness, Scheduler, Step, WorkDriver},
    wire::{Priority, WorkPriority},
};
use cdk_rsx_store::{
    Access, ModuleRef, ReadScope, Scope,
    hylix::binding::{Memory, MemoryView},
};
use std::{any::Any, cell::RefCell, collections::BTreeMap, ops::Deref, rc::Rc};

/// Process-local transport binding, registered with the workflow driver. The
/// wake contains only a weak Driver reference; no engine or memory loan is held.
pub(crate) struct Coordinated<E> {
    pub reactor: Rc<cdk_rsx_reactor::Reactor>,
    pub wake: crate::driver::Wake,
    pub send_error: fn(cdk_rsx_reactor::wire::SendError) -> E,
}

pub struct Runtime {
    settings: RuntimeSettings,
    memory: Memory<Mem::RuntimeMemory>,
    scheduler: Scheduler,
    permits: RefCell<BTreeMap<CallIdentity, Permit>>,
    leases: RefCell<BTreeMap<u64, Lease<WorkPriority>>>,
    coordinated: RefCell<BTreeMap<u64, (Rc<dyn Any>, crate::driver::Wake)>>,
}
pub struct RuntimeView<'a, A: Access> {
    runtime: &'a Runtime,
    memory: MemoryView<'a, A, Mem::RuntimeMemory>,
}
impl<A: Access> Deref for RuntimeView<'_, A> {
    type Target = Runtime;
    fn deref(&self) -> &Runtime {
        self.runtime
    }
}
impl Runtime {
    pub fn bind(
        reference: ModuleRef<Mem::RuntimeMemory>,
        settings: RuntimeSettings,
        scheduler: Scheduler,
    ) -> Result<Rc<Self>> {
        if settings.max_pending == 0 || settings.max_concurrent == 0 || settings.max_physical == 0 {
            return Err(Error::InvalidInput("invalid shared Takt runtime limits"));
        }
        Ok(Rc::new(Self {
            settings,
            memory: Mem::RuntimeMemory::bind(reference),
            scheduler,
            permits: RefCell::new(BTreeMap::new()),
            leases: RefCell::new(BTreeMap::new()),
            coordinated: RefCell::new(BTreeMap::new()),
        }))
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> RuntimeView<'a, A> {
        RuntimeView {
            runtime: self,
            memory: self.memory.view(access),
        }
    }
    pub(crate) fn unbind_coordinated(&self, namespace: u64, wake: &crate::driver::Wake) {
        let mut bindings = self.coordinated.borrow_mut();
        if bindings
            .get(&namespace)
            .is_some_and(|(_, current)| Rc::ptr_eq(current, wake))
        {
            bindings.remove(&namespace);
        }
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
    pub fn register(
        &self,
        namespace: u64,
        ready: impl Fn(&ReadScope<'_>, u64) -> Readiness<WorkPriority> + 'static,
        step: impl Fn(&Scope<'_>, u64) -> Result<Step<WorkPriority>> + 'static,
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
impl<A: Access> RuntimeView<'_, A> {
    pub fn workflow_metrics(&self) -> Result<WorkflowMetrics> {
        Ok(*self
            .memory
            .field(Mem::RuntimeState::FIELDS.metrics)
            .read()?)
    }
    pub fn stats(&self) -> Result<Stats> {
        Ok(*self.memory.field(Mem::RuntimeState::FIELDS.counts).read()?)
    }
    pub(crate) fn trace_capacity(&self, namespace: u64, configured: u32) -> Result<u32> {
        Ok(
            match self
                .memory
                .field(Mem::RuntimeState::FIELDS.tracing)
                .read()?
                .get(&namespace)
                .copied()
            {
                Some(false) => 0,
                Some(true) if configured == 0 => 128,
                _ => configured,
            },
        )
    }
    pub(crate) fn can_admit(&self) -> Result<bool> {
        Ok(*self
            .memory
            .field(Mem::RuntimeState::FIELDS.counts)
            .field(Stats::FIELDS.pending)
            .read()?
            < self.settings.max_pending)
    }
    pub(crate) fn can_start(&self, native: bool) -> Result<bool> {
        let c = self.stats()?;
        Ok(c.logical_calls < self.settings.max_concurrent
            && (!native
                || (c.physical_calls < self.settings.max_physical
                    && self.scheduler.can_acquire(Priority::Interactive, 2))))
    }
}
impl RuntimeView<'_, Scope<'_>> {
    pub fn shutdown(&self) -> Result<()> {
        let counts = self.stats()?;
        if counts.pending != 0
            || counts.logical_calls != 0
            || counts.physical_calls != 0
            || !self.permits.borrow().is_empty()
        {
            return Err(Error::InvalidInput(
                "Takt shutdown requires drained physical and logical work",
            ));
        }
        let leases = std::mem::take(&mut *self.leases.borrow_mut());
        let bindings = std::mem::take(&mut *self.coordinated.borrow_mut());
        drop((leases, bindings));
        Ok(())
    }
    pub(crate) fn configure_tracing(&self, namespace: u64, enabled: bool) -> Result<()> {
        self.memory
            .field(Mem::RuntimeState::FIELDS.tracing)
            .write()?
            .insert(namespace, enabled);

        Ok(())
    }
    pub(crate) fn record(&self, event: EventKind) -> Result<()> {
        let field = match event {
            EventKind::Entered => WorkflowMetrics::FIELDS.entered,
            EventKind::Completed => WorkflowMetrics::FIELDS.completed,
            EventKind::Failed => WorkflowMetrics::FIELDS.failed,
            EventKind::AttemptStarted => WorkflowMetrics::FIELDS.attempts,
            _ => return Ok(()),
        };
        *self
            .memory
            .field(Mem::RuntimeState::FIELDS.metrics)
            .field(field)
            .write()? += 1;
        Ok(())
    }
    pub(crate) fn admitted(&self) -> Result<()> {
        *self
            .memory
            .field(Mem::RuntimeState::FIELDS.metrics)
            .field(WorkflowMetrics::FIELDS.admitted)
            .write()? += 1;
        *self
            .memory
            .field(Mem::RuntimeState::FIELDS.counts)
            .field(Stats::FIELDS.pending)
            .write()? += 1;
        Ok(())
    }
    pub(crate) fn finished(&self, success: bool) -> Result<()> {
        let metric = if success {
            WorkflowMetrics::FIELDS.succeeded
        } else {
            WorkflowMetrics::FIELDS.failed_executions
        };
        *self
            .memory
            .field(Mem::RuntimeState::FIELDS.metrics)
            .field(metric)
            .write()? += 1;
        let mut pending = self
            .memory
            .field(Mem::RuntimeState::FIELDS.counts)
            .field(Stats::FIELDS.pending)
            .write()?;
        *pending = pending.checked_sub(1).expect("balanced workflow admission");
        Ok(())
    }
    pub(crate) fn started(&self, native: bool, identity: CallIdentity) -> Result<()> {
        if native {
            let permit = self
                .scheduler
                .acquire(Priority::Interactive, 2)
                .expect("shared callback capacity checked");
            self.permits.borrow_mut().insert(identity, permit);
        }
        let mut counts = self
            .memory
            .field(Mem::RuntimeState::FIELDS.counts)
            .write()?;
        counts.logical_calls += 1;
        if native {
            counts.physical_calls += 1;
        }

        Ok(())
    }
    pub(crate) fn replied(&self) -> Result<()> {
        {
            let mut logical = self
                .memory
                .field(Mem::RuntimeState::FIELDS.counts)
                .field(Stats::FIELDS.logical_calls)
                .write()?;
            *logical = logical.checked_sub(1).expect("balanced logical call");
        }
        self.changed_all();

        Ok(())
    }
    pub(crate) fn released(&self, identity: CallIdentity) -> Result<()> {
        let permit = self.permits.borrow_mut().remove(&identity);
        drop(permit);
        {
            let mut physical = self
                .memory
                .field(Mem::RuntimeState::FIELDS.counts)
                .field(Stats::FIELDS.physical_calls)
                .write()?;
            *physical = physical.checked_sub(1).expect("balanced physical call");
        }
        self.changed_all();

        Ok(())
    }
}
struct WorkflowDriver<R, S> {
    ready: R,
    step: S,
}
impl<
    R: Fn(&ReadScope<'_>, u64) -> Readiness<WorkPriority>,
    S: Fn(&Scope<'_>, u64) -> Result<Step<WorkPriority>>,
> WorkDriver for WorkflowDriver<R, S>
{
    fn readiness(&self, scope: &ReadScope<'_>, now: u64) -> Readiness<WorkPriority> {
        (self.ready)(scope, now)
    }
    fn step(&self, scope: &Scope<'_>, _: WorkPriority, now: u64) -> Result<Step<WorkPriority>> {
        (self.step)(scope, now)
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
