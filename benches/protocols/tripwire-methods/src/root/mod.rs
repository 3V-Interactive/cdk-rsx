//! Empty root: the probe has no domain state and makes no persistence claim.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;

use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
}

fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    let actor = store.install(&Mem::KEY, |scope| scope.create(&Mem::KEY, ()))?;
    save(App::new(actor));
    Ok(())
}

fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: generated startup admitted this exact root catalog first.
        let store = unsafe { Store::reopen() }?;
        save(App::new(store.open(&Mem::KEY)?));
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    Err(Error::NotInstalled)
}
