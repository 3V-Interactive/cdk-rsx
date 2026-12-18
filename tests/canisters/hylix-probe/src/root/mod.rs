//! Persistent composition and the one transient service graph.
mod admission;
#[cdk_rsx::root(init=install, restore=reopen, check=drained, shutdown=clear, arguments=())]
pub mod memory;
use crate::counter::{self, Counter};
use crate::records::{self, Records};
use cdk_rsx::transient::{Reclaimable, ReclaimableKey, TransientRoot};
use cdk_rsx_store::{Access, Actor, Error, ReadScope, Result, Scope, Store};
use memory::current as Mem;

pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    counter: Counter,
    records: Records,
}
impl App {
    fn install(store: &Store) -> Result<Self> {
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .counter
                .attach(scope, counter::memory::new(scope)?)?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .records
                .attach(scope, records::memory::new(scope)?)?;
            Ok(root)
        })?;
        Self::bind(actor)
    }
    fn open(store: &Store) -> Result<Self> {
        #[cfg(feature = "v2")]
        let actor = {
            use cdk_rsx_store::ModuleMemory;
            if store.root_contract()? == memory::v1::Memory::CONTRACT {
                memory::v2::upgrade(store.open(&memory::v1::KEY)?)?
            } else {
                store.open(&Mem::KEY)?
            }
        };
        #[cfg(not(feature = "v2"))]
        let actor = store.open(&Mem::KEY)?;
        Self::bind(actor)
    }
    fn bind(actor: Actor<Mem::Memory>) -> Result<Self> {
        let (counter, records) = actor.read(|scope, root| {
            let children = root.children(scope, &Mem::KEY)?;
            Ok((
                Counter::bind(
                    scope,
                    children
                        .counter
                        .reference(scope)?
                        .ok_or(Error::NotInstalled)?,
                )?,
                Records::bind(
                    children
                        .records
                        .reference(scope)?
                        .ok_or(Error::NotInstalled)?,
                ),
            ))
        })?;
        Ok(Self {
            actor,
            counter,
            records,
        })
    }
    fn read<T>(
        &self,
        f: impl for<'a, 's> FnOnce(View<'a, ReadScope<'s>>) -> Result<T>,
    ) -> Result<T> {
        self.actor.read(|access, _| f(View { app: self, access }))
    }
    fn with<T>(&self, f: impl for<'a, 's> FnOnce(View<'a, Scope<'s>>) -> Result<T>) -> Result<T> {
        self.actor.with(|access, _| f(View { app: self, access }))
    }
}
pub struct View<'a, A: Access> {
    app: &'a App,
    access: &'a A,
}
impl<'a, A: Access> View<'a, A> {
    pub fn counter(&self) -> counter::View<'a, A> {
        self.app.counter.view(self.access)
    }
    pub fn records(&self) -> records::View<'a, A> {
        self.app.records.view(self.access)
    }
}
thread_local! { static APP: Reclaimable<Option<App>> = const { Reclaimable::new() }; }
fn clear_app() {
    drop(APP.take());
}
fn app_clear() -> bool {
    APP.inspect(|slot| slot.is_none_or(Option::is_none))
}
static ROOTS: &[TransientRoot] = &[TransientRoot {
    name: "hylix-probe::APP",
    clear: clear_app,
    is_clear: app_clear,
}];
fn save(app: App) {
    APP.with_borrow_mut(|slot| {
        assert!(slot.is_none());
        *slot = Some(app);
    });
}
// Arena format is independent of the owner-local v1/v2 scalar conversion.
const HYLIX_CONTRACT: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "hylix-probe Hylix arena",
    &[],
    &[
        cdk_rsx_engine_hylix::HYLIX_POLICY,
        if cfg!(feature = "bad-hylix-contract") {
            [0x74; 32]
        } else {
            [0x73; 32]
        },
    ],
);
fn install((): ()) -> Result<()> {
    admission::require();
    #[cfg(target_family = "wasm")]
    let store = {
        let store = Store::initialize()?;
        // SAFETY: this actor installs one provider and drops it in registered
        // old-code teardown before recreating it on restore.
        let bytes = unsafe { cdk_rsx_platform::StableMemory::acquire() };
        #[cfg(not(feature = "bulk-upgrade"))]
        let bytes = crate::qualification::publication::Probe(bytes);
        store.with_hylix(
            cdk_rsx_engine_hylix::Arena::format(bytes, HYLIX_CONTRACT).map_err(|_| Error::Hylix)?,
        )?
    };
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default().with_hylix(
        cdk_rsx_engine_hylix::Arena::format(
            cdk_rsx_platform::memory::VecMemory::new(),
            HYLIX_CONTRACT,
        )
        .map_err(|_| Error::Hylix)?,
    )?;
    save(App::install(&store)?);
    admission::publish();
    Ok(())
}
fn reopen() -> Result<()> {
    admission::require();
    #[cfg(target_family = "wasm")]
    {
        // SAFETY: canonical startup admitted all retained physical contracts.
        let store = unsafe { Store::reopen() }?;
        // SAFETY: old-code teardown dropped the unique previous provider.
        let bytes = unsafe { cdk_rsx_platform::StableMemory::acquire() };
        #[cfg(not(feature = "bulk-upgrade"))]
        let bytes = crate::qualification::publication::Probe(bytes);
        let store = store.with_hylix(
            cdk_rsx_engine_hylix::Arena::open(bytes, HYLIX_CONTRACT).map_err(|_| Error::Hylix)?,
        )?;
        #[cfg(feature = "bulk-upgrade")]
        let bulk_conversion = {
            use cdk_rsx_store::ModuleMemory;
            store.root_contract()? == memory::v1::Memory::CONTRACT
        };
        save(App::open(&store)?);
        admission::publish();
        #[cfg(feature = "bulk-upgrade")]
        if bulk_conversion {
            crate::qualification::bulk_restore();
        }
        #[cfg(feature = "trap-upgrade")]
        crate::qualification::trap_restore();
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
fn clear() -> Result<()> {
    cdk_rsx::transient::run_registered(ROOTS);
    crate::qualification::clear();
    Ok(())
}
fn checked<T>(result: Result<T>) -> T {
    result.unwrap_or_else(|error| cdk_rsx::trap(format!("hylix-probe memory: {error:?}")))
}
pub fn read<T>(f: impl for<'a, 's> FnOnce(View<'a, ReadScope<'s>>) -> Result<T>) -> T {
    checked(APP.with_borrow(|slot| slot.as_ref().expect("root missing").read(f)))
}
pub fn with<T>(f: impl for<'a, 's> FnOnce(View<'a, Scope<'s>>) -> Result<T>) -> T {
    checked(APP.with_borrow(|slot| slot.as_ref().expect("root missing").with(f)))
}
