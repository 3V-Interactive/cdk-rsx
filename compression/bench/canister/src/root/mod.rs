//! Declarative composition; restoration creates a fresh transient fixture slot.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;
use crate::driver::{self, Bench};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

#[cfg(test)]
mod tests;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    bench: Bench,
}
impl App {
    fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .bench
                .attach(scope, driver::memory::new(scope)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let bench = actor.read(|scope, root| {
            let reference = root
                .children(scope, &Mem::KEY)?
                .bench
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            Ok(Bench::bind(reference, Default::default()))
        })?;
        Ok(Self::new(actor, bench))
    }
}
fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    save(App::install(&store)?);
    Ok(())
}
fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: generated startup has admitted the exact memory catalog.
        let store = unsafe { Store::reopen() }?;
        save(App::bind(store.open(&Mem::KEY)?)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::NotInstalled)
    }
}
