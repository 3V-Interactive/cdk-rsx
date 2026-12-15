use crate::Bench;
use cdk_rsx_store::{Actor, Result, Store};
use memory::current as Mem;

#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    bench: Bench,
}

fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    let actor = store.install(&Mem::KEY, |scope| scope.create(&Mem::KEY, ()))?;
    save(App::new(
        actor,
        Bench::new(Default::default(), Default::default()),
    ));
    Ok(())
}

fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: generated admission has accepted the retained root catalog.
        let store = unsafe { Store::reopen() }?;
        save(App::new(
            store.open(&Mem::KEY)?,
            Bench::new(Default::default(), Default::default()),
        ));
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    Err(cdk_rsx_store::Error::NotInstalled)
}
