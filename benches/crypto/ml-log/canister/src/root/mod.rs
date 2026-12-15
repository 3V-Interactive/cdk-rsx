use crate::Log;
use cdk_rsx_store::{Actor, Result, Store};
use memory::current as Mem;

#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    log: Log,
}

fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    let actor = store.install(&Mem::KEY, |scope| scope.create(&Mem::KEY, ()))?;
    save(App::new(actor, Log::new(Default::default())));
    Ok(())
}

// The synthetic keys and append cursor are only valid on this fresh install.
fn reopen() -> Result<()> {
    Err(cdk_rsx_store::Error::NotInstalled)
}
