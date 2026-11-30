//! One shared Nyxus admission/accounting runtime; Reactor owns turns/timers.
use crate::{Error, Result};
use crate::{EventKind, RuntimeSettings, memory::current as Mem, state::CallIdentity};
use crate::driver::{PendingReply, ReplyUpgrade};
pub use Mem::{RuntimeStats as Stats, WorkflowMetrics};
use cdk_rsx_reactor::{
    QueuedReply, Reactor,
    scheduler::{Lease, Permit, Readiness, Scheduler, Step, WorkDriver},
    wire::{Priority, WorkPriority},
};
use cdk_rsx_store::{
    Access, ModuleRef, ReadScope, Scope,
    binding::{Memory, MemoryView},
};
use std::{any::Any, cell::RefCell, collections::BTreeMap, ops::Deref, rc::Rc};

/// Process-local transport binding, registered with the workflow driver. The
/// wake contains only a weak Driver reference; no engine or memory loan is held.
pub(crate) struct Coordinated<E> {
    pub reactor: Rc<cdk_rsx_reactor::Reactor>,
    pub wake: crate::driver::Wake,
    pub send_error: fn(cdk_rsx_reactor::wire::SendError) -> E,
}

struct Registration {
    lease: Lease<WorkPriority>,
    local_upgrade: Box<dyn Fn(&ReadScope<'_>, Option<ReplyUpgrade<'_>>) -> Result<u32>>,
}

