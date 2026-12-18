//! Attachments, sole-provider construction and transient service wiring only.
#[cfg_attr(feature = "v2", cdk_rsx::root(state = App, init = install, restore = reopen,
    previous = [memory::v1::Memory]))]
#[cfg_attr(not(feature = "v2"), cdk_rsx::root(state = App, init = install, restore = reopen))]
pub mod memory;
use crate::{
    payloads::{self, Payloads},
    records::{self, Records},
};
use cdk_rsx_engine_minima::Arena;
use cdk_rsx_store::{Actor, Error, Result, Store};
use memory::current as Mem;
use std::{cell::RefCell, rc::Rc};

#[cfg(target_family = "wasm")]
pub(crate) type Physical = cdk_rsx_platform::StableMemory;
#[cfg(not(target_family = "wasm"))]
pub(crate) type Physical = cdk_rsx_platform::memory::VecMemory;
pub(crate) type Provider = Rc<RefCell<Arena<Physical>>>;
const HYLIX_CONTRACT: [u8; 32] = [0x63; 32];

#[cdk_rsx::service(actor = actor)]
pub(crate) struct App {
    actor: Actor<Mem::Memory>,
    #[service]
    payloads: Payloads,
    #[service]
    records: Records,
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
            root.reference()
                .children(scope, &Mem::KEY)?
                .payloads
                .attach(
                    scope,
                    payloads::memory::new(scope, &mut *provider.borrow_mut())?,
                )?;
            root.reference()
                .children(scope, &Mem::KEY)?
                .records
                .attach(scope, records::memory::new(scope)?)?;
            Ok(root)
        })?;
        Self::bind(actor, provider)
    }
    fn bind(actor: Actor<Mem::Memory>, provider: Provider) -> Result<Self> {
        let (payloads, records) = actor.read(|scope, root| {
            let children = root.children(scope, &Mem::KEY)?;
            Ok((
                Payloads::bind(
                    children
                        .payloads
                        .reference(scope)?
                        .ok_or(Error::NotInstalled)?,
                    provider,
                ),
                Records::bind(
                    children
                        .records
                        .reference(scope)?
                        .ok_or(Error::NotInstalled)?,
                ),
            ))
        })?;
        Ok(Self::new(actor, payloads, records))
    }
    #[cfg(target_family = "wasm")]
    fn open(store: Store) -> Result<Self> {
        // Before owner conversion, only the admitted source owner opens the descriptor.
        #[cfg(feature = "v2")]
        let descriptor = {
            use cdk_rsx_store::ModuleMemory;
            if store.root_contract()? == memory::v1::Memory::CONTRACT {
                let preliminary = store.open(&memory::v1::KEY)?;
                preliminary.read(|scope, root| {
                    let child = root
                        .children(scope, &memory::v1::KEY)?
                        .payloads
                        .reference(scope)?
                        .ok_or(Error::NotInstalled)?;
                    payloads::descriptor_v1(scope, child)
                })?
            } else {
                let preliminary = store.open(&Mem::KEY)?;
                preliminary.read(|scope, root| {
                    let child = root
                        .children(scope, &Mem::KEY)?
                        .payloads
                        .reference(scope)?
                        .ok_or(Error::NotInstalled)?;
                    payloads::descriptor(scope, child)
                })?
            }
        };
        #[cfg(not(feature = "v2"))]
        let preliminary = store.open(&Mem::KEY)?;
        #[cfg(not(feature = "v2"))]
        let descriptor = preliminary.read(|scope, root| {
            let child = root
                .children(scope, &Mem::KEY)?
                .payloads
                .reference(scope)?
                .ok_or(Error::NotInstalled)?;
            payloads::descriptor(scope, child)
        })?;
        // SAFETY: old-code generated teardown dropped every transient provider.
        // This root acquires the sole physical stable capability and shares it
        // through Minima; Hylix never independently acquires StableMemory.
        let arena =
            Arena::open(unsafe { Physical::acquire() }, descriptor).map_err(|_| Error::Arena)?;
        let store = store.with_hylix(
            cdk_rsx_engine_hylix::Arena::open(arena.hylix_memory(), HYLIX_CONTRACT)
                .map_err(|_| Error::Hylix)?,
        )?;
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
        Self::bind(actor, Rc::new(RefCell::new(arena)))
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
        // SAFETY: canonical startup admitted the exact retained catalog.
        let store = unsafe { Store::reopen() }?;
        save(App::open(store)?);
        #[cfg(feature = "trap-upgrade")]
        crate::trap_restoration();
        #[cfg(feature = "fail-migration")]
        return crate::fail_after_migration();
        #[cfg(not(any(feature = "trap-upgrade", feature = "fail-migration")))]
        Ok(())
    }
    #[cfg(not(target_family = "wasm"))]
    Err(Error::NotInstalled)
}

#[cfg(test)]
mod tests {
    #[test]
    fn both_engines_keep_their_values_and_generations() {
        super::install(()).unwrap();
        crate::seed_both(256);
        let expected = crate::api::ObsoleteGenerations {
            live: if cfg!(feature = "v2") { 0 } else { 256 },
            stale: 0,
        };
        assert_eq!(
            super::read(|app| app.records().obsolete_generations()),
            expected
        );
        let original = crate::snapshot_both();
        assert_eq!(original.minima.values.len(), 256);
        assert_eq!(original.hylix.keys, (0..256).collect::<Vec<_>>());
        assert_eq!(original.hylix.blob.len(), 100_000);

        crate::change_both(1);
        assert_eq!(
            super::read(|app| app.records().obsolete_generations()),
            expected
        );
        let changed = crate::snapshot_both();
        assert_eq!(
            changed.minima.values,
            (0..256).map(|i| i * 17 + 1012).collect::<Vec<_>>()
        );
        assert_eq!(
            changed.hylix.values,
            (0..256).map(|i| i * 31 + 1020).collect::<Vec<_>>()
        );
        assert_eq!(changed.hylix.keys, original.hylix.keys);
        assert_eq!(changed.hylix.blob.len(), 6000);
        assert_eq!(changed.minima.previous_slot, original.minima.current_slot);
        assert_ne!(changed.minima.current_slot, original.minima.current_slot);
        assert!(!changed.minima.previous_valid);
    }
}
