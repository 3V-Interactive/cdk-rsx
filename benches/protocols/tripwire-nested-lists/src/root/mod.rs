//! Declarative actor composition; Orders owns its authorization and counters.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;
use crate::orders::{self, Orders};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    orders: Orders,
}
impl App {
    fn install(store: &Store, owner: cdk_rsx::Principal) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .orders
                .attach(scope, orders::memory::new(scope, owner)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let orders = actor.read(|scope, root| {
            Ok(Orders::bind(
                root.children(scope, &Mem::KEY)?
                    .orders
                    .reference(scope)?
                    .ok_or(Error::NotInstalled)?,
            ))
        })?;
        Ok(Self::new(actor, orders))
    }
}
fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let (store, owner) = (Store::initialize()?, cdk_rsx::api::msg_caller());
    #[cfg(not(target_family = "wasm"))]
    let (store, owner) = (Store::default(), cdk_rsx::Principal::from_slice(&[17]));
    save(App::install(&store, owner)?);
    Ok(())
}
fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: canonical generated startup admitted this exact root catalog.
        let store = unsafe { Store::reopen() }?;
        save(App::bind(store.open(&Mem::KEY)?)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    Err(Error::NotInstalled)
}
