//! One Reactor scheduler drives the native Takt call and the local settlement.
#[cdk_rsx::root(
    state = App, init = install, restore = reopen, shutdown = shutdown,
    error = cdk_rsx_takt::Error, arguments = ()
)]
pub mod memory;

use crate::{
    book::{self, Book},
    workflows::payout::{Factory, generated, memory::v1 as Payout},
};
use cdk_rsx::Principal;
use cdk_rsx_reactor::{Reactor, Runtime, scheduler::Scheduler};
use cdk_rsx_store::{Actor, Error as StoreError, Store};
use cdk_rsx_takt::{Result, Settings, memory::v1::RuntimeMemory};
use memory::current as Mem;
use std::rc::Rc;

#[cdk_rsx::service(actor = actor, error = cdk_rsx_takt::Error)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    book: Rc<Book>,
    #[service]
    payouts: Rc<generated::Engine>,
}

fn source() -> Principal {
    #[cfg(target_family = "wasm")]
    return cdk_rsx::api::canister_self();
    #[cfg(not(target_family = "wasm"))]
    Principal::anonymous()
}

fn bind(actor: Actor<Mem::Memory>) -> Result<()> {
    let (book, runtime, reactor, takt, payouts) = actor.read(|scope, root| {
        let children = root.children(scope, &Mem::KEY)?;
        Ok((
            children
                .book
                .reference(scope)?
                .ok_or(StoreError::NotInstalled)?,
            children
                .runtime
                .reference(scope)?
                .ok_or(StoreError::NotInstalled)?,
            children
                .reactor
                .reference(scope)?
                .ok_or(StoreError::NotInstalled)?,
            children
                .takt
                .reference(scope)?
                .ok_or(StoreError::NotInstalled)?,
            children
                .payouts
                .reference(scope)?
                .ok_or(StoreError::NotInstalled)?,
        ))
    })?;
    let scheduler = Scheduler::new(Default::default())?;
    let reactor = actor.store().read(|scope| {
        let runtime = Runtime::bind(scope, runtime, source(), 1, scheduler.clone());
        Ok(runtime.and_then(|runtime| Reactor::bind(scope, reactor, Default::default(), runtime)))
    })??;
    let book = Rc::new(Book::bind(book));
    let runtime = cdk_rsx_takt::Runtime::bind(takt, Default::default(), scheduler)?;
    let payouts = Rc::new(generated::Engine::bind(
        payouts,
        1,
        generated::settings(Settings {
            max_pending: 1,
            max_nodes: 2,
            max_results: 1,
            ..Default::default()
        }),
        runtime,
    )?);
    cdk_rsx_takt::driver::attach(
        actor.store().clone(),
        payouts.clone(),
        Factory(book.clone()),
        reactor.clone(),
        |_| 1,
    )?;
    #[cfg(target_family = "wasm")]
    cdk_rsx_reactor::ic::start(
        actor.store().clone(),
        Rc::new(crate::runtime::NativeCalls),
        reactor.runtime_handle(),
    );
    save(App::new(actor, book, payouts));
    Ok(())
}

fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    let actor = store.install(&Mem::KEY, |scope| {
        let root = scope.create(&Mem::KEY, ())?;
        let children = root.reference().children(scope, &Mem::KEY)?;
        children.book.attach(scope, book::create(scope)?)?;
        let runtime = cdk_rsx_reactor::memory::new_runtime(scope, source(), 1)
            .expect("create Reactor runtime");
        children.runtime.attach(scope, runtime)?;
        let reactor =
            cdk_rsx_reactor::memory::new(scope, Default::default()).expect("create Reactor state");
        children.reactor.attach(scope, reactor)?;
        children.takt.attach(scope, RuntimeMemory::create(scope)?)?;
        children
            .payouts
            .attach(scope, Payout::Memory::create(scope)?)?;
        Ok(root)
    })?;
    bind(actor)
}

fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: the generated startup hook has admitted the retained catalog.
        let store = unsafe { Store::reopen()? };
        bind(store.open(&Mem::KEY)?)
    }
    #[cfg(not(target_family = "wasm"))]
    Err(StoreError::NotInstalled.into())
}

fn shutdown() -> Result<()> {
    cdk_rsx_reactor::ic::shutdown()?;
    with(|app| {
        let runtime = app.service.payouts.runtime_handle();
        runtime.view(app.access).shutdown()?;
        runtime.scheduler().shutdown()
    });
    Ok(())
}
