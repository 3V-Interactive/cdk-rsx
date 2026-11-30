//! Declarative root catalogs and owner-delegated predecessor transitions.
#[cfg_attr(not(feature = "revision2"), cdk_rsx::root(
    state = App, init = initialize, restore = restore, check = check_upgrade,
    shutdown = shutdown, error = cdk_rsx_reactor::Error
))]
#[cfg_attr(feature = "revision2", cdk_rsx::root(
    state = App, init = initialize, restore = restore, check = check_upgrade,
    shutdown = shutdown, error = cdk_rsx_reactor::Error,
    previous = [crate::root::memory::v1::Memory]
))]
pub mod memory;
use crate::configuration::v1 as Configuration;
use crate::{Contracts, State, WorkflowState, flows};
use cdk_rsx::Principal;
use cdk_rsx_reactor::{Error, Result};
use cdk_rsx_store::{Access, Actor, ModuleMemory, ReadScope, Scope, Store};
use memory::current as Mem;
use std::rc::Rc;

use crate::configuration::v1::reactor_settings;
pub use crate::configuration::v1::{NAMESPACE, workflow_settings};
fn memory_error(error: Error) -> cdk_rsx_store::Error {
    match error {
        Error::Memory(error) => error,
        other => panic!("fixture configuration: {other:?}"),
    }
}
struct Bindings {
    reactor_runtime: Rc<cdk_rsx_reactor::Runtime>,
    reactor: Rc<cdk_rsx_reactor::Reactor>,
    takt: Rc<cdk_rsx_takt::Runtime>,
    engine: Rc<cdk_rsx_takt::Engine<flows::Data, u32>>,
    #[cfg(feature = "side-by-side")]
    engine_v2: Rc<cdk_rsx_takt::Engine<u128, u32>>,
}
#[cdk_rsx::service(actor = actor, error = cdk_rsx_reactor::Error)]
pub struct App {
    actor: Actor<Mem::Memory>,
    bindings: Rc<Bindings>,
}
fn initialize((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    let actor = store.install(&Mem::KEY, |scope| {
        let root = scope.create(&Mem::KEY, ())?;
        let children = root.reference().children(scope, &Mem::KEY)?;
        children.reactor_runtime.attach(
            scope,
            cdk_rsx_reactor::new_runtime_memory(
                scope,
                crate::self_id(),
                Configuration::READER_VERSION,
            )
            .map_err(memory_error)?,
        )?;
        children.reactor.attach(
            scope,
            cdk_rsx_reactor::new_reactor_memory(scope, reactor_settings()).map_err(memory_error)?,
        )?;
        children.takt_runtime.attach(
            scope,
            cdk_rsx_takt::memory::v1::RuntimeMemory::create(scope)?,
        )?;
        children.workflow.attach(
            scope,
            cdk_rsx_takt::memory::v1::Workflow::<flows::Data, u32>::create(scope)?,
        )?;
        #[cfg(feature = "side-by-side")]
        children.workflow_v2.attach(
            scope,
            cdk_rsx_takt::memory::v1::Workflow::<u128, u32>::create(scope)?,
        )?;
        drop(children);
        Ok(root)
    })?;
    save(bind(actor)?);
    Ok(())
}
fn restore() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: generated checked startup admitted exactly the current root
        // or its declared frozen predecessor, before retained pointer access.
        let store = unsafe { Store::reopen() }?;
        #[cfg(not(feature = "revision2"))]
        let actor = store.open(&Mem::KEY)?;
        #[cfg(feature = "revision2")]
        let actor = if store.root_contract()? == Mem::Memory::CONTRACT {
            store.open(&Mem::KEY)?
        } else {
            let old = store.open(&memory::v1::KEY)?;
            #[cfg(not(feature = "side-by-side"))]
            let plan = crate::evolution::plan();
            #[cfg(not(feature = "side-by-side"))]
            old.read(|scope, root| {
                let child = root
                    .children(scope, &memory::v1::KEY)?
                    .workflow
                    .reference(scope)?
                    .unwrap();
                cdk_rsx_takt::memory::check_migration(scope, child, &plan)
                    .map_err(|_| cdk_rsx_store::Error::Conversion)?;
                Ok(())
            })?;
            old.upgrade(
                &memory::v1::KEY,
                &Mem::KEY,
                |_, data| Ok(data),
                |upgrade, old, next| {
                    let scope = upgrade.scope();
                    next.reactor_runtime
                        .attach(scope, old.reactor_runtime.take(scope)?.unwrap())?;
                    next.reactor
                        .attach(scope, old.reactor.take(scope)?.unwrap())?;
                    next.takt_runtime
                        .attach(scope, old.takt_runtime.take(scope)?.unwrap())?;
                    #[cfg(not(feature = "side-by-side"))]
                    next.workflow.attach(
                        scope,
                        cdk_rsx_takt::memory::evolve(
                            upgrade,
                            old.workflow.take(scope)?.unwrap(),
                            &plan,
                        )?,
                    )?;
                    #[cfg(feature = "side-by-side")]
                    {
                        next.workflow
                            .attach(scope, old.workflow.take(scope)?.unwrap())?;
                        next.workflow_v2.attach(
                            scope,
                            cdk_rsx_takt::memory::v1::Workflow::<u128, u32>::create(scope)?,
                        )?;
                    }
                    Ok(())
                },
            )?
        };
        save(bind(actor)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(cdk_rsx_store::Error::NotInstalled.into())
    }
}
fn bind(actor: Actor<Mem::Memory>) -> Result<App> {
    let store = actor.store().clone();
    let (reactor_runtime, reactor, takt, workflow) = actor.read(|scope, root| {
        let children = root.children(scope, &Mem::KEY)?;
        Ok((
            children.reactor_runtime.reference(scope)?.unwrap(),
            children.reactor.reference(scope)?.unwrap(),
            children.takt_runtime.reference(scope)?.unwrap(),
            children.workflow.reference(scope)?.unwrap(),
        ))
    })?;
    let scheduler = cdk_rsx_reactor::scheduler::Scheduler::new(reactor_settings().scheduler)?;
    let (reactor_runtime, reactor) = store.read(|scope| {
        Ok((|| -> Result<_> {
            let runtime = cdk_rsx_reactor::Runtime::bind(
                scope,
                reactor_runtime,
                crate::self_id(),
                Configuration::READER_VERSION,
                scheduler.clone(),
            )?;
            let reactor = cdk_rsx_reactor::Reactor::bind(
                scope,
                reactor,
                reactor_settings(),
                runtime.clone(),
            )?;
            Ok((runtime, reactor))
        })())
    })??;
    let takt = cdk_rsx_takt::Runtime::bind(takt, Configuration::runtime_settings(), scheduler)?;
    let engine = bind_workflow(&store, workflow, NAMESPACE, flows::Current, &takt, &reactor)?;
    #[cfg(feature = "side-by-side")]
    let engine_v2 = {
        let workflow_v2 = actor.read(|scope, root| {
            Ok(root
                .children(scope, &Mem::KEY)?
                .workflow_v2
                .reference(scope)?
                .unwrap())
        })?;
        bind_workflow(
            &store,
            workflow_v2,
            crate::configuration::v2::NAMESPACE,
            flows::v2::Flow,
            &takt,
            &reactor,
        )?
    };
    let app = App::new(
        actor,
        Rc::new(Bindings {
            reactor_runtime,
            reactor,
            takt,
            engine,
            #[cfg(feature = "side-by-side")]
            engine_v2,
        }),
    );
    // Validate each registered definition before arming the controller.
    app.read(|view| view.check_local())?;
    #[cfg(target_family = "wasm")]
    cdk_rsx_reactor::ic::start(
        store,
        Rc::new(Adapter(app.bindings.reactor.clone())),
        app.bindings.reactor_runtime.clone(),
    );
    Ok(app)
}
fn bind_workflow<F: cdk_rsx_takt::Definition<Error = u32> + 'static>(
    store: &Store,
    memory: cdk_rsx_store::ModuleRef<cdk_rsx_takt::memory::v1::Workflow<F::Data, u32>>,
    namespace: u64,
    definition: F,
    takt: &Rc<cdk_rsx_takt::Runtime>,
    reactor: &Rc<cdk_rsx_reactor::Reactor>,
) -> Result<Rc<cdk_rsx_takt::Engine<F::Data, u32>>> {
    let engine = Rc::new(cdk_rsx_takt::Engine::bind(
        memory,
        namespace,
        workflow_settings(),
        takt.clone(),
    )?);
    cdk_rsx_takt::driver::attach(
        store.clone(),
        engine.clone(),
        definition,
        reactor.clone(),
        |_| 99,
    )?;
    Ok(engine)
}
impl AppView<'_, ReadScope<'_>> {
    fn check_reactor(&self) -> Result<()> {
        self.service
            .bindings
            .reactor
            .view(self.access())
            .assert_drained()
    }
    fn check_local(&self) -> Result<()> {
        self.check_reactor()?;
        self.service
            .bindings
            .takt
            .check_local_upgrade(self.access())
    }
}
impl<A: Access> AppView<'_, A> {
    pub fn contracts(&self) -> Contracts {
        const PREVIOUS: cdk_rsx_store::Catalog = cdk_rsx_store::catalog::<memory::v1::Memory>();
        Contracts {
            root: Mem::Memory::CONTRACT.to_vec(),
            previous_root: memory::v1::Memory::CONTRACT.to_vec(),
            definition: <flows::Current as cdk_rsx_takt::Definition>::LOCAL_UPGRADE_SOURCE
                .unwrap()
                .to_vec(),
            previous_definition: crate::flows::v1::CONTRACT.to_vec(),
            catalog: __cdk_rsx_catalog_digest().to_vec(),
            previous_catalog: PREVIOUS.digest(__CDK_RSX_POLICIES).to_vec(),
        }
    }
    pub fn state(&self) -> Result<State> {
        let bindings = &self.service.bindings;
        let stats = bindings.takt.view(self.access()).stats()?;
        let scheduler = bindings.reactor_runtime.scheduler.stats();
        Ok(State {
            revision: if cfg!(feature = "side-by-side") {
                3
            } else if cfg!(feature = "revision2") {
                2
            } else {
                1
            },
            carrier_bits: (size_of::<flows::Data>() * 8) as u32,
            pending: stats.pending,
            logical: stats.logical_calls,
            physical: stats.physical_calls,
            callback_units: scheduler.callback_units,
            permits: scheduler.permits,
        })
    }
    pub fn workflow(&self, id: u64) -> Result<Option<WorkflowState>> {
        workflow_state(&self.service.bindings.engine.view(self.access()), id)
    }
    #[cfg(feature = "side-by-side")]
    pub fn workflow_v2(&self, id: u64) -> Result<Option<WorkflowState>> {
        workflow_state(&self.service.bindings.engine_v2.view(self.access()), id)
    }
}
fn workflow_state<D>(
    engine: &cdk_rsx_takt::EngineView<'_, impl Access, D, u32>,
    id: u64,
) -> Result<Option<WorkflowState>>
where
    D: cdk_rsx_takt::PayloadContract
        + cdk_rsx_takt::PayloadSize
        + Clone
        + std::fmt::Debug
        + ToString,
{
    Ok(engine.snapshot(id)?.map(|snapshot| {
        let node = snapshot.nodes.first();
        let result = match &snapshot.status {
            cdk_rsx_takt::Status::Succeeded(value) => Some(value.to_string()),
            _ => None,
        };
        WorkflowState {
            id: snapshot.id,
            version: snapshot.version,
            signature: snapshot.signature.map_or(vec![], |value| value.to_vec()),
            input: snapshot.input.to_string(),
            result,
            status: format!("{:?}", snapshot.status),
            created: snapshot.created_at,
            finished: snapshot.finished_at,
            expires: snapshot.expires_at,
            phase: node.map_or(String::new(), |node| format!("{:?}", node.phase)),
            step: node.map(|node| node.step),
            wake: node.and_then(|node| node.wake_at),
            key: node.map_or(vec![], |node| {
                vec![
                    node.key.namespace,
                    node.key.execution,
                    u64::from(node.key.node),
                    node.key.visit,
                    u64::from(node.key.version),
                ]
            }),
            attempt: node.map_or(0, |node| node.attempt),
            uncertain: node.is_some_and(|node| node.uncertain),
            retained_events: engine.history_metadata(id).unwrap().retained,
        }
    }))
}
impl AppView<'_, Scope<'_>> {
    pub fn launch(&self, at: u64) -> Result<u64> {
        Ok(self
            .service
            .bindings
            .engine
            .view(self.access())
            .send(&flows::Current, flows::input(at), cdk_rsx::api::time(), 32)?
            .unwrap())
    }
    #[cfg(feature = "side-by-side")]
    pub fn launch_v2(&self, at: u64) -> Result<u64> {
        Ok(self
            .service
            .bindings
            .engine_v2
            .view(self.access())
            .send(
                &flows::v2::Flow,
                flows::v2::input(at),
                cdk_rsx::api::time(),
                32,
            )?
            .unwrap())
    }
}
fn check_upgrade() -> Result<()> {
    read(|view| view.check_reactor());
    Ok(())
}
fn shutdown() -> Result<()> {
    let bindings = read(|view| Ok(view.service.bindings.clone()));
    cdk_rsx_reactor::ic::shutdown()?;
    with(|view| view.service.bindings.takt.suspend_local_work(view.access()));
    bindings.reactor_runtime.shutdown()?;
    bindings.reactor_runtime.scheduler.shutdown()
}

