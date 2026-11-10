//! Declarative attachment and restoration of the private graph owner.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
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
    #[cfg(target_family = "wasm")]
    fn open(store: &Store) -> Result<Self> {
        Self::bind(store.open(&Mem::KEY)?)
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
        save(App::open(&unsafe { Store::reopen() }?)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::NotInstalled)
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn private_owner_composes_and_does_full_work() {
        super::install(()).unwrap();
        super::with(|app| app.lab().reset(100, true, false));
        super::with(|app| app.lab().seed(0, 0, 1000));
        assert_eq!(super::read(|app| app.lab().status()).edges, 1000);
        let page = super::with(|app| app.lab().neighbors(0, false, Some(0), None, 128));
        assert_eq!(page.edges.len(), 4);
        assert!(!page.has_more);
        let page = super::with(|app| app.lab().neighbors(0, false, None, None, 128));
        assert_eq!(page.edges.len(), 10);
        for kind in 0..4 {
            let work = super::with(|app| app.lab().run(kind, 17, 16, 3, 1000000));
            assert!(work.complete);
        }
    }
}
