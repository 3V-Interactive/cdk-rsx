//! The root attaches just the history owner to the shared stable provider.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;

use crate::writes::Observed;
use cdk_rsx_engine_hylix::{Arena, HYLIX_POLICY, WorkingSetConfig};
use cdk_rsx_rechain::{ChainConfig, Limits, Runtime, stable};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;
use std::rc::Rc;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    history: Rc<Runtime>,
}

fn chains() -> [ChainConfig<'static>; 1] {
    [ChainConfig::of::<crate::Log>(
        "test",
        "",
        Limits {
            max_local_records: 3,
            ..Default::default()
        },
    )]
}

impl App {
    fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            let history = stable::new(scope, &chains()).expect("stable owner");
            root.reference()
                .children(scope, &Mem::KEY)?
                .history
                .attach(scope, history)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }

    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let runtime = actor.read(|scope, root| {
            let history = root
                .children(scope, &Mem::KEY)?
                .history
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            Ok(Runtime::bind_stable(scope, history, &chains()).expect("bind history"))
        })?;
        Ok(Self::new(actor, runtime))
    }
}
// A large record must evict dirty segments while dispatch is still in progress.
const CACHE: WorkingSetConfig = WorkingSetConfig {
    segment_bytes: 4096,
    max_segments: 8,
    retain_clean: true,
};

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

    let arena = Arena::format_with_config(Observed(bytes), HYLIX_POLICY, CACHE)
        .map_err(|_| Error::Hylix)?;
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
        let arena = Arena::open_with_config(Observed(bytes), HYLIX_POLICY, CACHE)
            .map_err(|_| Error::Hylix)?;
        let store = store.with_hylix(arena)?;
        save(App::bind(store.open(&Mem::KEY)?)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::NotInstalled)
    }
}
