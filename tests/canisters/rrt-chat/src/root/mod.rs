//! Root ownership, startup wiring and lifecycle only.
#[cfg(target_family = "wasm")]
mod admission;
#[cfg(any(target_family = "wasm", feature = "addressed-keep"))]
pub(crate) const SEND_GRAPH: [u8; 32] = cdk_rsx_memory_abi::semantic_source(
    "chat/send/definition",
    &[
        include_str!("../workflows/send/send.takt.json"),
        #[cfg(feature = "addressed-keep")]
        include_str!("../workflows/send/operations.rs"),
        #[cfg(feature = "addressed-keep")]
        include_str!("../workflows/send/rules.rs"),
        #[cfg(feature = "addressed-keep")]
        include_str!("../workflows/send/memory/v1.rs"),
    ],
);
#[cdk_rsx::root(init=initialize,restore=restore,check=check_upgrade,shutdown=shutdown,arguments=Init)]
pub mod memory;
use cdk_rsx::{
    Principal,
    transient::{Reclaimable, ReclaimableKey, TransientRoot},
    wire::Nat,
};
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{Access, Actor, ModuleRef, ReadScope, Scope, Store};
use memory::current as Mem;
use std::rc::Rc;
pub fn chains() -> [cdk_rsx_rechain::ChainConfig<'static>; 1] {
    [cdk_rsx_rechain::ChainConfig::of::<
        crate::workflows::send::operations::Business,
    >(
        "chat",
        "Chat business state",
        cdk_rsx_rechain::Limits {
            record: false,
            ..Default::default()
        },
    )]
}
struct Services {
    reactor: Rc<cdk_rsx_reactor::Reactor>,
    runtime: Rc<cdk_rsx_reactor::Runtime>,
    rechain: Rc<cdk_rsx_rechain::Runtime>,
    flow: Rc<cdk_rsx_takt::Runtime>,
    chat: Rc<crate::chat::Chat>,
    select: Rc<crate::chat::selectors::Selectors>,
    send: Rc<crate::workflows::send::Send>,
}

