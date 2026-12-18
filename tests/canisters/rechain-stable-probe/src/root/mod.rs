//! Stable history plus retained credits and one replay slot.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;

use crate::{
    credits::{self, Credits, Payments},
    writes::Observed,
};
use cdk_rsx_engine_hylix::{Arena, HYLIX_POLICY, WorkingSetConfig};
use cdk_rsx_rechain::{
    Chain,
    idempotency::{self, Idempotency},
};
use cdk_rsx_rechain::{ChainConfig, Limits, Runtime, stable};
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;
use std::rc::Rc;

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    history: Rc<Runtime>,
    #[service]
    credits: Credits,
}

fn chains() -> [ChainConfig<'static>; 2] {
    [
        ChainConfig::of::<crate::Log>(
            "test",
            "",
            Limits {
                max_local_records: 3,
                ..Default::default()
            },
        ),
        ChainConfig::of::<Payments>("payments", "", Limits::default()),
    ]
}

impl App {
    fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            let history = stable::new(scope, &chains()).expect("stable owner");
            let children = root.reference().children(scope, &Mem::KEY)?;
            children.history.attach(scope, history)?;
            children.credits.attach(scope, credits::create(scope)?)?;
            let replay = idempotency::memory::new(scope, Payments::ID, 1).expect("replay owner");
            children.replay.attach(scope, replay)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }

    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let (runtime, credits) = actor.read(|scope, root| {
            let children = root.children(scope, &Mem::KEY)?;
            let credits = children
                .credits
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            let replay = children
                .replay
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            let history = children
                .history
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            Ok((
                Runtime::bind_stable(scope, history, &chains()).expect("bind history"),
                Credits::bind(
                    credits,
                    Idempotency::bind(scope, replay, Payments::ID, 1).expect("bind replay"),
                ),
            ))
        })?;
        Ok(Self::new(actor, runtime, credits))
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
