//! Root composition and one transient service graph.
#[cdk_rsx::root(state = App, init = install, restore = reopen, check = drained)]
pub mod memory;
use crate::counters::{self, Counters};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    counters: Counters,
}
impl App {
    pub(crate) fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .counters
                .attach(scope, counters::memory::new(scope)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }
    pub(crate) fn open(store: &Store) -> Result<Self> {
        Self::bind(store.open(&Mem::KEY)?)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let counters = actor.read(|scope, root| {
            Ok(Counters::bind(
                root.children(scope, &Mem::KEY)?
                    .counters
                    .reference(scope)?
                    .ok_or(Error::NotInstalled)?,
            ))
        })?;
        Ok(Self::new(actor, counters))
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
        // SAFETY: the canonical raw hook admitted the complete catalog first.
        let store = unsafe { Store::reopen() }?;
        save(App::open(&store)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::NotInstalled)
    }
}
fn drained() -> Result<()> {
    cdk_rsx_store::assert_quiescent();
    Ok(())
}
