//! Root composition and one transient service graph.
#[cdk_rsx::root(state = App, init = install, restore = reopen, arguments = (u64, u32))]
pub mod memory;
use crate::scores::{self, Scores};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    scores: Scores,
}
impl App {
    pub(crate) fn install(store: &Store, seed: (u64, u32)) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .scores
                .attach(scope, scores::memory::new(scope, seed)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }
    pub(crate) fn open(store: &Store) -> Result<Self> {
        Self::bind(store.open(&Mem::KEY)?)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let scores = actor.read(|scope, root| {
            Ok(Scores::bind(
                root.children(scope, &Mem::KEY)?
                    .scores
                    .reference(scope)?
                    .ok_or(Error::NotInstalled)?,
            ))
        })?;
        Ok(Self::new(actor, scores))
    }
}
fn install(seed: (u64, u32)) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    save(App::install(&store, seed)?);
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
