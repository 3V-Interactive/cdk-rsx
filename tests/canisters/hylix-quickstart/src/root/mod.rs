//! Compose one retained root, one Hylix owner and its transient service.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;

use crate::counter::{self, Counter};
use cdk_rsx_engine_hylix::{Arena, HYLIX_POLICY};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    counter: Counter,
}

impl App {
    fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .counter
                .attach(scope, counter::memory::v1::new(scope)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }

    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let counter = actor.read(|scope, root| {
            let reference = root
                .children(scope, &Mem::KEY)?
                .counter
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            Ok(Counter::bind(reference))
        })?;
        Ok(Self::new(actor, counter))
    }
}

fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let (store, bytes) = {
        let store = Store::initialize()?;
        // SAFETY: this is the actor's only stable-memory provider. The actor
        // owns it until the generated pre-upgrade hook drops its services.
        let bytes = unsafe { cdk_rsx_platform::StableMemory::acquire() };
        (store, bytes)
    };
    #[cfg(not(target_family = "wasm"))]
    let (store, bytes) = (Store::default(), cdk_rsx_platform::memory::VecMemory::new());

    let arena = Arena::format(bytes, HYLIX_POLICY).map_err(|_| Error::Hylix)?;
    let store = store.with_hylix(arena)?;
    save(App::install(&store)?);
    Ok(())
}

fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: the canonical startup hook has admitted the retained catalog.
        let store = unsafe { Store::reopen() }?;
        // SAFETY: old-code teardown dropped the previous provider.
        let bytes = unsafe { cdk_rsx_platform::StableMemory::acquire() };
        let arena = Arena::open(bytes, HYLIX_POLICY).map_err(|_| Error::Hylix)?;
        let store = store.with_hylix(arena)?;
        save(App::bind(store.open(&Mem::KEY)?)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::NotInstalled)
    }
}