#[cfg(target_family = "wasm")]
struct Adapter(Rc<cdk_rsx_reactor::Reactor>);
#[cfg(target_family = "wasm")]
impl cdk_rsx_reactor::ic::Host for Adapter {
    fn receive(
        &self,
        scope: &Scope<'_>,
        sender: Principal,
        batch: cdk_rsx_reactor::wire::BatchRef<'_>,
        now: u64,
    ) -> Result<cdk_rsx_reactor::Acknowledgement> {
        self.0
            .view(scope)
            .receive(sender, batch, now, || cdk_rsx::api::performance_counter(0))
    }
    fn process(
        &self,
        scope: &Scope<'_>,
        priority: cdk_rsx_reactor::Priority,
        now: u64,
    ) -> Result<bool> {
        self.0.view(scope).process_one(priority, now, |_, _, _| {
            Ok(cdk_rsx_reactor::Decision::Blocked)
        })
    }
    fn fanout(&self, scope: &Scope<'_>, now: u64) -> Result<bool> {
        self.0.view(scope).fanout_one(now)
    }
    fn prepare(
        &self,
        scope: &Scope<'_>,
        priority: cdk_rsx_reactor::Priority,
        now: u64,
    ) -> Result<Option<cdk_rsx_reactor::Exchange>> {
        self.0.view(scope).prepare_exchange(priority, now)
    }
    fn finish(
        &self,
        scope: &Scope<'_>,
        exchange: &mut cdk_rsx_reactor::Exchange,
        ack: Option<cdk_rsx_reactor::Acknowledgement>,
        _: cdk_rsx_reactor::ic::PhysicalDisposition,
        now: u64,
    ) -> Result<()> {
        self.0.view(scope).finish_exchange(exchange, ack, now)
    }
}
