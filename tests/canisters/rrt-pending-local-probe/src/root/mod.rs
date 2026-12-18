//! Declarative construction and bind-once service composition.
#[cdk_rsx::root(init=crate::initialize,restore=crate::restore,check=crate::check,shutdown=crate::runtime::shutdown,arguments=())]
pub mod memory;
use crate::{memory::current as Probe, runtime::App};
use cdk_rsx_reactor::Result;
use cdk_rsx_store::{Actor, Store};
use memory::current as Root;
use std::rc::Rc;
pub(crate) fn settings() -> cdk_rsx_reactor::Settings {
    cdk_rsx_reactor::Settings {
        retry_millis: 1_000,
        max_retry_millis: 1_000,
        ..Default::default()
    }
}
fn memory_error(error: cdk_rsx_reactor::Error) -> cdk_rsx_store::Error {
    match error {
        cdk_rsx_reactor::Error::Memory(error) => error,
        other => panic!("validated fixture construction: {other:?}"),
    }
}
pub fn install(store: Store) -> Result<Rc<App>> {
    let actor = store.install(&Root::KEY, |scope| {
        let root = scope.create(&Root::KEY, ())?;
        let children = root.reference().children(scope, &Root::KEY)?;
        children
            .observer
            .attach(scope, scope.create(&Probe::KEY, Probe::State::default())?)?;
        children.reactor_runtime.attach(
            scope,
            cdk_rsx_reactor::new_runtime_memory(scope, crate::self_id(), 1)
                .map_err(memory_error)?,
        )?;
        children.reactor.attach(
            scope,
            cdk_rsx_reactor::new_reactor_memory(scope, settings()).map_err(memory_error)?,
        )?;
        children.takt_runtime.attach(
            scope,
            cdk_rsx_takt::memory::v1::RuntimeMemory::create(scope)?,
        )?;
        children
            .workflow
            .attach(scope, crate::flow::Memory::create(scope)?)?;
        drop(children);
        Ok(root)
    })?;
    bind(store, actor)
}
pub fn restore(store: Store) -> Result<Rc<App>> {
    let actor = store.open(&Root::KEY)?;
    bind(store, actor)
}
fn bind(store: Store, actor: Actor<Root::Memory>) -> Result<Rc<App>> {
    bind_at_namespace(
        store,
        actor,
        if cfg!(feature = "bad-namespace") {
            2
        } else {
            1
        },
    )
}
#[cfg(test)]
pub(crate) fn restore_at_namespace(store: Store, namespace: u64) -> Result<Rc<App>> {
    let actor = store.open(&Root::KEY)?;
    bind_at_namespace(store, actor, namespace)
}
fn bind_at_namespace(store: Store, actor: Actor<Root::Memory>, namespace: u64) -> Result<Rc<App>> {
    let (observer, reactor_runtime, reactor, takt_runtime, workflow) =
        actor.read(|scope, root| {
            let children = root.children(scope, &Root::KEY)?;
            Ok((
                children.observer.reference(scope)?.unwrap(),
                children.reactor_runtime.reference(scope)?.unwrap(),
                children.reactor.reference(scope)?.unwrap(),
                children.takt_runtime.reference(scope)?.unwrap(),
                children.workflow.reference(scope)?.unwrap(),
            ))
        })?;
    let scheduler = cdk_rsx_reactor::scheduler::Scheduler::new(settings().scheduler)?;
    let (reactor_runtime, reactor) = store.read(|scope| {
        Ok((|| -> Result<_> {
            let runtime = cdk_rsx_reactor::Runtime::bind(
                scope,
                reactor_runtime,
                crate::self_id(),
                1,
                scheduler.clone(),
            )?;
            let reactor =
                cdk_rsx_reactor::Reactor::bind(scope, reactor, settings(), runtime.clone())?;
            Ok((runtime, reactor))
        })())
    })??;
    let takt_runtime = cdk_rsx_takt::Runtime::bind(
        takt_runtime,
        cdk_rsx_takt::RuntimeSettings {
            max_pending: 8,
            max_concurrent: 1,
            max_physical: 1,
        },
        scheduler,
    )?;
    let engine = Rc::new(cdk_rsx_takt::Engine::bind(
        workflow,
        namespace,
        cdk_rsx_takt::Settings {
            max_pending: 8,
            max_concurrent: 1,
            max_data_bytes: 512,
            ..Default::default()
        },
        takt_runtime.clone(),
    )?);
    Ok(Rc::new(App {
        actor,
        store,
        probe: Rc::new(crate::probe::Probe::bind(observer)),
        reactor_runtime,
        reactor,
        takt_runtime,
        engine,
        workflow_driver: std::cell::Cell::new(None),
    }))
}
