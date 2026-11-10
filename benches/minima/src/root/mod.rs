//! Only attachments, provider setup and transient service wiring live here.
#[cdk_rsx::root(state = App, init = install, restore = reopen)]
pub mod memory;
use crate::{
    sketches::{self, Sketches},
    tables::{self, Tables},
};
use cdk_rsx_engine_minima::Arena;
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;
use std::{cell::RefCell, rc::Rc};

#[cfg(target_family = "wasm")]
pub(crate) type Physical = cdk_rsx_platform::StableMemory;
#[cfg(not(target_family = "wasm"))]
pub(crate) type Physical = cdk_rsx_platform::VecMemory;
pub(crate) type Provider = Rc<RefCell<Arena<Physical>>>;
const HYLIX_CONTRACT: [u8; 32] = [0x42; 32];
#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    tables: Tables,
    #[service]
    sketches: Sketches,
}
impl App {
    fn install(store: Store, arena: Arena<Physical>) -> Result<Self> {
        let store = store.with_hylix(
            cdk_rsx_engine_hylix::Arena::format(arena.hylix_memory(), HYLIX_CONTRACT)
                .map_err(|_| Error::Hylix)?,
        )?;
        let provider = Rc::new(RefCell::new(arena));
        let actor = store.install(&Mem::KEY, |scope| {
            let root = scope.create(&Mem::KEY, ())?;
            let child = tables::memory::new(scope, &mut *provider.borrow_mut())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .tables
                .attach(scope, child)?;
            let sketches = sketches::memory::new(scope, &mut *provider.borrow_mut())?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .sketches
                .attach(scope, sketches)?;
            Ok(root)
        })?;
        Self::bind(actor, provider)
    }
    fn bind(actor: Actor<Mem::Memory>, provider: Provider) -> Result<Self> {
        let tables = actor.read(|scope, root| {
            let reference = root
                .children(scope, &Mem::KEY)?
                .tables
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            Tables::open(scope, reference, provider.clone())
        })?;
        let sketches = actor.read(|scope, root| {
            let reference = root
                .children(scope, &Mem::KEY)?
                .sketches
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            Ok(Sketches::bind(reference, provider.clone()))
        })?;
        Ok(Self::new(actor, tables, sketches))
    }
    #[cfg(target_family = "wasm")]
    fn open(store: Store) -> Result<Self> {
        let preliminary = store.open(&Mem::KEY)?;
        let descriptor = preliminary.read(|scope, root| {
            let reference = root
                .children(scope, &Mem::KEY)?
                .tables
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            tables::descriptor(scope, reference)
        })?;
        // SAFETY: this root acquires the sole physical stable capability.
        let memory = unsafe { Physical::acquire() };
        let arena = Arena::open(memory, descriptor).map_err(|_| Error::Arena)?;
        let store = store.with_hylix(
            cdk_rsx_engine_hylix::Arena::open(arena.hylix_memory(), HYLIX_CONTRACT)
                .map_err(|_| Error::Hylix)?,
        )?;
        Self::bind(store.open(&Mem::KEY)?, Rc::new(RefCell::new(arena)))
    }
}
fn install((): ()) -> Result<()> {
    #[cfg(target_family = "wasm")]
    let store = Store::initialize()?;
    #[cfg(not(target_family = "wasm"))]
    let store = Store::default();
    #[cfg(target_family = "wasm")]
    let memory = unsafe { Physical::acquire() };
    #[cfg(not(target_family = "wasm"))]
    let memory = Physical::new();
    let arena = Arena::format(memory).map_err(|_| Error::Arena)?;
    save(App::install(store, arena)?);
    Ok(())
}
fn reopen() -> Result<()> {
    #[cfg(target_family = "wasm")]
    {
        let store = unsafe { Store::reopen() }?;
        save(App::open(store)?);
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    {
        Err(Error::NotInstalled)
    }
}

#[cfg(test)]
#[path = "operations_tests.rs"]
mod operations_tests;
