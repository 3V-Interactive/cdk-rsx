//! Bind the workflow service to the same owner on install and restore.
#[cdk_rsx::root(
    state = App, init = install, restore = reopen, shutdown = shutdown,
    error = cdk_rsx_takt::Error, arguments = ()
)]
pub mod memory;

use crate::workflows::permit::{PermitEngine, generated, memory::v1 as Permit};
use cdk_rsx_reactor::scheduler::Scheduler;
use cdk_rsx_store::{Actor, Error as StoreError, Store};
use cdk_rsx_takt::{Result, Runtime, Settings, memory::v1::RuntimeMemory};
use memory::current as Mem;

#[cdk_rsx::service(actor = actor, error = cdk_rsx_takt::Error)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    permits: PermitEngine,
}

impl App {
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let (runtime, permits) = actor.read(|scope, root| {
            let children = root.children(scope, &Mem::KEY)?;
            Ok((
                children
                    .runtime
                    .reference(scope)?
                    .ok_or(StoreError::NotInstalled)?,
                children
                    .permits
                    .reference(scope)?
                    .ok_or(StoreError::NotInstalled)?,
            ))
        })?;
        let scheduler = Scheduler::new(Default::default())?;
        let runtime = Runtime::bind(runtime, Default::default(), scheduler)?;
        let permits = PermitEngine::bind(
            permits,
            1,
            generated::settings(Settings {
                max_pending: 8,
                max_nodes: 4,
                max_results: 128,
                result_retention_nanos: 24 * 60 * 60 * 1_000_000_000,
                ..Default::default()
            }),
            runtime,
        )?;
        Ok(Self::new(actor, permits))
    }
}

fn install(_: ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    let actor = store.install(&Mem::KEY, |scope| {
        let root = scope.create(&Mem::KEY, ())?;
        {
            let children = root.reference().children(scope, &Mem::KEY)?;
            children
                .runtime
                .attach(scope, RuntimeMemory::create(scope)?)?;
            children
                .permits
                .attach(scope, Permit::Memory::create(scope)?)?;
        }
        Ok(root)
    })?;
    save(App::bind(actor)?);
    Ok(())
}

fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: the generated startup hook has admitted the retained catalog.
        let store = unsafe { Store::reopen()? };
        save(App::bind(store.open(&Mem::KEY)?)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    Err(StoreError::NotInstalled.into())
}

fn shutdown() -> Result<()> {
    with(|app| {
        let runtime = app.service.permits.runtime_handle();
        runtime.view(app.access).shutdown()?;
        runtime.scheduler().shutdown()
    });
    Ok(())
}
