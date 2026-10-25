//! Attachment construction and generated lifecycle only.
#[cdk_rsx::root(state = App, init = install, restore = reopen, transients = [RUNTIME])]
pub mod memory;
use crate::probe::{self, Probe, RUNTIME};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    probe: Probe,
}

impl App {
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let probe = actor.read(|scope, root| {
            Ok(Probe::bind(
                root.children(scope, &Mem::KEY)?
                    .probe
                    .reference(scope)?
                    .ok_or(Error::NotInstalled)?,
            ))
        })?;
        Ok(Self::new(actor, probe))
    }
}

fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    let actor = store.install(&Mem::KEY, |scope| {
        let root = scope.create(&Mem::KEY, ())?;
        root.reference()
            .children(scope, &Mem::KEY)?
            .probe
            .attach(scope, probe::memory::new(scope)?)?;
        Ok(root)
    })?;
    save(App::bind(actor)?);
    Ok(())
}

fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: generated startup admitted the exact target memory catalog.
        let store = unsafe { Store::reopen() }?;
        save(App::bind(store.open(&Mem::KEY)?)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    Err(Error::NotInstalled)
}
