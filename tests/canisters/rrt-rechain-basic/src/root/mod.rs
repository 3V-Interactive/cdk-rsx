//! Root ownership, startup wiring and lifecycle only.
#[cfg(target_family = "wasm")]
mod admission;
#[cdk_rsx::root(init=initialize,restore=restore,check=check_upgrade,shutdown=shutdown,arguments=())]
pub mod memory;
use cdk_rsx::{
    Principal,
    transient::{Reclaimable, ReclaimableKey, TransientRoot},
};
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{Access, Actor, ModuleRef, ReadScope, Scope, Store};
use memory::current as Mem;
use std::rc::Rc;
pub fn chains() -> [cdk_rsx_rechain::ChainConfig<'static>; 1] {
    [cdk_rsx_rechain::ChainConfig::of::<crate::commands::Main>(
        "main",
        "Counter increments and object creation",
        Default::default(),
    )]
}
struct Services {
    reactor: Rc<cdk_rsx_reactor::Reactor>,
    runtime: Rc<cdk_rsx_reactor::Runtime>,
    rechain: Rc<cdk_rsx_rechain::Runtime>,
    objects: crate::objects::selectors::Selectors,
    counter: crate::counter::selectors::Selectors,
    commands: crate::commands::Commands,
}
pub struct Root {
    actor: Actor<Mem::Memory>,
    services: Services,
}
impl Root {
    pub fn new(canister: Principal) -> Result<Rc<Self>> {
        #[cfg(not(target_family = "wasm"))]
        let store = Store::default();
        #[cfg(target_family = "wasm")]
        let store = Store::initialize()?;
        Self::install(&store, canister)
    }
    fn install(store: &Store, canister: Principal) -> Result<Rc<Self>> {
        let actor = store.install(&Mem::KEY, |scope| {
            let detached = scope.create(
                &Mem::KEY,
                Mem::Data {
                    canister,
                    settings: Default::default(),
                },
            )?;
            let children = detached.reference().children(scope, &Mem::KEY)?;
            children.runtime.attach(
                scope,
                checked(cdk_rsx_reactor::memory::new_runtime(scope, canister, 1)),
            )?;
            children.reactor.attach(
                scope,
                checked(cdk_rsx_reactor::memory::new(scope, Default::default())),
            )?;
            children.rechain.attach(
                scope,
                checked(cdk_rsx_rechain::memory::new(scope, &chains())),
            )?;
            children
                .counter
                .attach(scope, crate::counter::memory::current::new(scope)?)?;
            children
                .objects
                .attach(scope, crate::objects::memory::current::new(scope)?)?;
            drop(children);
            Ok(detached)
        })?;
        Self::bind(actor)
    }
    pub fn reopen(store: &Store) -> Result<Rc<Self>> {
        Self::bind(store.open(&Mem::KEY)?)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Rc<Self>> {
        let services = actor.read(|scope, root| Ok(Services::bind(scope, root)))??;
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
    pub fn reactor(&self) -> &Rc<cdk_rsx_reactor::Reactor> {
        &self.services.reactor
    }
}
impl Services {
    fn bind(access: &impl Access, root: ModuleRef<Mem::Memory>) -> Result<Self> {
        let data = *root.read(access, &Mem::KEY)?;
        let children = root.children(access, &Mem::KEY)?;
        let scheduler = cdk_rsx_reactor::scheduler::Scheduler::new(data.settings.scheduler)?;
        let runtime = cdk_rsx_reactor::Runtime::bind(
            access,
            children.runtime.reference(access)?.unwrap(),
            data.canister,
            1,
            scheduler,
        )?;
        let reactor = cdk_rsx_reactor::Reactor::bind(
            access,
            children.reactor.reference(access)?.unwrap(),
            data.settings,
            runtime.clone(),
        )?;
        let rechain = cdk_rsx_rechain::Runtime::bind(
            access,
            children.rechain.reference(access)?.unwrap(),
            &chains(),
        )?;
        let objects_ref = children.objects.reference(access)?.unwrap();
        let counter_ref = children.counter.reference(access)?.unwrap();
        let objects = Rc::new(crate::objects::Objects::bind(objects_ref));
        let counter = Rc::new(crate::counter::Counter::bind(counter_ref));
        Ok(Self {
            commands: crate::commands::Commands::new(
                rechain.clone(),
                objects,
                counter,
                data.canister,
            ),
            rechain,
            reactor,
            runtime,
            objects: crate::objects::selectors::Selectors::bind(objects_ref),
            counter: crate::counter::selectors::Selectors::bind(counter_ref),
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
        self.root.services.reactor.view(self.access)
    }
    pub fn rechain(&self) -> cdk_rsx_rechain::View<'_, A> {
        self.root.services.rechain.view(self.access)
    }
    pub fn counter(&self) -> crate::counter::selectors::View<'_, A> {
        self.root.services.counter.view(self.access)
    }
    pub fn objects(&self) -> crate::objects::selectors::View<'_, A> {
        self.root.services.objects.view(self.access)
    }
}
impl<'a, 's> RootView<'a, Scope<'s>> {
    pub fn commands(&self) -> crate::commands::CommandsView<'_, 's> {
        self.root.services.commands.view(self.access)
    }
}
thread_local! {static APP:Reclaimable<Option<Rc<Root>>>=const{Reclaimable::new()};}
pub fn checked<T>(r: Result<T>) -> T {
    r.unwrap_or_else(|e| cdk_rsx::trap(format!("Rechain basic: {e:?}")))
}
pub fn current() -> Rc<Root> {
    APP.with_borrow(|r| r.as_ref().expect("root initialized").clone())
}
pub fn read<T>(f: impl for<'a, 's> FnOnce(RootView<'a, ReadScope<'s>>) -> Result<T>) -> T {
    checked(current().read(f))
}
pub fn with<T>(f: impl for<'a, 's> FnOnce(RootView<'a, Scope<'s>>) -> Result<T>) -> T {
    checked(current().with(f))
}
fn install_app(root: Rc<Root>) -> Result<()> {
    APP.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        *slot = Some(root.clone())
    });
    #[cfg(target_family = "wasm")]
    crate::start_runtime(root)?;
    #[cfg(target_family = "wasm")]
    admission::publish();
    Ok(())
}
fn initialize((): ()) -> Result<()> {
    install_app(Root::new(cdk_rsx::api::canister_self())?)
}
fn restore() -> Result<()> {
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
fn check_upgrade() -> Result<()> {
    cdk_rsx_store::assert_quiescent();
    current().read(|app| {
        let s = app.reactor().stats()?;
        if s.incoming != 0
            || s.outgoing != 0
            || s.completions != 0
            || s.active_calls != 0
            || s.publications != 0
            || s.recipients != 0
            || s.subscriptions != 0
        {
            return Err(Error::InvalidInput("KEEP requires full transport drain"));
        }
        Ok(())
    })
}
fn clear_app() {
    if let Some(root) = APP.take().flatten() {
        checked(cdk_rsx_reactor::ic::shutdown());
        cdk_rsx_rechain::ic::shutdown();
        checked(root.services.runtime.shutdown());
        checked(root.services.runtime.scheduler.shutdown());
        drop(root)
    }
}
fn app_clear() -> bool {
    APP.inspect(|s| s.is_none_or(Option::is_none))
}
static TRANSIENT_ROOTS: &[TransientRoot] = &[
    TransientRoot {
        name: "rechain-basic root services",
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
fn shutdown() -> Result<()> {
    cdk_rsx::transient::run_registered(TRANSIENT_ROOTS);
    Ok(())
}
#[cfg(test)]
mod tests;
