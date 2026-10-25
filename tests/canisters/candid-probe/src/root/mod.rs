//! Retained child attachment and ordinary generated root lifecycle.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;
use crate::sentinels::{self, Sentinels};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;
#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    sentinels: Sentinels,
}
impl App {
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let sentinels = actor.read(|scope, root| {
            Ok(Sentinels::bind(
                root.children(scope, &Mem::KEY)?
                    .sentinels
                    .reference(scope)?
                    .ok_or(Error::NotInstalled)?,
            ))
        })?;
        Ok(Self::new(actor, sentinels))
    }
}
fn install((): ()) -> Result<()> {
    crate::codec::register_test_provider();
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    let actor = store.install(&Mem::KEY, |scope| {
        let root = scope.create(&Mem::KEY, ())?;
        root.reference()
            .children(scope, &Mem::KEY)?
            .sentinels
            .attach(scope, sentinels::memory::new(scope)?)?;
        Ok(root)
    })?;
    save(App::bind(actor)?);
    Ok(())
}
fn reopen() -> Result<()> {
    crate::codec::register_test_provider();
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: the generated startup admitted this exact memory catalog.
        let store = unsafe { Store::reopen() }?;
        save(App::bind(store.open(&Mem::KEY)?)?);
        #[cfg(feature = "trap-after-save")]
        {
            with(|app| app.sentinels().put(999, 999));
            cdk_rsx::trap("intentional restore trap after save");
        }
        #[cfg(not(feature = "trap-after-save"))]
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    Err(Error::NotInstalled)
}
