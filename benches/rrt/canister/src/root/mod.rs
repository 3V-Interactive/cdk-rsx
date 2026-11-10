//! One actor root owns all library modules; services borrow one execution frame.
#[cfg(target_family = "wasm")]
mod admission;
#[cdk_rsx::root(init=initialize,restore=restore,check=check_upgrade,shutdown=shutdown,arguments=(cdk_rsx::Principal,cdk_rsx::wire::Nat,u64,cdk_rsx::wire::Nat,cdk_rsx::wire::Nat,cdk_rsx::wire::Nat))]
pub mod memory;
#[cfg(not(target_family = "wasm"))]
use cdk_rsx::transient::Reclaimable;
use cdk_rsx::transient::{RootKey, TransientRoot};
use cdk_rsx::{Principal, wire::Nat};
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_reactor::{
    Reactor, Runtime as ReactorRuntime, SchedulerSettings, Settings, scheduler::Scheduler,
};
use cdk_rsx_store::{Access, Actor, ModuleRef, ReadScope, Scope, Store};
use std::rc::Rc;
struct Bindings {
    reactor: Rc<Reactor>,
    reactor_runtime: Rc<ReactorRuntime>,
    rechain: Rc<cdk_rsx_rechain::Runtime>,
    coordinator: Rc<cdk_rsx_takt::coordination::Coordinator>,
    select: crate::ledger::selectors::Selectors,
    commands: Rc<crate::ledger::Commands>,
    flows: Rc<crate::flows::Flows>,
    config: crate::config::Config,
    admissions: Rc<crate::admissions::Admissions>,
}
pub struct Root {
    actor: Actor<memory::Memory>,
    services: Bindings,
}
impl Root {
    pub fn new(
        owner: Principal,
        items: Nat,
        budget: u64,
        concurrent: Nat,
        bytes: Nat,
        callbacks: Nat,
        canister: Principal,
    ) -> Result<Rc<Self>> {
        let saved = configuration(
            (owner, items, budget, concurrent, bytes, callbacks),
            canister,
        )?;
        #[cfg(not(target_family = "wasm"))]
        let store = Store::default();
        #[cfg(target_family = "wasm")]
        let store = Store::initialize()?;
        Self::install(&store, saved)
    }
    fn install(store: &Store, saved: memory::v1::Data) -> Result<Rc<Self>> {
        let actor = store.install(&memory::v1::KEY, |scope| {
            let root = scope.create(&memory::v1::KEY, saved)?;
            let children = root.reference().children(scope, &memory::v1::KEY)?;
            children.reactor_runtime.attach(
                scope,
                checked(cdk_rsx_reactor::memory::new_runtime(
                    scope,
                    saved.canister,
                    1,
                )),
            )?;
            children.reactor.attach(
                scope,
                checked(cdk_rsx_reactor::memory::new(scope, saved.settings)),
            )?;
            children.rechain.attach(
                scope,
                checked(cdk_rsx_rechain::memory::new(
                    scope,
                    &crate::ledger::chains(),
                )),
            )?;
            children.replay.attach(
                scope,
                checked(cdk_rsx_rechain::idempotency::memory::new(scope, 0, 100_000)),
            )?;
            children.work.attach(
                scope,
                checked(crate::ledger::memory::new(scope, saved.owner)),
            )?;
            children
                .config
                .attach(scope, checked(crate::config::memory::new(scope)))?;
            children.admissions.attach(
                scope,
                checked(crate::admissions::memory::new(scope, saved.owner)),
            )?;
            children
                .flows
                .attach(scope, crate::flows::memory::new(scope, saved.concurrent)?)?;
            drop(children);
            Ok(root)
        })?;
        Self::bind(actor)
    }
    pub fn reopen(store: &Store) -> Result<Rc<Self>> {
        Self::bind(store.open(&memory::v1::KEY)?)
    }
    fn bind(actor: Actor<memory::Memory>) -> Result<Rc<Self>> {
        let services = actor.read(|scope, root| Ok(Bindings::bind(scope, root)))??;
        Ok(Rc::new(Self { actor, services }))
    }
    pub fn store(&self) -> &Store {
        self.actor.store()
    }
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> RootView<'a, A> {
        RootView { root: self, access }
    }
    pub fn read<T>(
        &self,
        f: impl for<'a, 's> FnOnce(RootView<'a, ReadScope<'s>>) -> Result<T>,
    ) -> Result<T> {
        self.actor.read(|scope, _| Ok(f(self.view(scope))))?
    }
    pub fn with<T>(
        &self,
        f: impl for<'a, 's> FnOnce(RootView<'a, Scope<'s>>) -> Result<T>,
    ) -> Result<T> {
        self.actor.with(|scope, _| Ok(f(self.view(scope))))?
    }
    pub fn reactor(&self) -> &Rc<Reactor> {
        &self.services.reactor
    }
    pub fn rechain(&self) -> &Rc<cdk_rsx_rechain::Runtime> {
        &self.services.rechain
    }
    pub fn coordinator(&self) -> &Rc<cdk_rsx_takt::coordination::Coordinator> {
        &self.services.coordinator
    }
    pub fn commands(&self) -> &Rc<crate::ledger::Commands> {
        &self.services.commands
    }
    pub fn flows(&self) -> &Rc<crate::flows::Flows> {
        &self.services.flows
    }
    pub fn admissions(&self) -> &Rc<crate::admissions::Admissions> {
        &self.services.admissions
    }
}
impl Bindings {
    fn bind(access: &impl Access, root: ModuleRef<memory::Memory>) -> Result<Self> {
        let saved = *root.read(access, &memory::v1::KEY)?;
        let children = root.children(access, &memory::v1::KEY)?;
        let scheduler = Scheduler::new(saved.settings.scheduler)?;
        let reactor_runtime = ReactorRuntime::bind(
            access,
            children.reactor_runtime.reference(access)?.unwrap(),
            saved.canister,
            1,
            scheduler.clone(),
        )?;
        let reactor = Reactor::bind(
            access,
            children.reactor.reference(access)?.unwrap(),
            saved.settings,
            reactor_runtime.clone(),
        )?;
        let rechain = cdk_rsx_rechain::Runtime::bind(
            access,
            children.rechain.reference(access)?.unwrap(),
            &crate::ledger::chains(),
        )?;
        let coordinator = cdk_rsx_takt::coordination::Coordinator::new(
            reactor.clone(),
            cdk_rsx_takt::coordination::Runtime::new(scheduler.clone()),
        );
        let work = crate::ledger::Work::bind(access, children.work.reference(access)?.unwrap())?;
        let select = crate::ledger::selectors::Selectors::new(work.clone());
        let replay = cdk_rsx_rechain::idempotency::Idempotency::bind(
            access,
            children.replay.reference(access)?.unwrap(),
            0,
            100_000,
        )?;
        let commands = Rc::new(crate::ledger::Commands::new(
            rechain.clone(),
            replay,
            work,
            coordinator.clone(),
            Rc::new(cdk_rsx_rechain::cleanup::Cleanup::default()),
            saved.canister,
        ));
        let flows = crate::flows::Flows::bind(
            access,
            children.flows.reference(access)?.unwrap(),
            saved.concurrent,
            scheduler,
            commands.clone(),
            coordinator.clone(),
            reactor.clone(),
        )?;
        let config =
            crate::config::Config::bind(access, children.config.reference(access)?.unwrap())?;
        let admissions = crate::admissions::Admissions::bind(
            access,
            children.admissions.reference(access)?.unwrap(),
            saved.owner,
        )?;
        Ok(Self {
            reactor,
            reactor_runtime,
            rechain,
            coordinator,
            select,
            commands,
            flows,
            config,
            admissions,
        })
    }
}
pub struct RootView<'a, A: Access> {
    root: &'a Root,
    access: &'a A,
}
impl<A: Access> Copy for RootView<'_, A> {}
impl<A: Access> Clone for RootView<'_, A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<A: Access> RootView<'_, A> {
    pub fn reactor(&self) -> cdk_rsx_reactor::ReactorView<'_, A> {
        cdk_rsx_store::binding::Service::view(&self.root.services.reactor, self.access)
    }
    pub fn reactor_runtime(&self) -> cdk_rsx_reactor::RuntimeView<'_, A> {
        self.root.services.reactor_runtime.view(self.access)
    }
    pub fn rechain(&self) -> cdk_rsx_rechain::View<'_, A> {
        self.root.services.rechain.view(self.access)
    }
    pub fn coordinator(&self) -> cdk_rsx_takt::coordination::CoordinatorView<'_, A> {
        self.root.services.coordinator.view(self.access)
    }
    pub fn flows(&self) -> crate::flows::FlowsView<'_, A> {
        cdk_rsx_store::binding::Service::view(&self.root.services.flows, self.access)
    }
    pub fn select(&self) -> crate::ledger::selectors::View<'_, A> {
        self.root.services.select.view(self.access)
    }
    pub fn commands(&self) -> crate::ledger::CommandsView<'_, A> {
        self.root.services.commands.view(self.access)
    }
    pub fn config(&self) -> crate::config::View<'_, A> {
        self.root.services.config.view(self.access)
    }
    pub fn admissions(&self) -> crate::admissions::View<'_, A> {
        self.root.services.admissions.view(self.access)
    }
}
type Init = (Principal, Nat, u64, Nat, Nat, Nat);
fn configuration(
    (owner, items, budget, concurrent, bytes, callbacks): Init,
    canister: Principal,
) -> Result<memory::v1::Data> {
    fn number(n: Nat) -> Result<u32> {
        n.try_to_u64()
            .and_then(|v| u32::try_from(v).ok())
            .ok_or(Error::InvalidInput("configuration exceeds u32"))
    }
    let settings = Settings {
        scheduler: SchedulerSettings {
            instruction_budget: budget,
            max_callbacks: number(callbacks)?,
            reserved_control: 4,
        },
        max_batch_items: number(items)?,
        max_batch_bytes: number(bytes)?,
        ..Default::default()
    };
    settings.validate()?;
    Ok(memory::v1::Data {
        owner,
        canister,
        concurrent: number(concurrent)?,
        settings,
    })
}
#[cfg(target_family = "wasm")]
static APP: cdk_rsx::transient::HotRoot<Rc<Root>> = {
    // SAFETY: this root owns the unique init/admission exports, fixes Rc<Root>
    // for the executable lifetime and clears this slot before KEEP. Canonical
    // startup resets the SDK's disjoint root interval before constructing it.
    unsafe { cdk_rsx::transient::HotRoot::new() }
};
#[cfg(not(target_family = "wasm"))]
thread_local! {static APP:Reclaimable<Option<Rc<Root>>>=const{Reclaimable::new()};}
pub fn current() -> Rc<Root> {
    RootKey::with(&APP, Rc::clone)
}
pub fn checked<T>(result: Result<T>) -> T {
    result.unwrap_or_else(|error| cdk_rsx::trap(format!("RRT Fourcans: {error:?}")))
}
pub fn read<T>(f: impl for<'a, 's> FnOnce(RootView<'a, ReadScope<'s>>) -> Result<T>) -> T {
    checked(current().read(f))
}
pub fn with<T>(f: impl for<'a, 's> FnOnce(RootView<'a, Scope<'s>>) -> Result<T>) -> T {
    checked(current().with(f))
}
fn install_app(app: Rc<Root>) -> Result<()> {
    RootKey::install(&APP, app.clone());
    #[cfg(target_family = "wasm")]
    crate::start_runtime(app)?;
    #[cfg(target_family = "wasm")]
    admission::publish();
    Ok(())
}
pub fn initialize(args: Init) -> Result<()> {
    let saved = configuration(args, cdk_rsx::api::canister_self())?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    install_app(Root::install(&store, saved)?)
}
pub fn restore() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        let store = unsafe { Store::reopen() }?;
        install_app(Root::reopen(&store)?)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::InvalidInput(
            "native restore requires an explicit Store",
        ))
    }
}
pub fn check_upgrade() -> Result<()> {
    cdk_rsx_store::assert_quiescent();
    current().read(|app| {
        let work = app.flows().runtime().stats()?;
        let wire = app.reactor().stats()?;
        if app.admissions().queued()? != 0
            || work.pending != 0
            || work.logical_calls != 0
            || work.physical_calls != 0
            || wire.incoming != 0
            || wire.outgoing != 0
            || wire.completions != 0
            || wire.active_calls != 0
            || wire.publications != 0
            || wire.recipients != 0
            || wire.subscriptions != 0
        {
            return Err(Error::InvalidInput(
                "typed-root KEEP requires full business and transport drain",
            ));
        }
        Ok(())
    })
}
fn clear_app() {
    let app = (!RootKey::is_empty(&APP)).then(current);
    RootKey::clear(&APP);
    if let Some(app) = app {
        checked(cdk_rsx_reactor::ic::shutdown());
        cdk_rsx_rechain::ic::shutdown();
        app.admissions().shutdown();
        app.commands().cleanup_handle().shutdown();
        checked(app.with(|view| view.flows().runtime().shutdown()));
        checked(app.coordinator().shutdown());
        checked(app.reactor().runtime_handle().shutdown());
        checked(app.reactor().runtime_handle().scheduler.shutdown());
        drop(app);
    }
}
fn app_clear() -> bool {
    RootKey::is_empty(&APP)
}
static TRANSIENT_ROOTS: &[TransientRoot] = &[
    TransientRoot {
        name: "fourcans::APP service graph",
        clear: clear_app,
        is_clear: app_clear,
    },
    TransientRoot {
        name: "Reactor controller",
        clear: || checked(cdk_rsx_reactor::ic::shutdown()),
        is_clear: cdk_rsx_reactor::ic::is_shutdown,
    },
    TransientRoot {
        name: "Rechain publisher",
        clear: cdk_rsx_rechain::ic::shutdown,
        is_clear: cdk_rsx_rechain::ic::is_shutdown,
    },
];
pub fn shutdown() -> Result<()> {
    cdk_rsx::transient::run_registered(TRANSIENT_ROOTS);
    Ok(())
}
