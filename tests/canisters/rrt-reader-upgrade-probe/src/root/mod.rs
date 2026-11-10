//! Declaration-only fixture composition; the observer owns its own state.
#[cdk_rsx::root(init = crate::initialize, restore = crate::restore,
    check = crate::check, shutdown = crate::runtime::shutdown, arguments = ())]
pub mod memory;

use cdk_rsx_reactor::Result;
use cdk_rsx_reactor::{Reactor, Runtime, Settings, scheduler::Scheduler};
use cdk_rsx_store::{Actor, Store};
use memory::current as Root;
use std::rc::Rc;

pub fn settings() -> Settings {
    Settings {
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
pub fn install(store: Store) -> Result<Rc<crate::runtime::App>> {
    let actor = store.install(&Root::KEY, |scope| {
        let root = scope.create(&Root::KEY, ())?;
        let children = root.reference().children(scope, &Root::KEY)?;
        children
            .observer
            .attach(scope, crate::observer::create(scope)?)?;
        children.runtime.attach(
            scope,
            cdk_rsx_reactor::new_runtime_memory(scope, crate::self_id(), crate::reader_version())
                .map_err(memory_error)?,
        )?;
        children.reactor.attach(
            scope,
            cdk_rsx_reactor::new_reactor_memory(scope, settings()).map_err(memory_error)?,
        )?;
        drop(children);
        Ok(root)
    })?;
    bind(store, actor)
}
pub fn reopen(store: Store) -> Result<Rc<crate::runtime::App>> {
    let actor = store.open(&Root::KEY)?;
    bind(store, actor)
}
fn bind(store: Store, actor: Actor<Root::Memory>) -> Result<Rc<crate::runtime::App>> {
    let (runtime, reactor, observer) = actor.read(|scope, root| {
        let children = root.children(scope, &Root::KEY)?;
        Ok((
            children.runtime.reference(scope)?.unwrap(),
            children.reactor.reference(scope)?.unwrap(),
            children.observer.reference(scope)?.unwrap(),
        ))
    })?;
    let (runtime, reactor) = store.read(|scope| {
        Ok((|| -> Result<_> {
            let runtime = Runtime::bind(
                scope,
                runtime,
                crate::self_id(),
                crate::reader_version(),
                Scheduler::new(settings().scheduler)?,
            )?;
            let reactor = Reactor::bind(scope, reactor, settings(), runtime.clone())?;
            Ok((runtime, reactor))
        })())
    })??;
    let app = Rc::new(crate::runtime::App {
        actor,
        store,
        runtime,
        reactor,
        observer: Rc::new(crate::observer::Observer::bind(observer)),
    });
    app.with(|scope| {
        let promoted = app
            .reactor
            .view(scope)
            .restore_reader(cdk_rsx::api::time())?;
        app.observer.view(scope).restored(promoted)
    })?;
    Ok(app)
}
