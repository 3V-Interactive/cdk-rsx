#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;
use crate::ledger::{self, Ledger};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    ledger: Ledger,
}
impl App {
    fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .ledger
                .attach(scope, ledger::memory::new(scope)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let ledger = actor.read(|scope, root| {
            Ok(Ledger::bind(
                root.children(scope, &Mem::KEY)?
                    .ledger
                    .reference(scope)?
                    .ok_or(Error::NotInstalled)?,
            ))
        })?;
        Ok(Self::new(actor, ledger))
    }
}
fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = {
        let store = Store::initialize()?;
        // SAFETY: this root owns one provider; generated shutdown drops App/Store.
        let memory = unsafe { cdk_rsx_platform::StableMemory::acquire() };
        store.with_hylix(
            cdk_rsx_engine_hylix::Arena::format(memory, [0x65; 32]).map_err(|_| Error::Hylix)?,
        )?
    };
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default().with_hylix(
        cdk_rsx_engine_hylix::Arena::format(cdk_rsx_platform::VecMemory::new(), [0x65; 32])
            .map_err(|_| Error::Hylix)?,
    )?;
    save(App::install(&store)?);
    Ok(())
}
fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: the generated hook admitted the complete saved catalog first.
        let store = unsafe { Store::reopen() }?;
        // SAFETY: old-code shutdown dropped the previous provider before KEEP.
        let memory = unsafe { cdk_rsx_platform::StableMemory::acquire() };
        let store = store.with_hylix(
            cdk_rsx_engine_hylix::Arena::open(memory, [0x65; 32]).map_err(|_| Error::Hylix)?,
        )?;
        save(App::bind(store.open(&Mem::KEY)?)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    Err(Error::NotInstalled)
}