pub struct Runtime {
    settings: RuntimeSettings,
    memory: Memory<Mem::RuntimeMemory>,
    scheduler: Scheduler,
    permits: RefCell<BTreeMap<CallIdentity, Permit>>,
    leases: RefCell<BTreeMap<u64, Registration>>,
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
#[cdk_rsx::service_view(view = RuntimeView<'a, A>)]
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
        let lease = self
            .leases
            .borrow()
            .get(&namespace)
            .map(|entry| entry.lease.clone());
        if let Some(lease) = lease {
            lease.changed();
        }
    }
    fn changed_all(&self) {
        let leases = self
            .leases
            .borrow()
            .values()
            .map(|entry| entry.lease.clone())
            .collect::<Vec<_>>();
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
        local_upgrade: impl Fn(&ReadScope<'_>) -> Result<u32> + 'static,
    ) -> Result<Lease<WorkPriority>> {
        self.register_driver(namespace, ready, step, move |scope, _| local_upgrade(scope))
    }
    pub(crate) fn register_driver(
        &self,
        namespace: u64,
        ready: impl Fn(&ReadScope<'_>, u64) -> Readiness<WorkPriority> + 'static,
        step: impl Fn(&Scope<'_>, u64) -> Result<Step<WorkPriority>> + 'static,
        local_upgrade: impl Fn(&ReadScope<'_>, Option<ReplyUpgrade<'_>>) -> Result<u32> + 'static,
    ) -> Result<Lease<WorkPriority>> {
        if self.leases.borrow().contains_key(&namespace) {
            return Err(Error::AlreadyExists);
        }
        let lease = self
            .scheduler
            .register_work(Rc::new(WorkflowDriver { ready, step }), true);
        self.leases.borrow_mut().insert(
            namespace,
            Registration {
                lease: lease.clone(),
                local_upgrade: Box::new(local_upgrade),
            },
        );
        Ok(lease)
    }

    /// Opt-in upgrade-boundary validation for unchanged definitions, including
    /// eligible pending dispatch and known replies. Every registered driver
    /// checks its saved nodes and addressed transport in this cold scan.
    /// The composing root must still run the SDK callback/executor gate and
    /// every other owner's ordinary physical/addressed shutdown checks.
    pub fn check_local_upgrade(&self, scope: &ReadScope<'_>) -> Result<()> {
        self.check_pending_upgrade(scope, None)
    }

    fn check_pending_upgrade(
        &self,
        scope: &ReadScope<'_>,
        mut upgrade: Option<ReplyUpgrade<'_>>,
    ) -> Result<()> {
        let counts = self.view(scope).stats()?;
        let scheduler = self.scheduler.stats();
        if (upgrade.is_none() && counts.logical_calls != 0)
            || counts.physical_calls != 0
            || !self.permits.borrow().is_empty()
            || scheduler.callback_units != 0
            || scheduler.permits != 0
        {
            return Err(Error::InvalidInput(
                "local-work KEEP requires physical and call drain",
            ));
        }
        let mut pending = 0u32;
        for registration in self.leases.borrow().values() {
            let next = upgrade.as_mut().map(|(reactor, replies)| (*reactor, &mut **replies));
            pending = pending
                .checked_add((registration.local_upgrade)(scope, next)?)
                .ok_or(Error::Overflow)?;
        }
        if pending != counts.pending {
            return Err(Error::InvalidInput(
                "local-work KEEP has unbound pending workflows",
            ));
        }
        if upgrade.is_some_and(|(_, replies)| replies.len() != counts.logical_calls as usize) {
            return Err(Error::Corrupt("queued-reply runtime accounting"));
        }
        Ok(())
    }

    /// Detach transient drivers while preserving validated workflow queues and
    /// absolute deadlines. Rebind/validate the same definitions before arming
    /// the new controller. This does not replace full-drain `shutdown`.
    pub fn suspend_local_work(&self, scope: &Scope<'_>) -> Result<()> {
        self.check_local_upgrade(&scope.read_only())?;
        self.clear_bindings();
        Ok(())
    }

    fn queued_reply_targets(&self, scope: &ReadScope<'_>, reactor: &Reactor) -> Result<Vec<PendingReply>> {
        let mut replies = Vec::new();
        self.check_pending_upgrade(scope, Some((reactor, &mut replies)))?;
        Ok(replies)
    }

    fn queued_reply_owners(&self, scope: &ReadScope<'_>, reactor: &Reactor) -> Result<Vec<QueuedReply>> {
        Ok(self.queued_reply_targets(scope, reactor)?.into_iter().map(|(_, reply)| reply).collect())
    }

    /// Opt into KEEP with first-attempt addressed replies accepted by the one
    /// shared Reactor inbox. The SDK root and other owners must still admit KEEP.
    pub fn check_queued_reply_upgrade(&self, scope: &ReadScope<'_>, reactor: &Reactor) -> Result<()> {
        let replies = self.queued_reply_owners(scope, reactor)?;
        if !replies.is_empty() && !cdk_rsx::dispatch::is_paused() {
            return Err(Error::InvalidInput("queued-reply KEEP requires paused dispatch"));
        }
        reactor.view(scope).check_queued_reply_upgrade(&replies)
    }

    /// Detach both the Reactor IC controller and Takt driver bindings after rechecking
    /// the queued-reply boundary. The retained inbox, call IDs and deadlines stay put.
    pub fn suspend_queued_reply_work(&self, reactor: &Reactor) -> Result<()> {
        cdk_rsx_reactor::ic::shutdown_for_queued_reply_upgrade(reactor, |scope| {
            self.queued_reply_owners(scope, reactor)
        })?;
        self.clear_bindings();
        Ok(())
    }

    /// Recreate process-local watches after attaching all the original workflow
    /// definitions. Call this before starting the new Reactor IC controller.
    pub fn restore_queued_reply_work(&self, scope: &Scope<'_>, reactor: &Reactor) -> Result<()> {
        let targets = self.queued_reply_targets(&scope.read_only(), reactor)?;
        let bindings = self.coordinated.borrow();
        let mut replies = Vec::with_capacity(targets.len());
        for (target, reply) in targets {
            let (_, wake) = bindings
                .get(&target.key.namespace)
                .ok_or(Error::Corrupt("queued-reply workflow watch has no driver"))?;
            replies.push((reply, crate::driver::reactor_wake(wake.clone(), target.key, target.attempt)));
        }
        reactor.view(scope).restore_queued_reply_watches(replies)
    }

    fn clear_bindings(&self) {
        let leases = std::mem::take(&mut *self.leases.borrow_mut());
        let bindings = std::mem::take(&mut *self.coordinated.borrow_mut());
        drop((leases, bindings));
    }
}
impl<A: Access> RuntimeView<'_, A> {
    fn read(&self) -> Result<cdk_rsx_store::Data<'_, Mem::RuntimeState>> {
        Ok(self.memory.read()?)
    }
    pub fn workflow_metrics(&self) -> Result<WorkflowMetrics> {
        Ok(self.read()?.metrics)
    }
    pub fn stats(&self) -> Result<Stats> {
        Ok(self.read()?.counts)
    }
    pub(crate) fn trace_capacity(&self, namespace: u64, configured: u32) -> Result<u32> {
        Ok(match self.read()?.tracing.get(&namespace) {
            Some(false) => 0,
            Some(true) if configured == 0 => 128,
            _ => configured,
        })
    }
    pub(crate) fn can_admit(&self) -> Result<bool> {
        Ok(self.read()?.counts.pending < self.settings.max_pending)
    }
    pub(crate) fn can_start(&self, native: bool) -> Result<bool> {
        let c = self.read()?.counts;
        Ok(c.logical_calls < self.settings.max_concurrent
            && if native {
                c.physical_calls < self.settings.max_physical
                    && self.scheduler.can_acquire(Priority::Interactive, 2)
            } else {
                !cdk_rsx::dispatch::is_paused()
            })
    }
}
impl RuntimeView<'_, Scope<'_>> {
    fn write(&self) -> Result<cdk_rsx_store::DataMut<'_, Mem::RuntimeState>> {
        Ok(self.memory.write()?)
    }
    pub fn shutdown(&self) -> Result<()> {
        let counts = self.read()?.counts;
        if counts.pending != 0
            || counts.logical_calls != 0
            || counts.physical_calls != 0
            || !self.permits.borrow().is_empty()
        {
            return Err(Error::InvalidInput(
                "Takt shutdown requires drained physical and logical work",
            ));
        }
        self.runtime.clear_bindings();
        Ok(())
    }
    pub(crate) fn configure_tracing(&self, namespace: u64, enabled: bool) -> Result<()> {
        self.write()?.tracing.insert(namespace, enabled);

        Ok(())
    }
    pub(crate) fn record(&self, event: EventKind) -> Result<()> {
        let mut state = match event {
            EventKind::Entered
            | EventKind::Completed
            | EventKind::Failed
            | EventKind::AttemptStarted => self.write()?,
            _ => return Ok(()),
        };
        let m = &mut state.metrics;
        match event {
            EventKind::Entered => m.entered += 1,
            EventKind::Completed => m.completed += 1,
            EventKind::Failed => m.failed += 1,
            EventKind::AttemptStarted => m.attempts += 1,
            _ => {}
        }

        Ok(())
    }
    pub(crate) fn admitted(&self) -> Result<()> {
        let mut state = self.write()?;
        state.metrics.admitted += 1;
        state.counts.pending += 1;

        Ok(())
    }
    pub(crate) fn finished(&self, success: bool) -> Result<()> {
        let mut state = self.write()?;
        if success {
            state.metrics.succeeded += 1;
        } else {
            state.metrics.failed_executions += 1;
        }
        state.counts.pending = state
            .counts
            .pending
            .checked_sub(1)
            .expect("balanced workflow admission");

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
        let mut state = self.write()?;
        state.counts.logical_calls += 1;
        if native {
            state.counts.physical_calls += 1;
        }

        Ok(())
    }
    pub(crate) fn replied(&self) -> Result<()> {
        {
            let mut state = self.write()?;
            state.counts.logical_calls = state
                .counts
                .logical_calls
                .checked_sub(1)
                .expect("balanced logical call");
        }
        self.changed_all();

        Ok(())
    }
    pub(crate) fn released(&self, identity: CallIdentity) -> Result<()> {
        let permit = self.permits.borrow_mut().remove(&identity);
        drop(permit);
        {
            let mut state = self.write()?;
            state.counts.physical_calls = state
                .counts
                .physical_calls
                .checked_sub(1)
                .expect("balanced physical call");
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
