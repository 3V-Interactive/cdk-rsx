//! Explicit opt-in lifecycle. Validate after binding and before timer arming.
use crate::{probe::Probe, root};
use cdk_rsx::transient::{Reclaimable, ReclaimableKey, TransientRoot};
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Actor, ReadScope, Scope, Store};
use std::rc::Rc;
pub struct App {
    pub actor: Actor<root::memory::current::Memory>,
    pub store: Store,
    pub probe: Rc<Probe>,
    pub reactor_runtime: Rc<cdk_rsx_reactor::Runtime>,
    pub reactor: Rc<cdk_rsx_reactor::Reactor>,
    pub takt_runtime: Rc<cdk_rsx_takt::Runtime>,
    pub engine: Rc<cdk_rsx_takt::Engine<crate::flow::Progress, u32>>,
    pub workflow_driver: std::cell::Cell<Option<cdk_rsx_reactor::scheduler::DriverId>>,
}
impl App {
    pub fn with<R>(&self, f: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
        self.store.with(|scope| Ok(f(scope)))?
    }
    pub fn read<R>(&self, f: impl for<'s> FnOnce(&ReadScope<'s>) -> Result<R>) -> Result<R> {
        self.store.read(|scope| Ok(f(scope)))?
    }
    pub fn check_reactor(&self) -> Result<()> {
        self.read(|scope| self.reactor.view(scope).assert_drained())
    }
    pub fn check_local(&self) -> Result<()> {
        self.check_reactor()?;
        self.read(|scope| self.takt_runtime.check_local_upgrade(scope))
    }
    pub fn bind_driver(&self) -> Result<()> {
        if cfg!(feature = "revision2") {
            self.reactor_runtime
                .scheduler
                .register_work(Rc::new(Inert), false);
        }
        let lease = cdk_rsx_takt::driver::attach(
            self.store.clone(),
            self.engine.clone(),
            crate::flow::Factory {
                probe: self.probe.clone(),
            },
            self.reactor.clone(),
            |_| 99,
        )?;
        self.workflow_driver.set(Some(lease.id()));
        if !cfg!(feature = "revision2") {
            self.reactor_runtime
                .scheduler
                .register_work(Rc::new(Inert), false);
        }
        self.check_local()
    }
    pub fn detach(&self) -> Result<()> {
        self.with(|scope| self.takt_runtime.suspend_local_work(scope))?;
        self.reactor_runtime.shutdown()?;
        self.reactor_runtime.scheduler.shutdown()
    }
}
struct Inert;
impl cdk_rsx_reactor::scheduler::WorkDriver for Inert {
    fn readiness(
        &self,
        _: &ReadScope<'_>,
        _: u64,
    ) -> cdk_rsx_reactor::scheduler::Readiness<cdk_rsx_reactor::WorkPriority> {
        Default::default()
    }
    fn step(
        &self,
        _: &Scope<'_>,
        _: cdk_rsx_reactor::WorkPriority,
        _: u64,
    ) -> Result<cdk_rsx_reactor::scheduler::Step<cdk_rsx_reactor::WorkPriority>> {
        unreachable!("inert driver is never ready")
    }
}
thread_local! { static APP:Reclaimable<Option<Rc<App>>> = const {Reclaimable::new()}; }
pub fn with<R>(f: impl FnOnce(&Rc<App>) -> Result<R>) -> Result<R> {
    APP.with_borrow(|slot| f(slot.as_ref().expect("pending-local runtime")))
}
pub fn install(app: Rc<App>, restoring: bool) -> Result<()> {
    app.bind_driver()?;
    // This fault is after retained rebinding/validation, before timer creation
    // and target publication. It tests restoration rollback, not admission.
    if restoring {
        app.with(|scope| {
            if app.probe.read(scope)?.trap_restore {
                app.probe.write(scope)?.sentinel = 12345;
                cdk_rsx::trap("intentional pending-local restore rollback");
            }
            Ok(())
        })?;
    }
    #[cfg(target_family = "wasm")]
    cdk_rsx_reactor::ic::start(
        app.store.clone(),
        Rc::new(Adapter(app.reactor.clone())),
        app.reactor_runtime.clone(),
    );
    APP.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        *slot = Some(app);
    });
    Ok(())
}
fn clear_app() {
    if let Some(Some(app)) = APP.take() {
        crate::checked(cdk_rsx_reactor::ic::shutdown());
        crate::checked(app.detach());
        drop(app);
    }
}
fn app_clear() -> bool {
    APP.inspect(|slot| slot.is_none_or(Option::is_none))
}
static ROOTS: &[TransientRoot] = &[
    TransientRoot {
        name: "pending-local services",
        clear: clear_app,
        is_clear: app_clear,
    },
    TransientRoot {
        name: "Reactor controller",
        clear: || crate::checked(cdk_rsx_reactor::ic::shutdown()),
        is_clear: cdk_rsx_reactor::ic::is_shutdown,
    },
];
pub fn shutdown() -> cdk_rsx_store::Result<()> {
    cdk_rsx::transient::run_registered(ROOTS);
    Ok(())
}
#[cfg(target_family = "wasm")]
struct Adapter(Rc<cdk_rsx_reactor::Reactor>);
#[cfg(target_family = "wasm")]
impl cdk_rsx_reactor::ic::Host for Adapter {
    fn receive(
        &self,
        s: &Scope<'_>,
        sender: cdk_rsx::Principal,
        batch: cdk_rsx_reactor::wire::BatchRef<'_>,
        now: u64,
    ) -> Result<cdk_rsx_reactor::Acknowledgement> {
        self.0
            .view(s)
            .receive(sender, batch, now, || cdk_rsx::api::performance_counter(0))
    }
    fn process(&self, s: &Scope<'_>, p: cdk_rsx_reactor::Priority, now: u64) -> Result<bool> {
        self.0
            .view(s)
            .process_one(p, now, |_, _, _| Ok(cdk_rsx_reactor::Decision::Blocked))
    }
    fn fanout(&self, s: &Scope<'_>, now: u64) -> Result<bool> {
        self.0.view(s).fanout_one(now)
    }
    fn prepare(
        &self,
        s: &Scope<'_>,
        p: cdk_rsx_reactor::Priority,
        now: u64,
    ) -> Result<Option<cdk_rsx_reactor::Exchange>> {
        self.0.view(s).prepare_exchange(p, now)
    }
    fn finish(
        &self,
        s: &Scope<'_>,
        e: &mut cdk_rsx_reactor::Exchange,
        ack: Option<cdk_rsx_reactor::Acknowledgement>,
        _disposition: cdk_rsx_reactor::ic::PhysicalDisposition,
        now: u64,
    ) -> Result<()> {
        self.0.view(s).finish_exchange(e, ack, now)
    }
}
