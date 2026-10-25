//! Composition only: the root owns Branches and Settings; Branches owns inventories.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;
use crate::{branches, settings};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;
use std::rc::Rc;
#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    branches: Rc<branches::Branches>,
    #[service]
    settings: Rc<settings::Settings>,
    #[service]
    checkout: crate::checkout::Checkout,
}
impl App {
    pub(crate) fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            let children = root.reference().children(scope, &Mem::KEY)?;
            children
                .branches
                .attach(scope, branches::memory::new(scope)?)?;
            children
                .settings
                .attach(scope, settings::memory::new(scope)?)?;
            drop(children);
            Ok(root)
        })?;
        Self::bind(actor)
    }
    pub(crate) fn open(store: &Store) -> Result<Self> {
        Self::bind(store.open(&Mem::KEY)?)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let (branches, settings) = actor.read(|scope, root| {
            let children = root.children(scope, &Mem::KEY)?;
            Ok((
                branches::Branches::bind(
                    children
                        .branches
                        .reference(scope)?
                        .ok_or(Error::NotInstalled)?,
                ),
                settings::Settings::bind(
                    children
                        .settings
                        .reference(scope)?
                        .ok_or(Error::NotInstalled)?,
                ),
            ))
        })?;
        let branches = Rc::new(branches);
        let settings = Rc::new(settings);
        let checkout = crate::checkout::Checkout::new(branches.clone(), settings.clone());
        Ok(Self::new(actor, branches, settings, checkout))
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
        // SAFETY: canonical startup admitted every source module before opening memory.
        let store = unsafe { Store::reopen() }?;
        save(App::open(&store)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::NotInstalled)
    }
}
