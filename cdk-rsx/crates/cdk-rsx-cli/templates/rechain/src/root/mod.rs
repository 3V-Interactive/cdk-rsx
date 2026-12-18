//! Attach the history, shared runtime, and application projection.
#[cdk_rsx::root(
    state = App, error = Error, init = install, restore = reopen,
    shutdown = shutdown, arguments = ()
)]
pub mod memory;

use crate::{
    history,
    notices::{self, Notices},
};
use cdk_rsx::Principal;
use cdk_rsx_reactor::{Error, Result, Runtime, scheduler::Scheduler};
use cdk_rsx_store::{Actor, ModuleRef, ReadScope, Store};
use memory::current as Mem;
use std::rc::Rc;

const READER_VERSION: u32 = 1;

#[cdk_rsx::service(actor = actor, error = Error)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    notices: Notices,
    #[service]
    history: Rc<cdk_rsx_rechain::Runtime>,
    runtime: Rc<Runtime>,
}

fn bind(
    scope: &ReadScope<'_>,
    root: ModuleRef<Mem::Memory>,
    source: Principal,
) -> Result<(Notices, Rc<cdk_rsx_rechain::Runtime>, Rc<Runtime>)> {
    let children = root.children(scope, &Mem::KEY)?;
    let notices = children.notices.reference(scope)?.ok_or(Error::NotFound)?;
    let history = children.history.reference(scope)?.ok_or(Error::NotFound)?;
    let runtime = children.runtime.reference(scope)?.ok_or(Error::NotFound)?;
    let history = cdk_rsx_rechain::Runtime::bind(scope, history, &history::config(source))?;
    let scheduler = Scheduler::new(Default::default())?;
    let runtime = Runtime::bind(scope, runtime, source, READER_VERSION, scheduler)?;
    Ok((Notices::bind(notices), history, runtime))
}

fn bind_app(actor: Actor<Mem::Memory>, source: Principal) -> Result<App> {
    let (notices, history, runtime) = actor.read(|scope, root| Ok(bind(scope, root, source)))??;
    Ok(App::new(actor, notices, history, runtime))
}

fn start(actor: Actor<Mem::Memory>, source: Principal) -> Result<()> {
    let app = bind_app(actor, source)?;
    #[cfg(target_family = "wasm")]
    {
        cdk_rsx_reactor::ic::start(
            app.actor.store().clone(),
            Rc::new(crate::runtime::LocalHistory),
            app.runtime.clone(),
        );
        app.read(|view| {
            cdk_rsx_rechain::ic::start(view.history(), app.runtime.scheduler.clone());
            Ok(())
        })?;
    }
    save(app);
    Ok(())
}

fn source() -> Principal {
    #[cfg(target_family = "wasm")]
    return cdk_rsx::api::canister_self();
    #[cfg(not(target_family = "wasm"))]
    Principal::anonymous()
}

fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    let source = source();
    start(create_actor(&store, source)?, source)
}

fn create_actor(store: &Store, source: Principal) -> Result<Actor<Mem::Memory>> {
    let actor = store.install(&Mem::KEY, |scope| {
        let root = scope.create(&Mem::KEY, ())?;
        let children = root.reference().children(scope, &Mem::KEY)?;
        children.notices.attach(scope, notices::create(scope)?)?;
        let history = cdk_rsx_rechain::memory::new(scope, &history::config(source))
            .expect("create configured history");
        children.history.attach(scope, history)?;
        let runtime = cdk_rsx_reactor::memory::new_runtime(scope, source, READER_VERSION)
            .expect("create configured Reactor runtime");
        children.runtime.attach(scope, runtime)?;
        Ok(root)
    })?;
    Ok(actor)
}

fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: the generated startup hook has admitted the retained catalog.
        let store = unsafe { Store::reopen()? };
        start(store.open(&Mem::KEY)?, source())
    }
    #[cfg(not(target_family = "wasm"))]
    Err(Error::InvalidInput(
        "restore requires a prepared Wasm image",
    ))
}

fn shutdown() -> Result<()> {
    cdk_rsx_rechain::ic::shutdown();
    cdk_rsx_reactor::ic::shutdown()?;
    cdk_rsx::transient::RootKey::with(&APP, |app| app.runtime.scheduler.shutdown())
}

#[cfg(test)]
#[path = "../../proof/notices.rs"]
mod correspondence;
