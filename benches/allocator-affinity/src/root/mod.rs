#[cfg_attr(
    feature = "scratch-lifecycle",
    cdk_rsx::root(state = App, init = install, restore = reopen, transients = [crate::lab::CACHE, crate::scratch::STATE])
)]
#[cfg_attr(
    not(feature = "scratch-lifecycle"),
    cdk_rsx::root(state = App, init = install, restore = reopen, transients = [crate::lab::CACHE])
)]
pub mod memory;
use crate::lab::{self, Lab};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;
#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    lab: Lab,
}
impl App {
    fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .lab
                .attach(scope, lab::memory::new(scope)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let lab = actor.read(|scope, root| {
            Ok(Lab::bind(
                root.children(scope, &Mem::KEY)?
                    .lab
                    .reference(scope)?
                    .ok_or(Error::NotInstalled)?,
            ))
        })?;
        Ok(Self::new(actor, lab))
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
        let store = unsafe { Store::reopen() }?;
        save(App::bind(store.open(&Mem::KEY)?)?);
        #[cfg(feature = "scratch-reject")]
        crate::scratch::reject_restore();
        #[cfg(not(feature = "scratch-reject"))]
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::NotInstalled)
    }
}