pub struct Root {
    actor: Actor<Mem::Memory>,
    services: Services,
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
        let data = configuration(
            (owner, items, budget, concurrent, bytes, callbacks),
            canister,
        )?;
        #[cfg(not(target_family = "wasm"))]
        let store = Store::default();
        #[cfg(target_family = "wasm")]
        let store = Store::initialize()?;
        Self::install(&store, data)
    }
    fn install(store: &Store, data: Mem::Data) -> Result<Rc<Self>> {
        let actor = store.install(&Mem::KEY, |scope| {
            let detached = scope.create(&Mem::KEY, data)?;
            let children = detached.reference().children(scope, &Mem::KEY)?;
            children.runtime.attach(
                scope,
                checked(cdk_rsx_reactor::memory::new_runtime(
                    scope,
                    data.canister,
                    1,
                )),
            )?;
            children.reactor.attach(
                scope,
                checked(cdk_rsx_reactor::memory::new(scope, data.settings)),
            )?;
            children.rechain.attach(
                scope,
                checked(cdk_rsx_rechain::memory::new(scope, &chains())),
            )?;
            children.flow.attach(
                scope,
                cdk_rsx_takt::memory::v1::RuntimeMemory::create(scope)?,
            )?;
            children.chat.attach(
                scope,
                crate::chat::memory::current::new(scope, data.owner, data.canister)?,
            )?;
            children.send.attach(
                scope,
                crate::workflows::send::memory::current::new(scope, data.owner, data.canister)?,
            )?;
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
    pub fn send(&self) -> &Rc<crate::workflows::send::Send> {
        &self.services.send
    }
    #[cfg(all(target_family = "wasm", feature = "addressed-keep"))]
    pub fn restore_queued_replies(&self) -> Result<()> {
        self.actor.with(|scope, _| {
            Ok(self
                .services
                .flow
                .restore_queued_reply_work(scope, self.reactor()))
        })?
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
        let flow = cdk_rsx_takt::Runtime::bind(
            children.flow.reference(access)?.unwrap(),
            cdk_rsx_takt::RuntimeSettings {
                max_pending: 20_000,
                max_concurrent: data.concurrent,
                max_physical: 40,
            },
            runtime.scheduler.clone(),
        )?;
        let chat_ref = children.chat.reference(access)?.unwrap();
        let chat = Rc::new(crate::chat::Chat::bind(chat_ref));
        let select = Rc::new(crate::chat::selectors::Selectors::bind(chat_ref));
        let send = crate::workflows::send::Send::bind(
            access,
            children.send.reference(access)?.unwrap(),
            data.concurrent,
            flow.clone(),
            rechain.clone(),
            chat.clone(),
            select.clone(),
        )?;
        Ok(Self {
            reactor,
            runtime,
            rechain,
            flow,
            chat,
            select,
            send,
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
    pub fn reactor_runtime(&self) -> cdk_rsx_reactor::RuntimeView<'_, A> {
        self.root.services.runtime.view(self.access)
    }
    pub fn flow(&self) -> cdk_rsx_takt::runtime::RuntimeView<'_, A> {
        self.root.services.flow.view(self.access)
    }
    pub fn chat(&self) -> crate::chat::ChatView<'_, A> {
        self.root.services.chat.view(self.access)
    }
    pub fn select(&self) -> crate::chat::selectors::SelectorsView<'_, A> {
        self.root.services.select.view(self.access)
    }
    pub fn send(&self) -> crate::workflows::send::SendView<'_, A> {
        self.root.services.send.view(self.access)
    }
}
thread_local! {static APP:Reclaimable<Option<Rc<Root>>>=const{Reclaimable::new()};}
pub fn checked<T>(r: Result<T>) -> T {
    r.unwrap_or_else(|e| cdk_rsx::trap(format!("Chat: {e:?}")))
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
fn install_app(root: Rc<Root>, _restoring: bool) -> Result<()> {
    APP.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        *slot = Some(root.clone())
    });
    #[cfg(target_family = "wasm")]
    crate::start_runtime(root, _restoring)?;
    #[cfg(target_family = "wasm")]
    admission::publish();
    Ok(())
}
fn initialize(args: Init) -> Result<()> {
    let data = configuration(args, cdk_rsx::api::canister_self())?;
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    install_app(Root::install(&store, data)?, false)
}
fn restore() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        let store = unsafe { Store::reopen() }?;
        install_app(Root::reopen(&store)?, true)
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
        #[cfg(feature = "addressed-keep")]
        return app.flow().check_queued_reply_upgrade(app.access, app.root.reactor());
        #[cfg(not(feature = "addressed-keep"))]
        {
            let s = app.reactor().stats()?;
            let work = app.flow().stats()?;
            if work.pending != 0
                || work.logical_calls != 0
                || work.physical_calls != 0
                || s.incoming != 0
                || s.outgoing != 0
                || s.completions != 0
                || s.active_calls != 0
                || s.publications != 0
                || s.recipients != 0
                || s.subscriptions != 0
            {
                return Err(Error::InvalidInput(
                    "KEEP requires full business and transport drain",
                ));
            }
            Ok(())
        }
    })
}
fn clear_app() {
    if let Some(root) = APP.take().flatten() {
        #[cfg(feature = "addressed-keep")]
        checked(root.services.flow.suspend_queued_reply_work(root.reactor()));
        #[cfg(not(feature = "addressed-keep"))]
        checked(cdk_rsx_reactor::ic::shutdown());
        cdk_rsx_rechain::ic::shutdown();
        #[cfg(not(feature = "addressed-keep"))]
        checked(root.with(|view| view.flow().shutdown()));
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
        name: "chat root services",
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

pub type Init = (Principal, Nat, u64, Nat, Nat, Nat);
fn configuration(
    (owner, items, budget, concurrent, bytes, callbacks): Init,
    canister: Principal,
) -> Result<Mem::Data> {
    fn number(n: Nat) -> Result<u32> {
        n.try_to_u64()
            .and_then(|v| u32::try_from(v).ok())
            .ok_or(Error::InvalidInput("configuration exceeds u32"))
    }
    let settings = cdk_rsx_reactor::Settings {
        scheduler: cdk_rsx_reactor::SchedulerSettings {
            instruction_budget: budget,
            max_callbacks: number(callbacks)?,
            reserved_control: 4,
        },
        max_batch_items: number(items)?,
        max_batch_bytes: number(bytes)?,
        ..Default::default()
    };
    settings.validate()?;
    Ok(Mem::Data {
        owner,
        canister,
        concurrent: number(concurrent)?,
        settings,
    })
}
